# Записи 1121001–1122000

[По модулям](README.md) · [Предыдущий том](symbols-1121.md) · [Следующий том](symbols-1123.md)

<a id="sym-1121001"></a>

## UE::Cook::FPackagePreloader::SetRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 541 · function

```
void UE::Cook::FPackagePreloader::SetRequestedLoads(TArray<TRefCountPtr<FPackagePreloader>> && InRequestedLoads,bool bMakeActive)
```

AST · строки 541–565

```
544 Объявляет — FPackageDatas& PackageDatas = PackageData.GetPackageDatas();
545 Вызывает check(RequestedLoads.IsEmpty())
549 Перебор — for (TRefCountPtr<FPackagePreloader>& NeedsLoadPreloader : ReverseIterate(InRequestedLoads))
551   Операция — FPackageData& NeedsLoadData(NeedsLoadPreloader->GetPackageData())
552   Если (NeedsLoadData.GetLeafToRootRank() == MAX_uint32)
554     Вызывает NeedsLoadData.SetLeafToRootRank(PackageDatas.GetNextLeafToRootRank())
557   Если (NeedsLoadPreloader->GetState() == EPreloaderState::Inactive && bMakeActive)
559     Вызывает NeedsLoadPreloader->SendToState(EPreloaderState::PendingKick, ESendFlags::QueueAddAndRemove)
562   Вызывает NeedsLoadPreloader->IncrementCountFromRequestedLoads()
564 Записывает в RequestedLoads значение MoveTemp(InRequestedLoads)
```

<a id="sym-1121002"></a>

## UE::Cook::FPackagePreloader::OnExitActive

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 567 · function

```
void UE::Cook::FPackagePreloader::OnExitActive()
```

AST · строки 567–571

```
569 Вызывает ClearPreload()
570 Вызывает EmptyImports()
```

<a id="sym-1121003"></a>

## UE::Cook::FPackagePreloader::NeedsLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 573 · function

```
bool UE::Cook::FPackagePreloader::NeedsLoad()
```

AST · строки 573–586

```
575 Если (WasLoadAttempted())
577   Возвращает false
579 Если (!IsPackageLoaded(PackageData))
581   Возвращает true
585 Возвращает !TryPreload()
```

<a id="sym-1121004"></a>

## UE::Cook::FPackagePreloader::IsHigherPriorityThan

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 588 · function

```
bool UE::Cook::FPackagePreloader::IsHigherPriorityThan(const FPackagePreloader & Other) const
```

AST · строки 588–599

```
590 Если (PackageData.GetUrgency() != Other.PackageData.GetUrgency())
592   Возвращает PackageData.GetUrgency() > Other.PackageData.GetUrgency()
598 Возвращает PackageData.GetLeafToRootRank() < Other.PackageData.GetLeafToRootRank()
```

<a id="sym-1121005"></a>

## UE::Cook::FPackagePreloader::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 601 · function

```
void UE::Cook::FPackagePreloader::SendToState(EPreloaderState NewState,ESendFlags SendFlags)
```

AST · строки 601–658

```
603 Объявляет — TRefCountPtr<FPackagePreloader> KeepRemovalResident;
604 Объявляет — FLoadQueue& LoadQueue = PackageData.GetPackageDatas().GetLoadQueue();
605 Если (EnumHasAnyFlags(SendFlags, ESendFlags::QueueRemove))
607   Записывает в KeepRemovalResident значение this
608   Выбор ветви — switch (State)
610     Ветка EPreloaderState::Inactive
611       Выходит из ближайшего цикла или switch — break;
612     Ветка EPreloaderState::PendingKick
613       Вызывает LoadQueue.PendingKicks.Remove(this)
614       Выходит из ближайшего цикла или switch — break;
615     Ветка EPreloaderState::ActivePreload
616       Вызывает LoadQueue.ActivePreloads.Remove(this)
617       Выходит из ближайшего цикла или switch — break;
618     Ветка EPreloaderState::ReadyForLoad
619       Вызывает LoadQueue.ReadyForLoads.Remove(this)
620       Выходит из ближайшего цикла или switch — break;
621     Ветка default
622       Вызывает checkNoEntry()
623       Выходит из ближайшего цикла или switch — break;
626 Объявляет — bool bActive = State != EPreloaderState::Inactive;
627 Объявляет — bool bNewActive = NewState != EPreloaderState::Inactive;
628 Если (bActive != bNewActive)
630   Если (!bNewActive)
632     Вызывает OnExitActive()
636 Записывает в State значение NewState
638 Если (EnumHasAnyFlags(SendFlags, ESendFlags::QueueAdd))
640   Выбор ветви — switch (State)
642     Ветка EPreloaderState::Inactive
643       Выходит из ближайшего цикла или switch — break;
644     Ветка EPreloaderState::PendingKick
645       Вызывает LoadQueue.PendingKicks.Add(this)
646       Выходит из ближайшего цикла или switch — break;
647     Ветка EPreloaderState::ActivePreload
648       Вызывает LoadQueue.ActivePreloads.Add(this)
649       Выходит из ближайшего цикла или switch — break;
650     Ветка EPreloaderState::ReadyForLoad
651       Вызывает LoadQueue.ReadyForLoads.Add(this)
652       Выходит из ближайшего цикла или switch — break;
653     Ветка default
654       Вызывает checkNoEntry()
655       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121006"></a>

## UE::Cook::FPackagePreloader::PumpLoadsTryStartInboxPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 660 · function

```
bool UE::Cook::FPackagePreloader::PumpLoadsTryStartInboxPackage(UCookOnTheFlyServer & COTFS)
```

AST с фрагментами · строки 660–741

```
662 Объявляет — using namespace UE::Cook;
664 Объявляет — TRingBuffer<FPackageData*>& Inbox = COTFS.PackageDatas->GetLoadQueue().Inbox;
665 Если (Inbox.IsEmpty())
667   Возвращает false
670 Объявляет — FPackageData* PoppedPackageData = Inbox.PopFrontValue();
671 Вызывает check(PoppedPackageData->GetState() == EPackageState::Load)
672 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PoppedPackageData->GetPackagePreloader();
673 Вызывает check(Preloader)
674 Вызывает Preloader->SetIsInInbox(false)
678 Операция — ON_SCOPE_EXIT { if (Preloader->GetState() != EPreloaderState::Inactive) { check(Preloader->GetCountFromRequestedLoads() > 0); } }
686 Если (COTFS.TryCreateRequestCluster(*PoppedPackageData))
688   Возвращает true
693 Если (!COTFS.bPreloadingEnabled || Preloader->IsPackageLoaded() || PoppedPackageData->GetUrgency() == EUrgency::Blocking)
696   Если (Preloader->GetState() != EPreloaderState::ReadyForLoad)
698     Если (!Preloader->HasInitializedRequestedLoads())
700       Вызывает Preloader->SetHasInitializedRequestedLoads(true)
701       Вызывает Preloader->SetRequestedLoads(TArray<TRefCountPtr<FPackagePreloader>>({ Preloader }), false /* bMakeActive */)
704     Вызывает Preloader->SendToState(EPreloaderState::ReadyForLoad, ESendFlags::QueueAddAndRemove)
706   Возвращает true
709 Если (!Preloader->HasInitializedRequestedLoads())
711   Вызывает Preloader->SetHasInitializedRequestedLoads(true)
713   Объявляет — TArray<TRefCountPtr<FPackagePreloader>> NeedsLoadPreloaders;
714   Если (bAllowPreloadImports)
716     Вызывает Preloader->GetNeedsLoadPreloadersInImportTree(NeedsLoadPreloaders)
718   Иначе
720     Вызывает NeedsLoadPreloaders.Add(Preloader)
722   Вызывает check(!NeedsLoadPreloaders.IsEmpty() && NeedsLoadPreloaders[0].GetReference() == Preloader)
723   Вызывает Preloader->SetRequestedLoads(MoveTemp(NeedsLoadPreloaders))
725   Вызывает check(Preloader->GetState() != EPreloaderState::Inactive)
727 Иначе
727   Если (Preloader->GetState() == EPreloaderState::Inactive)
731     Если (!Preloader->HasInitializedRequestedLoads())
733       Вызывает Preloader->SetHasInitializedRequestedLoads(true)
734       Вызывает Preloader->SetRequestedLoads(TArray<TRefCountPtr<FPackagePreloader>>({ Preloader }), false /* bMakeActive */)
737     Вызывает Preloader->SendToState(EPreloaderState::ReadyForLoad, ESendFlags::QueueAddAndRemove)
740 Возвращает true
```

<a id="sym-1121007"></a>

## UE::Cook::FPackagePreloader::PumpLoadsTryKickPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 743 · function

```
bool UE::Cook::FPackagePreloader::PumpLoadsTryKickPreload(UCookOnTheFlyServer & COTFS)
```

AST · строки 743–763

```
745 Объявляет — using namespace UE::Cook;
747 Объявляет — FPackagePreloaderPriorityQueue& PendingKicks = COTFS.PackageDatas->GetLoadQueue().PendingKicks;
748 Если (PendingKicks.IsEmpty())
750   Возвращает false
752 Объявляет — FPackageDataMonitor& Monitor = COTFS.PackageDatas->GetMonitor();
753 Если (Monitor.GetNumPreloadAllocated() >= static_cast<int32>(COTFS.MaxPreloadAllocated))
755   Возвращает false
758 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PendingKicks.PopFront();
759 Вызывает Preloader->TryPreload()
760 Вызывает Preloader->SendToState(EPreloaderState::ActivePreload, ESendFlags::QueueAdd)
762 Возвращает true
```

<a id="sym-1121008"></a>

## UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 765 · function

```
bool UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload(TRefCountPtr<FPackagePreloader> * OutBlocker,FString * OutBlockerReason)
```

AST · строки 765–802

```
777 Объявляет — TRefCountPtr<FPackagePreloader> Blocker;
778 Вызывает TraverseImportGraph( [](FPackagePreloader& Preloader) -> bool // ShouldKeep { // Only look at the imports that are in ActivePreload, per the comment above. Most notably, this includes // ourself, at the root of the import tree. return Preloader.GetState() == EPreloaderState::ActivePreload; }, [&Blocker, OutBlockerReason](FPackagePreloader& Preloader) -> bool // ReportAndIsContinue { if (!Preloader.TryPreload(OutBlockerReason)) { Blocker = &Preloader; return false; // Once we find we will return false, stop searching. } return true; // Keep searching. }, false /* bAllowGather */ )
796 Объявляет — bool bBlocked = Blocker.IsValid();
797 Если (OutBlocker)
799   Записывает в *OutBlocker значение MoveTemp(Blocker)
801 Возвращает !bBlocked
```

<a id="sym-1121009"></a>

## UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload::__anonebeed21d0502

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 780 · function

```
bool UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload::__anonebeed21d0502(FPackagePreloader& Preloader)
```

Лямбда AST · строки 780–784

```
779 Захват лямбды — []
783 Возвращает Preloader.GetState() == EPreloaderState::ActivePreload
```

<a id="sym-1121010"></a>

## UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload::__anonebeed21d0602

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 786 · function

```
bool UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload::__anonebeed21d0602(FPackagePreloader& Preloader)
```

Лямбда AST · строки 786–793

```
785 Захват лямбды — [&Blocker, OutBlockerReason]
787 Если (!Preloader.TryPreload(OutBlockerReason))
789   Записывает в Blocker значение &Preloader
790   Возвращает false
792 Возвращает true
```

<a id="sym-1121011"></a>

## UE::Cook::FPackagePreloader::PumpLoadsMarkLoadAttemptComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 804 · function

```
void UE::Cook::FPackagePreloader::PumpLoadsMarkLoadAttemptComplete()
```

AST · строки 804–809

```
806 Вызывает SetLoadAttempted(true)
808 Вызывает SendToState(EPreloaderState::Inactive, ESendFlags::QueueNone)
```

<a id="sym-1121012"></a>

## UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Set

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 811 · function

```
void UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Set(TSharedPtr<FPreloadableArchive> && InPtr,FPackageData & Owner)
```

Границы Ctags · строки 811–819

```
813 Вызывает Reset(Owner)
814 Если (InPtr)
816   Записывает в Ptr значение MoveTemp(InPtr)
817   Вызывает Owner.GetPackageDatas().GetMonitor().OnPreloadAllocatedChanged(Owner, true)
```

<a id="sym-1121013"></a>

## UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Reset

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 821 · function

```
void UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Reset(FPackageData & Owner)
```

Границы Ctags · строки 821–828

```
823 Если (Ptr)
825   Вызывает Owner.GetPackageDatas().GetMonitor().OnPreloadAllocatedChanged(Owner, false)
826   Вызывает Ptr.Reset()
```

<a id="sym-1121014"></a>

## UE::Cook::FPackagePreloaderPriorityWrapper::operator <

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 830 · function

```
bool UE::Cook::FPackagePreloaderPriorityWrapper::operator <(const FPackagePreloaderPriorityWrapper & Other) const
```

AST · строки 830–835

```
832 Вызывает check(Payload.IsValid() && Other.Payload.IsValid())
834 Возвращает Payload->IsHigherPriorityThan(*Other.Payload)
```

<a id="sym-1121015"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 837 · function

```
bool UE::Cook::FPackagePreloaderPriorityQueue::IsEmpty() const
```

Возвращает результат Heap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает Heap.IsEmpty()
```

<a id="sym-1121016"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 842 · function

```
void UE::Cook::FPackagePreloaderPriorityQueue::Add(TRefCountPtr<FPackagePreloader> Preloader)
```

AST · строки 842–845

```
844 Вызывает Heap.HeapPush(FPackagePreloaderPriorityWrapper{ MoveTemp(Preloader) })
```

<a id="sym-1121017"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 847 · function

```
void UE::Cook::FPackagePreloaderPriorityQueue::Remove(const TRefCountPtr<FPackagePreloader> & Preloader)
```

AST · строки 847–857

```
849 Объявляет — int32 Index = Heap.IndexOfByPredicate([&Preloader](const FPackagePreloaderPriorityWrapper& Element) { return Element.Payload == Preloader; });
853 Если (Index != INDEX_NONE)
855   Вызывает Heap.HeapRemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1121018"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::Remove::__anonebeed21d0702

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 850 · function

```
UE::Cook::FPackagePreloaderPriorityQueue::Remove::__anonebeed21d0702(const FPackagePreloaderPriorityWrapper& Element)
```

Лямбда AST · строки 850–852

```
849 Захват лямбды — [&Preloader]
851 Возвращает Element.Payload == Preloader
```

<a id="sym-1121019"></a>

## UE::Cook::FPackagePreloaderPriorityQueue::PopFront

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 859 · function

```
TRefCountPtr<FPackagePreloader> UE::Cook::FPackagePreloaderPriorityQueue::PopFront()
```

AST · строки 859–864

```
861 Объявляет — FPackagePreloaderPriorityWrapper Wrapper;
862 Вызывает Heap.HeapPop(Wrapper, EAllowShrinking::No)
863 Возвращает MoveTemp(Wrapper.Payload)
```

<a id="sym-1121020"></a>

## UE::Cook::FLoadQueue::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 866 · function

```
bool UE::Cook::FLoadQueue::IsEmpty()
```

Возвращает результат InProgress.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–869

```
868 Возвращает InProgress.IsEmpty()
```

<a id="sym-1121021"></a>

## UE::Cook::FLoadQueue::Num

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 871 · function

```
int32 UE::Cook::FLoadQueue::Num() const
```

Возвращает результат InProgress.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает InProgress.Num()
```

<a id="sym-1121022"></a>

## UE::Cook::FLoadQueue::Add

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 876 · function

```
void UE::Cook::FLoadQueue::Add(FPackageData * PackageData)
```

AST · строки 876–891

```
878 Объявляет — bool bAlreadyInSet;
882 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PackageData->GetPackagePreloader();
883 Вызывает check(Preloader)
885 Вызывает InProgress.Add(PackageData, &bAlreadyInSet)
886 Если (!bAlreadyInSet)
888   Вызывает Inbox.Add(PackageData)
889   Вызывает Preloader->SetIsInInbox(true)
```

<a id="sym-1121023"></a>

## UE::Cook::FLoadQueue::Contains

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 893 · function

```
bool UE::Cook::FLoadQueue::Contains(const FPackageData * PackageData) const
```

Возвращает результат InProgress.Contains с аргументами PackageData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает InProgress.Contains(PackageData)
```

<a id="sym-1121024"></a>

## UE::Cook::FLoadQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 898 · function

```
uint32 UE::Cook::FLoadQueue::Remove(FPackageData * PackageData)
```

AST · строки 898–916

```
900 Объявляет — uint32 Result = static_cast<uint32>(InProgress.Remove(PackageData));
901 Если (Result == 0)
903   Возвращает 0
906 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PackageData->GetPackagePreloader();
907 Если (Preloader && Preloader->IsInInbox())
909   Вызывает Inbox.Remove(PackageData)
910   Вызывает Preloader->SetIsInInbox(false)
915 Возвращает Result
```

<a id="sym-1121025"></a>

## UE::Cook::FLoadQueue::UpdateUrgency

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 918 · function

```
void UE::Cook::FLoadQueue::UpdateUrgency(FPackageData * PackageData,EUrgency bOldUrgency,EUrgency NewUrgency)
```

AST · строки 918–945

```
920 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PackageData->GetPackagePreloader();
921 Если (!Preloader)
924   Завершает вызов без значения
926 Выбор ветви — switch (Preloader->GetState())
928   Ветка EPreloaderState::Inactive
930     Выходит из ближайшего цикла или switch — break;
931   Ветка EPreloaderState::PendingKick
932     Вызывает PendingKicks.Remove(Preloader)
933     Вызывает PendingKicks.Add(Preloader)
934     Выходит из ближайшего цикла или switch — break;
935   Ветка EPreloaderState::ActivePreload
936     Выходит из ближайшего цикла или switch — break;
937   Ветка EPreloaderState::ReadyForLoad
938     Вызывает ReadyForLoads.Remove(Preloader)
939     Вызывает ReadyForLoads.AddFront(Preloader)
940     Выходит из ближайшего цикла или switch — break;
941   Ветка default
942     Вызывает checkNoEntry()
943     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121026"></a>

## UE::Cook::FLoadQueue::begin

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 947 · function

```
TSet<FPackageData * >::TRangedForIterator UE::Cook::FLoadQueue::begin()
```

Возвращает результат InProgress.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает InProgress.begin()
```

<a id="sym-1121027"></a>

## UE::Cook::FLoadQueue::end

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.cpp, строка 952 · function

```
TSet<FPackageData * >::TRangedForIterator UE::Cook::FLoadQueue::end()
```

Возвращает результат InProgress.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает InProgress.end()
```

<a id="sym-1121028"></a>

## UE::Cook::FPackagePreloader::FPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 25 · prototype

```
UE::Cook::FPackagePreloader::FPackagePreloader(FPackageData & InPackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121082)

<a id="sym-1121029"></a>

## UE::Cook::FPackagePreloader::~FPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 26 · prototype

```
UE::Cook::FPackagePreloader::~FPackagePreloader()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120981)

<a id="sym-1121030"></a>

## UE::Cook::FPackagePreloader::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 28 · prototype

```
FPackageData & UE::Cook::FPackagePreloader::GetPackageData()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121083)

<a id="sym-1121031"></a>

## UE::Cook::FPackagePreloader::GetState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 30 · prototype

```
EPreloaderState UE::Cook::FPackagePreloader::GetState() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121084)

<a id="sym-1121032"></a>

## UE::Cook::FPackagePreloader::Shutdown

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 33 · prototype

```
void UE::Cook::FPackagePreloader::Shutdown()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120982)

Комментарий исходника

```
Free any IO requests or buffers, and remove all references to any other FPackagePreloaders.
```

<a id="sym-1121033"></a>

## UE::Cook::FPackagePreloader::SetSelfReference

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 36 · prototype

```
void UE::Cook::FPackagePreloader::SetSelfReference()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121086)

Комментарий исходника

```
Set the SelfReference that keeps this object in memory while the owner package is using it.
```

<a id="sym-1121034"></a>

## UE::Cook::FPackagePreloader::ClearSelfReference

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 38 · prototype

```
void UE::Cook::FPackagePreloader::ClearSelfReference()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121087)

Комментарий исходника

```
Clear the SelfReference; the owner package is done using this object.
```

<a id="sym-1121035"></a>

## UE::Cook::FPackagePreloader::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 41 · prototype

```
void UE::Cook::FPackagePreloader::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120994)

Комментарий исходника

```
Clear our completion records; we need to reevaluate them since packages have been removed from memory.
```

<a id="sym-1121036"></a>

## UE::Cook::FPackagePreloader::OnPackageLeaveLoadState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 43 · prototype

```
void UE::Cook::FPackagePreloader::OnPackageLeaveLoadState()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120995)

Комментарий исходника

```
Called when the owner package exits the loadstate; clears reference counts of requested imports.
```

<a id="sym-1121037"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 45 · prototype

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded() const
```

[Разбор связанной реализации](symbols-1121.md#sym-1120996)

Комментарий исходника

```
Return whether the Preloader's package is loaded.
```

<a id="sym-1121038"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 47 · prototype

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded(const FPackageData & InPackageData)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120997)

Комментарий исходника

```
Return whether the given PackageData's package is loaded.
```

<a id="sym-1121039"></a>

## UE::Cook::FPackagePreloader::IsPackageLoaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 48 · prototype

```
bool UE::Cook::FPackagePreloader::IsPackageLoaded(FName InPackageName)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120998)

<a id="sym-1121040"></a>

## UE::Cook::FPackagePreloader::GetCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 49 · prototype

```
int32 UE::Cook::FPackagePreloader::GetCountFromRequestedLoads()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121088)

<a id="sym-1121041"></a>

## UE::Cook::FPackagePreloader::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 55 · prototype

```
void UE::Cook::FPackagePreloader::SendToState(EPreloaderState NewState,ESendFlags SendFlags)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121005)

Комментарий исходника

```
State transition function that calls OnEnter/OnExit functions and (optionally) removes and adds the
PackagePreloader to the container for its state.
```

<a id="sym-1121042"></a>

## UE::Cook::FPackagePreloader::PumpLoadsTryStartInboxPackage

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 58 · prototype

```
bool UE::Cook::FPackagePreloader::PumpLoadsTryStartInboxPackage(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121006)

Комментарий исходника

```
UCookOnTheFlyServer::PumpLoads helper functions, see comments in PumpLoads.
```

<a id="sym-1121043"></a>

## UE::Cook::FPackagePreloader::PumpLoadsTryKickPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 59 · prototype

```
bool UE::Cook::FPackagePreloader::PumpLoadsTryKickPreload(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121007)

<a id="sym-1121044"></a>

## UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 60 · prototype

```
bool UE::Cook::FPackagePreloader::PumpLoadsIsReadyToLeavePreload(TRefCountPtr<FPackagePreloader> * OutBlocker=nullptr,FString * OutBlockerReason=nullptr)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121008)

<a id="sym-1121045"></a>

## UE::Cook::FPackagePreloader::PumpLoadsMarkLoadAttemptComplete

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 61 · prototype

```
void UE::Cook::FPackagePreloader::PumpLoadsMarkLoadAttemptComplete()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121011)

<a id="sym-1121046"></a>

## UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Get

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 70 · function

```
const TSharedPtr<FPreloadableArchive> & UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Get()
```

Границы Ctags · строки 70–70

```
70 Возвращает Ptr
```

<a id="sym-1121047"></a>

## UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Set

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 71 · prototype

```
void UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Set(TSharedPtr<FPreloadableArchive> && InPtr,FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121012)

<a id="sym-1121048"></a>

## UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Reset

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 72 · prototype

```
void UE::Cook::FPackagePreloader::FTrackedPreloadableFilePtr::Reset(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121013)

<a id="sym-1121049"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 84 · prototype

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsSucceeded() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121101)

<a id="sym-1121050"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 85 · prototype

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsFailed() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121102)

<a id="sym-1121051"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsCompleted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 86 · prototype

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsCompleted() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121103)

<a id="sym-1121052"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 88 · prototype

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetSucceeded()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121104)

<a id="sym-1121053"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 89 · prototype

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetFailed()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121105)

<a id="sym-1121054"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::GetRequestID

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 91 · prototype

```
int32 UE::Cook::FPackagePreloader::FAsyncRequest::GetRequestID() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121106)

<a id="sym-1121055"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetRequestID

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 92 · prototype

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetRequestID(int32 InRequestID)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121107)

<a id="sym-1121056"></a>

## UE::Cook::FPackagePreloader::HasInitializedRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 114 · prototype

```
bool UE::Cook::FPackagePreloader::HasInitializedRequestedLoads() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121089)

<a id="sym-1121057"></a>

## UE::Cook::FPackagePreloader::SetHasInitializedRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 115 · prototype

```
void UE::Cook::FPackagePreloader::SetHasInitializedRequestedLoads(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121090)

<a id="sym-1121058"></a>

## UE::Cook::FPackagePreloader::IsInInbox

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 116 · prototype

```
bool UE::Cook::FPackagePreloader::IsInInbox() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121091)

<a id="sym-1121059"></a>

## UE::Cook::FPackagePreloader::SetIsInInbox

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 117 · prototype

```
void UE::Cook::FPackagePreloader::SetIsInInbox(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121092)

<a id="sym-1121060"></a>

## UE::Cook::FPackagePreloader::WasLoadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 118 · prototype

```
bool UE::Cook::FPackagePreloader::WasLoadAttempted() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121093)

<a id="sym-1121061"></a>

## UE::Cook::FPackagePreloader::SetLoadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 119 · prototype

```
void UE::Cook::FPackagePreloader::SetLoadAttempted(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121094)

<a id="sym-1121062"></a>

## UE::Cook::FPackagePreloader::IsPreloadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 120 · prototype

```
bool UE::Cook::FPackagePreloader::IsPreloadAttempted() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121095)

<a id="sym-1121063"></a>

## UE::Cook::FPackagePreloader::SetIsPreloadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 121 · prototype

```
void UE::Cook::FPackagePreloader::SetIsPreloadAttempted(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121096)

<a id="sym-1121064"></a>

## UE::Cook::FPackagePreloader::IsPreloaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 122 · prototype

```
bool UE::Cook::FPackagePreloader::IsPreloaded() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121097)

<a id="sym-1121065"></a>

## UE::Cook::FPackagePreloader::SetIsPreloaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 123 · prototype

```
void UE::Cook::FPackagePreloader::SetIsPreloaded(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121098)

<a id="sym-1121066"></a>

## UE::Cook::FPackagePreloader::IsImportsGathered

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 124 · prototype

```
bool UE::Cook::FPackagePreloader::IsImportsGathered() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121099)

<a id="sym-1121067"></a>

## UE::Cook::FPackagePreloader::SetIsImportsGathered

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 125 · prototype

```
void UE::Cook::FPackagePreloader::SetIsImportsGathered(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121100)

<a id="sym-1121068"></a>

## UE::Cook::FPackagePreloader::SetState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 127 · prototype

```
void UE::Cook::FPackagePreloader::SetState(EPreloaderState Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121085)

<a id="sym-1121069"></a>

## UE::Cook::FPackagePreloader::ClearPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 129 · prototype

```
void UE::Cook::FPackagePreloader::ClearPreload()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120993)

Комментарий исходника

```
Clear any allocated preload data.
```

<a id="sym-1121070"></a>

## UE::Cook::FPackagePreloader::EmptyImports

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 130 · prototype

```
void UE::Cook::FPackagePreloader::EmptyImports()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120989)

<a id="sym-1121071"></a>

## UE::Cook::FPackagePreloader::GatherUnloadedImports

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 132 · prototype

```
void UE::Cook::FPackagePreloader::GatherUnloadedImports()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120988)

Комментарий исходника

```
Gather imports from the AssetRegistry, but skip Preloads that return true for NeedsLoad.
```

<a id="sym-1121072"></a>

## UE::Cook::FPackagePreloader::TraverseImportGraph

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 150 · prototype

```
void UE::Cook::FPackagePreloader::TraverseImportGraph(ShouldKeepFunc && ShouldKeep,ReportAndIsContinueFunc && ReportAndIsContinue,bool bAllowGather)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120983)

Комментарий исходника

```
Traverse the import tree of this Preloader, optionally gathering imports from the asset registry if they have not
already been gathered. For each package found, if loaded skip it, otherwise add it to the list of imports needed
by the referencer, and make its PackagePreloader active in the loadqueue.

Caller can specify skipping a given import and not reporting it or its transitive imports.
Caller provides a Report function that is called for each reported import.
Packages are reported in root-to-leaf order. If a cycle is present, order in the cycle is arbitrary.

bool ShouldKeep(FPackagePreloader&) -> should Report be called and the preloader be explored.
bool ReportAndIsContinue(FPackagePreloader&) -> should the search continue.

If bAllowGather is true, caller must activate all inactive reported PackagePreloaders, otherwise
they will hold imports in the inactive state which is not valid.
```

<a id="sym-1121073"></a>

## UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 156 · prototype

```
void UE::Cook::FPackagePreloader::GetNeedsLoadPreloadersInImportTree(TArray<TRefCountPtr<FPackagePreloader>> & OutPreloaders)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120985)

Комментарий исходника

```
TraverseImportGraph and return all the discovered needs-loading imports. The output list is
in root to leaf order.
```

<a id="sym-1121074"></a>

## UE::Cook::FPackagePreloader::TryPreload

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 162 · prototype

```
bool UE::Cook::FPackagePreloader::TryPreload(FString * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1121.md#sym-1120990)

Комментарий исходника

```
Try to preload just the file for this PackagePreloader's owner package, does not consider imports.
Return true if preloading is complete (succeeded or failed or was skipped).
```

<a id="sym-1121075"></a>

## UE::Cook::FPackagePreloader::IncrementCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 165 · prototype

```
void UE::Cook::FPackagePreloader::IncrementCountFromRequestedLoads()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120999)

Комментарий исходника

```
Increment the countfromrequestedloads. When it is decremented back to zero, the preload+load is cancelled.
```

<a id="sym-1121076"></a>

## UE::Cook::FPackagePreloader::DecrementCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 167 · prototype

```
void UE::Cook::FPackagePreloader::DecrementCountFromRequestedLoads()
```

[Разбор связанной реализации](symbols-1121.md#sym-1121000)

Комментарий исходника

```
Decrement the countfromrequestedloads. When it is reaches zero, the preload+load is cancelled.
```

<a id="sym-1121077"></a>

## UE::Cook::FPackagePreloader::SetRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 175 · prototype

```
void UE::Cook::FPackagePreloader::SetRequestedLoads(TArray<TRefCountPtr<FPackagePreloader>> && InRequestedLoads,bool bMakeActive=true)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121001)

Комментарий исходника

```
Set the list of packages that are in the import tree of this one and have not loaded yet.
Each one will have its CountFromRequestedLoads incremented to keep it in an active state until
done loading.
InRequestedLoads must be in Root to Leaf order; that order is used to define the priority of
packages in PendingKick queue (leafwards packages are kicked earlier).
```

<a id="sym-1121078"></a>

## UE::Cook::FPackagePreloader::OnExitActive

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 180 · prototype

```
void UE::Cook::FPackagePreloader::OnExitActive()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121002)

Комментарий исходника

```
Called when a PackagePreloader leaves the active state (regardless of what state its Package is in) to
clear the resources used during preloading.
```

<a id="sym-1121079"></a>

## UE::Cook::FPackagePreloader::NeedsLoad

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 185 · prototype

```
bool UE::Cook::FPackagePreloader::NeedsLoad()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121003)

Комментарий исходника

```
Report whether the Preloader's package still needs to be loaded.
Performance sideeffect: ClearPreload if it no longer needs to load.
```

<a id="sym-1121080"></a>

## UE::Cook::FPackagePreloader::IsHigherPriorityThan

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 187 · prototype

```
bool UE::Cook::FPackagePreloader::IsHigherPriorityThan(const FPackagePreloader & Other) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121004)

Комментарий исходника

```
Used to decide which PendingKick PackagePreloaders should next be preloaded.
```

<a id="sym-1121081"></a>

## UE::Cook::FPackagePreloader::InitializeConfig

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 189 · prototype

```
void UE::Cook::FPackagePreloader::InitializeConfig()
```

[Разбор связанной реализации](symbols-1121.md#sym-1120980)

<a id="sym-1121082"></a>

## UE::Cook::FPackagePreloader::FPackagePreloader

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 227 · function

```
UE::Cook::FPackagePreloader::FPackagePreloader(FPackageData & InPackageData)
```

AST · строки 227–234

```
228 Инициализирует — : PackageData(InPackageData)
230 Если (!bConfigInitialized)
232   Вызывает InitializeConfig()
```

<a id="sym-1121083"></a>

## UE::Cook::FPackagePreloader::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 236 · function

```
FPackageData & UE::Cook::FPackagePreloader::GetPackageData()
```

Границы Ctags · строки 236–239

```
238 Возвращает PackageData
```

<a id="sym-1121084"></a>

## UE::Cook::FPackagePreloader::GetState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 241 · function

```
EPreloaderState UE::Cook::FPackagePreloader::GetState() const
```

AST · строки 241–244

```
243 Возвращает State
```

<a id="sym-1121085"></a>

## UE::Cook::FPackagePreloader::SetState

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 246 · function

```
void UE::Cook::FPackagePreloader::SetState(EPreloaderState Value)
```

Выполняет присваивание State из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в State значение Value
```

<a id="sym-1121086"></a>

## UE::Cook::FPackagePreloader::SetSelfReference

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 251 · function

```
void UE::Cook::FPackagePreloader::SetSelfReference()
```

Выполняет присваивание SelfReference из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в SelfReference значение this
```

<a id="sym-1121087"></a>

## UE::Cook::FPackagePreloader::ClearSelfReference

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 256 · function

```
void UE::Cook::FPackagePreloader::ClearSelfReference()
```

Передаёт управление SelfReference.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает SelfReference.SafeRelease()
```

<a id="sym-1121088"></a>

## UE::Cook::FPackagePreloader::GetCountFromRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 261 · function

```
int32 UE::Cook::FPackagePreloader::GetCountFromRequestedLoads()
```

AST · строки 261–264

```
263 Возвращает CountFromRequestedLoads
```

<a id="sym-1121089"></a>

## UE::Cook::FPackagePreloader::HasInitializedRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 266 · function

```
bool UE::Cook::FPackagePreloader::HasInitializedRequestedLoads() const
```

AST · строки 266–269

```
268 Возвращает bHasInitializedRequestedLoads
```

<a id="sym-1121090"></a>

## UE::Cook::FPackagePreloader::SetHasInitializedRequestedLoads

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 271 · function

```
void UE::Cook::FPackagePreloader::SetHasInitializedRequestedLoads(bool bValue)
```

Выполняет присваивание bHasInitializedRequestedLoads из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в bHasInitializedRequestedLoads значение bValue
```

<a id="sym-1121091"></a>

## UE::Cook::FPackagePreloader::IsInInbox

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 276 · function

```
bool UE::Cook::FPackagePreloader::IsInInbox() const
```

AST · строки 276–279

```
278 Возвращает bIsInInbox
```

<a id="sym-1121092"></a>

## UE::Cook::FPackagePreloader::SetIsInInbox

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 281 · function

```
void UE::Cook::FPackagePreloader::SetIsInInbox(bool bValue)
```

Выполняет присваивание bIsInInbox из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в bIsInInbox значение bValue
```

<a id="sym-1121093"></a>

## UE::Cook::FPackagePreloader::WasLoadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 286 · function

```
bool UE::Cook::FPackagePreloader::WasLoadAttempted() const
```

AST · строки 286–289

```
288 Возвращает bWasLoadAttempted
```

<a id="sym-1121094"></a>

## UE::Cook::FPackagePreloader::SetLoadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 291 · function

```
void UE::Cook::FPackagePreloader::SetLoadAttempted(bool bValue)
```

Выполняет присваивание bWasLoadAttempted из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в bWasLoadAttempted значение bValue
```

<a id="sym-1121095"></a>

## UE::Cook::FPackagePreloader::IsPreloadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 296 · function

```
bool UE::Cook::FPackagePreloader::IsPreloadAttempted() const
```

AST · строки 296–299

```
298 Возвращает bIsPreloadAttempted
```

<a id="sym-1121096"></a>

## UE::Cook::FPackagePreloader::SetIsPreloadAttempted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 301 · function

```
void UE::Cook::FPackagePreloader::SetIsPreloadAttempted(bool bValue)
```

Выполняет присваивание bIsPreloadAttempted из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bIsPreloadAttempted значение bValue
```

<a id="sym-1121097"></a>

## UE::Cook::FPackagePreloader::IsPreloaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 306 · function

```
bool UE::Cook::FPackagePreloader::IsPreloaded() const
```

AST · строки 306–309

```
308 Возвращает bIsPreloaded
```

<a id="sym-1121098"></a>

## UE::Cook::FPackagePreloader::SetIsPreloaded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 311 · function

```
void UE::Cook::FPackagePreloader::SetIsPreloaded(bool bValue)
```

Выполняет присваивание bIsPreloaded из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в bIsPreloaded значение bValue
```

<a id="sym-1121099"></a>

## UE::Cook::FPackagePreloader::IsImportsGathered

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 316 · function

```
bool UE::Cook::FPackagePreloader::IsImportsGathered() const
```

AST · строки 316–319

```
318 Возвращает bImportsGathered
```

<a id="sym-1121100"></a>

## UE::Cook::FPackagePreloader::SetIsImportsGathered

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 321 · function

```
void UE::Cook::FPackagePreloader::SetIsImportsGathered(bool bValue)
```

Выполняет присваивание bImportsGathered из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в bImportsGathered значение bValue
```

<a id="sym-1121101"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 326 · function

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsSucceeded() const
```

Границы Ctags · строки 326–329

```
328 Возвращает CompletionState.load() == ECompletionState::Succeeded
```

<a id="sym-1121102"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 331 · function

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsFailed() const
```

Границы Ctags · строки 331–334

```
333 Возвращает CompletionState.load() == ECompletionState::Failed
```

<a id="sym-1121103"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::IsCompleted

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 336 · function

```
bool UE::Cook::FPackagePreloader::FAsyncRequest::IsCompleted() const
```

Границы Ctags · строки 336–339

```
338 Возвращает CompletionState.load() != ECompletionState::Incomplete
```

<a id="sym-1121104"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetSucceeded

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 341 · function

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetSucceeded()
```

Выполняет присваивание CompletionState из ECompletionState::Succeeded. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 341–344

```
343 Записывает в CompletionState значение ECompletionState::Succeeded
```

<a id="sym-1121105"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetFailed

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 346 · function

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetFailed()
```

Выполняет присваивание CompletionState из ECompletionState::Failed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 346–349

```
348 Записывает в CompletionState значение ECompletionState::Failed
```

<a id="sym-1121106"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::GetRequestID

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 351 · function

```
int32 UE::Cook::FPackagePreloader::FAsyncRequest::GetRequestID() const
```

Границы Ctags · строки 351–354

```
353 Возвращает RequestID
```

<a id="sym-1121107"></a>

## UE::Cook::FPackagePreloader::FAsyncRequest::SetRequestID

Source/Editor/UnrealEd/Private/Cooker/CookPackagePreloader.h, строка 356 · function

```
void UE::Cook::FPackagePreloader::FAsyncRequest::SetRequestID(int32 InRequestID)
```

Выполняет присваивание RequestID из InRequestID. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 356–359

```
358 Записывает в RequestID значение InRequestID
```

<a id="sym-1121108"></a>

## ICookPackageSplitter::GetGeneratedPackageSubPath

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 10 · function

```
const TCHAR * ICookPackageSplitter::GetGeneratedPackageSubPath()
```

Возвращает результат FPackageName::GetGeneratedPackageSubPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FPackageName::GetGeneratedPackageSubPath()
```

<a id="sym-1121109"></a>

## ICookPackageSplitter::IsUnderGeneratedPackageSubPath

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 15 · function

```
bool ICookPackageSplitter::IsUnderGeneratedPackageSubPath(FStringView FileOrLongPackagePath)
```

Возвращает результат FPackageName::IsUnderGeneratedPackageSubPath с аргументами FileOrLongPackagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FPackageName::IsUnderGeneratedPackageSubPath(FileOrLongPackagePath)
```

<a id="sym-1121110"></a>

## ICookPackageSplitter::ConstructGeneratedPackageName

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 20 · function

```
FString ICookPackageSplitter::ConstructGeneratedPackageName(FName OwnerPackageName,FStringView RelPath,FStringView GeneratedRootOverride)
```

AST · строки 20–34

```
23 Объявляет — FString PackageRoot;
24 Если (GeneratedRootOverride.IsEmpty())
26   Записывает в PackageRoot значение OwnerPackageName.ToString()
28 Иначе
30   Записывает в PackageRoot значение GeneratedRootOverride
32 Возвращает FPaths::RemoveDuplicateSlashes(FString::Printf(TEXT("/%s/%s/%.*s"), *PackageRoot, GetGeneratedPackageSubPath(), RelPath.Len(), RelPath.GetData()))
```

<a id="sym-1121111"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::FRegisteredCookPackageSplitter

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 41 · function

```
UE::Cook::Private::FRegisteredCookPackageSplitter::FRegisteredCookPackageSplitter()
```

AST · строки 41–45

```
42 Инициализирует — : GlobalListLink(this)
44 Вызывает GlobalListLink.LinkHead(GetRegisteredList())
```

<a id="sym-1121112"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::~FRegisteredCookPackageSplitter

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 47 · function

```
UE::Cook::Private::FRegisteredCookPackageSplitter::~FRegisteredCookPackageSplitter()
```

Передаёт управление GlobalListLink.Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает GlobalListLink.Unlink()
```

<a id="sym-1121113"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::GetRegisteredList

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 52 · function

```
TLinkedList<FRegisteredCookPackageSplitter * > * & UE::Cook::Private::FRegisteredCookPackageSplitter::GetRegisteredList()
```

Границы Ctags · строки 52–55

```
54 Возвращает GRegisteredCookPackageSplitterList
```

<a id="sym-1121114"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::ForEach

Source/Editor/UnrealEd/Private/Cooker/CookPackageSplitter.cpp, строка 57 · function

```
void UE::Cook::Private::FRegisteredCookPackageSplitter::ForEach(TFunctionRef<void (FRegisteredCookPackageSplitter *)> Func)
```

AST · строки 57–63

```
59 Цикл — for (TLinkedList<FRegisteredCookPackageSplitter*>::TIterator It(GetRegisteredList()); It; It.Next())
61   Вызывает Func(*It)
```

<a id="sym-1121115"></a>

## UE::Cook::FRWScopeLockConditional::FRWScopeLockConditional

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 26 · function

```
UE::Cook::FRWScopeLockConditional::FRWScopeLockConditional(FRWLock & InLockObject,FRWScopeLockType InLockType,bool bInNeedsLock)
```

AST · строки 26–42

```
27 Инициализирует — :LockObject(InLockObject) , LockType(InLockType) , bNeedsLock(bInNeedsLock)
31 Если (bNeedsLock)
33   Если (LockType != SLT_ReadOnly)
35     Вызывает LockObject.WriteLock()
37   Иначе
39     Вызывает LockObject.ReadLock()
```

<a id="sym-1121116"></a>

## UE::Cook::FRWScopeLockConditional::~FRWScopeLockConditional

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 43 · function

```
UE::Cook::FRWScopeLockConditional::~FRWScopeLockConditional()
```

AST · строки 43–56

```
45 Если (bNeedsLock)
47   Если (LockType != SLT_ReadOnly)
49     Вызывает LockObject.WriteUnlock()
51   Иначе
53     Вызывает LockObject.ReadUnlock()
```

<a id="sym-1121117"></a>

## UE::Cook::FRWScopeLockConditional::UE_NONCOPYABLE

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 59 · prototype

```
UE::Cook::FRWScopeLockConditional::UE_NONCOPYABLE(FRWScopeLockConditional)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1121118"></a>

## UE::Cook::FPlatformData::FPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 66 · function

```
UE::Cook::FPlatformData::FPlatformData()
```

AST · строки 66–70

```
67 Инициализирует — : LastReferenceTime(0.0) , ReferenceCount(0)
69 Пустое тело функции.
```

<a id="sym-1121119"></a>

## UE::Cook::FPlatformManager::InitializeTls

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 74 · function

```
void UE::Cook::FPlatformManager::InitializeTls()
```

AST · строки 74–77

```
76 Записывает в IsInPlatformsLockTLSSlot значение FPlatformTLS::AllocTlsSlot()
```

<a id="sym-1121120"></a>

## UE::Cook::FPlatformManager::IsInPlatformsLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 79 · function

```
bool UE::Cook::FPlatformManager::IsInPlatformsLock()
```

AST · строки 79–82

```
81 Возвращает FPlatformTLS::GetTlsValue(IsInPlatformsLockTLSSlot) != 0
```

<a id="sym-1121121"></a>

## UE::Cook::FPlatformManager::SetIsInPlatformsLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 84 · function

```
void UE::Cook::FPlatformManager::SetIsInPlatformsLock(bool bValue)
```

AST · строки 84–87

```
86 Вызывает FPlatformTLS::SetTlsValue(IsInPlatformsLockTLSSlot, bValue ? (void*)0x1 : (void*)0x0)
```

<a id="sym-1121122"></a>

## UE::Cook::FPlatformManager::~FPlatformManager

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 89 · function

```
UE::Cook::FPlatformManager::~FPlatformManager()
```

AST · строки 89–101

```
92 Объявляет — FRWScopeLock PlatformDatasScopeLock(PlatformDatasLock, FRWScopeLockType::SLT_Write);
93 Перебор — for (TPair<const ITargetPlatform*, FPlatformData*>& kvpair : PlatformDatas)
95   Объявляет — FPlatformData* Value = kvpair.Value;
96   Операция — delete Value
98 Вызывает PlatformDatas.Empty()
99 Вызывает PlatformDatasByName.Empty()
```

<a id="sym-1121123"></a>

## UE::Cook::FPlatformManager::GetSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 103 · function

```
const TArray<FPlatformId> & UE::Cook::FPlatformManager::GetSessionPlatforms() const
```

Границы Ctags · строки 103–108

```
105 Вызывает checkf(IsSchedulerThread(), TEXT("Access to SessionPlatforms on non-scheduler thread that persists outside of function scope is not yet implemented."))
106 Вызывает checkf(bHasSelectedSessionPlatforms, TEXT("Calling GetSessionPlatforms or (any of the top level cook functions that call it) without first calling SelectSessionPlatforms is invalid"))
107 Возвращает SessionPlatforms
```

<a id="sym-1121124"></a>

## UE::Cook::FPlatformManager::GetNumSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 110 · function

```
int32 UE::Cook::FPlatformManager::GetNumSessionPlatforms() const
```

AST · строки 110–114

```
112 Вызывает checkf(IsSchedulerThread() || IsInPlatformsLock(), TEXT("Access to SessionPlatforms is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
113 Возвращает SessionPlatforms.Num()
```

<a id="sym-1121125"></a>

## UE::Cook::FPlatformManager::HasSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 116 · function

```
bool UE::Cook::FPlatformManager::HasSessionPlatform(FPlatformId TargetPlatform) const
```

AST · строки 116–122

```
118 Объявляет — const bool bIsSchedulerThread = IsSchedulerThread();
119 Вызывает checkf(bIsSchedulerThread || IsInPlatformsLock(), TEXT("Looking up platforms by PlatformId is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
120 Объявляет — FRWScopeLockConditional ScopeLock(SessionLock, FRWScopeLockType::SLT_ReadOnly, !bIsSchedulerThread);
121 Возвращает SessionPlatforms.Contains(TargetPlatform)
```

<a id="sym-1121126"></a>

## UE::Cook::FPlatformManager::SelectSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 124 · function

```
void UE::Cook::FPlatformManager::SelectSessionPlatforms(UCookOnTheFlyServer & COTFS,const TArrayView<FPlatformId const> & TargetPlatforms)
```

AST · строки 124–138

```
127 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to SessionPlatforms is only allowed from the scheduler thread."))
128 Перебор — for (FPlatformId TargetPlatform : TargetPlatforms)
130   Вызывает CreatePlatformData(COTFS, TargetPlatform)
133 Объявляет — FRWScopeLock ScopeLock(SessionLock, FRWScopeLockType::SLT_Write);
134 Вызывает SessionPlatforms.Empty(TargetPlatforms.Num())
135 Вызывает SessionPlatforms.Append(TargetPlatforms.GetData(), TargetPlatforms.Num())
136 Записывает в COTFS.bSessionRunning значение true
137 Записывает в bHasSelectedSessionPlatforms значение true
```

<a id="sym-1121127"></a>

## UE::Cook::FPlatformManager::ClearSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 140 · function

```
void UE::Cook::FPlatformManager::ClearSessionPlatforms(UCookOnTheFlyServer & COTFS)
```

AST · строки 140–147

```
142 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to SessionPlatforms is only allowed from the scheduler thread."))
143 Объявляет — FRWScopeLock ScopeLock(SessionLock, FRWScopeLockType::SLT_Write);
144 Вызывает SessionPlatforms.Empty()
145 Записывает в COTFS.bSessionRunning значение false
146 Записывает в bHasSelectedSessionPlatforms значение false
```

<a id="sym-1121128"></a>

## UE::Cook::FPlatformManager::AddSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 149 · function

```
void UE::Cook::FPlatformManager::AddSessionPlatform(UCookOnTheFlyServer & COTFS,FPlatformId TargetPlatform)
```

AST · строки 149–182

```
151 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to SessionPlatforms is only allowed from the scheduler thread."))
152 Вызывает CreatePlatformData(COTFS, TargetPlatform)
155 Объявляет — FRWScopeLock ScopeLock(SessionLock, FRWScopeLockType::SLT_ReadOnly);
156 Если (SessionPlatforms.Contains(TargetPlatform))
158   Завершает вызов без значения
162 Если (COTFS.bSessionRunning)
164   Вызывает COTFS.OnBeforePlatformAddedToSession(TargetPlatform)
168 Объявляет — FRWScopeLock ScopeLock(SessionLock, FRWScopeLockType::SLT_Write);
169 Если (SessionPlatforms.Contains(TargetPlatform))
171   Завершает вызов без значения
173 Вызывает SessionPlatforms.Add(TargetPlatform)
174 Записывает в COTFS.bSessionRunning значение true
175 Записывает в bHasSelectedSessionPlatforms значение true
178 Если (COTFS.bSessionRunning)
180   Вызывает COTFS.OnPlatformAddedToSession(TargetPlatform)
```

<a id="sym-1121129"></a>

## UE::Cook::FPlatformManager::GetPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 184 · function

```
FPlatformData * UE::Cook::FPlatformManager::GetPlatformData(FPlatformId Platform)
```

AST · строки 184–190

```
186 Объявляет — const bool bIsSchedulerThread = IsSchedulerThread();
187 Вызывает checkf(bIsSchedulerThread || IsInPlatformsLock(), TEXT("Reading FPlatformData on non-scheduler threads is only allowed when inside a ReadLockPlatforms scope."))
188 Объявляет — FPlatformData** Existing = PlatformDatas.Find(Platform);
189 Возвращает Existing ? *Existing : nullptr
```

<a id="sym-1121130"></a>

## UE::Cook::FPlatformManager::GetPlatformDataByName

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 192 · function

```
FPlatformData * UE::Cook::FPlatformManager::GetPlatformDataByName(FName PlatformName)
```

AST · строки 192–198

```
194 Объявляет — const bool bIsSchedulerThread = IsSchedulerThread();
195 Вызывает checkf(bIsSchedulerThread || IsInPlatformsLock(), TEXT("Reading FPlatformData on non-scheduler threads is only allowed when inside a ReadLockPlatforms scope."))
196 Объявляет — FPlatformData** Existing = PlatformDatasByName.Find(PlatformName);
197 Возвращает Existing ? *Existing : nullptr
```

<a id="sym-1121131"></a>

## UE::Cook::FPlatformManager::CreatePlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 200 · function

```
FPlatformData & UE::Cook::FPlatformManager::CreatePlatformData(UCookOnTheFlyServer & COTFS,const ITargetPlatform * Platform)
```

Границы Ctags · строки 200–240

```
202 Вызывает check(Platform != nullptr)
203 Объявляет — FPlatformData** ExistingPlatformData = PlatformDatas.Find(Platform);
204 Если (ExistingPlatformData)
206   Возвращает **ExistingPlatformData
209 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to FPlatformData is only allowed from the scheduler thread."))
210 Объявляет — FName PlatformName(Platform->PlatformName());
211 Вызывает checkf(!PlatformName.IsNone(), TEXT("Invalid ITargetPlatform with an empty name"))
213 Объявляет — FRWScopeLock PlatformDatasScopeLock(PlatformDatasLock, FRWScopeLockType::SLT_Write);
215 Объявляет — FPlatformData*& PlatformData = PlatformDatas.Add(Platform);
216 Записывает в PlatformData значение new FPlatformData
217 Вызывает PlatformDatasByName.Add(PlatformName, PlatformData)
221 Объявляет — ITargetPlatform* NonConstPlatform = const_cast<ITargetPlatform*>(Platform);
222 Записывает в PlatformData->TargetPlatform значение NonConstPlatform
223 Записывает в PlatformData->PlatformName значение PlatformName
225 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
226 Вызывает AssetRegistry.InitializeSerializationOptions(PlatformData->AssetRegistryDevelopmentSaveOptions, Platform, // This set of filters applies to the DevelopmentAssetRegistry created by AssetRegistryGenerator, so pass // in ForDevelopment. The AssetRegistryState will be filtered further as ForGame when the // AssetRegistryGenerator creates the RuntimeAssetRegistry from the DevelopmentAssetRegistry during // FAssetRegistryGenerator::SaveAssetRegistry. UE::AssetRegistry::ESerializationTarget::ForDevelopment)
232 Записывает в PlatformData->AssetRegistryDevelopmentSaveOptions.bKeepDevelopmentAssetRegistryTags значение true
233 Если (COTFS.IsForceNoFilterAssetsFromAssetRegistry())
235   Вызывает PlatformData->AssetRegistryDevelopmentSaveOptions.DisableFilters()
238 Возвращает *PlatformData
```

<a id="sym-1121132"></a>

## UE::Cook::FPlatformManager::IsPlatformInitialized

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 242 · function

```
bool UE::Cook::FPlatformManager::IsPlatformInitialized(FPlatformId Platform) const
```

AST · строки 242–251

```
244 Вызывает checkf(IsSchedulerThread() || IsInPlatformsLock(), TEXT("Looking up platforms by PlatformId is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
245 Объявляет — const FPlatformData*const* PlatformData = PlatformDatas.Find(Platform);
246 Если (!PlatformData)
248   Возвращает false
250 Возвращает (*PlatformData)->bIsSandboxInitialized
```

<a id="sym-1121133"></a>

## UE::Cook::FPlatformManager::SetArePlatformsPrepopulated

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 253 · function

```
void UE::Cook::FPlatformManager::SetArePlatformsPrepopulated(bool bValue)
```

AST · строки 253–257

```
255 Вызывает checkf(IsSchedulerThread(), TEXT("Get/SetArePlatformsPrepopulated is only allowed from the scheduler thread."))
256 Записывает в bArePlatformsPrepopulated значение bValue
```

<a id="sym-1121134"></a>

## UE::Cook::FPlatformManager::GetArePlatformsPrepopulated

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 259 · function

```
bool UE::Cook::FPlatformManager::GetArePlatformsPrepopulated() const
```

AST · строки 259–263

```
261 Вызывает checkf(IsSchedulerThread(), TEXT("Get/SetArePlatformsPrepopulated is only allowed from the scheduler thread."))
262 Возвращает bArePlatformsPrepopulated
```

<a id="sym-1121135"></a>

## UE::Cook::FPlatformManager::PruneUnreferencedSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 265 · function

```
void UE::Cook::FPlatformManager::PruneUnreferencedSessionPlatforms(UCookOnTheFlyServer & CookOnTheFlyServer)
```

AST · строки 265–325

```
267 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to SessionPlatforms is only allowed from the scheduler thread."))
268 Объявляет — const double SecondsToLive = 5.0 * 60;
271 Объявляет — double OldestKeepTime = -1.0e10;
272 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<1>> RemovePlatforms;
274 Перебор — for (TPair<const ITargetPlatform*, FPlatformData*>& kvpair : PlatformDatas)
276   Объявляет — FPlatformData* PlatformData = kvpair.Value;
277   Если (PlatformData->LastReferenceTime > 0. && PlatformData->ReferenceCount == 0)
281     Если (OldestKeepTime < -SecondsToLive)
283       Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
284       Записывает в OldestKeepTime значение CurrentTimeSeconds - SecondsToLive
289     Если (kvpair.Value->LastReferenceTime < OldestKeepTime)
291       Вызывает RemovePlatforms.Add(kvpair.Key)
296 Если (RemovePlatforms.Num() > 0)
298   Объявляет — FRWScopeLock Lock(SessionLock, FRWScopeLockType::SLT_Write);
300   Перебор — for (const ITargetPlatform* TargetPlatform : RemovePlatforms)
302     Объявляет — FPlatformData* PlatformData = *PlatformDatas.Find(TargetPlatform);
303     Если (PlatformData->LastReferenceTime > 0. && PlatformData->ReferenceCount == 0 && PlatformData->LastReferenceTime < OldestKeepTime)
306       Объявляет — int32 RemovedIndex = SessionPlatforms.IndexOfByKey(TargetPlatform);
307       Вызывает check(RemovedIndex != INDEX_NONE)
311       Записывает в PlatformData->LastReferenceTime значение 0.
314       Вызывает CookOnTheFlyServer.OnRemoveSessionPlatform(TargetPlatform, RemovedIndex)
316       Вызывает SessionPlatforms.RemoveAt(RemovedIndex)
317       Если (SessionPlatforms.Num() == 0)
319         Записывает в CookOnTheFlyServer.bSessionRunning значение false
320         Записывает в bHasSelectedSessionPlatforms значение false
```

<a id="sym-1121136"></a>

## UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 327 · function

```
void UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform(FName PlatformName,UCookOnTheFlyServer & CookOnTheFlyServer)
```

AST · строки 327–353

```
329 Вызывает checkf(IsSchedulerThread() || IsInPlatformsLock(), TEXT("AddRefCookOnTheFlyPlatform is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
331 Объявляет — FPlatformData* PlatformData = GetPlatformDataByName(PlatformName);
332 Вызывает checkf(PlatformData != nullptr, TEXT("Unrecognized Platform %s"), *PlatformName.ToString())
333 Операция — ++PlatformData->ReferenceCount
335 Если (!HasSessionPlatform(PlatformData->TargetPlatform))
337   Вызывает CookOnTheFlyServer.WorkerRequests->AddCookOnTheFlyCallback([PlatformName, LocalCookOnTheFlyServer = &CookOnTheFlyServer, this]() { ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName.ToString()); if (TargetPlatform) { // We might get multiple AddRef calls that add this callback before the first one reaches // StartCookOnTheFlySessionFromGameThread, so check again whether some earlier request // has already added the sessionplatform if (!HasSessionPlatform(TargetPlatform)) { LocalCookOnTheFlyServer->StartCookOnTheFlySessionFromGameThread(TargetPlatform); } } })
```

<a id="sym-1121137"></a>

## UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform::__anon5a070d930102

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 339 · function

```
UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform::__anon5a070d930102()
```

Лямбда AST · строки 339–351

```
337 Захват лямбды — [PlatformName, LocalCookOnTheFlyServer = &CookOnTheFlyServer, this]
340 Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName.ToString());
341 Если (TargetPlatform)
346   Если (!HasSessionPlatform(TargetPlatform))
348     Вызывает LocalCookOnTheFlyServer->StartCookOnTheFlySessionFromGameThread(TargetPlatform)
```

<a id="sym-1121138"></a>

## UE::Cook::FPlatformManager::ReleaseCookOnTheFlyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 355 · function

```
void UE::Cook::FPlatformManager::ReleaseCookOnTheFlyPlatform(FName PlatformName)
```

AST · строки 355–364

```
357 Вызывает checkf(IsSchedulerThread() || IsInPlatformsLock(), TEXT("ReleaseCookOnTheFlyPlatform is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
359 Объявляет — FPlatformData* PlatformData = GetPlatformDataByName(PlatformName);
360 Вызывает checkf(PlatformData != nullptr, TEXT("Unrecognized Platform %s"), *PlatformName.ToString())
361 Вызывает check(PlatformData->ReferenceCount > 0)
362 Операция — --PlatformData->ReferenceCount
363 Записывает в PlatformData->LastReferenceTime значение FPlatformTime::Seconds()
```

<a id="sym-1121139"></a>

## UE::Cook::FPlatformManager::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 366 · function

```
TMap<ITargetPlatform *,ITargetPlatform * > UE::Cook::FPlatformManager::RemapTargetPlatforms()
```

AST · строки 366–402

```
368 Вызывает checkf(IsSchedulerThread(), TEXT("Writing to PlatformDatas is only allowed from the scheduler thread."))
369 Объявляет — TMap<ITargetPlatform*, ITargetPlatform*> Remap;
371 Объявляет — ITargetPlatformManagerModule* PlatformManager = GetTargetPlatformManager();
372 Объявляет — TMap<const ITargetPlatform*, FPlatformData*> NewPlatformDatas;
375 Объявляет — FRWScopeLock PlatformDatasScopeLock(PlatformDatasLock, FRWScopeLockType::SLT_Write);
376 Перебор — for (TPair<const ITargetPlatform*, FPlatformData*>& kvpair : PlatformDatas)
378   Объявляет — ITargetPlatform* Old = const_cast<ITargetPlatform*>(kvpair.Key);
379   Объявляет — FPlatformData& Data = *kvpair.Value;
380   Объявляет — FName PlatformName = Data.PlatformName;
382   Объявляет — ITargetPlatform* New = PlatformManager->FindTargetPlatform(PlatformName.ToString());
383   Вызывает checkf(New, TEXT("TargetPlatform %s has been removed from the list of TargetPlatforms from ITargetPlatformManagerModule after cooking has started; this case is not handled."), *PlatformName.ToString())
385   Записывает в Data.TargetPlatform значение New
387   Вызывает Remap.Add(Old, New)
388   Вызывает NewPlatformDatas.Add(New, &Data)
393 Вызывает Swap(PlatformDatas, NewPlatformDatas)
396 Объявляет — FRWScopeLock SessionScopeLock(SessionLock, FRWScopeLockType::SLT_Write);
397 Вызывает RemapArrayElements(SessionPlatforms, Remap)
401 Возвращает Remap
```

<a id="sym-1121140"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 404 · function

```
UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock(FPlatformManager & InPlatformManager)
```

Границы Ctags · строки 404–411

```
407 Записывает в bAttached значение true
408 Вызывает PlatformManager.PlatformDatasLock.ReadLock()
409 Вызывает check(!IsInPlatformsLock())
410 Вызывает SetIsInPlatformsLock(true)
```

<a id="sym-1121141"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 413 · function

```
UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock(FReadScopeLock && Other)
```

Границы Ctags · строки 413–418

```
416 Записывает в bAttached значение Other.bAttached
417 Записывает в Other.bAttached значение false
```

<a id="sym-1121142"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::~FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 420 · function

```
UE::Cook::FPlatformManager::FReadScopeLock::~FReadScopeLock()
```

Границы Ctags · строки 420–428

```
422 Если (bAttached)
424   Вызывает SetIsInPlatformsLock(false)
425   Вызывает PlatformManager.PlatformDatasLock.ReadUnlock()
426   Записывает в bAttached значение false
```

<a id="sym-1121143"></a>

## UE::Cook::FPlatformManager::ReadLockPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.cpp, строка 430 · function

```
FPlatformManager::FReadScopeLock UE::Cook::FPlatformManager::ReadLockPlatforms()
```

Возвращает результат FReadScopeLock с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает FReadScopeLock(*this)
```

<a id="sym-1121144"></a>

## UE::Cook::FPlatformData::FPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 36 · prototype

```
UE::Cook::FPlatformData::FPlatformData()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121118)

<a id="sym-1121145"></a>

## UE::Cook::FPlatformManager::~FPlatformManager

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 100 · prototype

```
UE::Cook::FPlatformManager::~FPlatformManager()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121122)

<a id="sym-1121146"></a>

## UE::Cook::FPlatformManager::GetSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 103 · prototype

```
const TArray<const ITargetPlatform * > & UE::Cook::FPlatformManager::GetSessionPlatforms() const
```

Комментарий исходника

```
Returns the TargetPlatforms that are active for the CurrentCookByTheBook session or CookOnTheFly request.
```

<a id="sym-1121147"></a>

## UE::Cook::FPlatformManager::EnumerateSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 109 · prototype

```
void UE::Cook::FPlatformManager::EnumerateSessionPlatforms(CallbackType && Callback) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121173)

Комментарий исходника

```
Calls the Callback with each platform in GetSessionPlatforms. This is the accessor that must be used when
trying to read the SessionPlatforms from an async thread in an FPlatformManager::FReadScopeLock.
```

<a id="sym-1121148"></a>

## UE::Cook::FPlatformManager::GetNumSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 110 · prototype

```
int32 UE::Cook::FPlatformManager::GetNumSessionPlatforms() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121124)

<a id="sym-1121149"></a>

## UE::Cook::FPlatformManager::HasSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 113 · prototype

```
bool UE::Cook::FPlatformManager::HasSessionPlatform(FPlatformId TargetPlatform) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121125)

Комментарий исходника

```
Return whether the given platform is already in the list of platforms for the current session.
```

<a id="sym-1121150"></a>

## UE::Cook::FPlatformManager::SelectSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 116 · prototype

```
void UE::Cook::FPlatformManager::SelectSessionPlatforms(UCookOnTheFlyServer & COTFS,const TArrayView<FPlatformId const> & TargetPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121126)

Комментарий исходника

```
Specify the TargetPlatforms to use for the currently CookByTheBook session or CookOnTheFly request.
```

<a id="sym-1121151"></a>

## UE::Cook::FPlatformManager::ClearSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 122 · prototype

```
void UE::Cook::FPlatformManager::ClearSessionPlatforms(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121127)

Комментарий исходника

```
Mark that the TargetPlatforms are no longer set; reading them without first calling
SelectSessionPlatforms is an error.
```

<a id="sym-1121152"></a>

## UE::Cook::FPlatformManager::AddSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 125 · prototype

```
void UE::Cook::FPlatformManager::AddSessionPlatform(UCookOnTheFlyServer & COTFS,FPlatformId TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121128)

Комментарий исходника

```
Add @param TargetPlatform to the session platforms if not already present.
```

<a id="sym-1121153"></a>

## UE::Cook::FPlatformManager::GetPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 131 · prototype

```
FPlatformData * UE::Cook::FPlatformManager::GetPlatformData(FPlatformId Platform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121129)

Комментарий исходника

```
Get The PlatformData for the given Platform.
Guaranteed to return non-null for any Platform in the current list of SessionPlatforms.
```

<a id="sym-1121154"></a>

## UE::Cook::FPlatformManager::GetPlatformDataByName

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 137 · prototype

```
FPlatformData * UE::Cook::FPlatformManager::GetPlatformDataByName(FName PlatformName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121130)

Комментарий исходника

```
Get The PlatformData for the given Platform, looked up by name since NetworkThread does not have
FPlatformId to start out with.
```

<a id="sym-1121155"></a>

## UE::Cook::FPlatformManager::CreatePlatformData

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 140 · prototype

```
FPlatformData & UE::Cook::FPlatformManager::CreatePlatformData(UCookOnTheFlyServer & COTFS,const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121131)

Комментарий исходника

```
Create if not already created the necessary platform-specific data for the given platform.
```

<a id="sym-1121156"></a>

## UE::Cook::FPlatformManager::IsPlatformInitialized

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 143 · prototype

```
bool UE::Cook::FPlatformManager::IsPlatformInitialized(FPlatformId Platform) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121132)

Комментарий исходника

```
Return whether platform-specific setup steps have run in the current UCookOnTheFlyServer.
```

<a id="sym-1121157"></a>

## UE::Cook::FPlatformManager::SetArePlatformsPrepopulated

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 149 · prototype

```
void UE::Cook::FPlatformManager::SetArePlatformsPrepopulated(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121133)

Комментарий исходника

```
Get/Set the Prepopulated flag. If platforms are prepopulated, then we need to repopulate the list
whenever targetplatforms are invalidated.
```

<a id="sym-1121158"></a>

## UE::Cook::FPlatformManager::GetArePlatformsPrepopulated

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 150 · prototype

```
bool UE::Cook::FPlatformManager::GetArePlatformsPrepopulated() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121134)

<a id="sym-1121159"></a>

## UE::Cook::FPlatformManager::PruneUnreferencedSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 159 · prototype

```
void UE::Cook::FPlatformManager::PruneUnreferencedSessionPlatforms(UCookOnTheFlyServer & CookOnTheFlyServer)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121135)

Комментарий исходника

```
Platforms requested in CookOnTheFly requests are added to the list of SessionPlatforms, and some packages
(e.g. unsolicited packages) are cooked against all session packages.
To have good performance in the case where multiple targetplatforms are being requested over time from the
same CookOnTheFly server, we prune platforms from the list of active session platforms if they haven't been
requested in a while.
```

<a id="sym-1121160"></a>

## UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 165 · prototype

```
void UE::Cook::FPlatformManager::AddRefCookOnTheFlyPlatform(FName PlatformName,UCookOnTheFlyServer & CookOnTheFlyServer)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121136)

Комментарий исходника

```
Increment the counter indicating the current platform is requested in an active CookOnTheFly request.
Add it to the SessionPlatforms if not already present.
```

<a id="sym-1121161"></a>

## UE::Cook::FPlatformManager::ReleaseCookOnTheFlyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 168 · prototype

```
void UE::Cook::FPlatformManager::ReleaseCookOnTheFlyPlatform(FName TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121138)

Комментарий исходника

```
Decrement the counter indicating the current platform is being used in a CookOnTheFly request.
```

<a id="sym-1121162"></a>

## UE::Cook::FPlatformManager::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 176 · prototype

```
TMap<ITargetPlatform *,ITargetPlatform * > UE::Cook::FPlatformManager::RemapTargetPlatforms()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121139)

Комментарий исходника

```
Called from CookOnTheFlyServer when TargetPlatformManagerModule reports that ITargetPlatform* have been
invalided. Constructs a map from the old ITargetPlatform* to the new ITargetPlatform* using the PlatformName
that we cached from the old ITargetPlatform* to identify the matching new one. Modifies all internal
ITargetPlatform* values and returns the map to use for other stored copies of ITargetPlatform*.
```

<a id="sym-1121163"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::~FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 184 · prototype

```
UE::Cook::FPlatformManager::FReadScopeLock::~FReadScopeLock()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121142)

<a id="sym-1121164"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 185 · prototype

```
UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock(FReadScopeLock && Other)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121141)

<a id="sym-1121165"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 188 · prototype

```
UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock(FPlatformManager & InPlatformManager)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121140)

<a id="sym-1121166"></a>

## UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 189 · prototype

```
UE::Cook::FPlatformManager::FReadScopeLock::FReadScopeLock(const FReadScopeLock & Other)
```

Явное объявление · строки 189–189

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121167"></a>

## UE::Cook::FPlatformManager::ReadLockPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 195 · prototype

```
FReadScopeLock UE::Cook::FPlatformManager::ReadLockPlatforms()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121143)

<a id="sym-1121168"></a>

## UE::Cook::FPlatformManager::InitializeTls

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 198 · prototype

```
void UE::Cook::FPlatformManager::InitializeTls()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121119)

Комментарий исходника

```
Initialize storage for the global ThreadLocalStorage used by this class.
```

<a id="sym-1121169"></a>

## UE::Cook::FPlatformManager::IsInPlatformsLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 201 · prototype

```
bool UE::Cook::FPlatformManager::IsInPlatformsLock()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121120)

<a id="sym-1121170"></a>

## UE::Cook::FPlatformManager::SetIsInPlatformsLock

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 202 · prototype

```
void UE::Cook::FPlatformManager::SetIsInPlatformsLock(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121121)

<a id="sym-1121171"></a>

## RemapMapKeys

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 251 · function

```
void RemapMapKeys(TMap<const ITargetPlatform *,Value> & Map,const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 251–261

```
254 Объявляет — TMap<const ITargetPlatform*, Value> NewMap;
255 Вызывает NewMap.Reserve(Map.Num())
256 Перебор — for (TPair<const ITargetPlatform*, Value>& OldPair : Map)
258   Вызывает NewMap.Add(Remap[OldPair.Key], MoveTemp(OldPair.Value))
260 Вызывает Swap(Map, NewMap)
```

<a id="sym-1121172"></a>

## RemapArrayElements

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 263 · function

```
void RemapArrayElements(TArray<const ITargetPlatform * > & Array,const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 263–270

```
266 Перебор — for (const ITargetPlatform*& Old : Array)
268   Записывает в Old значение Remap[Old]
```

<a id="sym-1121173"></a>

## UE::Cook::FPlatformManager::EnumerateSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookPlatformManager.h, строка 277 · function

```
void UE::Cook::FPlatformManager::EnumerateSessionPlatforms(CallbackType && Callback) const
```

AST · строки 277–285

```
279 Вызывает checkf(IsSchedulerThread() || IsInPlatformsLock(), TEXT("Access to SessionPlatforms is only legal on non-scheduler threads when inside a ReadLockPlatforms scope."))
280 Вызывает checkf(bHasSelectedSessionPlatforms, TEXT("Calling GetSessionPlatforms or (any of the top level cook functions that call it) without first calling SelectSessionPlatforms is invalid"))
281 Перебор — for (const ITargetPlatform* TargetPlatform : SessionPlatforms)
283   Вызывает Callback(TargetPlatform)
```

<a id="sym-1121174"></a>

## FHierarchicalTimerInfo::FHierarchicalTimerInfo

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 59 · prototype

```
FHierarchicalTimerInfo::FHierarchicalTimerInfo(const FHierarchicalTimerInfo & InTimerInfo)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121175"></a>

## FHierarchicalTimerInfo::FHierarchicalTimerInfo

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 60 · prototype

```
FHierarchicalTimerInfo::FHierarchicalTimerInfo(FHierarchicalTimerInfo && InTimerInfo)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121176"></a>

## FHierarchicalTimerInfo::FHierarchicalTimerInfo

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 62 · function

```
FHierarchicalTimerInfo::FHierarchicalTimerInfo(const char * InName,uint16 InId)
```

AST · строки 62–66

```
63 Инициализирует — : Id(InId) , Name(InName)
65 Пустое тело функции.
```

<a id="sym-1121177"></a>

## FHierarchicalTimerInfo::~FHierarchicalTimerInfo

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 68 · function

```
FHierarchicalTimerInfo::~FHierarchicalTimerInfo()
```

Передаёт управление ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ClearChildren()
```

<a id="sym-1121178"></a>

## FHierarchicalTimerInfo::ClearChildren

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 73 · function

```
void FHierarchicalTimerInfo::ClearChildren()
```

AST · строки 73–84

```
75 Цикл — for (FHierarchicalTimerInfo* Child = FirstChild; Child;)
77   Объявляет — FHierarchicalTimerInfo* NextChild = Child->NextSibling;
79   Вызывает DestroyAndFree(Child)
81   Записывает в Child значение NextChild
83 Записывает в FirstChild значение nullptr
```

<a id="sym-1121179"></a>

## FHierarchicalTimerInfo::GetChild

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 85 · function

```
FHierarchicalTimerInfo * FHierarchicalTimerInfo::GetChild(uint16 InId,const char * InName)
```

AST · строки 85–101

```
87 Цикл — for (FHierarchicalTimerInfo* Child = FirstChild; Child;)
89   Если (Child->Id == InId)
90     Возвращает Child
92   Записывает в Child значение Child->NextSibling
95 Объявляет — FHierarchicalTimerInfo* Child = AllocNew(InName, InId);
97 Записывает в Child->NextSibling значение FirstChild
98 Записывает в FirstChild значение Child
100 Возвращает Child
```

<a id="sym-1121180"></a>

## FHierarchicalTimerInfo::AllocNew

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 114 · prototype

```
FHierarchicalTimerInfo * FHierarchicalTimerInfo::AllocNew(const char * InName,uint16 InId)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121182)

<a id="sym-1121181"></a>

## FHierarchicalTimerInfo::DestroyAndFree

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 115 · prototype

```
void FHierarchicalTimerInfo::DestroyAndFree(FHierarchicalTimerInfo * InPtr)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121183)

<a id="sym-1121182"></a>

## FHierarchicalTimerInfo::AllocNew

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 122 · function

```
FHierarchicalTimerInfo * FHierarchicalTimerInfo::AllocNew(const char * InName,uint16 InId)
```

AST · строки 122–125

```
124 Возвращает new(TimerInfoAllocator.Allocate()) FHierarchicalTimerInfo(InName, InId)
```

<a id="sym-1121183"></a>

## FHierarchicalTimerInfo::DestroyAndFree

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 127 · function

```
void FHierarchicalTimerInfo::DestroyAndFree(FHierarchicalTimerInfo * InPtr)
```

AST · строки 127–131

```
129 Вызывает InPtr->~FHierarchicalTimerInfo()
130 Вызывает TimerInfoAllocator.Free(InPtr)
```

<a id="sym-1121184"></a>

## FScopeTimer::FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 133 · function

```
FScopeTimer::FScopeTimer(int InId,const char * InName,bool IncrementScope)
```

AST · строки 133–143

```
135 Вызывает checkSlow(IsInGameThread())
137 Записывает в HierarchyTimerInfo значение CurrentTimerInfo->GetChild(static_cast<uint16>(InId), InName)
139 Записывает в HierarchyTimerInfo->IncrementDepth значение IncrementScope
141 Записывает в PrevTimerInfo значение CurrentTimerInfo
142 Записывает в CurrentTimerInfo значение HierarchyTimerInfo
```

<a id="sym-1121185"></a>

## FScopeTimer::Start

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 145 · function

```
void FScopeTimer::Start()
```

AST · строки 145–153

```
147 Если (StartTime)
149   Завершает вызов без значения
152 Записывает в StartTime значение FPlatformTime::Cycles64()
```

<a id="sym-1121186"></a>

## FScopeTimer::Stop

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 155 · function

```
void FScopeTimer::Stop()
```

AST · строки 155–166

```
157 Если (!StartTime)
159   Завершает вызов без значения
162 Обновляет HierarchyTimerInfo->Length операцией += с FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime)
163 Операция — ++HierarchyTimerInfo->HitCount
165 Записывает в StartTime значение 0
```

<a id="sym-1121187"></a>

## FScopeTimer::~FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 168 · function

```
FScopeTimer::~FScopeTimer()
```

AST · строки 168–174

```
170 Вызывает Stop()
172 Вызывает check(CurrentTimerInfo == HierarchyTimerInfo)
173 Записывает в CurrentTimerInfo значение PrevTimerInfo
```

<a id="sym-1121188"></a>

## OutputHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 176 · function

```
void OutputHierarchyTimers(const FHierarchicalTimerInfo * TimerInfo,int32 Depth)
```

AST · строки 176–200

```
178 Объявляет — FString TimerName(TimerInfo->Name);
180 Объявляет — static const TCHAR LeftPad[] = TEXT("                                ");
181 Объявляет — const SIZE_T PadOffset = FMath::Max<int>(UE_ARRAY_COUNT(LeftPad) - 1 - Depth * 2, 0);
183 Вызывает UE_LOGF(LogCookStats, Display, "  %ls%ls: %.3fs (%u)", &LeftPad[PadOffset], *TimerName, TimerInfo->Length, TimerInfo->HitCount)
187 Объявляет — TArray<const FHierarchicalTimerInfo*> Stack;
189 Цикл — for (const FHierarchicalTimerInfo* Child = TimerInfo->FirstChild; Child; Child = Child->NextSibling)
191   Вызывает Stack.Add(Child)
194 Объявляет — const int32 ChildDepth = Depth + TimerInfo->IncrementDepth;
196 Цикл — for (size_t i = Stack.Num(); i > 0; --i)
198   Вызывает OutputHierarchyTimers(Stack[i - 1], ChildDepth)
```

<a id="sym-1121189"></a>

## OutputHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 202 · function

```
void OutputHierarchyTimers()
```

AST · строки 202–207

```
204 Вызывает UE_LOGF(LogCookStats, Display, "Hierarchy Timer Information:")
206 Вызывает OutputHierarchyTimers(&RootTimerInfo, 0)
```

<a id="sym-1121190"></a>

## ClearHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 209 · function

```
void ClearHierarchyTimers()
```

Передаёт управление RootTimerInfo.ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает RootTimerInfo.ClearChildren()
```

<a id="sym-1121191"></a>

## DetailedCookStats::__anon54ac481d0102

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 267 · function

```
DetailedCookStats::__anon54ac481d0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 267–332

```
266 Захват лямбды — []
269 Операция — #define COOK_PROFILE_STAT_TEXT(name) TEXT(#name), name
271 Вызывает AddStat(TEXT("Cook.Profile.Params"), FCookStatsManager::CreateKeyValueArray( COOK_PROFILE_STAT_TEXT(CookProject), COOK_PROFILE_STAT_TEXT(CookCultures), COOK_PROFILE_STAT_TEXT(CookLabel), COOK_PROFILE_STAT_TEXT(TargetPlatforms), COOK_PROFILE_STAT_TEXT(IsCookAll), COOK_PROFILE_STAT_TEXT(IsCookOnTheFly), COOK_PROFILE_STAT_TEXT(IsIncrementalCook), COOK_PROFILE_STAT_TEXT(IsIterativeCook), COOK_PROFILE_STAT_TEXT(IsFastCook), COOK_PROFILE_STAT_TEXT(IsUnversioned) ) )
286 Вызывает AddStat(TEXT("CookOnTheFlyServer.Package.Load"), FCookStatsManager::CreateKeyValueArray( TEXT("NumRequestedLoads"), NumRequestedLoads, TEXT("NumPackagesLoaded"), NumDetectedLoads.load(), TEXT("NumInlineLoads"), NumDetectedLoads - NumRequestedLoads ) )
294 Вызывает AddStat(TEXT("CookOnTheFlyServer.Package.Save"), FCookStatsManager::CreateKeyValueArray( TEXT("NumPackagesIncrementallySkipped"), NumPackagesIncrementallySkipped ) )
300 Вызывает AddStat(TEXT("CookOnTheFlyServer.QueueSize"), FCookStatsManager::CreateKeyValueArray( TEXT("PeakRequest"), PeakRequestQueueSize, TEXT("PeakLoad"), PeakLoadQueueSize, TEXT("PeakSave"), PeakSaveQueueSize ) )
309 Объявляет — const FString StatName(TEXT("Cook.Profile"));
310 Операция — #define ADD_COOK_STAT_FLT(Path, Name) AddStat(StatName, FCookStatsManager::CreateKeyValueArray(TEXT("Path"), TEXT(Path), TEXT(#Name), Name))
312 Вызывает ADD_COOK_STAT_FLT(" 0", CookWallTimeSec)
313 Вызывает ADD_COOK_STAT_FLT(" 0. 0", StartupWallTimeSec)
314 Объявляет — double CookProcessingTime = CookWallTimeSec - StartupWallTimeSec;
315 Вызывает ADD_COOK_STAT_FLT(" 0. 1", CookProcessingTime)
316 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 1", StartCookByTheBookTimeSec)
317 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 1. 0", BlockOnAssetRegistryTimeSec)
318 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 1. 1", GameCookModificationDelegateTimeSec)
319 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 2", TickCookOnTheSideTimeSec)
320 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 2. 0", TickCookOnTheSideLoadPackagesTimeSec)
321 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 2. 1", TickCookOnTheSideSaveCookedPackageTimeSec)
322 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 2. 1. 0", TickCookOnTheSideResolveRedirectorsTimeSec)
323 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 2. 2", TickCookOnTheSidePrepareSaveTimeSec)
324 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 3", TickLoopGCTimeSec)
325 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 4", TickLoopRecompileShaderRequestsTimeSec)
326 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 5", TickLoopShaderProcessAsyncResultsTimeSec)
327 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 6", TickLoopProcessDeferredCommandsTimeSec)
328 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 7", TickLoopTickCommandletStatsTimeSec)
329 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 8", TickLoopFlushRenderingCommandsTimeSec)
330 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 9", ShaderFlushTimeSec)
331 Вызывает ADD_COOK_STAT_FLT(" 0. 1. 10", ValidationTimeSec)
```

<a id="sym-1121192"></a>

## DetailedCookStats::SendLogCookStats

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 334 · function

```
void DetailedCookStats::SendLogCookStats(ECookMode::Type CookMode)
```

AST · строки 334–601

```
336 Если (IsCookingInEditor(CookMode))
338   Завершает вызов без значения
342 Операция — struct FCookProfileData { public: FCookProfileData(FString InPath, FString InKey, FString InValue) : Path(MoveTemp(InPath)), Key(MoveTemp(InKey)), Value(MoveTemp(InValue)) {} FString Path; FString Key; FString Value; }
352 Объявляет — TArray<FCookProfileData> CookProfileData;
353 Объявляет — TArray<FString> StatCategories;
354 Объявляет — TMap<FString, TArray<FCookStatsManager::StringKeyValue>> StatsInCategories;
357 Объявляет — auto LogStatsFunc = [&CookProfileData, &StatCategories, &StatsInCategories] (const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes) { // Some stats will use custom formatting to make a visibly pleasing summary. bool bStatUsedCustomFormatting = false; if (StatName == TEXT("DDC.Usage")) { // Don't even log this detailed DDC data. It's mostly only consumable by ingestion into pivot tools. bStatUsedCustomFormatting = true; } else if (StatName.EndsWith(TEXT(".Usage"), ESearchCase::IgnoreCase)) { // These are gathered through GatherResourceStats. bStatUsedCustomFormatting = true; } else if (StatName == TEXT("DDC.Summary")) { bStatUsedCustomFormatting = true; } else if (StatName == TEXT("Cook.Profile")) { if (StatAttributes.Num() >= 2) { CookProfileData.Emplace(StatAttributes[0].Value, StatAttributes[1].Key, StatAttributes[1].Value); } bStatUsedCustomFormatting = true; } // if a stat doesn't use custom formatting, just spit out the raw info. if (!bStatUsedCustomFormatting) { TArray<FCookStatsManager::StringKeyValue>& StatsInCategory = StatsInCategories.FindOrAdd(StatName); if (StatsInCategory.Num() == 0) { StatCategories.Add(StatName); } StatsInCategory.Append(StatAttributes); } };
398 Объявляет — FDerivedDataCacheSummaryStats DDCSummaryStats;
399 Вызывает GetDerivedDataCacheRef().GatherSummaryStats(DDCSummaryStats)
401 Объявляет — TArray<FDerivedDataCacheResourceStat> DDCResourceUsageStats;
402 Вызывает GetDerivedDataCacheRef().GatherResourceStats(DDCResourceUsageStats)
404 Вызывает FCookStatsManager::LogCookStats(LogStatsFunc)
406 Объявляет — TMap<FString, FDerivedDataCacheResourceStat> DDCStatsPerAssetType;
407 Вызывает CookProfiling::CollectAccumulatedDDCStats(DDCResourceUsageStats, DDCStatsPerAssetType)
409 Объявляет — FString CookStatsFileName;
410 Объявляет — FString CookStatsJsonString;
411 Объявляет — TSharedPtr<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> CookStatsWriter{};
412 Если (FParse::Value(FCommandLine::Get(), TEXT("-CookStatsFile="), CookStatsFileName))
414   Объявляет — uint32 MultiprocessId = UE::GetMultiprocessId();
415   Если (MultiprocessId == 0)
417     Записывает в CookStatsWriter значение TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&CookStatsJsonString).ToSharedPtr()
418     Вызывает CookStatsWriter->WriteObjectStart()
420   Иначе
427 Вызывает UE_LOGF(LogCookStats, Display, "Misc Cook Stats")
428 Вызывает UE_LOGF(LogCookStats, Display, "===============")
429 Перебор — for (FString& StatCategory : StatCategories)
431   Вызывает UE_LOGF(LogCookStats, Display, "%ls", *StatCategory)
432   Объявляет — TArray<FCookStatsManager::StringKeyValue>& StatsInCategory = StatsInCategories.FindOrAdd(StatCategory);
435   Перебор — for (const FCookStatsManager::StringKeyValue& StatKeyValue : StatsInCategory)
437     Вызывает UE_LOGF(LogCookStats, Display, "    %ls=%ls", *StatKeyValue.Key, *StatKeyValue.Value)
440   Если (CookStatsWriter)
442     Вызывает CookStatsWriter->WriteObjectStart(StatCategory)
443     Перебор — for (const FCookStatsManager::StringKeyValue& StatKeyValue : StatsInCategory)
445       Вызывает CookStatsWriter->WriteValue(*StatKeyValue.Key, *StatKeyValue.Value)
447     Вызывает CookStatsWriter->WriteObjectEnd()
452 Если (CookProfileData.Num() > 0)
454   Вызывает UE_LOGF(LogCookStats, Display, "")
455   Вызывает UE_LOGF(LogCookStats, Display, "Cook Profile")
456   Вызывает UE_LOGF(LogCookStats, Display, "============")
457   Перебор — for (const auto& ProfileEntry : CookProfileData)
459     Вызывает UE_LOGF(LogCookStats, Display, "%ls.%ls=%ls", *ProfileEntry.Path, *ProfileEntry.Key, *ProfileEntry.Value)
462   Если (CookStatsWriter)
464     Вызывает CookStatsWriter->WriteObjectStart("CookProfile")
465     Перебор — for (const auto& ProfileEntry : CookProfileData)
467       Вызывает CookStatsWriter->WriteObjectStart(ProfileEntry.Key)
468       Вызывает CookStatsWriter->WriteValue(TEXT("Path"), ProfileEntry.Path)
469       Вызывает CookStatsWriter->WriteValue(TEXT("Value"), ProfileEntry.Value)
470       Вызывает CookStatsWriter->WriteObjectEnd()
472     Вызывает CookStatsWriter->WriteObjectEnd()
475 Если (DDCSummaryStats.Stats.Num() > 0)
477   Вызывает UE_LOGF(LogCookStats, Display, "")
478   Вызывает UE_LOGF(LogCookStats, Display, "DDC Summary Stats")
479   Вызывает UE_LOGF(LogCookStats, Display, "=================")
480   Перебор — for (const auto& Attr : DDCSummaryStats.Stats)
482     Вызывает UE_LOGF(LogCookStats, Display, "%-16ls=%10ls", *Attr.Key, *Attr.Value)
485   Если (CookStatsWriter)
487     Вызывает CookStatsWriter->WriteObjectStart("DDCSummaryStats")
488     Перебор — for (const auto& Attr : DDCSummaryStats.Stats)
490       Вызывает CookStatsWriter->WriteValue(*Attr.Key, *Attr.Value)
492     Вызывает CookStatsWriter->WriteObjectEnd()
496 Вызывает DumpDerivedDataBuildRemoteExecutorStats()
498 Если (!DDCResourceUsageStats.IsEmpty())
500   Вызывает Algo::SortBy(DDCResourceUsageStats, [](const FDerivedDataCacheResourceStat& Stat) { return Stat.BuildTimeSec + Stat.LoadTimeSec; }, TGreater())
502   Вызывает UE_LOGF(LogCookStats, Display, "")
503   Вызывает UE_LOGF(LogCookStats, Display, "DDC Resource Stats")
504   Вызывает UE_LOGF(LogCookStats, Display, "=======================================================================================================")
505   Вызывает UE_LOGF(LogCookStats, Display, "Asset Type                          Total Time (Sec)  GameThread Time (Sec)  Assets Built  MB Processed")
506   Вызывает UE_LOGF(LogCookStats, Display, "----------------------------------  ----------------  ---------------------  ------------  ------------")
507   Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceUsageStats)
509     Вызывает UE_LOGF(LogCookStats, Display, "%-34ls  %16.2f  %21.2f  %12lld  %12.2f", *Stat.AssetType, Stat.LoadTimeSec + Stat.BuildTimeSec, Stat.GameThreadTimeSec, Stat.BuildCount, Stat.LoadSizeMB + Stat.BuildSizeMB)
514   Если (CookStatsWriter)
516     Вызывает CookStatsWriter->WriteObjectStart("DDCResourceStats")
517     Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceUsageStats)
519       Вызывает CookStatsWriter->WriteObjectStart(*Stat.AssetType)
520       Вызывает CookStatsWriter->WriteValue(TEXT("TotalTimeSec"), Stat.LoadTimeSec + Stat.BuildTimeSec)
521       Вызывает CookStatsWriter->WriteValue(TEXT("GameThreadTimeSec"), Stat.GameThreadTimeSec)
522       Вызывает CookStatsWriter->WriteValue(TEXT("AssetsBuilt"), Stat.BuildCount)
523       Вызывает CookStatsWriter->WriteValue(TEXT("MBProcessed"), Stat.LoadSizeMB + Stat.BuildSizeMB)
524       Вызывает CookStatsWriter->WriteObjectEnd()
526     Вызывает CookStatsWriter->WriteObjectEnd()
530 Если (!DDCStatsPerAssetType.IsEmpty())
532   Вызывает UE_LOGF(LogCookStats, Display, "")
533   Вызывает UE_LOGF(LogCookStats, Display, "Accumulated DDC Resource Stats Per Asset Type")
534   Вызывает UE_LOGF(LogCookStats, Display, "=======================================================================================================")
536   Перебор — for (const TPair< FString, FDerivedDataCacheResourceStat>& Stat : DDCStatsPerAssetType)
538     Вызывает UE_LOGF(LogCookStats, Display, "%-34ls  %16.2f  %21.2f  %12lld  %12.2f", *Stat.Key, Stat.Value.LoadTimeSec + Stat.Value.BuildTimeSec, Stat.Value.GameThreadTimeSec, Stat.Value.BuildCount, Stat.Value.LoadSizeMB + Stat.Value.BuildSizeMB)
543   Если (CookStatsWriter)
545     Вызывает CookStatsWriter->WriteObjectStart("DDCAccumulatedStats")
546     Перебор — for (const TPair< FString, FDerivedDataCacheResourceStat>& Stat : DDCStatsPerAssetType)
548       Вызывает CookStatsWriter->WriteObjectStart(*Stat.Key)
549       Вызывает CookStatsWriter->WriteValue(TEXT("LoadTimeSec"), Stat.Value.LoadTimeSec)
550       Вызывает CookStatsWriter->WriteValue(TEXT("LoadSizeMB"), Stat.Value.LoadSizeMB)
551       Вызывает CookStatsWriter->WriteValue(TEXT("LoadCount"), Stat.Value.LoadCount)
552       Вызывает CookStatsWriter->WriteValue(TEXT("BuildTimeSec"), Stat.Value.BuildTimeSec)
553       Вызывает CookStatsWriter->WriteValue(TEXT("BuildSizeMB"), Stat.Value.BuildSizeMB)
554       Вызывает CookStatsWriter->WriteValue(TEXT("BuildCount"), Stat.Value.BuildCount)
555       Вызывает CookStatsWriter->WriteValue(TEXT("TotalCount"), Stat.Value.TotalCount)
556       Вызывает CookStatsWriter->WriteValue(TEXT("Efficiency"), Stat.Value.Efficiency)
557       Вызывает CookStatsWriter->WriteValue(TEXT("GameThreadTimeSec"), Stat.Value.GameThreadTimeSec)
558       Вызывает CookStatsWriter->WriteValue(TEXT("TotalTimeSec"), Stat.Value.LoadTimeSec + Stat.Value.BuildTimeSec)
559       Вызывает CookStatsWriter->WriteObjectEnd()
561     Вызывает CookStatsWriter->WriteObjectEnd()
565 Вызывает DumpBuildDependencyTrackerStats()
567 Если (UE::Virtualization::IVirtualizationSystem::IsInitialized())
569   Вызывает UE::Virtualization::IVirtualizationSystem::Get().DumpStats()
572 Если (CookStatsWriter)
574   Объявляет — FShaderCompilerStats ShaderCompilerStats;
575   Вызывает GShaderCompilingManager->GetLocalStats(ShaderCompilerStats)
577   Объявляет — TSharedPtr<FJsonObject> JsonShaderCompilerStats = ShaderCompilerStats.ToJson();
578   Вызывает FJsonSerializer::Serialize( MakeShared<FJsonValueObject>(JsonShaderCompilerStats), TEXT("ShaderCompilerStats"), CookStatsWriter.ToSharedRef(), false )
586 Если (!CookStatsFileName.IsEmpty() && CookStatsWriter)
588   Вызывает CookStatsWriter->WriteObjectEnd()
589   Вызывает CookStatsWriter->Close()
590   Объявляет — TUniquePtr<FArchive> CookStatsJsonFile(IFileManager::Get().CreateFileWriter(*CookStatsFileName));
591   Если (!CookStatsJsonFile)
593     Вызывает UE_LOGF(LogCookStats, Warning, "Could not write to CookStatsFile %ls.", *CookStatsFileName)
595   Иначе
597     Вызывает CookStatsJsonFile->Serialize(TCHAR_TO_ANSI(*CookStatsJsonString), CookStatsJsonString.Len())
598     Вызывает CookStatsJsonFile->Close()
```

<a id="sym-1121193"></a>

## DetailedCookStats::SendLogCookStats::FCookProfileData::FCookProfileData

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 345 · function

```
DetailedCookStats::SendLogCookStats::FCookProfileData::FCookProfileData(FString InPath,FString InKey,FString InValue)
```

AST · строки 345–345

```
345 Инициализирует — : Path(MoveTemp(InPath)), Key(MoveTemp(InKey)), Value(MoveTemp(InValue))
345 Пустое тело функции.
```

<a id="sym-1121194"></a>

## DetailedCookStats::SendLogCookStats::__anon54ac481d0202

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 359 · function

```
DetailedCookStats::SendLogCookStats::__anon54ac481d0202(const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes)
```

Лямбда AST · строки 359–396

```
357 Захват лямбды — [&CookProfileData, &StatCategories, &StatsInCategories]
361 Объявляет — bool bStatUsedCustomFormatting = false;
363 Если (StatName == TEXT("DDC.Usage"))
366   Записывает в bStatUsedCustomFormatting значение true
368 Иначе
368   Если (StatName.EndsWith(TEXT(".Usage"), ESearchCase::IgnoreCase))
371     Записывает в bStatUsedCustomFormatting значение true
373   Иначе
373     Если (StatName == TEXT("DDC.Summary"))
375       Записывает в bStatUsedCustomFormatting значение true
377     Иначе
377       Если (StatName == TEXT("Cook.Profile"))
379         Если (StatAttributes.Num() >= 2)
381           Вызывает CookProfileData.Emplace(StatAttributes[0].Value, StatAttributes[1].Key, StatAttributes[1].Value)
383         Записывает в bStatUsedCustomFormatting значение true
387 Если (!bStatUsedCustomFormatting)
389   Объявляет — TArray<FCookStatsManager::StringKeyValue>& StatsInCategory = StatsInCategories.FindOrAdd(StatName);
390   Если (StatsInCategory.Num() == 0)
392     Вызывает StatCategories.Add(StatName)
394   Вызывает StatsInCategory.Append(StatAttributes)
```

<a id="sym-1121195"></a>

## DetailedCookStats::SendLogCookStats::__anon54ac481d0302

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 500 · function

```
DetailedCookStats::SendLogCookStats::__anon54ac481d0302(const FDerivedDataCacheResourceStat& Stat)
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — []
500 Возвращает Stat.BuildTimeSec + Stat.LoadTimeSec
```

<a id="sym-1121196"></a>

## OutputIncrementalCookStats

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 604 · function

```
void OutputIncrementalCookStats()
```

AST · строки 604–636

```
606 Объявляет — using namespace DetailedCookStats;
608 Объявляет — uint32 NumPackagesIncrementallyModifiedByClassSum = 0;
609 Объявляет — TArray<TPair<FTopLevelAssetPath, uint32>> ClassAndNums = NumPackagesIncrementallyModifiedByClass.Array();
610 Вызывает ClassAndNums.RemoveAllSwap( [&NumPackagesIncrementallyModifiedByClassSum](const TPair<FTopLevelAssetPath, uint32>& Pair) { NumPackagesIncrementallyModifiedByClassSum += Pair.Value; return Pair.Value == 0; })
616 Если (NumPackagesIncrementallyModifiedByClassSum > 0)
618   Вызывает Algo::Sort(ClassAndNums, [](const TPair<FTopLevelAssetPath, uint32>& A, const TPair<FTopLevelAssetPath, uint32>& B) { if (A.Value != B.Value) { return A.Value > B.Value; } return A.Key.Compare(B.Key) < 0; })
628   Вызывает UE_LOGF(LogCookStats, Display, "Incrementally Modified Counts for Each Class:")
629   Вызывает UE_LOGF(LogCookStats, Display, "\tTotal, %u", NumPackagesIncrementallyModifiedByClassSum)
630   Перебор — for (const TPair<FTopLevelAssetPath, uint32>& Pair : ClassAndNums)
632     Вызывает UE_LOGF(LogCookStats, Display, "\t%ls, %u", Pair.Key.IsValid() ? *Pair.Key.ToString() : TEXT("<UnknownClass>"), Pair.Value)
```

<a id="sym-1121197"></a>

## OutputIncrementalCookStats::__anon54ac481d0402

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 612 · function

```
OutputIncrementalCookStats::__anon54ac481d0402(const TPair<FTopLevelAssetPath, uint32>& Pair)
```

Лямбда AST · строки 612–615

```
611 Захват лямбды — [&NumPackagesIncrementallyModifiedByClassSum]
613 Обновляет NumPackagesIncrementallyModifiedByClassSum операцией += с Pair.Value
614 Возвращает Pair.Value == 0
```

<a id="sym-1121198"></a>

## OutputIncrementalCookStats::__anon54ac481d0502

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 620 · function

```
OutputIncrementalCookStats::__anon54ac481d0502(const TPair<FTopLevelAssetPath, uint32>& A, const TPair<FTopLevelAssetPath, uint32>& B)
```

Лямбда AST · строки 620–626

```
619 Захват лямбды — []
621 Если (A.Value != B.Value)
623   Возвращает A.Value > B.Value
625 Возвращает A.Key.Compare(B.Key) < 0
```

<a id="sym-1121199"></a>

## UE::Cook::FObjectReferencer::FObjectReferencer

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 659 · prototype

```
UE::Cook::FObjectReferencer::FObjectReferencer()
```

Явное объявление · строки 659–659

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1121200"></a>

## UE::Cook::FObjectReferencer::FObjectReferencer

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 660 · function

```
UE::Cook::FObjectReferencer::FObjectReferencer(EObjectReferencerType InLinkType,Algo::Graph::FVertex InVertexArgument=Algo::Graph::InvalidVertex)
```

Передаёт управление Set с аргументами InLinkType, InVertexArgument. Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает Set(InLinkType, InVertexArgument)
```

<a id="sym-1121201"></a>

## UE::Cook::FObjectReferencer::GetVertexArgument

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 665 · function

```
Algo::Graph::FVertex UE::Cook::FObjectReferencer::GetVertexArgument() const
```

AST · строки 665–668

```
667 Возвращает VertexArgument
```

<a id="sym-1121202"></a>

## UE::Cook::FObjectReferencer::GetLinkType

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 669 · function

```
EObjectReferencerType UE::Cook::FObjectReferencer::GetLinkType()
```

AST · строки 669–672

```
671 Возвращает LinkType
```

<a id="sym-1121203"></a>

## UE::Cook::FObjectReferencer::Set

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 673 · function

```
void UE::Cook::FObjectReferencer::Set(EObjectReferencerType InLinkType,Algo::Graph::FVertex InVertexArgument=Algo::Graph::InvalidVertex)
```

AST · строки 673–689

```
675 Выбор ветви — switch (InLinkType)
677   Ветка EObjectReferencerType::GCObjectRef
678     Вызывает check(InVertexArgument != Algo::Graph::InvalidVertex)
679     Выходит из ближайшего цикла или switch — break;
680   Ветка EObjectReferencerType::Referenced
681     Вызывает check(InVertexArgument != Algo::Graph::InvalidVertex)
682     Выходит из ближайшего цикла или switch — break;
683   Ветка default
684     Выходит из ближайшего цикла или switch — break;
687 Записывает в VertexArgument значение InVertexArgument
688 Записывает в LinkType значение InLinkType
```

<a id="sym-1121204"></a>

## UE::Cook::FObjectReferencer::ToString

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 690 · prototype

```
void UE::Cook::FObjectReferencer::ToString(FStringBuilderBase & Builder,FObjectGraphProfileData & ProfileData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121206)

<a id="sym-1121205"></a>

## UE::Cook::FObjectGraphProfileData::AppendVertexName

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 726 · function

```
void UE::Cook::FObjectGraphProfileData::AppendVertexName(Algo::Graph::FVertex Vertex,FStringBuilderBase & Builder)
```

AST · строки 726–744

```
728 Если (Vertex < 0)
730   Операция — Builder << TEXT("InvalidVertex")
732 Иначе
732   Если (Vertex < NumObjectVertices)
734     Вызывает AllObjects[Vertex]->GetPathName(nullptr, Builder)
736   Иначе
736     Если (Vertex - NumObjectVertices < NumGCObjectNameVertices)
738       Операция — Builder << TEXT("FGCObject ") << AllGCObjectNames[Vertex - NumObjectVertices]
740     Иначе
742       Операция — Builder << TEXT("InvalidVertex")
```

<a id="sym-1121206"></a>

## UE::Cook::FObjectReferencer::ToString

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 747 · function

```
void UE::Cook::FObjectReferencer::ToString(FStringBuilderBase & Builder,FObjectGraphProfileData & ProfileData)
```

AST · строки 747–775

```
749 Выбор ветви — switch (GetLinkType())
751   Ветка EObjectReferencerType::Unknown
752     Операция — Builder << TEXT("<Unknown>")
753     Выходит из ближайшего цикла или switch — break;
754   Ветка EObjectReferencerType::Rooted
755     Операция — Builder << TEXT("<Rooted>")
756     Выходит из ближайшего цикла или switch — break;
757   Ветка EObjectReferencerType::GCObjectRef
759     Вызывает check(VertexArgument != Algo::Graph::InvalidVertex)
760     Вызывает check(ProfileData.NumObjectVertices <= VertexArgument && VertexArgument < ProfileData.NumObjectVertices + ProfileData.NumGCObjectNameVertices)
761     Вызывает ProfileData.AppendVertexName(VertexArgument, Builder)
762     Выходит из ближайшего цикла или switch — break;
764   Ветка EObjectReferencerType::Referenced
766     Вызывает check(VertexArgument != Algo::Graph::InvalidVertex)
767     Вызывает check(VertexArgument < ProfileData.NumObjectVertices)
768     Вызывает ProfileData.AppendVertexName(VertexArgument, Builder)
769     Выходит из ближайшего цикла или switch — break;
771   Ветка default
772     Вызывает checkNoEntry()
773     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121207"></a>

## UE::Cook::FArchiveGetReferences::FArchiveGetReferences

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 780 · function

```
UE::Cook::FArchiveGetReferences::FArchiveGetReferences(UObject * Object,TArray<UObject * > & OutReferencedObjects)
```

AST · строки 780–787

```
781 Инициализирует — :ReferencedObjects(OutReferencedObjects)
783 Записывает в ArIsObjectReferenceCollector значение true
784 Записывает в ArIgnoreOuterRef значение false
785 Вызывает SetShouldSkipCompilingAssets(false)
786 Вызывает Object->Serialize(*this)
```

<a id="sym-1121208"></a>

## UE::Cook::FArchiveGetReferences::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 789 · function

```
FArchive & UE::Cook::FArchiveGetReferences::operator <<(UObject * & Object)
```

Границы Ctags · строки 789–797

```
791 Если (Object)
793   Вызывает ReferencedObjects.Add(Object)
796 Возвращает *this
```

<a id="sym-1121209"></a>

## UE::Cook::FGCObjectReferencerFinder::FGCObjectReferencerFinder

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 810 · function

```
UE::Cook::FGCObjectReferencerFinder::FGCObjectReferencerFinder(TArray<UObject * > & InObjectArray,TMap<UObject *,FString> & InObjectReferencerNames)
```

AST · строки 810–814

```
811 Инициализирует — : FReferenceFinder(InObjectArray) , ObjectReferencerNames(InObjectReferencerNames)
813 Пустое тело функции.
```

<a id="sym-1121210"></a>

## UE::Cook::FGCObjectReferencerFinder::HandleObjectReference

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 816 · function

```
void UE::Cook::FGCObjectReferencerFinder::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 816–838

```
819 Если (InObject != NULL)
822   Объявляет — UObject* Object = const_cast<UObject*>(InObject);
824   Объявляет — bool bAlreadyExists;
825   Вызывает ObjectSet.Add(Object, &bAlreadyExists)
826   Если (!bAlreadyExists)
828     Вызывает check(Object->IsValidLowLevel())
829     Вызывает ObjectArray.Add(Object)
830     Объявляет — FString ReferencerName;
831     Вызывает FGCObject::GGCObjectReferencer->GetReferencerName(Object, ReferencerName, true /* bOnlyIfAddingReferenced */)
832     Если (!ReferencerName.IsEmpty())
834       Вызывает ObjectReferencerNames.Add(Object, MoveTemp(ReferencerName))
```

<a id="sym-1121211"></a>

## UE::Cook::ConstructObjectGraph

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 851 · function

```
void UE::Cook::ConstructObjectGraph(TConstArrayView<UObject * > AllObjects,const TMap<UObject *,Algo::Graph::FVertex> & ObjectToVertex,TArray64<Algo::Graph::FVertex> & OutGraphBuffer,TArray<TConstArrayView<Algo::Graph::FVertex>> & OutGraph,TMap<UObject *,FString> & OutGCObjectReferencerNames)
```

AST · строки 851–918

```
855 Объявляет — using namespace Algo::Graph;
857 Объявляет — TArray<TArray<FVertex>> LooseEdges;
858 Объявляет — int32 NumVertices = AllObjects.Num();
859 Вызывает LooseEdges.SetNum(NumVertices)
860 Объявляет — TArray<UObject*> TargetObjects;
861 Объявляет — int32 NumEdges = 0;
862 Вызывает OutGCObjectReferencerNames.Reset()
864 Цикл — for (FVertex SourceVertex = 0; SourceVertex < NumVertices; ++SourceVertex)
866   Объявляет — UObject* SourceObject = AllObjects[SourceVertex];
867   Вызывает TargetObjects.Reset()
869   Если (SourceObject == FGCObject::GGCObjectReferencer)
871     Объявляет — FGCObjectReferencerFinder Collector(TargetObjects, OutGCObjectReferencerNames);
872     Вызывает UGCObjectReferencer::AddReferencedObjects(FGCObject::GGCObjectReferencer, Collector)
874   Иначе
876     Объявляет — FReferenceFinder Collector(TargetObjects);
877     Объявляет — FArchiveGetReferences Ar(SourceObject, TargetObjects);
878     Если (SourceObject->GetClass())
880       Вызывает SourceObject->GetClass()->CallAddReferencedObjects(SourceObject, Collector)
884     Объявляет — UObject* Outer = SourceObject->GetOuter();
885     Если (Outer)
887       Вызывает TargetObjects.Add(Outer)
892   Если (TargetObjects.Num())
894     Вызывает Algo::Sort(TargetObjects)
895     Вызывает TargetObjects.SetNum(Algo::Unique(TargetObjects), EAllowShrinking::No)
896     Объявляет — TArray<FVertex>& TargetVertices = LooseEdges[SourceVertex];
897     Вызывает TargetVertices.Reserve(TargetObjects.Num())
898     Перебор — for (UObject* TargetObject : TargetObjects)
900       Объявляет — const FVertex* TargetVertex = ObjectToVertex.Find(TargetObject);
901       Если (TargetVertex && *TargetVertex != SourceVertex)
903         Вызывает TargetVertices.Add(*TargetVertex)
906     Обновляет NumEdges операцией += с TargetVertices.Num()
909 Вызывает OutGraphBuffer.Empty(NumEdges)
910 Вызывает OutGraph.Empty(NumVertices)
911 Цикл — for (FVertex SourceVertex = 0; SourceVertex < NumVertices; ++SourceVertex)
913   Объявляет — TArray<FVertex>& InEdges = LooseEdges[SourceVertex];
914   Объявляет — TConstArrayView<FVertex>& OutEdges = OutGraph.Emplace_GetRef();
915   Записывает в OutEdges значение TConstArrayView<FVertex>(OutGraphBuffer.GetData() + OutGraphBuffer.Num(), InEdges.Num())
916   Вызывает OutGraphBuffer.Append(InEdges)
```

<a id="sym-1121212"></a>

## UE::Cook::ConstructObjectGraphProfileData

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 920 · function

```
void UE::Cook::ConstructObjectGraphProfileData(TConstArrayView<FWeakObjectPtr> InitialObjects,FObjectGraphProfileData & OutProfileData)
```

AST · строки 920–1050

```
922 Объявляет — using namespace Algo::Graph;
924 Вызывает OutProfileData.AllObjects.Reset()
925 Цикл — for (FThreadSafeObjectIterator Iter; Iter; ++Iter)
927   Объявляет — UObject* Object = *Iter;
928   Если (!Object)
930     Переходит к следующей итерации — continue;
932   Вызывает OutProfileData.AllObjects.Add(Object)
936 Записывает в OutProfileData.NumObjectVertices значение OutProfileData.AllObjects.Num()
937 Записывает в OutProfileData.NumVertices значение OutProfileData.NumObjectVertices
938 Вызывает OutProfileData.VertexOfObject.Reset()
939 Цикл — for (FVertex Vertex = 0; Vertex < OutProfileData.NumObjectVertices; ++Vertex)
941   Вызывает OutProfileData.VertexOfObject.Add(OutProfileData.AllObjects[Vertex], Vertex)
945 Вызывает OutProfileData.IsNew.Init(true, OutProfileData.NumObjectVertices)
946 Перебор — for (const FWeakObjectPtr& InitialObjectWeak : InitialObjects)
948   Объявляет — UObject* InitialObject = InitialObjectWeak.Get();
949   Если (InitialObject)
951     Объявляет — FVertex* Vertex = OutProfileData.VertexOfObject.Find(InitialObject);
952     Если (Vertex)
954       Записывает в OutProfileData.IsNew[*Vertex] значение false
960 Объявляет — TMap<UObject*, FString> GCObjectReferencerNames;
961 Вызывает ConstructObjectGraph(OutProfileData.AllObjects, OutProfileData.VertexOfObject, OutProfileData.ObjectGraphBuffer, OutProfileData.ObjectGraph, GCObjectReferencerNames)
965 Записывает в OutProfileData.GCObjectReferencerVertex значение InvalidVertex
966 Вызывает OutProfileData.AliveReason.SetNum(OutProfileData.NumObjectVertices)
967 Вызывает OutProfileData.RootOfVertex.SetNumUninitialized(OutProfileData.NumObjectVertices)
968 Перебор — for (FVertex& Root : OutProfileData.RootOfVertex)
970   Записывает в Root значение InvalidVertex
974 Цикл — for (FVertex Vertex = 0; Vertex < OutProfileData.NumObjectVertices; ++Vertex)
976   Объявляет — UObject* Object = OutProfileData.AllObjects[Vertex];
977   Если (Object->IsRooted())
979     Вызывает OutProfileData.AliveReason[Vertex].Set(EObjectReferencerType::Rooted)
980     Записывает в OutProfileData.RootOfVertex[Vertex] значение Vertex
982   Если (Object == FGCObject::GGCObjectReferencer)
984     Записывает в OutProfileData.GCObjectReferencerVertex значение Vertex
987 Вызывает check(OutProfileData.GCObjectReferencerVertex != InvalidVertex)
991 Вызывает OutProfileData.GCObjectNameToVertex.Reset()
992 Вызывает OutProfileData.AllGCObjectNames.Reset()
993 Объявляет — FString UnknownReferencer(TEXT("<Unknown>"));
994 Перебор — for (FVertex Vertex : OutProfileData.ObjectGraph[OutProfileData.GCObjectReferencerVertex])
996   Если (OutProfileData.AliveReason[Vertex].GetLinkType() == EObjectReferencerType::Unknown)
998     Объявляет — UObject* Object = OutProfileData.AllObjects[Vertex];
999     Объявляет — FString* ReferencerName = &UnknownReferencer;
1000     Если (Object)
1002       Записывает в ReferencerName значение GCObjectReferencerNames.Find(Object)
1003       Если (!ReferencerName)
1005         Записывает в ReferencerName значение &UnknownReferencer
1008     Объявляет — FVertex& ReferencerVertex = OutProfileData.GCObjectNameToVertex.FindOrAdd(*ReferencerName);
1009     Если (ReferencerVertex == (FVertex)0)
1011       Записывает в ReferencerVertex значение OutProfileData.NumVertices++
1012       Вызывает OutProfileData.AllGCObjectNames.Add(*ReferencerName)
1013       Вызывает check(OutProfileData.NumVertices == OutProfileData.AllObjects.Num() + OutProfileData.AllGCObjectNames.Num())
1015     Вызывает OutProfileData.AliveReason[Vertex].Set(EObjectReferencerType::GCObjectRef, ReferencerVertex)
1016     Записывает в OutProfileData.RootOfVertex[Vertex] значение ReferencerVertex
1019 Записывает в OutProfileData.NumObjectVertices значение OutProfileData.AllObjects.Num()
1020 Записывает в OutProfileData.NumGCObjectNameVertices значение OutProfileData.AllGCObjectNames.Num()
1023 Объявляет — TArray<FVertex> Stack;
1024 Цикл — for (FVertex PotentialRoot = 0; PotentialRoot < OutProfileData.NumObjectVertices; ++PotentialRoot)
1026   Если (PotentialRoot == OutProfileData.GCObjectReferencerVertex || (OutProfileData.AliveReason[PotentialRoot].GetLinkType() != EObjectReferencerType::Rooted && OutProfileData.AliveReason[PotentialRoot].GetLinkType() != EObjectReferencerType::GCObjectRef))
1030     Переходит к следующей итерации — continue;
1032   Объявляет — FVertex RootVertex = OutProfileData.RootOfVertex[PotentialRoot];
1034   Вызывает Stack.Reset()
1035   Вызывает Stack.Add(PotentialRoot)
1036   Цикл с условием — while (!Stack.IsEmpty())
1038     Объявляет — FVertex SourceVertex = Stack.Pop(EAllowShrinking::No);
1039     Перебор — for (FVertex TargetVertex : OutProfileData.ObjectGraph[SourceVertex])
1041       Если (OutProfileData.AliveReason[TargetVertex].GetLinkType() == EObjectReferencerType::Unknown)
1043         Вызывает OutProfileData.AliveReason[TargetVertex].Set(EObjectReferencerType::Referenced, SourceVertex)
1044         Записывает в OutProfileData.RootOfVertex[TargetVertex] значение RootVertex
1045         Вызывает Stack.Add(TargetVertex)
```

<a id="sym-1121213"></a>

## UE::Cook::DumpObjClassList

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1052 · function

```
void UE::Cook::DumpObjClassList(TConstArrayView<FWeakObjectPtr> InitialObjects)
```

AST · строки 1052–1151

```
1054 Объявляет — using namespace Algo::Graph;
1056 Объявляет — FOutputDevice& LogAr = *(GLog);
1057 Объявляет — FObjectGraphProfileData ProfileData;
1058 Вызывает ConstructObjectGraphProfileData(InitialObjects, ProfileData)
1061 Операция — struct FClassInfo { TMap<FVertex, int32> Roots; int32 Count = 0; UClass* Class = nullptr; }
1067 Объявляет — TMap<UClass*, FClassInfo> ClassInfos;
1068 Цикл — for (FVertex Vertex = 0; Vertex < ProfileData.NumObjectVertices; ++Vertex)
1071   Если (!ProfileData.IsNew[Vertex] || Vertex == ProfileData.GCObjectReferencerVertex)
1073     Переходит к следующей итерации — continue;
1075   Объявляет — FObjectReferencer Link = ProfileData.AliveReason[Vertex];
1076   Объявляет — EObjectReferencerType LinkType = Link.GetLinkType();
1079   Если (LinkType == EObjectReferencerType::Unknown)
1081     Переходит к следующей итерации — continue;
1083   Объявляет — UClass* Class = ProfileData.AllObjects[Vertex]->GetClass();
1084   Если (!Class || !Class->IsNative())
1086     Переходит к следующей итерации — continue;
1088   Объявляет — FClassInfo& ClassInfo = ClassInfos.FindOrAdd(Class);
1089   Записывает в ClassInfo.Class значение Class
1090   Операция — ClassInfo.Roots.FindOrAdd(ProfileData.RootOfVertex[Vertex], 0)++
1091   Операция — ClassInfo.Count++
1094 Объявляет — TArray<FClassInfo> ClassInfoArray;
1095 Вызывает ClassInfoArray.Reserve(ClassInfos.Num())
1096 Перебор — for (TPair<UClass*, FClassInfo>& Pair : ClassInfos)
1098   Вызывает ClassInfoArray.Add(MoveTemp(Pair.Value))
1100 Вызывает Algo::Sort(ClassInfoArray, [](const FClassInfo& A, const FClassInfo& B) { return FTopLevelAssetPath(A.Class).Compare(FTopLevelAssetPath(B.Class)) < 0; })
1106 Вызывает LogAr.Logf(TEXT("Memory Analysis: New Objects of each class and the top roots keeping them alive:"))
1107 Вызывает LogAr.Logf(TEXT("\t%6s %s"), TEXT("Count"), TEXT("ClassPath"))
1108 Вызывает LogAr.Logf(TEXT("\t\t%6s %s"), TEXT("Count"), TEXT("RootObjectAndChain"))
1109 Объявляет — TStringBuilder<1024> RootObjectString;
1110 Объявляет — constexpr int32 MaxRootCount = 2;
1111 Объявляет — TArray<TPair<FVertex, int32>, TInlineAllocator<MaxRootCount + 1>> MaxRoots;
1112 Перебор — for (FClassInfo& ClassInfo : ClassInfoArray)
1114   Вызывает MaxRoots.Reset()
1115   Перебор — for (TPair<FVertex, int32>& RootPair : ClassInfo.Roots)
1117     Цикл — for (int32 IndexFromMax = 0; IndexFromMax < MaxRootCount; ++IndexFromMax)
1119       Если (MaxRoots.Num() <= IndexFromMax || MaxRoots[IndexFromMax].Value < RootPair.Value)
1121         Вызывает MaxRoots.Insert(RootPair, IndexFromMax)
1122         Выходит из ближайшего цикла или switch — break;
1125     Если (MaxRoots.Num() > MaxRootCount)
1127       Вызывает MaxRoots.Pop(EAllowShrinking::No)
1130   Вызывает LogAr.Logf(TEXT("\t%6d %s"), ClassInfo.Count, *ClassInfo.Class->GetPathName())
1131   Перебор — for (TPair<FVertex, int32>& RootPair : MaxRoots)
1133     Вызывает RootObjectString.Reset()
1134     Вызывает RootObjectString.Appendf(TEXT("\t\t%6d: "), RootPair.Value)
1135     Вызывает ProfileData.AppendVertexName(RootPair.Key, RootObjectString)
1136     Если (RootPair.Key < ProfileData.NumObjectVertices)
1138       Объявляет — FObjectReferencer Link = ProfileData.AliveReason[RootPair.Key];
1139       Цикл с условием — while (Link.GetLinkType() == EObjectReferencerType::Referenced)
1141         Операция — RootObjectString << TEXT(" <- ")
1142         Вызывает Link.ToString(RootObjectString, ProfileData)
1143         Записывает в Link значение ProfileData.AliveReason[Link.GetVertexArgument()]
1145       Операция — RootObjectString << TEXT(" <- ")
1146       Вызывает Link.ToString(RootObjectString, ProfileData)
1148     Вызывает LogAr.Logf(TEXT("%s"), *RootObjectString)
```

<a id="sym-1121214"></a>

## UE::Cook::DumpObjClassList::__anon54ac481d0602

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1101 · function

```
UE::Cook::DumpObjClassList::__anon54ac481d0602(const FClassInfo& A, const FClassInfo& B)
```

Лямбда AST · строки 1101–1103

```
1100 Захват лямбды — []
1102 Возвращает FTopLevelAssetPath(A.Class).Compare(FTopLevelAssetPath(B.Class)) < 0
```

<a id="sym-1121215"></a>

## UE::Cook::DumpPackageReferencers

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1153 · function

```
void UE::Cook::DumpPackageReferencers(const TCHAR * DebugNameOfPackageList,TConstArrayView<FWeakObjectPtr> InitialObjects,TConstArrayView<UPackage * > Packages)
```

AST · строки 1153–1330

```
1156 Объявляет — using namespace Algo::Graph;
1158 Объявляет — FOutputDevice& LogAr = *(GLog);
1159 Объявляет — FObjectGraphProfileData ProfileData;
1160 Вызывает ConstructObjectGraphProfileData(TConstArrayView<FWeakObjectPtr>(), ProfileData)
1162 Объявляет — TArray<UPackage*> AllPackagesInMemory;
1163 Если (Packages.IsEmpty())
1166   Объявляет — TSet<UPackage*> InitialPackages;
1167   Перебор — for (const FWeakObjectPtr& WeakObject : InitialObjects)
1169     Объявляет — UObject* Object = WeakObject.Get();
1170     Если (Object)
1172       Вызывает InitialPackages.Add(Object->GetPackage())
1175   Цикл — for (TObjectIterator<UPackage> Iter; Iter; ++Iter)
1177     Объявляет — UPackage* Package = *Iter;
1178     Если (FPackageName::IsScriptPackage(WriteToString<256>(Package->GetFName())))
1180       Переходит к следующей итерации — continue;
1182     Если (InitialPackages.Contains(Package))
1184       Переходит к следующей итерации — continue;
1186     Вызывает AllPackagesInMemory.Add(Package)
1188   Записывает в Packages значение AllPackagesInMemory
1192 Операция — struct FPackageDumpData { UPackage* Package = nullptr; FVertex Vertex = InvalidVertex; FVertex RootVertex = InvalidVertex; uint64 Size = 0; }
1199 Операция — struct FRootDumpData { FVertex Vertex = InvalidVertex; TArray<FPackageDumpData*> Packages; uint64 Size = 0; }
1205 Объявляет — uint64 TotalPackageSize = 0;
1206 Объявляет — TMap<UPackage*, TUniquePtr<FPackageDumpData>> PackageDatas;
1207 Объявляет — TMap<FVertex, FRootDumpData> RootDatas;
1208 Перебор — for (UPackage* Package : Packages)
1210   Объявляет — TUniquePtr<FPackageDumpData>& PackageData = PackageDatas.FindOrAdd(Package);
1211   Если (!PackageData)
1213     Вызывает PackageData.Reset(new FPackageDumpData)
1214     Записывает в PackageData->Package значение Package
1216   Объявляет — FVertex* FoundVertex = ProfileData.VertexOfObject.Find(Package);
1217   Записывает в PackageData->Vertex значение FoundVertex ? *FoundVertex : InvalidVertex
1218   Записывает в PackageData->RootVertex значение PackageData->Vertex != InvalidVertex ? ProfileData.RootOfVertex[PackageData->Vertex] : InvalidVertex
1221   Обновляет PackageData->Size операцией += с Package->GetClass()->GetStructureSize()
1222   Обновляет PackageData->Size операцией += с Package->GetResourceSizeBytes(EResourceSizeMode::Exclusive)
1223   Вызывает ForEachObjectWithPackage(Package, [&PackageData](UObject* Object) { PackageData->Size += Object->GetClass()->GetStructureSize(); PackageData->Size += Object->GetResourceSizeBytes(EResourceSizeMode::Exclusive); return true; }, EGetObjectsFlags::IncludeNestedObjects)
1230   Объявляет — FRootDumpData& RootData = RootDatas.FindOrAdd(PackageData->RootVertex);
1231   Если (RootData.Packages.IsEmpty())
1233     Записывает в RootData.Vertex значение PackageData->RootVertex
1235   Вызывает RootData.Packages.Add(PackageData.Get())
1236   Обновляет RootData.Size операцией += с PackageData->Size
1237   Обновляет TotalPackageSize операцией += с PackageData->Size
1240 Вызывает LogAr.Logf(TEXT("Memory Analysis: Referencers of %s"), DebugNameOfPackageList)
1241 Если (RootDatas.Num() == 0)
1243   Вызывает LogAr.Logf(TEXT("No %s found to report"), DebugNameOfPackageList)
1244   Завершает вызов без значения
1246 Вызывает LogAr.Logf(TEXT("%d Referencers are holding in memory %d packages totalling %d MiB in size."), RootDatas.Num(), PackageDatas.Num(), (int32)(TotalPackageSize / 1024 / 1024))
1250 Вызывает RootDatas.ValueSort([&ProfileData](const FRootDumpData& A, const FRootDumpData& B) { if (A.Size != B.Size) { return A.Size > B.Size; } TStringBuilder<256> AName; TStringBuilder<256> BName; A.Vertex != InvalidVertex ? ProfileData.AppendVertexName(A.Vertex, AName) : (void) AName.Append(TEXT("<Unknown>")); B.Vertex != InvalidVertex ? ProfileData.AppendVertexName(B.Vertex, BName) : (void) BName.Append(TEXT("<Unknown>")); return AName.ToView().Compare(BName) < 0; })
1265 Объявляет — uint64 MaxSize = 0;
1266 Объявляет — int32 NumSoFar = 0;
1267 Объявляет — constexpr float MinimumRelativeSizeToDisplay = 0.10f;
1268 Объявляет — constexpr int PackagesPerRoot = 5;
1269 Перебор — for (TPair<FVertex, FRootDumpData>& Pair : RootDatas)
1271   Объявляет — FRootDumpData& RootData = Pair.Value;
1272   Операция — ++NumSoFar
1273   Если (MaxSize == 0)
1275     Записывает в MaxSize значение RootData.Size
1277   Если (RootData.Size < (uint64)(MinimumRelativeSizeToDisplay * MaxSize))
1279     Вызывает LogAr.Logf(TEXT("\t... (%d more referencers each responsible for <= %d MiB in size)"), RootDatas.Num() - NumSoFar, (int32)(RootData.Size / 1024 / 1024))
1281     Выходит из ближайшего цикла или switch — break;
1284   Объявляет — TStringBuilder<256> ReferencerName;
1285   Операция — RootData.Vertex != InvalidVertex ? ProfileData.AppendVertexName(RootData.Vertex, ReferencerName) : (void)ReferencerName.Append(TEXT("<Unknown>"))
1287   Вызывает LogAr.Logf(TEXT("\t%s"), *ReferencerName)
1288   Вызывает check(!RootData.Packages.IsEmpty())
1289   Вызывает Algo::Sort(RootData.Packages, [](FPackageDumpData* A, FPackageDumpData* B) { if (A->Size != B->Size) { return A->Size < B->Size; } return A->Package->GetFName().LexicalLess(B->Package->GetFName()); })
1297   Объявляет — FPackageDumpData* ExamplePackage = RootData.Packages[0];
1298   Если (ExamplePackage->Vertex != InvalidVertex)
1300     Объявляет — TStringBuilder<256> Chain;
1301     Объявляет — FObjectReferencer Link = ProfileData.AliveReason[ExamplePackage->Vertex];
1302     Вызывает ProfileData.AllObjects[ExamplePackage->Vertex]->GetFullName(Chain)
1303     Цикл с условием — while (Link.GetLinkType() == EObjectReferencerType::Referenced)
1305       Операция — Chain << TEXT(" <- ")
1306       Вызывает Link.ToString(Chain, ProfileData)
1307       Записывает в Link значение ProfileData.AliveReason[Link.GetVertexArgument()]
1309     Операция — Chain << TEXT(" <- ")
1310     Вызывает Link.ToString(Chain, ProfileData)
1311     Вызывает LogAr.Logf(TEXT("\t\tExample Chain: %s"), *Chain)
1313   Вызывает LogAr.Logf(TEXT("\t\t%d MiB, %d Packages"), (int32)(RootData.Size / 1024 / 1024), RootData.Packages.Num())
1314   Объявляет — int32 NumPackagesSoFar = 0;
1315   Объявляет — uint64 SizeSoFar = 0;
1316   Перебор — for (FPackageDumpData* PackageData : RootData.Packages)
1318     Операция — ++NumPackagesSoFar
1319     Если (NumPackagesSoFar > PackagesPerRoot)
1321       Вызывает LogAr.Logf(TEXT("\t\t\t... (%d more packages totalling %d MiB in size)"), RootData.Packages.Num() - NumPackagesSoFar, (int32)((RootData.Size - SizeSoFar) / 1024 / 1024))
1323       Выходит из ближайшего цикла или switch — break;
1325     Обновляет SizeSoFar операцией += с PackageData->Size
1326     Вызывает LogAr.Logf(TEXT("\t\t\t%4d MiB: %s"), (int32)(PackageData->Size / 1024 / 1024), *WriteToString<256>(PackageData->Package->GetFName()))
```

<a id="sym-1121216"></a>

## UE::Cook::DumpPackageReferencers::__anon54ac481d0702

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1224 · function

```
UE::Cook::DumpPackageReferencers::__anon54ac481d0702(UObject* Object)
```

Лямбда AST · строки 1224–1228

```
1223 Захват лямбды — [&PackageData]
1225 Обновляет PackageData->Size операцией += с Object->GetClass()->GetStructureSize()
1226 Обновляет PackageData->Size операцией += с Object->GetResourceSizeBytes(EResourceSizeMode::Exclusive)
1227 Возвращает true
```

<a id="sym-1121217"></a>

## UE::Cook::DumpPackageReferencers::__anon54ac481d0802

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1251 · function

```
UE::Cook::DumpPackageReferencers::__anon54ac481d0802(const FRootDumpData& A, const FRootDumpData& B)
```

Лямбда AST · строки 1251–1263

```
1250 Захват лямбды — [&ProfileData]
1252 Если (A.Size != B.Size)
1254   Возвращает A.Size > B.Size
1256 Объявляет — TStringBuilder<256> AName;
1257 Объявляет — TStringBuilder<256> BName;
1258 Операция — A.Vertex != InvalidVertex ? ProfileData.AppendVertexName(A.Vertex, AName) : (void) AName.Append(TEXT("<Unknown>"))
1260 Операция — B.Vertex != InvalidVertex ? ProfileData.AppendVertexName(B.Vertex, BName) : (void) BName.Append(TEXT("<Unknown>"))
1262 Возвращает AName.ToView().Compare(BName) < 0
```

<a id="sym-1121218"></a>

## UE::Cook::DumpPackageReferencers::__anon54ac481d0902

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1290 · function

```
UE::Cook::DumpPackageReferencers::__anon54ac481d0902(FPackageDumpData* A, FPackageDumpData* B)
```

Лямбда AST · строки 1290–1296

```
1289 Захват лямбды — []
1291 Если (A->Size != B->Size)
1293   Возвращает A->Size < B->Size
1295 Возвращает A->Package->GetFName().LexicalLess(B->Package->GetFName())
```

<a id="sym-1121219"></a>

## CookProfiling::CollectAccumulatedDDCStats

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1352 · function

```
void CookProfiling::CollectAccumulatedDDCStats(TArray<FDerivedDataCacheResourceStat> DDCResourceUsageStats,TMap<FString,FDerivedDataCacheResourceStat> & StatsPerAssetType)
```

AST · строки 1352–1373

```
1356 Перебор — for (const char* KnownAssetType : CookProfiling::AssetTypesToAccumulate)
1358   Вызывает StatsPerAssetType.Add(KnownAssetType, FDerivedDataCacheResourceStat())
1361 Объявляет — FDerivedDataCacheResourceStat* OtherAccumulator = StatsPerAssetType.Find("Other");
1362 Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceUsageStats)
1364   Объявляет — FDerivedDataCacheResourceStat* Accumulator = StatsPerAssetType.Find(Stat.AssetType);
1366   Если (!Accumulator)
1368     Записывает в Accumulator значение OtherAccumulator
1371   Обновляет *Accumulator операцией += с Stat
```

<a id="sym-1121220"></a>

## CookProfiling::CollectAttributesForAccumulatedDDCUsageStats

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1375 · function

```
void CookProfiling::CollectAttributesForAccumulatedDDCUsageStats(TMap<FString,FDerivedDataCacheResourceStat> StatsPerAssetType,TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 1375–1397

```
1379 Объявляет — const FString BaseName = TEXT("DDCAccumulatedStats_");
1380 Вызывает Attributes.Reserve(StatsPerAssetType.Num() * 10)
1382 Перебор — for (auto& StatForAsset : StatsPerAssetType)
1384   Объявляет — FDerivedDataCacheResourceStat& Stat = StatForAsset.Value;
1385   Объявляет — FString AttrName = BaseName + StatForAsset.Key;
1386   Вызывает Attributes.Emplace(AttrName + TEXT("LoadTimeSec"), Stat.LoadTimeSec)
1387   Вызывает Attributes.Emplace(AttrName + TEXT("LoadSizeMB"), Stat.LoadSizeMB)
1388   Вызывает Attributes.Emplace(AttrName + TEXT("LoadCount"), Stat.LoadCount)
1389   Вызывает Attributes.Emplace(AttrName + TEXT("BuildTimeSec"), Stat.BuildTimeSec)
1390   Вызывает Attributes.Emplace(AttrName + TEXT("BuildSizeMB"), Stat.BuildSizeMB)
1391   Вызывает Attributes.Emplace(AttrName + TEXT("BuildCount"), Stat.BuildCount)
1392   Вызывает Attributes.Emplace(AttrName + TEXT("TotalCount"), Stat.TotalCount)
1393   Вызывает Attributes.Emplace(AttrName + TEXT("Efficiency"), Stat.Efficiency)
1394   Вызывает Attributes.Emplace(AttrName + TEXT("GameThreadTimeSec"), Stat.GameThreadTimeSec)
1395   Вызывает Attributes.Emplace(AttrName + TEXT("TotalTimeSec"), Stat.LoadTimeSec + Stat.BuildTimeSec)
```

<a id="sym-1121221"></a>

## CookProfiling::GatherAccumulatedDDCStats

Source/Editor/UnrealEd/Private/Cooker/CookProfiling.cpp, строка 1399 · function

```
void CookProfiling::GatherAccumulatedDDCStats(TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 1399–1409

```
1402 Объявляет — TArray<FDerivedDataCacheResourceStat> DDCResourceUsageStats;
1403 Вызывает GetDerivedDataCacheRef().GatherResourceStats(DDCResourceUsageStats)
1405 Объявляет — TMap<FString, FDerivedDataCacheResourceStat> StatsPerAssetType;
1406 Вызывает CollectAccumulatedDDCStats(DDCResourceUsageStats, StatsPerAssetType)
1408 Вызывает CollectAttributesForAccumulatedDDCUsageStats(StatsPerAssetType, Attributes)
```

<a id="sym-1121222"></a>

## OutputHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 31 · prototype

```
void OutputHierarchyTimers()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121231)

<a id="sym-1121223"></a>

## OutputIncrementalCookStats

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 32 · prototype

```
void OutputIncrementalCookStats()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121196)

<a id="sym-1121224"></a>

## ClearHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 33 · prototype

```
void ClearHierarchyTimers()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121232)

<a id="sym-1121225"></a>

## FScopeTimer::FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 40 · prototype

```
FScopeTimer::FScopeTimer(const FScopeTimer &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121226"></a>

## FScopeTimer::FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 41 · prototype

```
FScopeTimer::FScopeTimer(FScopeTimer &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121227"></a>

## FScopeTimer::FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 43 · prototype

```
FScopeTimer::FScopeTimer(int InId,const char * InName,bool IncrementScope=false)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121184)

<a id="sym-1121228"></a>

## FScopeTimer::Start

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 45 · prototype

```
void FScopeTimer::Start()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121185)

<a id="sym-1121229"></a>

## FScopeTimer::Stop

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 46 · prototype

```
void FScopeTimer::Stop()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121186)

<a id="sym-1121230"></a>

## FScopeTimer::~FScopeTimer

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 48 · prototype

```
FScopeTimer::~FScopeTimer()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121187)

<a id="sym-1121231"></a>

## OutputHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 128 · function

```
void OutputHierarchyTimers()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1121232"></a>

## ClearHierarchyTimers

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 129 · function

```
void ClearHierarchyTimers()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1121233"></a>

## DetailedCookStats::SendLogCookStats

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 182 · prototype

```
void DetailedCookStats::SendLogCookStats(ECookMode::Type CookMode)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121192)

<a id="sym-1121234"></a>

## UE::Cook::DumpObjClassList

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 210 · prototype

```
void UE::Cook::DumpObjClassList(TConstArrayView<FWeakObjectPtr> SessionStartupObjects)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121213)

Комментарий исходника

```
Used for profiling memory after a garbage collect. Find how many instances of each class exist, and find the list
of referencers that are keeping instances of each class in memory. Dump this information to the log (GLog).

@param SessionStartupObjects: The list of objects that existed at the start of the cook session. Objects in this
                              list are removed from the results since we do not expect them to be garbage collected.
```

<a id="sym-1121235"></a>

## UE::Cook::DumpPackageReferencers

Source/Editor/UnrealEd/Private/Cooker/CookProfilingPrivate.h, строка 213 · prototype

```
void UE::Cook::DumpPackageReferencers(const TCHAR * DebugNameOfPackageList,TConstArrayView<FWeakObjectPtr> InitialObjects,TConstArrayView<UPackage * > Packages=TConstArrayView<UPackage * > ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121215)

Комментарий исходника

```
Used for profiling after a soft garbage collect. Find the referencers keeping each package in memory.
```

<a id="sym-1121236"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 46 · function

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & InCOTFS,EReachability ExploreReachability)
```

AST · строки 46–131

```
47 Инициализирует — : GraphSearch(*this) , COTFS(InCOTFS) , PackageDatas(*InCOTFS.PackageDatas) , AssetRegistry(*IAssetRegistry::Get()) , PackageTracker(*InCOTFS.PackageTracker) , BuildDefinitions(*InCOTFS.BuildDefinitions)
54 Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = COTFS.PlatformManager->GetSessionPlatforms();
55 Вызывает check(SessionPlatforms.Num() > 0)
56 Записывает в NumFetchPlatforms значение SessionPlatforms.Num() + 2
57 Вызывает VertexAllocator.SetMinBlockSize(1024)
58 Вызывает VertexAllocator.SetMaxBlockSize(65536)
61 Объявляет — UE::Cook::FCookByTheBookOptions& Options = *COTFS.CookByTheBookOptions;
62 Записывает в bAllowHardDependencies значение !Options.bSkipHardReferences
63 Записывает в bAllowSoftDependencies значение !Options.bSkipSoftReferences
64 Записывает в bErrorOnEngineContentUse значение Options.bErrorOnEngineContentUse
65 Если (COTFS.IsCookOnTheFlyMode())
70   Записывает в bAllowSoftDependencies значение false
73 Если (COTFS.IsCookWorkerMode())
75   Если (ExploreReachability == EReachability::Build)
77     Записывает в TraversalTier значение ETraversalTier::MarkForBuildDependency
79   Иначе
81     Вызывает check(ExploreReachability == EReachability::Runtime)
82     Записывает в TraversalTier значение ETraversalTier::MarkForRuntime
85 Иначе
85   Если (ExploreReachability == EReachability::Build)
87     Записывает в TraversalTier значение ETraversalTier::BuildDependencies
89   Иначе
91     Вызывает check(ExploreReachability == EReachability::Runtime)
92     Записывает в TraversalTier значение bAllowHardDependencies ? ETraversalTier::RuntimeFollowDependencies : ETraversalTier::RuntimeVisitVertices
96 Если (bErrorOnEngineContentUse)
98   Записывает в DLCPath значение FPaths::Combine(*COTFS.GetBaseDirectoryForDLC(), TEXT("Content"))
99   Вызывает FPaths::MakeStandardFilename(DLCPath)
101 Если (TraversalMarkCookable())
103   Вызывает GConfig->GetBool(TEXT("CookSettings"), TEXT("PreQueueBuildDefinitions"), bPreQueueBuildDefinitions, GEditorIni)
106 Иначе
108   Записывает в bPreQueueBuildDefinitions значение false
111 Записывает в bAllowIncrementalResults значение true
112 Объявляет — bool bFirst = true;
113 Перебор — for (const ITargetPlatform* TargetPlatform : COTFS.PlatformManager->GetSessionPlatforms())
115   Объявляет — FPlatformData* PlatformData = COTFS.PlatformManager->GetPlatformData(TargetPlatform);
116   Если (bFirst)
118     Записывает в bAllowIncrementalResults значение PlatformData->bAllowIncrementalResults
119     Записывает в bFirst значение false
121   Иначе
123     Если (PlatformData->bAllowIncrementalResults != bAllowIncrementalResults)
125       Вызывает UE_LOGF(LogCook, Warning, "Full build is requested for some platforms but not others, but this is not supported. All platforms will be built full.")
127       Записывает в bAllowIncrementalResults значение false
```

<a id="sym-1121237"></a>

## UE::Cook::FRequestCluster::~FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 133 · function

```
UE::Cook::FRequestCluster::~FRequestCluster()
```

Передаёт управление EmptyClusterPackages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает EmptyClusterPackages()
```

<a id="sym-1121238"></a>

## UE::Cook::FRequestCluster::EmptyClusterPackages

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 138 · function

```
void UE::Cook::FRequestCluster::EmptyClusterPackages()
```

AST · строки 138–151

```
142 Перебор — for (TPair<FName, FVertexData*>& VertexPair : ClusterPackages)
144   Вызывает check(VertexPair.Value)
145   Объявляет — FVertexData& Vertex = *VertexPair.Value;
146   Вызывает Vertex.~FVertexData()
148 Вызывает ClusterPackages.Empty()
150 Вызывает VertexAllocator.Empty()
```

<a id="sym-1121239"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 153 · function

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & InCOTFS,TArray<FFilePlatformRequest> && InRequests)
```

AST · строки 153–159

```
154 Инициализирует — : FRequestCluster(InCOTFS, EReachability::Runtime)
156 Вызывает ReserveInitialRequests(InRequests.Num())
157 Записывает в FilePlatformRequests значение MoveTemp(InRequests)
158 Вызывает InRequests.Empty()
```

<a id="sym-1121240"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 161 · function

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & InCOTFS,TPackageDataMap<ESuppressCookReason> && InRequests,EReachability InExploreReachability)
```

AST · строки 161–200

```
163 Инициализирует — : FRequestCluster(InCOTFS, InExploreReachability)
165 Вызывает ReserveInitialRequests(InRequests.Num())
166 Перебор — for (TPair<FPackageData*, ESuppressCookReason>& Pair : InRequests)
168   Объявляет — FPackageData* PackageData = Pair.Key;
169   Объявляет — ESuppressCookReason SuppressCookReason = Pair.Value;
170   Вызывает check(PackageData)
171   Объявляет — FVertexData& Vertex = FindOrAddVertex(*PackageData);
175   Вызывает check(PackageData->GetState() == EPackageState::Request)
176   Вызывает SetOwnedByCluster(Vertex, true /* bOwnedByCluster */, false /* bNeedsStateChange */)
180   Выбор ветви — switch (SuppressCookReason)
182     Ветка ESuppressCookReason::GeneratedPackageNeedsRequestUpdate
187       Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = InCOTFS.PlatformManager->GetSessionPlatforms();
188       Если (PackageData->HasReachablePlatforms(InExploreReachability, SessionPlatforms))
190         Вызывает PackageData->AddReachablePlatforms(*this, InExploreReachability, SessionPlatforms, FInstigator(EInstigator::GeneratedPackage, PackageData->GetPackageName()))
193       Выходит из ближайшего цикла или switch — break;
195     Ветка default
196       Выходит из ближайшего цикла или switch — break;
199 Вызывает InRequests.Empty()
```

<a id="sym-1121241"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 202 · function

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & InCOTFS,TRingBuffer<FDiscoveryQueueElement> & DiscoveryQueue)
```

AST с фрагментами · строки 202–331

```
203 Инициализирует — : FRequestCluster(InCOTFS, EReachability::Runtime)
205 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> BufferPlatforms;
206 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> ImmediateAddPlatforms;
207 Если (!COTFS.bSkipOnlyEditorOnly)
209   Записывает в BufferPlatforms значение COTFS.PlatformManager->GetSessionPlatforms()
210   Вызывает BufferPlatforms.Add(CookerLoadingPlatformKey)
213 Цикл с условием — while (!DiscoveryQueue.IsEmpty())
215   Объявляет — FDiscoveryQueueElement* Discovery = &DiscoveryQueue.First();
216   Операция — ON_SCOPE_EXIT { DiscoveryQueue.PopFrontNoCheck(); }
220   Объявляет — FPackageData& PackageData = *Discovery->PackageData;
222   Объявляет — TConstArrayView<const ITargetPlatform*> NewReachablePlatforms;
223   Если (COTFS.bSkipOnlyEditorOnly)
225     Записывает в NewReachablePlatforms значение Discovery->ReachablePlatforms.GetPlatforms(COTFS, &Discovery->Instigator, TConstArrayView<const ITargetPlatform*>(), EReachability::Runtime, BufferPlatforms)
228   Иначе
230     Записывает в NewReachablePlatforms значение BufferPlatforms
233   Объявляет — FPackageData* Referencer = COTFS.PackageDatas->FindPackageDataByPackageName(Discovery->Instigator.Referencer);
234   Если (Referencer)
237     Вызывает Referencer->AddDiscoveredDependency(Discovery->ReachablePlatforms, &PackageData, Discovery->Instigator.Category)
245   Если (!Referencer || Discovery->Urgency > PackageData.GetUrgency())
253     Записывает в ImmediateAddPlatforms значение NewReachablePlatforms
255   Иначе
257     Вызывает ImmediateAddPlatforms.Reset()
258     Перебор — for (const ITargetPlatform* TargetPlatform : NewReachablePlatforms)
260       Объявляет — FPackagePlatformData& PlatformData = Referencer->FindOrAddPlatformData(TargetPlatform);
261       Если (PlatformData.IsReachable(EReachability::Runtime) && PlatformData.IsExplorable())
263         Вызывает ImmediateAddPlatforms.Add(TargetPlatform)
270   Цикл — for (TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>>::TIterator Iter(ImmediateAddPlatforms); Iter; ++Iter)
273     Объявляет — const ITargetPlatform* TargetPlatform = *Iter;
274     Объявляет — FPackagePlatformData& PlatformData = PackageData.FindOrAddPlatformData(TargetPlatform);
276     Если (Discovery->Instigator.Category == EInstigator::ForceExplorableSaveTimeSoftDependency && !PlatformData.IsExplorable())
279       Вызывает PlatformData.MarkAsExplorable()
281     Если (PlatformData.IsReachable(EReachability::Runtime))
283       Вызывает Iter.RemoveCurrentSwap()
287   Объявляет — bool bAddToCluster = !ImmediateAddPlatforms.IsEmpty();
291   Если (!bAddToCluster && !PackageData.IsInProgress() && (PackageData.GetPlatformsNeedingCommitNum(EReachability::Runtime) > 0 || !PackageData.AreAllReachablePlatformsVisitedByCluster(EReachability::Runtime)))
295     Записывает в bAddToCluster значение true
298   Если (bAddToCluster)
301     Вызывает PackageData.AddReachablePlatforms(*this, EReachability::Runtime, ImmediateAddPlatforms, MoveTemp(Discovery->Instigator))
306     Объявляет — FVertexData& Vertex = FindOrAddVertex(PackageData);
307     Если (!Vertex.IsOwnedByCluster())
311       Вызывает PackageData.SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::RequestCluster)
312       Вызывает SetOwnedByCluster(Vertex, true /* bOwnedByCluster */, false /* bNeedsStateChange */)
314     Иначе
317       Вызывает ensure(PackageData.GetState() == EPackageState::Request)
322   Если (Discovery->Urgency > PackageData.GetUrgency() && PackageData.IsInProgress())
324     Вызывает PackageData.RaiseUrgency(Discovery->Urgency, // Raising urgency depending on state will need to remove and readd it, but don't allow that
				// if we added it to this cluster because RaiseUrgency doesn't know how to handle adding and // removing from the cluster. bAddToCluster ? ESendFlags::QueueNone : ESendFlags::QueueAddAndRemove)
```

<a id="sym-1121242"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 333 · function

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & InCOTFS,EBuildDependencyQueueConstructorType,TRingBuffer<FPackageData * > & BuildDependencyDiscoveryQueue)
```

AST · строки 333–352

```
335 Инициализирует — : FRequestCluster(InCOTFS, EReachability::Build)
337 Цикл с условием — while (!BuildDependencyDiscoveryQueue.IsEmpty())
339   Объявляет — FPackageData& PackageData = *BuildDependencyDiscoveryQueue.PopFrontValue();
340   Если (PackageData.IsInProgress() || PackageData.GetPlatformsNeedingCommitNum(EReachability::Build) == 0)
344     Переходит к следующей итерации — continue;
347   Вызывает PackageData.SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::RequestCluster)
349   Объявляет — FVertexData& Vertex = FindOrAddVertex(PackageData);
350   Вызывает SetOwnedByCluster(Vertex, true /* bOwnedByCluster */, false /* bNeedsStateChange */)
```

<a id="sym-1121243"></a>

## UE::Cook::FRequestCluster::TraversalExploreRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 354 · function

```
bool UE::Cook::FRequestCluster::TraversalExploreRuntimeDependencies()
```

AST · строки 354–372

```
356 Выбор ветви — switch (TraversalTier)
358   Ветка ETraversalTier::MarkForRuntime
359     Возвращает false
360   Ветка ETraversalTier::MarkForBuildDependency
361     Возвращает false
362   Ветка ETraversalTier::BuildDependencies
363     Возвращает false
364   Ветка ETraversalTier::RuntimeVisitVertices
365     Возвращает false
366   Ветка ETraversalTier::RuntimeFollowDependencies
367     Возвращает true
368   Ветка default
369     Вызывает checkNoEntry()
370     Возвращает false
```

<a id="sym-1121244"></a>

## UE::Cook::FRequestCluster::TraversalExploreIncremental

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 374 · function

```
bool UE::Cook::FRequestCluster::TraversalExploreIncremental()
```

AST · строки 374–392

```
376 Выбор ветви — switch (TraversalTier)
378   Ветка ETraversalTier::MarkForRuntime
379     Возвращает false
380   Ветка ETraversalTier::MarkForBuildDependency
381     Возвращает false
382   Ветка ETraversalTier::BuildDependencies
383     Возвращает IsIncrementalCook()
384   Ветка ETraversalTier::RuntimeVisitVertices
385     Возвращает IsIncrementalCook()
386   Ветка ETraversalTier::RuntimeFollowDependencies
387     Возвращает IsIncrementalCook()
388   Ветка default
389     Вызывает checkNoEntry()
390     Возвращает false
```

<a id="sym-1121245"></a>

## UE::Cook::FRequestCluster::TraversalMarkCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 394 · function

```
bool UE::Cook::FRequestCluster::TraversalMarkCookable()
```

AST · строки 394–412

```
396 Выбор ветви — switch (TraversalTier)
398   Ветка ETraversalTier::MarkForRuntime
399     Возвращает true
400   Ветка ETraversalTier::MarkForBuildDependency
401     Возвращает false
402   Ветка ETraversalTier::BuildDependencies
403     Возвращает false
404   Ветка ETraversalTier::RuntimeVisitVertices
405     Возвращает true
406   Ветка ETraversalTier::RuntimeFollowDependencies
407     Возвращает true
408   Ветка default
409     Вызывает checkNoEntry()
410     Возвращает false
```

<a id="sym-1121246"></a>

## UE::Cook::FRequestCluster::Process

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 416 · function

```
void UE::Cook::FRequestCluster::Process(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

AST · строки 416–431

```
418 Записывает в bOutComplete значение true
420 Вызывает FetchPackageNames(CookerTimer, bOutComplete)
421 Если (!bOutComplete)
423   Завершает вызов без значения
425 Вызывает PumpExploration(CookerTimer, bOutComplete)
426 Если (!bOutComplete)
428   Завершает вызов без значения
430 Вызывает StartAsync(CookerTimer, bOutComplete)
```

<a id="sym-1121247"></a>

## UE::Cook::FRequestCluster::FetchPackageNames

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 433 · function

```
void UE::Cook::FRequestCluster::FetchPackageNames(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

AST · строки 433–517

```
435 Если (bPackageNamesComplete)
437   Завершает вызов без значения
440 Вызывает check(TraversalMarkCookable() || FilePlatformRequests.IsEmpty())
441 Объявляет — constexpr int32 TimerCheckPeriod = 100;
442 Объявляет — int32 NextRequest = 0;
443 Цикл — for (; NextRequest < FilePlatformRequests.Num(); ++NextRequest)
445   Если ((NextRequest+1) % TimerCheckPeriod == 0 && CookerTimer.IsActionTimeUp())
447     Выходит из ближайшего цикла или switch — break;
450   Объявляет — FFilePlatformRequest& Request = FilePlatformRequests[NextRequest];
451   Объявляет — FName OriginalName = Request.GetFilename();
455   Объявляет — bool bExactMatchRequired = false;
456   Объявляет — FPackageData* PackageData = PackageDatas.TryAddPackageDataByStandardFileName(OriginalName, bExactMatchRequired);
458   Если (!PackageData)
460     Вызывает LogCookerMessage(FString::Printf(TEXT("Could not find package at file %s!"), *OriginalName.ToString()), EMessageSeverity::Error)
462     Вызывает UE_LOGF(LogCook, Error, "Could not find package at file %ls!", *OriginalName.ToString())
463     Объявляет — FCompletionCallback CompletionCallback(MoveTemp(Request.GetCompletionCallback()));
464     Если (CompletionCallback)
466       Вызывает CompletionCallback(nullptr)
468     Переходит к следующей итерации — continue;
472   Если (!PackageData->HasReachablePlatforms(EReachability::Runtime, Request.GetPlatforms()))
474     Вызывает PackageData->AddReachablePlatforms(*this, EReachability::Runtime, Request.GetPlatforms(), MoveTemp(Request.GetInstigator()))
476     Объявляет — FVertexData& Vertex = FindOrAddVertex(*PackageData);
477     Вызывает SetOwnedByCluster(Vertex, true)
478     Если (Request.IsUrgent())
480       Вызывает PackageData->SetUrgency(EUrgency::Blocking, ESendFlags::QueueNone)
483   Иначе
485     Если (PackageData->IsInProgress())
489       Если (Request.IsUrgent())
491         Вызывает PackageData->SetUrgency(EUrgency::Blocking, ESendFlags::QueueAddAndRemove)
494     Иначе
494       Если (PackageData->GetPlatformsNeedingCommitNum(EReachability::Runtime) > 0 || !PackageData->AreAllReachablePlatformsVisitedByCluster(EReachability::Runtime))
497         Объявляет — FVertexData& Vertex = FindOrAddVertex(*PackageData);
498         Вызывает SetOwnedByCluster(Vertex, true)
499         Если (Request.IsUrgent())
501           Вызывает PackageData->SetUrgency(EUrgency::Blocking, ESendFlags::QueueNone)
506   Вызывает PackageData->AddCompletionCallback(Request.GetPlatforms(), MoveTemp(Request.GetCompletionCallback()))
508 Если (NextRequest < FilePlatformRequests.Num())
510   Вызывает FilePlatformRequests.RemoveAt(0, NextRequest)
511   Записывает в bOutComplete значение false
512   Завершает вызов без значения
515 Вызывает FilePlatformRequests.Empty()
516 Записывает в bPackageNamesComplete значение true
```

<a id="sym-1121248"></a>

## UE::Cook::FRequestCluster::ReserveInitialRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 519 · function

```
void UE::Cook::FRequestCluster::ReserveInitialRequests(int32 RequestNum)
```

AST · строки 519–522

```
521 Вызывает ClusterPackages.Reserve(FMath::Max(RequestNum, 1024))
```

<a id="sym-1121249"></a>

## UE::Cook::FRequestCluster::AddVertexCounts

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 524 · function

```
void UE::Cook::FRequestCluster::AddVertexCounts(FVertexData & Vertex,int32 Delta)
```

AST · строки 524–534

```
526 Если (Vertex.IsOwnedByCluster())
528   Обновляет NumOwned операцией += с Delta
529   Если (Vertex.IsOwnedButNotInProgress())
531     Обновляет NumOwnedButNotInProgress операцией += с Delta
```

<a id="sym-1121250"></a>

## UE::Cook::FRequestCluster::SetOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 536 · function

```
void UE::Cook::FRequestCluster::SetOwnedByCluster(FVertexData & Vertex,bool bOwnedByCluster,bool bNeedsStateChange)
```

AST · строки 536–560

```
538 Если (bOwnedByCluster == Vertex.IsOwnedByCluster())
540   Завершает вызов без значения
542 Вызывает AddVertexCounts(Vertex, -1)
543 Вызывает Vertex.SetOwnedByCluster(bOwnedByCluster)
544 Вызывает AddVertexCounts(Vertex, 1)
546 Если (bOwnedByCluster && bNeedsStateChange && Vertex.GetPackageData())
548   Объявляет — FPackageData& PackageData = *Vertex.GetPackageData();
550   Если (PackageData.GetState() == EPackageState::Request)
552     Вызывает COTFS.PackageDatas->GetRequestQueue().RemoveRequestExceptFromCluster(&PackageData, this)
554   Иначе
556     Вызывает PackageData.SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::RequestCluster)
```

<a id="sym-1121251"></a>

## UE::Cook::FRequestCluster::SetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 562 · function

```
void UE::Cook::FRequestCluster::SetSuppressReason(FVertexData & Vertex,ESuppressCookReason Reason)
```

AST · строки 562–569

```
564 Вызывает check(Reason != ESuppressCookReason::Invalid)
566 Вызывает AddVertexCounts(Vertex, -1)
567 Вызывает Vertex.SetSuppressReason(Reason)
568 Вызывает AddVertexCounts(Vertex, 1)
```

<a id="sym-1121252"></a>

## UE::Cook::FRequestCluster::SetWasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 571 · function

```
void UE::Cook::FRequestCluster::SetWasMarkedSkipped(FVertexData & Vertex,bool bValue)
```

AST · строки 571–576

```
573 Вызывает AddVertexCounts(Vertex, -1)
574 Вызывает Vertex.SetWasMarkedSkipped(bValue)
575 Вызывает AddVertexCounts(Vertex, 1)
```

<a id="sym-1121253"></a>

## UE::Cook::FRequestCluster::StartAsync

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 578 · function

```
void UE::Cook::FRequestCluster::StartAsync(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

AST · строки 578–616

```
580 Объявляет — using namespace UE::DerivedData;
581 Объявляет — using namespace UE::EditorDomain;
583 Если (bStartAsyncComplete)
585   Завершает вызов без значения
588 Если (!TraversalMarkCookable())
590   Завершает вызов без значения
593 Объявляет — FEditorDomain* EditorDomain = FEditorDomain::Get();
594 Если (EditorDomain && EditorDomain->IsReadingPackages())
596   Объявляет — bool bBatchDownloadEnabled = true;
597   Вызывает GConfig->GetBool(TEXT("EditorDomain"), TEXT("BatchDownloadEnabled"), bBatchDownloadEnabled, GEditorIni)
598   Если (bBatchDownloadEnabled)
601     Объявляет — TArray<FName> BatchDownload;
602     Вызывает BatchDownload.Reserve(ClusterPackages.Num())
603     Перебор — for (TPair<FName, FVertexData*>& Pair : ClusterPackages)
605       Объявляет — FVertexData* Vertex = Pair.Value;
606       Если (Vertex->IsOwnedByCluster() && Vertex->GetSuppressReason() == ESuppressCookReason::NotSuppressed)
608         Вызывает BatchDownload.Add(Pair.Key)
610     Операция — ;
611     Вызывает EditorDomain->BatchDownload(BatchDownload)
615 Записывает в bStartAsyncComplete значение true
```

<a id="sym-1121254"></a>

## UE::Cook::FRequestCluster::RemovePackageData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 618 · function

```
void UE::Cook::FRequestCluster::RemovePackageData(FPackageData * PackageData)
```

AST · строки 618–632

```
620 Если (!PackageData)
622   Завершает вызов без значения
624 Объявляет — FVertexData** VertexPtr = ClusterPackages.Find(PackageData->GetPackageName());
625 Если (!VertexPtr)
627   Завершает вызов без значения
629 Вызывает check(*VertexPtr)
630 Объявляет — FVertexData& Vertex = **VertexPtr;
631 Вызывает SetOwnedByCluster(Vertex, false)
```

<a id="sym-1121255"></a>

## UE::Cook::FRequestCluster::OnNewReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 634 · function

```
void UE::Cook::FRequestCluster::OnNewReachablePlatforms(FPackageData * PackageData)
```

AST · строки 634–640

```
636 Если (GraphSearch.IsInitialized())
638   Вызывает GraphSearch.OnNewReachablePlatforms(PackageData)
```

<a id="sym-1121256"></a>

## UE::Cook::FRequestCluster::OnBeforePlatformAddedToSession

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 642 · function

```
void UE::Cook::FRequestCluster::OnBeforePlatformAddedToSession(const ITargetPlatform * TargetPlatform)
```

AST · строки 642–651

```
644 Объявляет — FCookerTimer CookerTimer(FCookerTimer::Forever);
645 Объявляет — bool bComplete;
646 Цикл с условием — while (Process(CookerTimer, bComplete), !bComplete)
648   Вызывает UE_LOGF(LogCook, Display, "Waiting for RequestCluster to finish before adding platform to session.")
649   Вызывает FPlatformProcess::Sleep(.001f)
```

<a id="sym-1121257"></a>

## UE::Cook::FRequestCluster::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 653 · function

```
void UE::Cook::FRequestCluster::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 653–663

```
655 Объявляет — FCookerTimer CookerTimer(FCookerTimer::Forever);
656 Объявляет — bool bComplete;
657 Цикл с условием — while (Process(CookerTimer, bComplete), !bComplete)
659   Вызывает UE_LOGF(LogCook, Display, "Waiting for RequestCluster to finish before removing platform from session.")
661   Вызывает FPlatformProcess::Sleep(.001f)
```

<a id="sym-1121258"></a>

## UE::Cook::FRequestCluster::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 665 · function

```
void UE::Cook::FRequestCluster::RemapTargetPlatforms(TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 665–673

```
667 Если (GraphSearch.IsStarted())
671   Вызывает checkNoEntry()
```

<a id="sym-1121259"></a>

## UE::Cook::FRequestCluster::Contains

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 675 · function

```
bool UE::Cook::FRequestCluster::Contains(FPackageData * PackageData) const
```

AST · строки 675–688

```
677 Если (!PackageData)
679   Возвращает false
681 Объявляет — FVertexData*const* VertexPtr = ClusterPackages.Find(PackageData->GetPackageName());
682 Если (!VertexPtr)
684   Возвращает false
686 Вызывает check(*VertexPtr)
687 Возвращает (*VertexPtr)->IsOwnedByCluster()
```

<a id="sym-1121260"></a>

## UE::Cook::FRequestCluster::ClearAndDetachOwnedPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 690 · function

```
void UE::Cook::FRequestCluster::ClearAndDetachOwnedPackageDatas(TArray<FPackageData * > & OutRequestsToLoad,TArray<TPair<FPackageData *,ESuppressCookReason>> & OutRequestsToDemote,TMap<FPackageData *,TArray<FPackageData * >> & OutRequestGraph)
```

AST · строки 690–738

```
694 Если (bStartAsyncComplete)
696   Вызывает check(!GraphSearch.IsStarted())
697   Вызывает OutRequestsToLoad.Reset()
698   Вызывает OutRequestsToDemote.Reset()
699   Перебор — for (TPair<FName, FVertexData*>& Pair : ClusterPackages)
701     Вызывает check(Pair.Value)
702     Объявляет — FVertexData& Vertex = *Pair.Value;
703     Если (Vertex.IsOwnedByCluster() && Vertex.GetPackageData())
705       Если (Vertex.GetSuppressReason() == ESuppressCookReason::NotSuppressed)
707         Вызывает OutRequestsToLoad.Add(Vertex.GetPackageData())
709       Иначе
711         Вызывает OutRequestsToDemote.Add({ Vertex.GetPackageData(), Vertex.GetSuppressReason()})
715   Записывает в OutRequestGraph значение MoveTemp(RequestGraph)
717 Иначе
719   Вызывает OutRequestsToLoad.Reset()
720   Перебор — for (TPair<FName, FVertexData*>& Pair : ClusterPackages)
722     Вызывает check(Pair.Value)
723     Объявляет — FVertexData& Vertex = *Pair.Value;
724     Если (Vertex.IsOwnedByCluster() && Vertex.GetPackageData())
726       Вызывает OutRequestsToLoad.Add(Vertex.GetPackageData())
729   Вызывает OutRequestsToDemote.Reset()
730   Вызывает OutRequestGraph.Reset()
732 Вызывает FilePlatformRequests.Empty()
733 Вызывает EmptyClusterPackages()
734 Записывает в NumOwned значение 0
735 Записывает в NumOwnedButNotInProgress значение 0
736 Вызывает GraphSearch.Reset()
737 Вызывает RequestGraph.Reset()
```

<a id="sym-1121261"></a>

## UE::Cook::FRequestCluster::PumpExploration

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 740 · function

```
void UE::Cook::FRequestCluster::PumpExploration(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

AST с фрагментами · строки 740–826

```
742 Если (bDependenciesComplete)
744   Завершает вызов без значения
747 Операция — ON_SCOPE_EXIT { COTFS.LogHandler->ConditionalPruneReplay(); }
751 Если (!GraphSearch.IsStarted())
753   Вызывает GraphSearch.Initialize()
754   Если (!TraversalExploreIncremental() && !TraversalExploreRuntimeDependencies())
756     Вызывает GraphSearch.VisitWithoutFetching()
757     Записывает в bDependenciesComplete значение true
758     Завершает вызов без значения
760   Вызывает GraphSearch.StartSearch()
763 Объявляет — constexpr double WaitTime = 0.50;
764 Объявляет — bool bDone;
765 Цикл с условием — while (GraphSearch.TickExploration(bDone), !bDone)
767   Вызывает GraphSearch.WaitForAsyncQueue(WaitTime)
768   Если (CookerTimer.IsActionTimeUp())
770     Записывает в bOutComplete значение false
771     Завершает вызов без значения
775 Объявляет — TArray<FPackageData*> SortedPackages;
776 Вызывает SortedPackages.Reserve(ClusterPackages.Num())
777 Перебор — for (TPair<FName, FVertexData*>& Pair : ClusterPackages)
779   Вызывает check(Pair.Value)
780   Объявляет — FVertexData& Vertex = *Pair.Value;
781   Если (Vertex.IsOwnedByCluster() && Vertex.GetPackageData() && Vertex.GetSuppressReason() == ESuppressCookReason::NotSuppressed)
784     Вызывает SortedPackages.Add(Vertex.GetPackageData())
789 Объявляет — TArray<FPackageData*> Empty;
790 Объявляет — auto GetElementDependencies = [this, &Empty](FPackageData* PackageData) -> const TArray<FPackageData*>& { const TArray<FPackageData*>* VertexEdges = GraphSearch.GetGraphEdges().Find(PackageData); return VertexEdges ? *VertexEdges : Empty; };
796 Вызывает Algo::TopologicalSort(SortedPackages, GetElementDependencies, Algo::ETopologicalSort::AllowCycles)
797 Объявляет — TMap<FPackageData*, int32> SortOrder;
798 Объявляет — int32 Counter = 0;
799 Вызывает SortOrder.Reserve(SortedPackages.Num())
800 Перебор — for (FPackageData* PackageData : SortedPackages)
802   Вызывает SortOrder.Add(PackageData, Counter++)
804 Вызывает ClusterPackages.ValueSort([&SortOrder](const FVertexData& A, const FVertexData& B) { int32* CounterA = SortOrder.Find(A.GetPackageData()); int32* CounterB = SortOrder.Find(B.GetPackageData()); if ((CounterA != nullptr) != (CounterB != nullptr)) { // Sort the missing packages, unowned vertices, or demotes to occur last return CounterB == nullptr; } else if (CounterA) { return *CounterA < *CounterB; } else { return false; // missing packages, unowned vertices and demotes are unsorted } })
823 Записывает в RequestGraph значение MoveTemp(GraphSearch.GetGraphEdges())
824 Вызывает GraphSearch.Reset()
825 Записывает в bDependenciesComplete значение true
```

<a id="sym-1121262"></a>

## UE::Cook::FRequestCluster::PumpExploration::__anona3aed9be0102

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 791 · function

```
const TArray<FPackageData * > & UE::Cook::FRequestCluster::PumpExploration::__anona3aed9be0102(FPackageData* PackageData)
```

Лямбда AST · строки 791–794

```
790 Захват лямбды — [this, &Empty]
792 Объявляет — const TArray<FPackageData*>* VertexEdges = GraphSearch.GetGraphEdges().Find(PackageData);
793 Возвращает VertexEdges ? *VertexEdges : Empty
```

<a id="sym-1121263"></a>

## UE::Cook::FRequestCluster::PumpExploration::__anona3aed9be0202

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 805 · function

```
UE::Cook::FRequestCluster::PumpExploration::__anona3aed9be0202(const FVertexData& A, const FVertexData& B)
```

Лямбда AST · строки 805–821

```
804 Захват лямбды — [&SortOrder]
806 Объявляет — int32* CounterA = SortOrder.Find(A.GetPackageData());
807 Объявляет — int32* CounterB = SortOrder.Find(B.GetPackageData());
808 Если ((CounterA != nullptr) != (CounterB != nullptr))
811   Возвращает CounterB == nullptr
813 Иначе
813   Если (CounterA)
815     Возвращает *CounterA < *CounterB
817   Иначе
819     Возвращает false
```

<a id="sym-1121264"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FGraphSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 828 · function

```
UE::Cook::FRequestCluster::FGraphSearch::FGraphSearch(FRequestCluster & InCluster)
```

Границы Ctags · строки 828–833

```
832 Пустое тело функции.
```

<a id="sym-1121265"></a>

## UE::Cook::FRequestCluster::FGraphSearch::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 835 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::Initialize()
```

Границы Ctags с фрагментами · строки 835–868

```
837 Если (bInitialized)
839   Завершает вызов без значения
842 Вызывает AsyncResultsReadyEvent->Trigger()
843 Записывает в LastActivityTime значение FPlatformTime::Seconds()
844 Вызывает BatchAllocator.SetMinBlockSize(16)
845 Вызывает BatchAllocator.SetMaxBlockSize(16)
847 Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = Cluster.COTFS.PlatformManager->GetSessionPlatforms();
848 Вызывает check(SessionPlatforms.Num() > 0)
849 Вызывает check(SessionPlatforms.Num() == Cluster.GetNumSessionPlatforms())
850 Вызывает FetchPlatforms.SetNum(Cluster.GetNumFetchPlatforms())
851 Записывает в FetchPlatforms[PlatformAgnosticPlatformIndex].bIsPlatformAgnosticPlatform значение true
852 Записывает в FetchPlatforms[CookerLoadingPlatformIndex].Platform значение CookerLoadingPlatformKey
853 Записывает в FetchPlatforms[CookerLoadingPlatformIndex].bIsCookerLoadingPlatform значение true
854 Цикл — for (int32 SessionPlatformIndex = 0; SessionPlatformIndex < SessionPlatforms.Num(); ++SessionPlatformIndex)
856   Объявляет — FFetchPlatformData& FetchPlatform = FetchPlatforms[SessionPlatformIndex + 2];
857   Записывает в FetchPlatform.Platform значение SessionPlatforms[SessionPlatformIndex]
858   Записывает в FetchPlatform.Writer значение &Cluster.COTFS.FindOrCreatePackageWriter(FetchPlatform.Platform)
860 Вызывает Algo::Sort(FetchPlatforms, [](const FFetchPlatformData& A, const FFetchPlatformData& B) { return A.Platform < B.Platform; })
864 Вызывает check(FetchPlatforms[PlatformAgnosticPlatformIndex].bIsPlatformAgnosticPlatform)
865 Вызывает check(FetchPlatforms[CookerLoadingPlatformIndex].bIsCookerLoadingPlatform)
867 Записывает в bInitialized значение true
```

<a id="sym-1121266"></a>

## UE::Cook::FRequestCluster::FGraphSearch::Initialize::__anona3aed9be0302

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 861 · function

```
UE::Cook::FRequestCluster::FGraphSearch::Initialize::__anona3aed9be0302(const FFetchPlatformData& A, const FFetchPlatformData& B)
```

Лямбда AST · строки 861–863

```
860 Захват лямбды — []
862 Возвращает A.Platform < B.Platform
```

<a id="sym-1121267"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitWithoutFetching

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 870 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitWithoutFetching()
```

Границы Ctags · строки 870–885

```
874 Перебор — for (TPair<FName, FVertexData*>& Pair : Cluster.ClusterPackages)
876   Вызывает check(Pair.Value)
877   Объявляет — FVertexData& Vertex = *Pair.Value;
878   Если (!Vertex.GetPackageData())
880     Переходит к следующей итерации — continue;
882   Вызывает check(Vertex.IsOwnedByCluster())
883   Вызывает VisitVertex(Vertex)
```

<a id="sym-1121268"></a>

## UE::Cook::FRequestCluster::FGraphSearch::StartSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 887 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::StartSearch()
```

Границы Ctags · строки 887–902

```
889 Вызывает VisitVertexQueue.Reserve(Cluster.ClusterPackages.Num())
890 Перебор — for (TPair<FName, FVertexData*>& Pair : Cluster.ClusterPackages)
892   Вызывает check(Pair.Value)
893   Объявляет — FVertexData& Vertex = *Pair.Value;
894   Если (!Vertex.GetPackageData())
896     Переходит к следующей итерации — continue;
898   Вызывает check(Vertex.IsOwnedByCluster())
899   Вызывает AddToVisitVertexQueue(Vertex)
901 Записывает в bStarted значение true
```

<a id="sym-1121269"></a>

## UE::Cook::FRequestCluster::FGraphSearch::~FGraphSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 904 · function

```
UE::Cook::FRequestCluster::FGraphSearch::~FGraphSearch()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 904–907

```
906 Вызывает Reset()
```

<a id="sym-1121270"></a>

## UE::Cook::FRequestCluster::FGraphSearch::Reset

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 909 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::Reset()
```

Границы Ctags · строки 909–963

```
911 Цикл — for (;;)
913   Объявляет — bool bHadActivity = false;
914   Объявляет — bool bAsyncBatchesEmpty = false;
916   Объявляет — FScopeLock ScopeLock(&Lock);
917   Записывает в bAsyncBatchesEmpty значение AsyncQueueBatches.IsEmpty()
918   Если (!bAsyncBatchesEmpty)
922     Вызывает AsyncResultsReadyEvent->Reset()
925   Цикл — for (;;)
927     Если (AsyncQueueResults.Dequeue())
929       Записывает в bHadActivity значение true
931     Иначе
933       Выходит из ближайшего цикла или switch — break;
936   Если (bAsyncBatchesEmpty)
938     Выходит из ближайшего цикла или switch — break;
940   Если (bHadActivity)
942     Записывает в LastActivityTime значение FPlatformTime::Seconds()
944   Иначе
946     Вызывает UpdateDisplay()
948   Объявляет — constexpr double WaitTime = 1.0;
949   Вызывает WaitForAsyncQueue(WaitTime)
952 Вызывает GraphEdges.Empty()
953 Вызывает VisitVertexQueue.Empty()
954 Вызывает PendingTransitiveBuildDependencyVertices.Empty()
955 Вызывает PreAsyncQueue.Empty()
956 Записывает в RunAwayTickLoopCount значение 0
957 Записывает в bStarted значение false
959 Вызывает BatchAllocator.Empty()
960 Вызывает check(AsyncQueueBatches.IsEmpty())
961 Вызывает check(AsyncQueueResults.IsEmpty())
962 Вызывает AsyncResultsReadyEvent->Trigger()
```

<a id="sym-1121271"></a>

## UE::Cook::FRequestCluster::FGraphSearch::OnNewReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 965 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::OnNewReachablePlatforms(FPackageData * PackageData)
```

Границы Ctags · строки 965–977

```
967 Если (!PackageData)
969   Завершает вызов без значения
971 Объявляет — FVertexData** VertexPtr = Cluster.ClusterPackages.Find(PackageData->GetPackageName());
972 Если (!VertexPtr)
974   Завершает вызов без значения
976 Вызывает AddToVisitVertexQueue(**VertexPtr)
```

<a id="sym-1121272"></a>

## UE::Cook::FRequestCluster::FGraphSearch::QueueEdgesFetch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 979 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::QueueEdgesFetch(FVertexData & Vertex,TConstArrayView<int32> PlatformIndexes)
```

Границы Ctags · строки 979–1016

```
981 Вызывает check(Vertex.GetPackageData())
983 Объявляет — bool bAnyRequestedNeedsPlatformAgnostic = false;
984 Объявляет — bool bAnyRequested = false;
985 Объявляет — bool bAllHaveAlreadyCompletedFetch = true;
987 Перебор — for (int32 PlatformIndex : PlatformIndexes)
990   Объявляет — FQueryPlatformData& QueryData = Vertex.GetPlatformData()[PlatformIndex];
991   Если (!QueryData.bSchedulerThreadFetchCompleted)
993     Записывает в bAllHaveAlreadyCompletedFetch значение false
994     Объявляет — EAsyncQueryStatus ExpectedStatus = EAsyncQueryStatus::NotRequested;
995     Если (QueryData.CompareExchangeAsyncQueryStatus(ExpectedStatus, EAsyncQueryStatus::SchedulerRequested))
997       Записывает в bAnyRequested значение true
1002 Если (bAnyRequested)
1004   Вызывает PreAsyncQueue.Add(&Vertex)
1005   Вызывает CreateAvailableBatches(false /* bAllowIncompleteBatch */)
1008 Если (bAllHaveAlreadyCompletedFetch)
1014   Вызывает KickVertex(&Vertex)
```

<a id="sym-1121273"></a>

## UE::Cook::FRequestCluster::FGraphSearch::WaitForAsyncQueue

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1018 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::WaitForAsyncQueue(double WaitTimeSeconds)
```

Границы Ctags · строки 1018–1022

```
1020 Объявляет — uint32 WaitTime = (WaitTimeSeconds > 0.0) ? static_cast<uint32>(FMath::Floor(WaitTimeSeconds * 1000)) : MAX_uint32;
1021 Вызывает AsyncResultsReadyEvent->Wait(WaitTime)
```

<a id="sym-1121274"></a>

## UE::Cook::FRequestCluster::FGraphSearch::TickExploration

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1024 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::TickExploration(bool & bOutDone)
```

Границы Ctags · строки 1024–1159

```
1026 Объявляет — bool bHadActivity = false;
1028 Объявляет — int64 RunawayLoopCount = 0;
1033 Объявляет — int64 RunawayLoopUpperBound = 2 * Cluster.ClusterPackages.Num() * (FetchPlatforms.Num() - 1);
1034 Цикл — for (;;)
1036   Объявляет — TOptional<FVertexData*> FrontVertex = AsyncQueueResults.Dequeue();
1037   Если (!FrontVertex.IsSet())
1039     Выходит из ближайшего цикла или switch — break;
1041   Объявляет — FVertexData* Vertex = *FrontVertex;
1042   Перебор — for (FQueryPlatformData& PlatformData : GetPlatformDataArray(*Vertex))
1044     Если (!PlatformData.bSchedulerThreadFetchCompleted)
1046       Записывает в PlatformData.bSchedulerThreadFetchCompleted значение PlatformData.GetAsyncQueryStatus() >= EAsyncQueryStatus::Complete
1055   Вызывает ExploreEdgesContext.Explore(*Vertex)
1056   Записывает в bHadActivity значение true
1058   Если (RunawayLoopCount++ > RunawayLoopUpperBound)
1060     Вызывает UE_LOGF(LogCook, Fatal, "Infinite loop detected in FRequestCluster::TickExploration's AsyncQueueResults.")
1064 Записывает в RunawayLoopCount значение 0
1066 Записывает в RunawayLoopUpperBound значение Cluster.ClusterPackages.Num() * (FetchPlatforms.Num() - 1)
1067 Цикл с условием — while (!VisitVertexQueue.IsEmpty())
1069   Записывает в bHadActivity значение true
1073   Объявляет — TSet<FVertexData*> Snapshot = MoveTemp(VisitVertexQueue);
1074   Вызывает VisitVertexQueue.Reset()
1075   Перебор — for (FVertexData* Vertex : Snapshot)
1077     Вызывает VisitVertex(*Vertex)
1079   Вызывает Snapshot.Reset()
1080   Вызывает Snapshot.Append(VisitVertexQueue)
1081   Записывает в VisitVertexQueue значение MoveTemp(Snapshot)
1083   Если (RunawayLoopCount++ > RunawayLoopUpperBound)
1085     Вызывает UE_LOGF(LogCook, Fatal, "Infinite loop detected in FRequestCluster::TickExploration's VisitVertexQueue.")
1089 Если (bHadActivity)
1091   Операция — ++RunAwayTickLoopCount
1092   Если (RunAwayTickLoopCount++ > 2 * Cluster.ClusterPackages.Num()*Cluster.GetNumFetchPlatforms())
1094     Вызывает UE_LOGF(LogCook, Fatal, "Infinite loop detected in reentrant calls to FRequestCluster::TickExploration.")
1096   Записывает в LastActivityTime значение FPlatformTime::Seconds()
1097   Записывает в bOutDone значение false
1098   Завершает вызов без значения
1101 Объявляет — bool bAsyncQueueEmpty;
1103 Объявляет — FScopeLock ScopeLock(&Lock);
1104 Если (!AsyncQueueResults.IsEmpty())
1106   Записывает в bAsyncQueueEmpty значение false
1108 Иначе
1110   Записывает в bAsyncQueueEmpty значение AsyncQueueBatches.IsEmpty()
1116   Вызывает AsyncResultsReadyEvent->Reset()
1119 Если (!bAsyncQueueEmpty)
1122   Вызывает UpdateDisplay()
1123   Записывает в bOutDone значение false
1124   Завершает вызов без значения
1130 Если (!PreAsyncQueue.IsEmpty())
1132   Вызывает CreateAvailableBatches(true /* bAllowInCompleteBatch */)
1133   Записывает в bOutDone значение false
1134   Завершает вызов без значения
1137 Если (!VisitVertexQueue.IsEmpty() || !bAsyncQueueEmpty || !PreAsyncQueue.IsEmpty())
1140   Записывает в bOutDone значение false
1141   Завершает вызов без значения
1146 Если (!PendingTransitiveBuildDependencyVertices.IsEmpty())
1148   Вызывает ResolveTransitiveBuildDependencyCycle()
1149   Записывает в bOutDone значение false
1150   Операция — ++RunAwayTickLoopCount
1151   Если (RunAwayTickLoopCount++ > 2 * Cluster.ClusterPackages.Num() * Cluster.GetNumFetchPlatforms())
1153     Вызывает UE_LOGF(LogCook, Fatal, "Infinite loop detected in FRequestCluster::PendingTransitiveBuildDependencyVertices.")
1155   Завершает вызов без значения
1158 Записывает в bOutDone значение true
```

<a id="sym-1121275"></a>

## UE::Cook::FRequestCluster::FGraphSearch::ResolveTransitiveBuildDependencyCycle

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1161 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::ResolveTransitiveBuildDependencyCycle()
```

Границы Ctags · строки 1161–1208

```
1182 Объявляет — FVertexData* FirstVertex = nullptr;
1183 Перебор — for (FVertexData* CycleVert : PendingTransitiveBuildDependencyVertices)
1185   Вызывает check(CycleVert != nullptr)
1186   Если (!FirstVertex)
1188     Записывает в FirstVertex значение CycleVert
1190   Перебор — for (FQueryPlatformData& PlatformData : GetPlatformDataArray(*CycleVert))
1192     Если (PlatformData.bIncrementallyUnmodifiedRequested || PlatformData.bExploreRequested)
1194       Записывает в PlatformData.bTransitiveBuildDependenciesResolvedAsNotModified значение true
1200   Вызывает CycleVert->GetIncrementallyModifiedListeners().Empty()
1201   Вызывает KickVertex(CycleVert)
1203 Вызывает check(FirstVertex)
1204 Вызывает PendingTransitiveBuildDependencyVertices.Empty()
1205 Вызывает UE_LOGF(LogCook, Verbose, "Cycle detected in the graph of transitive build dependencies." " No vertices in the cycle are invalidated by their direct dependencies, so marking them all as incrementally skippable." "\n\tVertex in the cycle: %ls", *FirstVertex->GetPackageName().ToString())
```

<a id="sym-1121276"></a>

## UE::Cook::FRequestCluster::FGraphSearch::UpdateDisplay

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1210 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::UpdateDisplay()
```

Границы Ctags · строки 1210–1228

```
1212 Объявляет — constexpr double WarningTimeout = 60.0;
1213 Если (FPlatformTime::Seconds() > LastActivityTime + WarningTimeout && Cluster.IsIncrementalCook())
1215   Объявляет — FScopeLock ScopeLock(&Lock);
1216   Объявляет — int32 NumPendingRequestsInBatches = 0;
1217   Объявляет — int32 NumBatches = AsyncQueueBatches.Num();
1218   Перебор — for (FQueryVertexBatch* Batch : AsyncQueueBatches)
1220     Обновляет NumPendingRequestsInBatches операцией += с Batch->NumPendingRequests
1223   Вызывает UE_LOGF(LogCook, Warning, "FRequestCluster waited more than %.0lfs for previous build results from the oplog. " "NumPendingBatches == %d, NumPendingRequestsInBatches == %d. Continuing to wait...", WarningTimeout, NumBatches, NumPendingRequestsInBatches)
1226   Записывает в LastActivityTime значение FPlatformTime::Seconds()
```

<a id="sym-1121277"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1230 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitVertex(FVertexData & Vertex)
```

Границы Ctags · строки 1230–1450

```
1235 Если (!Vertex.GetPackageData())
1237   Завершает вызов без значения
1239 Объявляет — FPackageData& PackageData = *Vertex.GetPackageData();
1241 Объявляет — const EReachability ClusterReachability = Cluster.TraversalMarkCookable() ? EReachability::Runtime : EReachability::Build;
1243 Объявляет — int32 LocalNumFetchPlatforms = Cluster.GetNumFetchPlatforms();
1244 Объявляет — TBitArray<> ShouldFetchPlatforms(false, LocalNumFetchPlatforms);
1246 Объявляет — FPackagePlatformData* CookerLoadingPlatform = nullptr;
1247 Объявляет — const ITargetPlatform* FirstReachableSessionPlatform = nullptr;
1248 Объявляет — bool bAnyPlatformNeedsCook = false;
1249 Объявляет — ESuppressCookReason SuppressCookReason = ESuppressCookReason::Invalid;
1250 Перебор — for (TPair<const ITargetPlatform*, FPackagePlatformData>& Pair : PackageData.GetPlatformDatasConstKeysMutableValues())
1253   Объявляет — FPackagePlatformData& PlatformData = Pair.Value;
1254   Объявляет — const ITargetPlatform* TargetPlatform = Pair.Key;
1255   Если (TargetPlatform == CookerLoadingPlatformKey)
1257     Записывает в CookerLoadingPlatform значение &PlatformData
1259   Иначе
1259     Если (PlatformData.IsReachable(ClusterReachability))
1261       Объявляет — int32 PlatformIndex = Algo::BinarySearchBy(FetchPlatforms, TargetPlatform, [](const FFetchPlatformData& D) { return D.Platform; });
1265       Вызывает check(PlatformIndex != INDEX_NONE)
1267       Если (!FirstReachableSessionPlatform)
1269         Записывает в FirstReachableSessionPlatform значение TargetPlatform
1271       Объявляет — ESuppressCookReason SuppressCookReasonForPlatform;
1272       Если (!PlatformData.IsVisitedByCluster(ClusterReachability))
1274         Вызывает VisitVertexForPlatform(Vertex, TargetPlatform, ClusterReachability, PlatformData, SuppressCookReasonForPlatform)
1277       Иначе
1280         Записывает в SuppressCookReasonForPlatform значение PlatformData.IsCookable() ? ESuppressCookReason::NotSuppressed : ESuppressCookReason::Invalid
1287       Если (SuppressCookReasonForPlatform == ESuppressCookReason::NotSuppressed || SuppressCookReason == ESuppressCookReason::NotSuppressed)
1290         Записывает в SuppressCookReason значение ESuppressCookReason::NotSuppressed
1292       Иначе
1292         Если (SuppressCookReason == ESuppressCookReason::Invalid)
1294           Записывает в SuppressCookReason значение SuppressCookReasonForPlatform
1297       Объявляет — bool bPlatformNeedsCook = PlatformData.IsCookable() && !PlatformData.IsCookAttempted();
1298       Обновляет bAnyPlatformNeedsCook операцией |= с bPlatformNeedsCook
1306       Объявляет — const bool bWasCookedThisSessionOrReevaluateRequested = PlatformData.GetWhereCooked() == EWhereCooked::ThisSession || EnumHasAnyFlags(Cluster.COTFS.CookByTheBookOptions->StartupOptions, ECookByTheBookOptions::DlcReevaluateUncookedAssets);
1307       Объявляет — const bool bShouldExploreDependencies = (Cluster.TraversalExploreRuntimeDependencies() && PlatformData.IsExplorable() && bWasCookedThisSessionOrReevaluateRequested);
1311       Если ((Cluster.TraversalExploreIncremental() && bPlatformNeedsCook) || bShouldExploreDependencies)
1314         Записывает в ShouldFetchPlatforms[PlatformIndex] значение true
1315         Записывает в Vertex.GetPlatformData()[PlatformIndex].bExploreRequested значение true
1317         Записывает в Vertex.GetPlatformData()[PlatformAgnosticPlatformIndex].bExploreRequested значение true
1325 Если (PackageData.GetGenerationHelper() && FirstReachableSessionPlatform != nullptr)
1327   Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = Cluster.COTFS.PlatformManager->GetSessionPlatforms();
1328   Если (!PackageData.HasReachablePlatforms(ClusterReachability, SessionPlatforms))
1330     Вызывает PackageData.AddReachablePlatforms(Cluster, ClusterReachability, SessionPlatforms, FInstigator(EInstigator::GeneratedPackage, PackageData.GetPackageName()))
1334     Возвращает VisitVertex(Vertex)
1338 Если (Cluster.TraversalMarkCookable())
1345   Объявляет — bool bMarkPackageAsCookable = FirstReachableSessionPlatform == nullptr || SuppressCookReason == ESuppressCookReason::NotSuppressed;
1347   Если (bMarkPackageAsCookable != Vertex.IsAnyCookable())
1349     Если (!bMarkPackageAsCookable)
1351       Если (SuppressCookReason == ESuppressCookReason::Invalid)
1358         Вызывает check(FirstReachableSessionPlatform)
1359         Объявляет — bool bCookable;
1360         Объявляет — bool bExplorable;
1361         Вызывает Cluster.IsRequestCookable(FirstReachableSessionPlatform, PackageData, SuppressCookReason, bCookable, bExplorable)
1363         Если (bCookable && PackageData.FindOrAddPlatformData(FirstReachableSessionPlatform).IsCookAttempted())
1365           Записывает в SuppressCookReason значение ESuppressCookReason::AlreadyCooked
1370         Вызывает check(SuppressCookReason != ESuppressCookReason::Invalid && SuppressCookReason != ESuppressCookReason::NotSuppressed)
1374     Иначе
1376       Вызывает check(SuppressCookReason == ESuppressCookReason::NotSuppressed)
1378     Вызывает Cluster.SetSuppressReason(Vertex, SuppressCookReason)
1379     Вызывает Vertex.SetAnyCookable(bMarkPackageAsCookable)
1385   Если (bAnyPlatformNeedsCook)
1387     Если (!CookerLoadingPlatform)
1389       Записывает в CookerLoadingPlatform значение &PackageData.FindOrAddPlatformData(CookerLoadingPlatformKey)
1391     Вызывает CookerLoadingPlatform->AddReachability(EReachability::Runtime)
1392     Если (!CookerLoadingPlatform->IsVisitedByCluster(EReachability::Runtime))
1396       Вызывает CookerLoadingPlatform->SetCookable(true)
1397       Вызывает CookerLoadingPlatform->SetExplorable(true)
1398       Вызывает CookerLoadingPlatform->AddVisitedByCluster(EReachability::Runtime)
1405     Если (Cluster.TraversalExploreRuntimeDependencies())
1407       Записывает в ShouldFetchPlatforms[CookerLoadingPlatformIndex] значение true
1408       Записывает в Vertex.GetPlatformData()[CookerLoadingPlatformIndex].bExploreRequested значение true
1413 Объявляет — const bool bMightNeedToFetch = Cluster.TraversalExploreIncremental() || Cluster.TraversalExploreRuntimeDependencies();
1415 Если (bMightNeedToFetch)
1417   Цикл — for (int32 PlatformIndex = 0; PlatformIndex < LocalNumFetchPlatforms; ++PlatformIndex)
1419     Объявляет — FQueryPlatformData& PlatformData = Vertex.GetPlatformData()[PlatformIndex];
1422     Если (PlatformData.bIncrementallyUnmodifiedRequested)
1424       Записывает в ShouldFetchPlatforms[PlatformIndex] значение true
1429     Если (ShouldFetchPlatforms[PlatformIndex] && PlatformIndex != CookerLoadingPlatformIndex && PlatformIndex != PlatformAgnosticPlatformIndex)
1432       Записывает в ShouldFetchPlatforms[PlatformAgnosticPlatformIndex] значение true
1437   Объявляет — TArray<int32, TInlineAllocator<10>> FetchPlatformIndexes;
1438   Цикл — for (int32 PlatformIndex = 0; PlatformIndex < LocalNumFetchPlatforms; ++PlatformIndex)
1440     Если (ShouldFetchPlatforms[PlatformIndex])
1442       Вызывает FetchPlatformIndexes.Add(PlatformIndex)
1445   Если (!FetchPlatformIndexes.IsEmpty())
1447     Вызывает QueueEdgesFetch(Vertex, FetchPlatformIndexes)
```

<a id="sym-1121278"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitVertex::__anona3aed9be0402

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1262 · function

```
UE::Cook::FRequestCluster::FGraphSearch::VisitVertex::__anona3aed9be0402(const FFetchPlatformData& D)
```

Лямбда AST · строки 1262–1264

```
1261 Захват лямбды — []
1263 Возвращает D.Platform
```

<a id="sym-1121279"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitVertexForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1452 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitVertexForPlatform(FVertexData & Vertex,const ITargetPlatform * Platform,EReachability ClusterReachability,FPackagePlatformData & PlatformData,ESuppressCookReason & OutSuppressCookReason)
```

Границы Ctags · строки 1452–1480

```
1456 Если (Cluster.TraversalMarkCookable())
1458   Объявляет — FPackageData& PackageData = *Vertex.GetPackageData();
1459   Объявляет — bool bCookable;
1460   Объявляет — bool bExplorable;
1461   Вызывает Cluster.IsRequestCookable(Platform, PackageData, OutSuppressCookReason, bCookable, bExplorable)
1463   Вызывает PlatformData.SetCookable(bCookable)
1464   Вызывает PlatformData.SetExplorable(bExplorable)
1465   Если (bCookable)
1467     Записывает в OutSuppressCookReason значение ESuppressCookReason::NotSuppressed
1469   Иначе
1471     Вызывает check(OutSuppressCookReason != ESuppressCookReason::Invalid && OutSuppressCookReason != ESuppressCookReason::NotSuppressed)
1475 Иначе
1477   Записывает в OutSuppressCookReason значение ESuppressCookReason::Invalid
1479 Вызывает PlatformData.AddVisitedByCluster(ClusterReachability)
```

<a id="sym-1121280"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::FExploreEdgesContext

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1482 · function

```
UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::FExploreEdgesContext(FRequestCluster & InCluster,FGraphSearch & InGraphSearch)
```

Границы Ctags · строки 1482–1487

```
1486 Пустое тело функции.
```

<a id="sym-1121281"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Explore

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1489 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Explore(FVertexData & InVertex)
```

Границы Ctags · строки 1489–1517

```
1493 Вызывает Initialize(InVertex)
1494 Вызывает CalculatePlatformsToProcess()
1495 Если (PlatformsToProcess.IsEmpty())
1497   Завершает вызов без значения
1500 Если (!TryCalculateIncrementallyUnmodified())
1504   Завершает вызов без значения
1506 Если (PlatformsToExplore.IsEmpty())
1510   Завершает вызов без значения
1513 Вызывает CalculatePackageDataDependenciesPlatformAgnostic()
1514 Вызывает CalculateDependenciesAndIncrementallySkippable()
1515 Вызывает QueueVisitsOfDependencies()
1516 Вызывает MarkExploreComplete()
```

<a id="sym-1121282"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1519 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Initialize(FVertexData & InVertex)
```

Границы Ctags · строки 1519–1542

```
1521 Записывает в Vertex значение &InVertex
1522 Записывает в PackageData значение Vertex->GetPackageData()
1523 Записывает в PackageName значение Vertex->GetPackageName()
1525 Вызывает check(PackageData)
1527 Вызывает HardGameDependencies.Reset()
1528 Вызывает HardEditorDependencies.Reset()
1529 Вызывает SoftGameDependencies.Reset()
1530 Вызывает CookerLoadingDependencies.Reset()
1531 Вызывает PlatformsToProcess.Reset()
1532 Вызывает PlatformsToExplore.Reset()
1533 Вызывает PlatformDependencyMap.Reset()
1534 Вызывает HardDependenciesSet.Reset()
1535 Вызывает SkippedPackages.Reset()
1536 Вызывает UnreadyTransitiveBuildVertices.Reset()
1538 Записывает в LocalNumFetchPlatforms значение Cluster.GetNumFetchPlatforms()
1539 Записывает в bFetchAnyTargetPlatform значение false
1541 Вызывает GraphSearch.PendingTransitiveBuildDependencyVertices.Remove(Vertex)
```

<a id="sym-1121283"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePlatformsToProcess

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1544 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePlatformsToProcess()
```

Границы Ctags · строки 1544–1587

```
1546 Объявляет — FQueryPlatformData& PlatformAgnosticQueryData = Vertex->GetPlatformData()[PlatformAgnosticPlatformIndex];
1547 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < LocalNumFetchPlatforms; ++PlatformIndex)
1549   Если (PlatformIndex == PlatformAgnosticPlatformIndex)
1551     Переходит к следующей итерации — continue;
1553   Объявляет — FQueryPlatformData& QueryPlatformData = Vertex->GetPlatformData()[PlatformIndex];
1554   Если (!QueryPlatformData.bSchedulerThreadFetchCompleted)
1556     Переходит к следующей итерации — continue;
1558   Объявляет — bool bIncrementallyUnmodifiedNeeded = false;
1559   Если (PlatformIndex != CookerLoadingPlatformIndex)
1561     Объявляет — const ITargetPlatform* TargetPlatform = GraphSearch.FetchPlatforms[PlatformIndex].Platform;
1562     Объявляет — const FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1563     Записывает в bIncrementallyUnmodifiedNeeded значение !PackagePlatformData.IsIncrementallyUnmodifiedSet()
1565   Объявляет — bool bExploreNeeded = !QueryPlatformData.bExploreCompleted && QueryPlatformData.bExploreRequested;
1566   Если (!bIncrementallyUnmodifiedNeeded && !bExploreNeeded)
1568     Переходит к следующей итерации — continue;
1570   Если (bExploreNeeded && PlatformIndex != CookerLoadingPlatformIndex)
1572     Если (!PlatformAgnosticQueryData.bSchedulerThreadFetchCompleted)
1574       Переходит к следующей итерации — continue;
1578     Вызывает check(PlatformAgnosticQueryData.bExploreRequested)
1579     Записывает в bFetchAnyTargetPlatform значение true
1581   Вызывает PlatformsToProcess.Add(PlatformIndex)
1582   Если (bExploreNeeded)
1584     Вызывает PlatformsToExplore.Add(PlatformIndex)
```

<a id="sym-1121284"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::TryCalculateIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1589 · function

```
bool UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::TryCalculateIncrementallyUnmodified()
```

Границы Ctags · строки 1589–1848

```
1591 Объявляет — using namespace UE::TargetDomain;
1593 Если (!Cluster.IsIncrementalCook())
1595   Возвращает true
1598 Вызывает Vertex->GetUnreadyDependencies().Reset()
1599 Вызывает Vertex->SetWaitingOnUnreadyDependencies(false)
1600 Объявляет — bool bAllPlatformsAreReady = true;
1602 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper;
1603 Объявляет — FPackageData* ParentPackageData = nullptr;
1604 Если (!PackageData->IsGenerated())
1606   Записывает в GenerationHelper значение PackageData->GetGenerationHelper()
1608 Иначе
1610   Записывает в GenerationHelper значение Vertex->IsOwnedByCluster() ? PackageData->GetOrFindParentGenerationHelper() : PackageData->GetOrFindParentGenerationHelperNoCache()
1612   Если (GenerationHelper)
1614     Записывает в ParentPackageData значение &GenerationHelper->GetOwner()
1618 Перебор — for (int32 PlatformIndex : PlatformsToProcess)
1620   Если (PlatformIndex == CookerLoadingPlatformIndex)
1622     Переходит к следующей итерации — continue;
1625   Объявляет — FFetchPlatformData& FetchPlatformData = GraphSearch.FetchPlatforms[PlatformIndex];
1626   Объявляет — const ITargetPlatform* TargetPlatform = FetchPlatformData.Platform;
1627   Объявляет — FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1628   Если (PackagePlatformData.IsIncrementallyUnmodifiedSet())
1630     Переходит к следующей итерации — continue;
1632   Объявляет — FQueryPlatformData& QueryPlatformData = Vertex->GetPlatformData()[PlatformIndex];
1634   Объявляет — UE::Cook::FPackageArtifacts& Artifacts = QueryPlatformData.CookAttachments.Artifacts;
1635   Объявляет — bool bPreviouslyCooked = (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Success) | (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Error);
1638   Объявляет — FIncrementallyModifiedContext SetModifiedArgs;
1639   Записывает в SetModifiedArgs.Artifacts значение &Artifacts
1640   Записывает в SetModifiedArgs.GenerationHelper значение GenerationHelper.GetReference()
1641   Записывает в SetModifiedArgs.TargetPlatform значение TargetPlatform
1643   Если (PackageData->IsGenerated())
1645     Если (!GenerationHelper)
1649       Вызывает SetIncrementallyModified(PlatformIndex, PackagePlatformData, bPreviouslyCooked, EIncrementallyModifiedReason::NoGenerator, SetModifiedArgs)
1651       Переходит к следующей итерации — continue;
1653     Вызывает check(ParentPackageData)
1656     Объявляет — const FPackagePlatformData* ParentPlatformData = ParentPackageData->GetPlatformDatas().Find(TargetPlatform);
1658     Если (ParentPlatformData && ParentPlatformData->IsIncrementallyUnmodified())
1660       Вызывает SetIncrementallyUnmodified(PlatformIndex, PackagePlatformData)
1661       Переходит к следующей итерации — continue;
1664   Если (!Artifacts.HasKeyMatch(TargetPlatform, GenerationHelper.GetReference()))
1666     Вызывает SetIncrementallyModified(PlatformIndex, PackagePlatformData, bPreviouslyCooked, Artifacts.IsValid() ? EIncrementallyModifiedReason::TargetDomainKey : EIncrementallyModifiedReason::NotPreviouslyCooked, SetModifiedArgs)
1670     Переходит к следующей итерации — continue;
1676   Объявляет — FName PackageNameForIncrementalTest = ParentPackageData ? ParentPackageData->GetPackageName() : PackageName;
1677   Объявляет — bool bIncrementalCookEnabled = IsIncrementalCookEnabled(PackageNameForIncrementalTest, Cluster.COTFS.bCookIncrementalAllowAllClasses);
1680   Если (!bIncrementalCookEnabled)
1682     Вызывает SetIncrementallyModified(PlatformIndex, PackagePlatformData, bPreviouslyCooked, EIncrementallyModifiedReason::IncrementalCookDisabled, SetModifiedArgs)
1684     Переходит к следующей итерации — continue;
1687   Если (!QueryPlatformData.bTransitiveBuildDependenciesResolvedAsNotModified)
1689     Объявляет — FName ModifiedTransitiveBuildDependency;
1690     Вызывает UnreadyTransitiveBuildVertices.Reset()
1691     Объявляет — TArray<FName, TInlineAllocator<10>> TransitiveBuildDependencies;
1692     Вызывает Artifacts.GetTransitiveBuildDependencies(TransitiveBuildDependencies)
1693     Перебор — for (FName TransitiveBuildPackageName : TransitiveBuildDependencies)
1695       Объявляет — FVertexData& TransitiveBuildVertex = GraphSearch.Cluster.FindOrAddVertex(TransitiveBuildPackageName);
1696       Если (!TransitiveBuildVertex.GetPackageData())
1703         Вызывает UE_LOGF(LogCook, Warning, "TransitiveBuildDependency to non-existent package." " Package %ls has a transitive build dependency on package %ls, which does not exist or is not mounted." " Package %ls will be marked as not incrementally skippable and will be recooked.", *Vertex->GetPackageName().ToString(), *TransitiveBuildPackageName.ToString(), *Vertex->GetPackageName().ToString())
1707         Записывает в ModifiedTransitiveBuildDependency значение TransitiveBuildPackageName
1708         Выходит из ближайшего цикла или switch — break;
1711       Объявляет — FPackagePlatformData& TransitivePlatformData = TransitiveBuildVertex.GetPackageData()->FindOrAddPlatformData(TargetPlatform);
1712       Если (!TransitivePlatformData.IsIncrementallyUnmodifiedSet())
1714         Вызывает UnreadyTransitiveBuildVertices.Add(&TransitiveBuildVertex)
1715         Переходит к следующей итерации — continue;
1717       Если (!TransitivePlatformData.IsIncrementallyUnmodified())
1719         Записывает в ModifiedTransitiveBuildDependency значение TransitiveBuildPackageName
1720         Выходит из ближайшего цикла или switch — break;
1724     Если (!ModifiedTransitiveBuildDependency.IsNone())
1726       Записывает в SetModifiedArgs.TransitiveBuildDependencyName значение ModifiedTransitiveBuildDependency
1727       Вызывает SetIncrementallyModified(PlatformIndex, PackagePlatformData, bPreviouslyCooked, EIncrementallyModifiedReason::TransitiveBuildDependency, SetModifiedArgs)
1729       Переходит к следующей итерации — continue;
1731     Если (!UnreadyTransitiveBuildVertices.IsEmpty())
1734       Перебор — for (FVertexData* TransitiveBuildVertex : UnreadyTransitiveBuildVertices)
1736         Объявляет — FQueryPlatformData& TransitivePlatformData = TransitiveBuildVertex->GetPlatformData()[PlatformIndex];
1740         Если (!TransitivePlatformData.bSchedulerThreadFetchCompleted)
1742           Записывает в TransitivePlatformData.bIncrementallyUnmodifiedRequested значение true
1743           Вызывает GraphSearch.AddToVisitVertexQueue(*TransitiveBuildVertex)
1746         Вызывает TransitiveBuildVertex->GetIncrementallyModifiedListeners().Add(this->Vertex)
1747         Вызывает Vertex->GetUnreadyDependencies().Add(TransitiveBuildVertex)
1750       Записывает в bAllPlatformsAreReady значение false
1751       Переходит к следующей итерации — continue;
1755   Вызывает SetIncrementallyUnmodified(PlatformIndex, PackagePlatformData)
1758 Если (!bAllPlatformsAreReady)
1760   Вызывает GraphSearch.PendingTransitiveBuildDependencyVertices.Add(Vertex)
1761   Вызывает Vertex->SetWaitingOnUnreadyDependencies(true)
1762   Возвращает false
1765 Если (GenerationHelper && !PackageData->IsGenerated())
1770   Объявляет — bool bAllUnmodified = true;
1771   Перебор — for (int32 PlatformIndex : PlatformsToProcess)
1773     Если (PlatformIndex == CookerLoadingPlatformIndex)
1775       Переходит к следующей итерации — continue;
1777     Объявляет — const ITargetPlatform* TargetPlatform = GraphSearch.FetchPlatforms[PlatformIndex].Platform;
1778     Объявляет — FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1779     Вызывает check(PackagePlatformData.IsIncrementallyUnmodifiedSet())
1780     Обновляет bAllUnmodified операцией &= с PackagePlatformData.IsIncrementallyUnmodified()
1782   Если (!bAllUnmodified)
1784     Перебор — for (int32 PlatformIndex : PlatformsToProcess)
1786       Если (PlatformIndex == CookerLoadingPlatformIndex)
1788         Переходит к следующей итерации — continue;
1790       Объявляет — FFetchPlatformData& FetchPlatformData = GraphSearch.FetchPlatforms[PlatformIndex];
1791       Объявляет — const ITargetPlatform* TargetPlatform = FetchPlatformData.Platform;
1792       Объявляет — FQueryPlatformData& QueryPlatformData = Vertex->GetPlatformData()[PlatformIndex];
1793       Объявляет — bool bPreviouslyCooked = (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Success) | (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Error);
1797       Объявляет — FIncrementallyModifiedContext SetModifiedArgs;
1798       Записывает в SetModifiedArgs.Artifacts значение &QueryPlatformData.CookAttachments.Artifacts
1799       Записывает в SetModifiedArgs.GenerationHelper значение GenerationHelper.GetReference()
1800       Записывает в SetModifiedArgs.TargetPlatform значение TargetPlatform
1802       Объявляет — FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1803       Вызывает SetIncrementallyModified(PlatformIndex, PackagePlatformData, bPreviouslyCooked, EIncrementallyModifiedReason::GeneratorOtherPlatform, SetModifiedArgs)
1805       Вызывает PackagePlatformData.SetIncrementallyUnmodified(false)
1810 Вызывает Vertex->GetUnreadyDependencies().Empty()
1811 Объявляет — TArray<FVertexData*>& Listeners = Vertex->GetIncrementallyModifiedListeners();
1812 Если (!Listeners.IsEmpty())
1814   Объявляет — bool bAnyPlatformIncrementallyModified = false;
1815   Цикл — for (int32 PlatformIndex = 0; PlatformIndex < LocalNumFetchPlatforms; ++PlatformIndex)
1817     Если (PlatformIndex == PlatformAgnosticPlatformIndex)
1819       Переходит к следующей итерации — continue;
1821     Объявляет — const ITargetPlatform* TargetPlatform = GraphSearch.FetchPlatforms[PlatformIndex].Platform;
1822     Объявляет — FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1823     Если (PackagePlatformData.IsIncrementallyUnmodifiedSet() && !PackagePlatformData.IsIncrementallyUnmodified())
1825       Записывает в bAnyPlatformIncrementallyModified значение true
1826       Выходит из ближайшего цикла или switch — break;
1829   Вызывает Algo::Sort(Listeners)
1830   Вызывает Listeners.SetNum(Algo::Unique(Listeners))
1831   Перебор — for (FVertexData* ListenerVertex : Listeners)
1833     Если (!ListenerVertex->IsWaitingOnUnreadyDependencies())
1835       Переходит к следующей итерации — continue;
1838     Вызывает ListenerVertex->GetUnreadyDependencies().Remove(Vertex)
1839     Если (bAnyPlatformIncrementallyModified || ListenerVertex->GetUnreadyDependencies().IsEmpty())
1841       Вызывает ListenerVertex->SetWaitingOnUnreadyDependencies(false)
1842       Вызывает GraphSearch.KickVertex(ListenerVertex)
1845   Вызывает Listeners.Empty()
1847 Возвращает true
```

<a id="sym-1121285"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1850 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic()
```

Границы Ctags · строки 1850–1899

```
1852 Объявляет — using namespace UE::AssetRegistry;
1854 Если (!bFetchAnyTargetPlatform || !Cluster.TraversalMarkCookable())
1856   Завершает вызов без значения
1859 Объявляет — EDependencyQuery FlagsForHardDependencyQuery;
1860 Если (Cluster.COTFS.bSkipOnlyEditorOnly)
1862   Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, HardGameDependencies, EDependencyCategory::Package, EDependencyQuery::Game | EDependencyQuery::Hard)
1864   Вызывает HardDependenciesSet.Append(HardGameDependencies)
1866 Иначе
1869   Записывает в FlagsForHardDependencyQuery значение EDependencyQuery::Hard
1870   Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, HardGameDependencies, EDependencyCategory::Package, EDependencyQuery::Game | EDependencyQuery::Hard)
1872   Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, HardEditorDependencies, EDependencyCategory::Package, EDependencyQuery::EditorOnly | EDependencyQuery::Hard)
1874   Вызывает HardDependenciesSet.Append(HardGameDependencies)
1875   Вызывает HardDependenciesSet.Append(HardEditorDependencies)
1877 Если (Cluster.bAllowSoftDependencies)
1880   Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, SoftGameDependencies, EDependencyCategory::Package, EDependencyQuery::Game | EDependencyQuery::Soft)
1885   Если (GRedirectCollector.RemoveAndCopySoftObjectPathExclusions(PackageName, SkippedPackages))
1887     Вызывает SoftGameDependencies.RemoveAll([this](FName SoftDependency) { return SkippedPackages.Contains(SoftDependency); })
1894   Вызывает SoftGameDependencies.Append(GetLocalizationReferences(PackageName, Cluster.COTFS))
1897   Вызывает SoftGameDependencies.Append(GetAssetManagerReferences(PackageName))
```

<a id="sym-1121286"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic::__anona3aed9be0502

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1888 · function

```
UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic::__anona3aed9be0502(FName SoftDependency)
```

Лямбда AST · строки 1888–1890

```
1887 Захват лямбды — [this]
1889 Возвращает SkippedPackages.Contains(SoftDependency)
```

<a id="sym-1121287"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculateDependenciesAndIncrementallySkippable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1901 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculateDependenciesAndIncrementallySkippable()
```

Границы Ctags · строки 1901–1960

```
1903 Объявляет — using namespace UE::AssetRegistry;
1905 Перебор — for (int32 PlatformIndex : PlatformsToExplore)
1907   Объявляет — FQueryPlatformData& QueryPlatformData = Vertex->GetPlatformData()[PlatformIndex];
1908   Объявляет — FFetchPlatformData& FetchPlatformData = GraphSearch.FetchPlatforms[PlatformIndex];
1909   Объявляет — const ITargetPlatform* TargetPlatform = FetchPlatformData.Platform;
1910   Объявляет — FPackagePlatformData& PackagePlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
1911   Если (!GraphSearch.Cluster.TraversalExploreRuntimeDependencies() || !PackagePlatformData.IsExplorable())
1917     Если (PlatformIndex != CookerLoadingPlatformIndex)
1919       Вызывает ProcessPlatformAttachments(PlatformIndex, TargetPlatform, FetchPlatformData, PackagePlatformData, QueryPlatformData.CookAttachments, false /* bExploreRuntimeDependencies */)
1922     Переходит к следующей итерации — continue;
1925   Если (PlatformIndex == CookerLoadingPlatformIndex)
1927     Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, CookerLoadingDependencies, EDependencyCategory::Package, EDependencyQuery::Hard)
1940     Объявляет — constexpr bool bAddBuildDependenciesToGraph = false;
1941     Если (bAddBuildDependenciesToGraph)
1943       Вызывает Cluster.AssetRegistry.GetDependencies(PackageName, CookerLoadingDependencies, EDependencyCategory::Package, EDependencyQuery::Build)
1948     Вызывает AddPlatformDependencyRange(CookerLoadingDependencies, PlatformIndex, EInstigator::InvalidCategory)
1950   Иначе
1952     Вызывает AddPlatformDependencyRange(HardGameDependencies, PlatformIndex, EInstigator::HardDependency)
1953     Вызывает AddPlatformDependencyRange(HardEditorDependencies, PlatformIndex, EInstigator::HardEditorOnlyDependency)
1954     Вызывает AddPlatformDependencyRange(SoftGameDependencies, PlatformIndex, EInstigator::SoftDependency)
1955     Вызывает ProcessPlatformDiscoveredDependencies(PlatformIndex, TargetPlatform)
1956     Вызывает ProcessPlatformAttachments(PlatformIndex, TargetPlatform, FetchPlatformData, PackagePlatformData, QueryPlatformData.CookAttachments, true /* bExploreRuntimeDependencies */)
```

<a id="sym-1121288"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1962 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformDiscoveredDependencies(int32 PlatformIndex,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1962–1987

```
1967 Вызывает check(TargetPlatform != nullptr)
1968 Объявляет — const TMap<FPackageData*, EInstigator>* PlatformDependencies = PackageData->GetDiscoveredDependencies(TargetPlatform);
1970 Объявляет — const TMap<FPackageData*, EInstigator>* AgnosticDependencies = PackageData->GetDiscoveredDependencies(nullptr);
1972 Перебор — for (const TMap<FPackageData*, EInstigator>* DependenciesMap : { AgnosticDependencies, PlatformDependencies })
1974   Если (DependenciesMap)
1976     Перебор — for (const TPair<FPackageData*, EInstigator>& PackagePair : *DependenciesMap)
1981       Объявляет — EInstigator EdgeType = PackagePair.Value == EInstigator::ForceExplorableSaveTimeSoftDependency ? EInstigator::ForceExplorableSaveTimeSoftDependency : EInstigator::SoftDependency;
1983       Вызывает AddPlatformDependency(PackagePair.Key->GetPackageName(), PlatformIndex, EdgeType)
```

<a id="sym-1121289"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::QueueVisitsOfDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 1989 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::QueueVisitsOfDependencies()
```

Границы Ctags · строки 1989–2126

```
1991 Если (PlatformDependencyMap.IsEmpty())
1993   Завершает вызов без значения
1996 Объявляет — const EReachability ClusterReachability = Cluster.TraversalMarkCookable() ? EReachability::Runtime : EReachability::Build;
1998 Объявляет — TArray<FPackageData*>* Edges = nullptr;
1999 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
2000 Перебор — for (TPair<FName, FScratchPlatformDependencyBits>& PlatformDependencyPair : PlatformDependencyMap)
2002   Объявляет — FName DependencyName = PlatformDependencyPair.Key;
2003   Объявляет — TBitArray<>& HasRuntimePlatformByIndex = PlatformDependencyPair.Value.HasRuntimePlatformByIndex;
2004   Объявляет — TBitArray<>& HasBuildPlatformByIndex = PlatformDependencyPair.Value.HasBuildPlatformByIndex;
2005   Объявляет — TBitArray<>& ForceExplorableByIndex = PlatformDependencyPair.Value.ForceExplorableByIndex;
2006   Объявляет — EInstigator InstigatorType = PlatformDependencyPair.Value.InstigatorType;
2007   Объявляет — EInstigator BuildInstigatorType = PlatformDependencyPair.Value.BuildInstigatorType;
2010   Объявляет — FName Redirected = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, DependencyName)).PackageName;
2012   Записывает в DependencyName значение Redirected
2014   Объявляет — FVertexData& DependencyVertex = GraphSearch.Cluster.FindOrAddVertex(DependencyName, GenerationHelper.GetReference());
2016   Если (!DependencyVertex.GetPackageData())
2018     Объявляет — TStringBuilder<256> DependencyNameStr(InPlace, DependencyName);
2019     Если (!FPackageName::IsScriptPackage(DependencyNameStr))
2021       Вызывает UE_LOGFMT(LogCook, Display, "Package {PackageName} has a dependency on package {MissingDependency} which does not exist.", PackageName.ToString(), *DependencyNameStr)
2024     Переходит к следующей итерации — continue;
2026   Операция — FPackageData& DependencyPackageData(*DependencyVertex.GetPackageData())
2027   Объявляет — bool bAddToVisitVertexQueue = false;
2029   Цикл — for (int32 PlatformIndex = 0; PlatformIndex < LocalNumFetchPlatforms; ++PlatformIndex)
2031     Если (!HasRuntimePlatformByIndex[PlatformIndex] && !HasBuildPlatformByIndex[PlatformIndex])
2034       Переходит к следующей итерации — continue;
2037     Объявляет — FFetchPlatformData& FetchPlatformData = GraphSearch.FetchPlatforms[PlatformIndex];
2038     Объявляет — const ITargetPlatform* TargetPlatform = FetchPlatformData.Platform;
2039     Объявляет — FPackagePlatformData& PlatformData = DependencyPackageData.FindOrAddPlatformData(TargetPlatform);
2041     Если (HasRuntimePlatformByIndex[PlatformIndex] && ClusterReachability == EReachability::Runtime)
2045       Если (TargetPlatform != CookerLoadingPlatformKey && ForceExplorableByIndex[PlatformIndex])
2052         Если (!PlatformData.IsExplorableOverride())
2056           Вызывает PlatformData.MarkAsExplorable()
2060       Если (PlatformIndex == CookerLoadingPlatformIndex)
2062         Если (!Edges)
2064           Записывает в Edges значение &GraphSearch.GraphEdges.FindOrAdd(PackageData)
2065           Вызывает Edges->Reset(PlatformDependencyMap.Num())
2067         Вызывает Edges->Add(&DependencyPackageData)
2070       Если (!PlatformData.IsReachable(EReachability::Runtime))
2072         Вызывает PlatformData.AddReachability(EReachability::Runtime)
2073         Если (InstigatorType != EInstigator::InvalidCategory && !DependencyPackageData.HasInstigator(EReachability::Runtime) && TargetPlatform != CookerLoadingPlatformKey)
2077           Вызывает DependencyPackageData.SetInstigator(Cluster, EReachability::Runtime, FInstigator(InstigatorType, PackageName))
2081       Если (!PlatformData.IsVisitedByCluster(EReachability::Runtime))
2083         Записывает в bAddToVisitVertexQueue значение true
2086     Если (HasBuildPlatformByIndex[PlatformIndex] && PlatformIndex != CookerLoadingPlatformIndex)
2093       Если (!PlatformData.IsReachable(EReachability::Build))
2095         Вызывает PlatformData.AddReachability(EReachability::Build)
2096         Если (BuildInstigatorType != EInstigator::InvalidCategory && !DependencyPackageData.HasInstigator(EReachability::Build))
2099           Вызывает DependencyPackageData.SetInstigator(Cluster, EReachability::Build, FInstigator(BuildInstigatorType, PackageName))
2103       Если (ClusterReachability == EReachability::Build)
2108         Если (!PlatformData.IsCommitted() && !PlatformData.IsVisitedByCluster(EReachability::Build))
2110           Записывает в bAddToVisitVertexQueue значение true
2115   Если (bAddToVisitVertexQueue)
2119     Если (!DependencyVertex.HasBeenPulledIntoCluster())
2121       Вызывает Cluster.SetOwnedByCluster(DependencyVertex, true)
2123     Вызывает GraphSearch.AddToVisitVertexQueue(DependencyVertex)
```

<a id="sym-1121290"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::MarkExploreComplete

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2128 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::MarkExploreComplete()
```

Границы Ctags · строки 2128–2134

```
2130 Перебор — for (int32 PlatformIndex : PlatformsToExplore)
2132   Записывает в Vertex->GetPlatformData()[PlatformIndex].bExploreCompleted значение true
```

<a id="sym-1121291"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependency

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2136 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependency(FName DependencyName,int32 PlatformIndex,EInstigator InstigatorType)
```

Границы Ctags · строки 2136–2194

```
2139 Объявляет — FScratchPlatformDependencyBits& PlatformDependencyBits = PlatformDependencyMap.FindOrAdd(DependencyName);
2140 Если (PlatformDependencyBits.HasRuntimePlatformByIndex.Num() != LocalNumFetchPlatforms)
2142   Вызывает PlatformDependencyBits.HasRuntimePlatformByIndex.Init(false, LocalNumFetchPlatforms)
2143   Вызывает PlatformDependencyBits.HasBuildPlatformByIndex.Init(false, LocalNumFetchPlatforms)
2144   Вызывает PlatformDependencyBits.ForceExplorableByIndex.Init(false, LocalNumFetchPlatforms)
2145   Записывает в PlatformDependencyBits.InstigatorType значение EInstigator::InvalidCategory
2146   Записывает в PlatformDependencyBits.BuildInstigatorType значение EInstigator::InvalidCategory
2149 Если (InstigatorType != EInstigator::BuildDependency)
2151   Записывает в PlatformDependencyBits.HasRuntimePlatformByIndex[PlatformIndex] значение true
2156   Выбор ветви — switch (InstigatorType)
2158     Ветка EInstigator::HardDependency
2159       Записывает в PlatformDependencyBits.InstigatorType значение InstigatorType
2160       Выходит из ближайшего цикла или switch — break;
2161     Ветка EInstigator::HardEditorOnlyDependency
2162       Если (PlatformDependencyBits.InstigatorType != EInstigator::HardDependency)
2164         Записывает в PlatformDependencyBits.InstigatorType значение InstigatorType
2166       Выходит из ближайшего цикла или switch — break;
2167     Ветка EInstigator::SoftDependency
2167       Операция — [[fallthrough]];
2168     Ветка EInstigator::ForceExplorableSaveTimeSoftDependency
2169       Если (PlatformDependencyBits.InstigatorType != EInstigator::HardDependency && PlatformDependencyBits.InstigatorType != EInstigator::HardEditorOnlyDependency)
2172         Записывает в PlatformDependencyBits.InstigatorType значение InstigatorType
2174       Если (InstigatorType == EInstigator::ForceExplorableSaveTimeSoftDependency)
2176         Записывает в PlatformDependencyBits.ForceExplorableByIndex[PlatformIndex] значение true
2178       Выходит из ближайшего цикла или switch — break;
2179     Ветка EInstigator::InvalidCategory
2181       Выходит из ближайшего цикла или switch — break;
2182     Ветка default
2183       Вызывает checkNoEntry()
2184       Выходит из ближайшего цикла или switch — break;
2187 Иначе
2189   Записывает в PlatformDependencyBits.HasBuildPlatformByIndex[PlatformIndex] значение true
2192   Записывает в PlatformDependencyBits.BuildInstigatorType значение InstigatorType
```

<a id="sym-1121292"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependencyRange

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2196 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependencyRange(TConstArrayView<FName> Range,int32 PlatformIndex,EInstigator InstigatorType)
```

Границы Ctags · строки 2196–2203

```
2199 Перебор — for (FName DependencyName : Range)
2201   Вызывает AddPlatformDependency(DependencyName, PlatformIndex, InstigatorType)
```

<a id="sym-1121293"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformAttachments

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2205 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformAttachments(int32 PlatformIndex,const ITargetPlatform * TargetPlatform,FFetchPlatformData & FetchPlatformData,FPackagePlatformData & PackagePlatformData,FIncrementalCookAttachments & PlatformAttachments,bool bExploreRuntimeDependencies)
```

Границы Ctags · строки 2205–2395

```
2210 Объявляет — bool bFoundBuildDefinitions = false;
2211 Объявляет — ICookedPackageWriter* PackageWriter = FetchPlatformData.Writer;
2212 Объявляет — FQueryPlatformData& QueryPlatformData = Vertex->GetPlatformData()[PlatformIndex];
2213 Объявляет — bool bReportedInstigator = false;
2215 Если (Cluster.IsIncrementalCook())
2217   Вызывает check(PackagePlatformData.IsIncrementallyUnmodifiedSet())
2218   Объявляет — bool bIncrementallyUnmodified = PackagePlatformData.IsIncrementallyUnmodified();
2219   Объявляет — bool bShouldIncrementallySkip = bIncrementallyUnmodified;
2220   Объявляет — ECookResult CookResult = QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Success ? ECookResult::Succeeded : ECookResult::Failed;
2223   Объявляет — bool bPreviouslyCooked = (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Success) | (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Error);
2226   Если (QueryPlatformData.CookAttachments.CommitStatus == IPackageWriter::ECommitStatus::Error)
2230     Записывает в bShouldIncrementallySkip значение false
2237   Если (!QueryPlatformData.CookAttachments.Artifacts.HasSaveResults() && Cluster.TraversalMarkCookable())
2243     Записывает в bShouldIncrementallySkip значение false
2246   Если (Cluster.TraversalMarkCookable())
2248     Объявляет — ICookedPackageWriter::FUpdatePackageModifiedStatusContext Context;
2249     Записывает в Context.PackageName значение PackageName
2250     Вызывает check(!bIncrementallyUnmodified || !QueryPlatformData.bIncrementallyModifiedInstigated)
2251     Записывает в Context.bIncrementallyUnmodified значение bIncrementallyUnmodified
2252     Записывает в Context.bPreviouslyCooked значение bPreviouslyCooked
2253     Записывает в Context.bInOutShouldIncrementallySkip значение bShouldIncrementallySkip
2254     Вызывает PackageWriter->UpdatePackageModifiedStatus(Context)
2255     Записывает в bShouldIncrementallySkip значение Context.bInOutShouldIncrementallySkip
2258   Объявляет — TRefCountPtr<FGenerationHelper> ParentGenerationHelper;
2259   Если (PackageData->IsGenerated())
2262     Объявляет — FPackageData* ParentPackage = Cluster.PackageDatas.FindPackageDataByPackageName(PackageData->GetParentGenerator());
2263     Если (ParentPackage)
2265       Записывает в ParentGenerationHelper значение ParentPackage->GetGenerationHelper()
2266       Объявляет — const FPackagePlatformData* ParentPlatformData = ParentPackage->GetPlatformDatas().Find(TargetPlatform);
2267       Если (ParentPlatformData && ParentPlatformData->IsIncrementallySkipped())
2269         Записывает в bShouldIncrementallySkip значение true
2274   Если (bShouldIncrementallySkip)
2278     Объявляет — UE::Cook::FPackageArtifacts& Artifacts = PlatformAttachments.Artifacts;
2279     Если (Artifacts.IsValid())
2283       Если (bExploreRuntimeDependencies && PackagePlatformData.IsCookable() && Cluster.bAllowSoftDependencies)
2285         Объявляет — TArray<FName, TInlineAllocator<16>> RuntimeContentDependencies;
2286         Вызывает Artifacts.GetRuntimeContentDependencies(RuntimeContentDependencies)
2287         Вызывает AddPlatformDependencyRange(RuntimeContentDependencies, PlatformIndex, EInstigator::SoftDependency)
2290       Если (Cluster.bPreQueueBuildDefinitions && PackagePlatformData.IsCookable())
2292         Записывает в bFoundBuildDefinitions значение true
2293         Вызывает Cluster.BuildDefinitions.AddBuildDefinitionList(PackageName, TargetPlatform, PlatformAttachments.BuildDefinitions.Definitions)
2297       Объявляет — TArray<FName, TInlineAllocator<10>> TransitiveBuildDependencies;
2298       Вызывает Artifacts.GetTransitiveBuildDependencies(TransitiveBuildDependencies)
2299       Перебор — for (FName TransitivePackageName : TransitiveBuildDependencies)
2301         Вызывает AddPlatformDependency(TransitivePackageName, PlatformIndex, EInstigator::BuildDependency)
2305     Если (Cluster.TraversalMarkCookable())
2309       Вызывает PackageData->SetPlatformCooked(TargetPlatform, CookResult)
2310       Вызывает PackagePlatformData.SetIncrementallySkipped(true)
2311       Если (TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper())
2313         Вызывает GenerationHelper->MarkPackageIncrementallySkipped(*PackageData, TargetPlatform, true /* bIncrementallySkipped */)
2316       Если (ParentGenerationHelper)
2318         Вызывает ParentGenerationHelper->MarkPackageIncrementallySkipped(*PackageData, TargetPlatform, true /* bIncrementallySkipped */)
2321       Если (PlatformIndex == FirstSessionPlatformIndex && CookResult == ECookResult::Succeeded)
2323         Вызывает COOK_STAT(++DetailedCookStats::NumPackagesIncrementallySkipped)
2325       Если ((GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators) && !bReportedInstigator)
2327         Записывает в bReportedInstigator значение true
2328         Вызывает UE_LOGF(LogCook, Display, "Incrementally Skipped %ls, Instigator: { %ls }", *WriteToString<256>(PackageData->GetPackageName()), *PackageData->GetInstigator(EReachability::Runtime).ToString())
2334       Вызывает FEDLCookCheckerThreadState::Get().Add(QueryPlatformData.CookAttachments.ImportsCheckerData, PackageData->GetPackageName())
2336       Объявляет — TConstArrayView<FReplicatedLogData> LogMessages = QueryPlatformData.CookAttachments.LogMessages;
2337       Если (!LogMessages.IsEmpty() && !PackageData->HasReplayedLogMessages())
2339         Вызывает Cluster.COTFS.LogHandler->ReplayLogsFromIncrementallySkipped(PackageData->GetPackageName(), LogMessages)
2341         Вызывает PackageData->SetHasReplayedLogMessages(true)
2344     Иначе
2347       Вызывает PackagePlatformData.SetCommitted(true)
2350     Вызывает Cluster.SetWasMarkedSkipped(*Vertex, true)
2352   Иначе
2354     Если (Cluster.TraversalMarkCookable())
2356       Если (TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper())
2358         Вызывает GenerationHelper->MarkPackageIncrementallySkipped(*PackageData, TargetPlatform, false /* bIncrementallySkipped */)
2361       Если (ParentGenerationHelper)
2363         Вызывает ParentGenerationHelper->MarkPackageIncrementallySkipped(*PackageData, TargetPlatform, false /* bIncrementallySkipped */)
2370 Если (Cluster.bPreQueueBuildDefinitions && !bFoundBuildDefinitions)
2372   Объявляет — FQueryPlatformData& PlatformAgnosticQueryData = Vertex->GetPlatformData()[PlatformAgnosticPlatformIndex];
2374   Если (PlatformAgnosticQueryData.bSchedulerThreadFetchCompleted && PlatformAgnosticQueryData.CookAttachments.Artifacts.IsValid())
2377     Объявляет — const FAssetPackageData* OverrideAssetPackageData = nullptr;
2378     Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper;
2379     Если (!PackageData->IsGenerated())
2381       Записывает в GenerationHelper значение PackageData->GetGenerationHelper()
2383     Иначе
2385       Записывает в GenerationHelper значение Vertex->IsOwnedByCluster() ? PackageData->GetOrFindParentGenerationHelper() : PackageData->GetOrFindParentGenerationHelperNoCache()
2388     Если (PlatformAgnosticQueryData.CookAttachments.Artifacts.HasKeyMatch(nullptr, GenerationHelper.GetReference()))
2390       Вызывает Cluster.BuildDefinitions.AddBuildDefinitionList(PackageName, TargetPlatform, PlatformAgnosticQueryData.CookAttachments.BuildDefinitions.Definitions)
```

<a id="sym-1121294"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2397 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyUnmodified(int32 PlatformIndex,FPackagePlatformData & PackagePlatformData)
```

Передаёт управление PackagePlatformData.SetIncrementallyUnmodified с аргументами true. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2397–2401

```
2400 Вызывает PackagePlatformData.SetIncrementallyUnmodified(true)
```

<a id="sym-1121295"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2403 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified(int32 PlatformIndex,FPackagePlatformData & PackagePlatformData,bool bPreviouslyCooked,EIncrementallyModifiedReason Reason,FIncrementallyModifiedContext & Context)
```

Границы Ctags · строки 2403–2437

```
2407 Объявляет — FQueryPlatformData& ClusterPlatformData = Vertex->GetPlatformData()[PlatformIndex];
2408 Если (!PackagePlatformData.IsIncrementallyUnmodifiedSet())
2410   Записывает в ClusterPlatformData.bIncrementallyModifiedInstigated значение true
2411   Вызывает PackagePlatformData.SetIncrementallyUnmodified(false)
2413   Ветка препроцессора — #if ENABLE_COOK_STATS
2414     Если (PlatformIndex == FirstSessionPlatformIndex && bPreviouslyCooked && Cluster.TraversalMarkCookable())
2416       Объявляет — FTopLevelAssetPath AssetClassPath;
2417       Объявляет — FARFilter PackageNameFilter;
2418       Вызывает PackageNameFilter.PackageNames.Add(PackageData->GetPackageName())
2419       Вызывает Cluster.AssetRegistry.EnumerateAssets(PackageNameFilter, [&AssetClassPath](const FAssetData& AssetData) { AssetClassPath = AssetData.AssetClassPath; return false; })
2425       Операция — ++DetailedCookStats::NumPackagesIncrementallyModifiedByClass.FindOrAdd(AssetClassPath, 0)
2427       Если (Cluster.COTFS.IncrementallyModifiedDiagnostics)
2429         Записывает в Context.PackageData значение PackageData
2430         Записывает в Context.Reason значение Reason
2431         Записывает в Context.AssetClass значение AssetClassPath
2432         Вызывает Cluster.COTFS.IncrementallyModifiedDiagnostics->AddPackage(Context)
```

<a id="sym-1121296"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified::__anona3aed9be0602

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2420 · function

```
UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified::__anona3aed9be0602(const FAssetData& AssetData)
```

Лямбда AST · строки 2420–2423

```
2419 Захват лямбды — [&AssetClassPath]
2421 Записывает в AssetClassPath значение AssetData.AssetClassPath
2422 Возвращает false
```

<a id="sym-1121297"></a>

## UE::Cook::FRequestCluster::AllocateVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2439 · function

```
FRequestCluster::FVertexData * UE::Cook::FRequestCluster::AllocateVertex(FName PackageName,FPackageData * PackageData)
```

AST · строки 2439–2444

```
2443 Возвращает VertexAllocator.NewElement(PackageName, PackageData, GetNumFetchPlatforms())
```

<a id="sym-1121298"></a>

## UE::Cook::FRequestCluster::FVertexData::FVertexData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2446 · function

```
UE::Cook::FRequestCluster::FVertexData::FVertexData(FName InPackageName,UE::Cook::FPackageData * InPackageData,int32 NumFetchPlatforms)
```

Передаёт управление PlatformData.SetNum с аргументами NumFetchPlatforms. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2446–2452

```
2451 Вызывает PlatformData.SetNum(NumFetchPlatforms)
```

<a id="sym-1121299"></a>

## UE::Cook::FRequestCluster::FindOrAddVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2455 · function

```
FRequestCluster::FVertexData & UE::Cook::FRequestCluster::FindOrAddVertex(FName PackageName,FGenerationHelper * ParentGenerationHelper)
```

AST · строки 2455–2490

```
2458 Объявляет — FVertexData*& ExistingVertex = ClusterPackages.FindOrAdd(PackageName);
2459 Если (ExistingVertex)
2461   Возвращает *ExistingVertex
2464 Объявляет — FPackageData* PackageData = nullptr;
2465 Объявляет — TStringBuilder<256> NameBuffer;
2466 Вызывает PackageName.ToString(NameBuffer)
2467 Если (!FPackageName::IsScriptPackage(NameBuffer))
2469   Записывает в PackageData значение COTFS.PackageDatas->TryAddPackageDataByPackageName(PackageName)
2470   Если (!PackageData && ParentGenerationHelper && ICookPackageSplitter::IsUnderGeneratedPackageSubPath(NameBuffer))
2474     Объявляет — const FAssetPackageData* PreviousPackageData = ParentGenerationHelper->GetAssetPackageDataAnyPlatform(PackageName);
2475     Если (PreviousPackageData)
2477       Объявляет — bool bIsMap = PreviousPackageData->Extension == EPackageExtension::Map;
2478       Записывает в PackageData значение COTFS.PackageDatas->TryAddPackageDataByPackageName(PackageName, false /* bRequireExists */, bIsMap)
2480       Если (PackageData)
2482         Вызывает PackageData->SetGenerated(ParentGenerationHelper->GetOwner().GetPackageName())
2488 Записывает в ExistingVertex значение AllocateVertex(PackageName, PackageData)
2489 Возвращает *ExistingVertex
```

<a id="sym-1121300"></a>

## UE::Cook::FRequestCluster::FindOrAddVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2493 · function

```
FRequestCluster::FVertexData & UE::Cook::FRequestCluster::FindOrAddVertex(FPackageData & PackageData)
```

AST · строки 2493–2506

```
2496 Объявляет — FName PackageName = PackageData.GetPackageName();
2497 Объявляет — FVertexData*& ExistingVertex = ClusterPackages.FindOrAdd(PackageName);
2498 Если (ExistingVertex)
2500   Вызывает check(!ExistingVertex->GetPackageData() || ExistingVertex->GetPackageData() == &PackageData)
2501   Возвращает *ExistingVertex
2504 Записывает в ExistingVertex значение AllocateVertex(PackageName, &PackageData)
2505 Возвращает *ExistingVertex
```

<a id="sym-1121301"></a>

## UE::Cook::FRequestCluster::FGraphSearch::AddToVisitVertexQueue

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2508 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::AddToVisitVertexQueue(FVertexData & Vertex)
```

Передаёт управление VisitVertexQueue.Add с аргументами &Vertex. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2508–2511

```
2510 Вызывает VisitVertexQueue.Add(&Vertex)
```

<a id="sym-1121302"></a>

## UE::Cook::FRequestCluster::FGraphSearch::CreateAvailableBatches

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2513 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::CreateAvailableBatches(bool bAllowIncompleteBatch)
```

Границы Ctags · строки 2513–2538

```
2515 Объявляет — constexpr int32 BatchSize = 1000;
2516 Если (PreAsyncQueue.IsEmpty() || (!bAllowIncompleteBatch && PreAsyncQueue.Num() < BatchSize))
2518   Завершает вызов без значения
2521 Объявляет — TArray<FQueryVertexBatch*> NewBatches;
2522 Вызывает NewBatches.Reserve((PreAsyncQueue.Num() + BatchSize - 1) / BatchSize)
2524 Объявляет — FScopeLock ScopeLock(&Lock);
2525 Цикл с условием — while (PreAsyncQueue.Num() >= BatchSize)
2527   Вызывает NewBatches.Add(CreateBatchOfPoppedVertices(BatchSize))
2529 Если (PreAsyncQueue.Num() > 0 && bAllowIncompleteBatch)
2531   Вызывает NewBatches.Add(CreateBatchOfPoppedVertices(PreAsyncQueue.Num()))
2534 Перебор — for (FQueryVertexBatch* NewBatch : NewBatches)
2536   Вызывает NewBatch->Send()
```

<a id="sym-1121303"></a>

## UE::Cook::FRequestCluster::FGraphSearch::AllocateBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2540 · function

```
FRequestCluster::FQueryVertexBatch * UE::Cook::FRequestCluster::FGraphSearch::AllocateBatch()
```

Возвращает результат BatchAllocator.NewElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2540–2546

```
2545 Возвращает BatchAllocator.NewElement(*this)
```

<a id="sym-1121304"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FreeBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2548 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::FreeBatch(FQueryVertexBatch * Batch)
```

Границы Ctags · строки 2548–2553

```
2551 Вызывает Batch->Reset()
2552 Вызывает BatchAllocator.Free(Batch)
```

<a id="sym-1121305"></a>

## UE::Cook::FRequestCluster::FGraphSearch::CreateBatchOfPoppedVertices

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2555 · function

```
FRequestCluster::FQueryVertexBatch * UE::Cook::FRequestCluster::FGraphSearch::CreateBatchOfPoppedVertices(int32 BatchSize)
```

Границы Ctags · строки 2555–2574

```
2558 Вызывает check(BatchSize <= PreAsyncQueue.Num())
2559 Объявляет — FQueryVertexBatch* BatchData = AllocateBatch();
2560 Вызывает BatchData->Vertices.Reserve(BatchSize)
2561 Цикл — for (int32 BatchIndex = 0; BatchIndex < BatchSize; ++BatchIndex)
2563   Объявляет — FVertexData* Vertex = PreAsyncQueue.PopFrontValue();
2564   Объявляет — FVertexData*& ExistingVert = BatchData->Vertices.FindOrAdd(Vertex->GetPackageName());
2566   Вызывает check(!ExistingVert || ExistingVert == Vertex)
2570   Записывает в ExistingVert значение Vertex
2572 Вызывает AsyncQueueBatches.Add(BatchData)
2573 Возвращает BatchData
```

<a id="sym-1121306"></a>

## UE::Cook::FRequestCluster::FGraphSearch::OnBatchCompleted

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2576 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::OnBatchCompleted(FQueryVertexBatch * Batch)
```

Границы Ctags · строки 2576–2582

```
2578 Объявляет — FScopeLock ScopeLock(&Lock);
2579 Вызывает AsyncQueueBatches.Remove(Batch)
2580 Вызывает FreeBatch(Batch)
2581 Вызывает AsyncResultsReadyEvent->Trigger()
```

<a id="sym-1121307"></a>

## UE::Cook::FRequestCluster::FGraphSearch::KickVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2584 · function

```
void UE::Cook::FRequestCluster::FGraphSearch::KickVertex(FVertexData * Vertex)
```

Границы Ctags · строки 2584–2593

```
2591 Вызывает AsyncQueueResults.Enqueue(Vertex)
2592 Вызывает AsyncResultsReadyEvent->Trigger()
```

<a id="sym-1121308"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::FQueryVertexBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2595 · function

```
UE::Cook::FRequestCluster::FQueryVertexBatch::FQueryVertexBatch(FGraphSearch & InGraphSearch)
```

Границы Ctags · строки 2595–2599

```
2598 Вызывает PlatformDatas.SetNum(InGraphSearch.FetchPlatforms.Num())
```

<a id="sym-1121309"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::Reset

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2601 · function

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::Reset()
```

Границы Ctags · строки 2601–2608

```
2603 Перебор — for (FPlatformData& PlatformData : PlatformDatas)
2605   Вызывает PlatformData.PackageIds.Reset()
2607 Вызывает Vertices.Reset()
```

<a id="sym-1121310"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::Send

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2610 · function

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::Send()
```

Границы Ctags · строки 2610–2704

```
2612 Объявляет — int32 NumAddedRequests = 0;
2613 Перебор — for (const TPair<FName, FVertexData*>& Pair : Vertices)
2615   Объявляет — FVertexData* Vertex = Pair.Value;
2616   Объявляет — bool bAnyRequested = false;
2617   Объявляет — bool bAllHaveAlreadyCompletedFetch = false;
2618   Цикл — for (int32 PlatformIndex = 0; PlatformIndex < PlatformDatas.Num(); ++PlatformIndex)
2621     Объявляет — FQueryPlatformData& PlatformData = Vertex->GetPlatformData()[PlatformIndex];
2622     Если (!PlatformData.bSchedulerThreadFetchCompleted)
2624       Записывает в bAllHaveAlreadyCompletedFetch значение false
2625       Объявляет — EAsyncQueryStatus ExpectedStatus = EAsyncQueryStatus::SchedulerRequested;
2626       Если (PlatformData.CompareExchangeAsyncQueryStatus(ExpectedStatus, EAsyncQueryStatus::AsyncRequested))
2629         Объявляет — FFetchPlatformData& FetchPlatformData = ThreadSafeOnlyVars.FetchPlatforms[PlatformIndex];
2630         Объявляет — EWhereCooked WhereCooked = EWhereCooked::ThisSession;
2631         Если (FetchPlatformData.Platform)
2633           Объявляет — FPackagePlatformData& PackagePlatformData = Vertex->GetPackageData()->FindOrAddPlatformData(FetchPlatformData.Platform);
2634           Записывает в WhereCooked значение PackagePlatformData.GetWhereCooked()
2637         Вызывает PlatformDatas[PlatformIndex].PackageIds.Add(FPackageIncrementalCookId{ Pair.Key, WhereCooked })
2638         Операция — ++NumAddedRequests
2642   Если (bAllHaveAlreadyCompletedFetch)
2649     Вызывает ThreadSafeOnlyVars.KickVertex(Vertex)
2652 Если (NumAddedRequests == 0)
2655   Вызывает ThreadSafeOnlyVars.OnBatchCompleted(this)
2657   Завершает вызов без значения
2660 Вызывает NumPendingRequests.store(NumAddedRequests, std::memory_order_release)
2662 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < PlatformDatas.Num(); ++PlatformIndex)
2664   Объявляет — FPlatformData& PlatformData = PlatformDatas[PlatformIndex];
2665   Если (PlatformData.PackageIds.IsEmpty())
2667     Переходит к следующей итерации — continue;
2669   Объявляет — FFetchPlatformData& FetchPlatformData = ThreadSafeOnlyVars.FetchPlatforms[PlatformIndex];
2671   Если (ThreadSafeOnlyVars.Cluster.IsIncrementalCook() // Only FetchCookAttachments if our cookmode supports it. // Otherwise keep them all empty && !FetchPlatformData.bIsPlatformAgnosticPlatform // The PlatformAgnosticPlatform has no stored // CookAttachments; always use empty && !FetchPlatformData.bIsCookerLoadingPlatform // The CookerLoadingPlatform has no stored CookAttachments; // always use empty )
2679     Объявляет — TFunction<void(FName PackageName, FIncrementalCookAttachments&& Result)> Callback = [this, PlatformIndex](FName PackageName, FIncrementalCookAttachments&& Attachments) { RecordCacheResults(PackageName, PlatformIndex, MoveTemp(Attachments)); };
2684     Вызывает FIncrementalCookAttachments::Fetch(PlatformData.PackageIds, FetchPlatformData.Platform, FetchPlatformData.Writer, MoveTemp(Callback))
2687   Иначе
2694     Объявляет — int32 NumPackages = PlatformData.PackageIds.Num();
2695     Объявляет — FPackageIncrementalCookId* PackageIdsData = PlatformData.PackageIds.GetData();
2696     Цикл — for (int32 PackageNameIndex = 0; PackageNameIndex < NumPackages; ++PackageNameIndex)
2698       Объявляет — const FPackageIncrementalCookId& PackageId = PackageIdsData[PackageNameIndex];
2699       Объявляет — FIncrementalCookAttachments Attachments;
2700       Вызывает RecordCacheResults(PackageId.PackageName, PlatformIndex, MoveTemp(Attachments))
```

<a id="sym-1121311"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::Send::__anona3aed9be0702

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2681 · function

```
UE::Cook::FRequestCluster::FQueryVertexBatch::Send::__anona3aed9be0702(FName PackageName, FIncrementalCookAttachments&& Attachments)
```

Лямбда AST · строки 2681–2683

```
2680 Захват лямбды — [this, PlatformIndex]
2682 Вызывает RecordCacheResults(PackageName, PlatformIndex, MoveTemp(Attachments))
```

<a id="sym-1121312"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::RecordCacheResults

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2706 · function

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::RecordCacheResults(FName PackageName,int32 PlatformIndex,FIncrementalCookAttachments && CookAttachments)
```

Границы Ctags · строки 2706–2750

```
2709 Объявляет — FVertexData* Vertex = Vertices.FindChecked(PackageName);
2710 Объявляет — FQueryPlatformData& PlatformData = Vertex->GetPlatformData()[PlatformIndex];
2711 Записывает в PlatformData.CookAttachments значение MoveTemp(CookAttachments)
2713 Объявляет — EAsyncQueryStatus Expected = EAsyncQueryStatus::AsyncRequested;
2714 Если (PlatformData.CompareExchangeAsyncQueryStatus(Expected, EAsyncQueryStatus::Complete))
2723   Объявляет — bool bAllPlatformsComplete = true;
2724   Объявляет — int32 LocalNumFetchPlatforms = ThreadSafeOnlyVars.Cluster.GetNumFetchPlatforms();
2725   Цикл — for (int32 OtherPlatformIndex = 0; OtherPlatformIndex < LocalNumFetchPlatforms; ++OtherPlatformIndex)
2727     Если (OtherPlatformIndex == PlatformIndex)
2729       Переходит к следующей итерации — continue;
2731     Объявляет — FQueryPlatformData& OtherPlatformData = Vertex->GetPlatformData()[OtherPlatformIndex];
2732     Объявляет — EAsyncQueryStatus OtherStatus = OtherPlatformData.GetAsyncQueryStatus();
2733     Если (EAsyncQueryStatus::AsyncRequested <= OtherStatus && OtherStatus < EAsyncQueryStatus::Complete)
2735       Записывает в bAllPlatformsComplete значение false
2736       Выходит из ближайшего цикла или switch — break;
2739   Если (bAllPlatformsComplete)
2741     Вызывает ThreadSafeOnlyVars.KickVertex(Vertex)
2745 Если (NumPendingRequests.fetch_sub(1, std::memory_order_relaxed) == 1)
2747   Вызывает ThreadSafeOnlyVars.OnBatchCompleted(this)
```

<a id="sym-1121313"></a>

## UE::Cook::FRequestCluster::FGraphSearch::GetGraphEdges

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2752 · function

```
TMap<FPackageData *,TArray<FPackageData * >> & UE::Cook::FRequestCluster::FGraphSearch::GetGraphEdges()
```

Границы Ctags · строки 2752–2755

```
2754 Возвращает GraphEdges
```

<a id="sym-1121314"></a>

## UE::Cook::FRequestCluster::IsIncrementalCook

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2757 · function

```
bool UE::Cook::FRequestCluster::IsIncrementalCook() const
```

AST · строки 2757–2760

```
2759 Возвращает bAllowIncrementalResults && !COTFS.bLegacyBuildDependencies
```

<a id="sym-1121315"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2762 · function

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * Platform,const FPackageData & PackageData,UCookOnTheFlyServer & COTFS,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

AST · строки 2762–2773

```
2765 Объявляет — FString LocalDLCPath;
2766 Если (COTFS.CookByTheBookOptions->bErrorOnEngineContentUse)
2768   Записывает в LocalDLCPath значение FPaths::Combine(*COTFS.GetBaseDirectoryForDLC(), TEXT("Content"))
2769   Вызывает FPaths::MakeStandardFilename(LocalDLCPath)
2772 Вызывает IsRequestCookable(Platform, PackageData, COTFS, LocalDLCPath, OutReason, bOutCookable, bOutExplorable)
```

<a id="sym-1121316"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2775 · function

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * Platform,const FPackageData & PackageData,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

Возвращает результат IsRequestCookable с аргументами Platform, PackageData, COTFS, DLCPath, OutReason, bOutCookable, bOutExplorable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2775–2780

```
2778 Возвращает IsRequestCookable(Platform, PackageData, COTFS, DLCPath, OutReason, bOutCookable, bOutExplorable)
```

<a id="sym-1121317"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2782 · function

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * Platform,const FPackageData & PackageData,UCookOnTheFlyServer & InCOTFS,FStringView InDLCPath,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

AST с фрагментами · строки 2782–2962

```
2787 Вызывает check(Platform != CookerLoadingPlatformKey)
2788 Объявляет — FName PackageName = PackageData.GetPackageName();
2790 Объявляет — TStringBuilder<256> NameBuffer;
2794 Вызывает PackageName.ToString(NameBuffer)
2795 Если (FPackageName::IsScriptPackage(NameBuffer))
2797   Записывает в OutReason значение ESuppressCookReason::ScriptPackage
2798   Записывает в bOutCookable значение false
2799   Записывает в bOutExplorable значение false
2800   Завершает вызов без значения
2803 Объявляет — const FPackagePlatformData* PlatformData = PackageData.FindPlatformData(Platform);
2804 Объявляет — bool bExplorableOverride = PlatformData ? PlatformData->IsExplorableOverride() : false;
2805 Операция — ON_SCOPE_EXIT { bOutExplorable = bOutExplorable | bExplorableOverride; }
2810 Объявляет — FName FileName = PackageData.GetFileName();
2812 Если (InCOTFS.CookByTheBookOptions->bDlcPluginOnly && !InDLCPath.IsEmpty())
2814   Вызывает FileName.ToString(NameBuffer)
2815   Если (!FStringView(NameBuffer).StartsWith(InDLCPath))
2817     Записывает в OutReason значение ESuppressCookReason::NotInCurrentPlugin
2818     Записывает в bOutCookable значение false
2819     Записывает в bOutExplorable значение false
2820     Завершает вызов без значения
2824 Если (InCOTFS.PackageTracker->NeverCookPackageList.Contains(PackageName))
2826   Если (INDEX_NONE != UE::String::FindFirst(NameBuffer, ULevel::GetExternalActorsFolderName(), ESearchCase::IgnoreCase) || INDEX_NONE != UE::String::FindFirst(NameBuffer, FPackagePath::GetExternalObjectsFolderName(), ESearchCase::IgnoreCase))
2833     Записывает в OutReason значение ESuppressCookReason::NeverCook
2834     Записывает в bOutCookable значение false
2842     Записывает в bOutExplorable значение false
2844   Иначе
2846     Вызывает UE_LOGF(LogCook, Verbose, "Package %ls is referenced but is in the never cook package list, discarding request", *NameBuffer)
2849     Записывает в OutReason значение ESuppressCookReason::NeverCook
2850     Записывает в bOutCookable значение false
2851     Записывает в bOutExplorable значение false
2853   Завершает вызов без значения
2856 Если (InCOTFS.CookByTheBookOptions->bErrorOnEngineContentUse && !InDLCPath.IsEmpty())
2858   Вызывает FileName.ToString(NameBuffer)
2859   Если (!FStringView(NameBuffer).StartsWith(InDLCPath))
2866     Объявляет — TArray<FAssetData> Assets;
2867     Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(PackageName, Assets, true /* bIncludeOnlyOnDiskAssets */)
2869     Объявляет — bool bEditorOnly = !Assets.IsEmpty() && Algo::AllOf(Assets, [](const FAssetData& Asset) { return Asset.IsRedirector(); });
2875     Если (!bEditorOnly)
2877       Объявляет — bool bIsReferenceAnError = true;
2878       Объявляет — const UPackage* UnrealPackage = FindPackage(NULL, *PackageData.GetPackageName().ToString());
2879       Если (UnrealPackage && UnrealPackage->HasAnyPackageFlags(PKG_RuntimeGenerated))
2881         Записывает в bIsReferenceAnError значение false
2883       Если (bIsReferenceAnError)
2885         Записывает в bIsReferenceAnError значение !PackageData.HasCookedPlatform(Platform, true /* bIncludeFailed */) && !InCOTFS.CookByTheBookOptions->bAllowUncookedAssetReferences
2887       Если (bIsReferenceAnError)
2889         Вызывает UE_LOGF(LogCook, Error, "Uncooked Engine or Game content %ls is being referenced by DLC!", *NameBuffer)
2891       Записывает в OutReason значение ESuppressCookReason::NotInCurrentPlugin
2892       Записывает в bOutCookable значение false
2893       Записывает в bOutExplorable значение false
2894       Завершает вызов без значения
2901 Записывает в bOutExplorable значение true
2902 Если (InCOTFS.bCookFilter)
2904   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
2905   Объявляет — FName PackageNameToTest = PackageName;
2906   Если (PackageData.IsGenerated())
2908     Объявляет — FName ParentName = PackageData.GetParentGenerator();
2909     Объявляет — FPackageData* ParentData = InCOTFS.PackageDatas->FindPackageDataByPackageName(ParentName);
2910     Если (ParentData)
2912       Записывает в PackageNameToTest значение ParentName
2916   Если (!InCOTFS.CookFilterIncludedClasses.IsEmpty())
2918     Объявляет — TOptional<FAssetPackageData> AssetData = AssetRegistry.GetAssetPackageDataCopy(PackageNameToTest);
2919     Объявляет — bool bIncluded = false;
2920     Если (AssetData)
2922       Перебор — for (FName ClassName : AssetData->ImportedClasses)
2924         Если (InCOTFS.CookFilterIncludedClasses.Contains(ClassName))
2926           Записывает в bIncluded значение true
2927           Выходит из ближайшего цикла или switch — break;
2931     Если (!bIncluded)
2933       Записывает в OutReason значение ESuppressCookReason::CookFilter
2934       Записывает в bOutCookable значение false
2935       Завершает вызов без значения
2938   Если (!InCOTFS.CookFilterIncludedAssetClasses.IsEmpty())
2940     Объявляет — TArray<FAssetData> AssetDatas;
2941     Вызывает AssetRegistry.GetAssetsByPackageName(PackageNameToTest, AssetDatas, true /* bIncludeOnlyDiskAssets */)
2942     Объявляет — bool bIncluded = false;
2943     Перебор — for (FAssetData& AssetData : AssetDatas)
2945       Если (InCOTFS.CookFilterIncludedAssetClasses.Contains(FName(*AssetData.AssetClassPath.ToString())))
2947         Записывает в bIncluded значение true
2948         Выходит из ближайшего цикла или switch — break;
2951     Если (!bIncluded)
2953       Записывает в OutReason значение ESuppressCookReason::CookFilter
2954       Записывает в bOutCookable значение false
2955       Завершает вызов без значения
2960 Записывает в OutReason значение ESuppressCookReason::NotSuppressed
2961 Записывает в bOutCookable значение true
```

<a id="sym-1121318"></a>

## UE::Cook::FRequestCluster::IsRequestCookable::__anona3aed9be0802

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2871 · function

```
UE::Cook::FRequestCluster::IsRequestCookable::__anona3aed9be0802(const FAssetData& Asset)
```

Лямбда AST · строки 2871–2873

```
2870 Захват лямбды — []
2872 Возвращает Asset.IsRedirector()
```

<a id="sym-1121319"></a>

## UE::Cook::FRequestCluster::GetLocalizationReferences

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2964 · function

```
TConstArrayView<FName> UE::Cook::FRequestCluster::GetLocalizationReferences(FName PackageName,UCookOnTheFlyServer & InCOTFS)
```

AST · строки 2964–2975

```
2966 Если (!FPackageName::IsLocalizedPackage(WriteToString<256>(PackageName)))
2968   Объявляет — TArray<FName>* Result = InCOTFS.CookByTheBookOptions->SourceToLocalizedPackageVariants.Find(PackageName);
2969   Если (Result)
2971     Возвращает TConstArrayView<FName>(*Result)
2974 Возвращает TConstArrayView<FName>()
```

<a id="sym-1121320"></a>

## UE::Cook::FRequestCluster::GetAssetManagerReferences

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2977 · function

```
TArray<FName> UE::Cook::FRequestCluster::GetAssetManagerReferences(FName PackageName)
```

AST · строки 2977–2982

```
2979 Объявляет — TArray<FName> Results;
2980 Вызывает UAssetManager::Get().ModifyCookReferences(PackageName, Results)
2981 Возвращает Results
```

<a id="sym-1121321"></a>

## UE::Cook::ArrayShuffle

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2985 · function

```
void UE::Cook::ArrayShuffle(TArray<T> & Array)
```

AST · строки 2985–2993

```
2988 Объявляет — int32 N = Array.Num();
2989 Цикл — for (int32 I = 0; I < N; ++I)
2991   Вызывает Array.Swap(I, FMath::RandRange(I, N - 1))
```

<a id="sym-1121322"></a>

## UE::Cook::FindRootsFromLeafToRootOrderList

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 2996 · function

```
TArray<T> UE::Cook::FindRootsFromLeafToRootOrderList(TConstArrayView<T> LeafToRootOrder,const TMap<T,TArray<T>> & Edges,const TSet<T> & ValidVertices)
```

AST · строки 2996–3068

```
3004 Объявляет — TArray<T> Roots;
3005 Объявляет — TSet<T> Visited;
3006 Вызывает Visited.Reserve(LeafToRootOrder.Num())
3007 Операция — struct FVisitEntry { T Vertex; const TArray<T>* Edges; int32 NextEdge; void Set(T V, const TMap<T, TArray<T>>& AllEdges) { Vertex = V; Edges = AllEdges.Find(V); NextEdge = 0; } }
3019 Объявляет — TArray<FVisitEntry> DFSStack;
3020 Объявляет — int32 StackNum = 0;
3021 Объявляет — auto Push = [&DFSStack, &Edges, &StackNum](T Vertex) { while (DFSStack.Num() <= StackNum) { DFSStack.Emplace(); } DFSStack[StackNum++].Set(Vertex, Edges); };
3029 Объявляет — auto Pop = [&StackNum]() { --StackNum; };
3034 Перебор — for (T Root : ReverseIterate(LeafToRootOrder))
3036   Объявляет — bool bAlreadyExists;
3037   Вызывает Visited.Add(Root, &bAlreadyExists)
3038   Если (bAlreadyExists)
3040     Переходит к следующей итерации — continue;
3042   Вызывает Roots.Add(Root)
3044   Вызывает Push(Root)
3045   Вызывает check(StackNum == 1)
3046   Цикл с условием — while (StackNum > 0)
3048     Объявляет — FVisitEntry& Entry = DFSStack[StackNum - 1];
3049     Объявляет — bool bPushed = false;
3050     Цикл с условием — while (Entry.Edges && Entry.NextEdge < Entry.Edges->Num())
3052       Объявляет — T Target = (*Entry.Edges)[Entry.NextEdge++];
3053       Вызывает Visited.Add(Target, &bAlreadyExists)
3054       Если (!bAlreadyExists && ValidVertices.Contains(Target))
3056         Вызывает Push(Target)
3057         Записывает в bPushed значение true
3058         Выходит из ближайшего цикла или switch — break;
3061     Если (!bPushed)
3063       Вызывает Pop()
3067 Возвращает Roots
```

<a id="sym-1121323"></a>

## UE::Cook::FindRootsFromLeafToRootOrderList::FVisitEntry::Set

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 3012 · function

```
void UE::Cook::FindRootsFromLeafToRootOrderList::FVisitEntry::Set(T V,const TMap<T,TArray<T>> & AllEdges)
```

AST · строки 3012–3017

```
3014 Записывает в Vertex значение V
3015 Записывает в Edges значение AllEdges.Find(V)
3016 Записывает в NextEdge значение 0
```

<a id="sym-1121324"></a>

## UE::Cook::FindRootsFromLeafToRootOrderList::__anona3aed9be0902

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 3022 · function

```
UE::Cook::FindRootsFromLeafToRootOrderList::__anona3aed9be0902(T Vertex)
```

Лямбда AST · строки 3022–3028

```
3021 Захват лямбды — [&DFSStack, &Edges, &StackNum]
3023 Цикл с условием — while (DFSStack.Num() <= StackNum)
3025   Вызывает DFSStack.Emplace()
3027 Вызывает DFSStack[StackNum++].Set(Vertex, Edges)
```

<a id="sym-1121325"></a>

## UE::Cook::FindRootsFromLeafToRootOrderList::__anona3aed9be0a02

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.cpp, строка 3030 · function

```
UE::Cook::FindRootsFromLeafToRootOrderList::__anona3aed9be0a02()
```

Лямбда AST · строки 3030–3032

```
3029 Захват лямбды — [&StackNum]
3031 Операция — --StackNum
```

<a id="sym-1121326"></a>

## UE::Cook::FRequestCluster::~FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 55 · prototype

```
UE::Cook::FRequestCluster::~FRequestCluster()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121237)

<a id="sym-1121327"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 56 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & COTFS,TArray<FFilePlatformRequest> && InRequests)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121239)

<a id="sym-1121328"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 57 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & COTFS,TPackageDataMap<ESuppressCookReason> && InRequests,EReachability InExploreReachability)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121240)

<a id="sym-1121329"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 58 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & COTFS,TRingBuffer<FDiscoveryQueueElement> & DiscoveryQueue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121241)

<a id="sym-1121330"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 59 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(FRequestCluster &&)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121331"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 60 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(const FRequestCluster &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1121332"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 65 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & COTFS,EBuildDependencyQueueConstructorType,TRingBuffer<FPackageData * > & BuildDependencyDiscoveryQueue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121242)

<a id="sym-1121333"></a>

## UE::Cook::FRequestCluster::Process

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 72 · prototype

```
void UE::Cook::FRequestCluster::Process(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121246)

Комментарий исходника

```
Calculate the information needed to create a PackageData, and transitive search dependencies for all requests.
Called repeatedly (due to timeslicing) until bOutComplete is set to true.
```

<a id="sym-1121334"></a>

## UE::Cook::FRequestCluster::NeedsProcessing

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 75 · prototype

```
bool UE::Cook::FRequestCluster::NeedsProcessing() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121454)

Комментарий исходника

```
Return whether the cluster found work to do after construction and needs to be processed.
```

<a id="sym-1121335"></a>

## UE::Cook::FRequestCluster::NumPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 78 · prototype

```
int32 UE::Cook::FRequestCluster::NumPackageDatas() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121455)

Комментарий исходника

```
PackageData container interface: return the number of PackageDatas owned by this container.
```

<a id="sym-1121336"></a>

## UE::Cook::FRequestCluster::RemovePackageData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 80 · prototype

```
void UE::Cook::FRequestCluster::RemovePackageData(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121254)

Комментарий исходника

```
PackageData container interface: remove the PackageData from this container.
```

<a id="sym-1121337"></a>

## UE::Cook::FRequestCluster::OnNewReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 81 · prototype

```
void UE::Cook::FRequestCluster::OnNewReachablePlatforms(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121255)

<a id="sym-1121338"></a>

## UE::Cook::FRequestCluster::OnBeforePlatformAddedToSession

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 82 · prototype

```
void UE::Cook::FRequestCluster::OnBeforePlatformAddedToSession(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121256)

<a id="sym-1121339"></a>

## UE::Cook::FRequestCluster::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 83 · prototype

```
void UE::Cook::FRequestCluster::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121257)

<a id="sym-1121340"></a>

## UE::Cook::FRequestCluster::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 84 · prototype

```
void UE::Cook::FRequestCluster::RemapTargetPlatforms(TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121258)

<a id="sym-1121341"></a>

## UE::Cook::FRequestCluster::Contains

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 87 · prototype

```
bool UE::Cook::FRequestCluster::Contains(FPackageData * PackageData) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121259)

Комментарий исходника

```
PackageData container interface: whether the PackageData is owned by this container.
```

<a id="sym-1121342"></a>

## UE::Cook::FRequestCluster::ClearAndDetachOwnedPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 94 · prototype

```
void UE::Cook::FRequestCluster::ClearAndDetachOwnedPackageDatas(TArray<FPackageData * > & OutRequestsToLoad,TArray<TPair<FPackageData *,ESuppressCookReason>> & OutRequestsToDemote,TMap<FPackageData *,TArray<FPackageData * >> & OutRequestGraph)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121260)

Комментарий исходника

```
Remove all PackageDatas owned by this container and return them.
OutRequestsToLoad is the set of PackageDatas sorted by leaf to root load order.
OutRequestToDemote is the set of Packages that are uncookable or have already been cooked.
If called before Process sets bOutComplete=true, all packages are put in OutRequestToLoad and are unsorted.
```

<a id="sym-1121343"></a>

## UE::Cook::FRequestCluster::GetPackagesToMarkNotInProgress

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 101 · prototype

```
int32 UE::Cook::FRequestCluster::GetPackagesToMarkNotInProgress() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121456)

Комментарий исходника

```
Report packages that are in request state and assigned to this Cluster, but that should not be counted as in
progress for progress displays because this cluster has marked them as already cooked or as to be demoted.
```

<a id="sym-1121344"></a>

## UE::Cook::FRequestCluster::GetLocalizationReferences

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 103 · prototype

```
TConstArrayView<FName> UE::Cook::FRequestCluster::GetLocalizationReferences(FName PackageName,UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121319)

<a id="sym-1121345"></a>

## UE::Cook::FRequestCluster::GetAssetManagerReferences

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 104 · prototype

```
TArray<FName> UE::Cook::FRequestCluster::GetAssetManagerReferences(FName PackageName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121320)

<a id="sym-1121346"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 105 · prototype

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * TargetPlatform,const FPackageData & PackageData,UCookOnTheFlyServer & COTFS,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121315)

<a id="sym-1121347"></a>

## UE::Cook::FRequestCluster::FQueryPlatformData::GetAsyncQueryStatus

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 130 · prototype

```
EAsyncQueryStatus UE::Cook::FRequestCluster::FQueryPlatformData::GetAsyncQueryStatus()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121452)

<a id="sym-1121348"></a>

## UE::Cook::FRequestCluster::FQueryPlatformData::CompareExchangeAsyncQueryStatus

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 131 · prototype

```
bool UE::Cook::FRequestCluster::FQueryPlatformData::CompareExchangeAsyncQueryStatus(EAsyncQueryStatus & Expected,EAsyncQueryStatus Desired)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121453)

<a id="sym-1121349"></a>

## UE::Cook::FRequestCluster::FVertexData::FVertexData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 160 · prototype

```
UE::Cook::FRequestCluster::FVertexData::FVertexData(FName InPackageName,UE::Cook::FPackageData * InPackageData,int32 NumFetchPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121298)

Комментарий исходника

```
Constructor and initialization that occurs before async work on the vertex is possible
```

<a id="sym-1121350"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 166 · prototype

```
FName UE::Cook::FRequestCluster::FVertexData::GetPackageName() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121432)

<a id="sym-1121351"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 174 · prototype

```
TArrayView<FQueryPlatformData> UE::Cook::FRequestCluster::FVertexData::GetPlatformData()
```

Комментарий исходника

```
Settings and Results for each of the GraphSearch's FetchPlatforms. Element n corresponds to FetchPlatform n.
```

<a id="sym-1121352"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 180 · prototype

```
FPackageData * UE::Cook::FRequestCluster::FVertexData::GetPackageData() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121434)

<a id="sym-1121353"></a>

## UE::Cook::FRequestCluster::FVertexData::GetIncrementallyModifiedListeners

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 181 · prototype

```
TArray<FVertexData * > & UE::Cook::FRequestCluster::FVertexData::GetIncrementallyModifiedListeners()
```

Реализация для этой записи пока не установлена.

<a id="sym-1121354"></a>

## UE::Cook::FRequestCluster::FVertexData::GetUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 182 · prototype

```
TSet<FVertexData * > UE::Cook::FRequestCluster::FVertexData::GetUnreadyDependencies()
```

Реализация для этой записи пока не установлена.

<a id="sym-1121355"></a>

## UE::Cook::FRequestCluster::FVertexData::IsOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 189 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::IsOwnedByCluster() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121437)

Комментарий исходника

```
Whether the package is owned by this cluster and the cluster should decide its next state.
BuildDependency packages are the example where this is not true; they are tracked by the cluster to decide
skippability of other packages but are not in the cluster and might be idle or in another state.
```

<a id="sym-1121356"></a>

## UE::Cook::FRequestCluster::FVertexData::SetOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 190 · prototype

```
void UE::Cook::FRequestCluster::FVertexData::SetOwnedByCluster(bool bOwned)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121438)

<a id="sym-1121357"></a>

## UE::Cook::FRequestCluster::FVertexData::HasBeenPulledIntoCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 196 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::HasBeenPulledIntoCluster() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121439)

Комментарий исходника

```
Whether the package has already been pulled into the cluster once. If there is access from multiple
clusters this can be true even if GetOwnedByCluster is false.
```

<a id="sym-1121358"></a>

## UE::Cook::FRequestCluster::FVertexData::GetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 199 · prototype

```
ESuppressCookReason UE::Cook::FRequestCluster::FVertexData::GetSuppressReason() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121440)

Комментарий исходника

```
The package's SuppressCookReason, either NotSuppressed or a reason it was suppressed.
```

<a id="sym-1121359"></a>

## UE::Cook::FRequestCluster::FVertexData::SetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 200 · prototype

```
void UE::Cook::FRequestCluster::FVertexData::SetSuppressReason(ESuppressCookReason Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121441)

<a id="sym-1121360"></a>

## UE::Cook::FRequestCluster::FVertexData::IsAnyCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 203 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::IsAnyCookable() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121442)

Комментарий исходника

```
Whether the package has been marked cookable by any platform.
```

<a id="sym-1121361"></a>

## UE::Cook::FRequestCluster::FVertexData::SetAnyCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 204 · prototype

```
void UE::Cook::FRequestCluster::FVertexData::SetAnyCookable(bool bInCookable)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121443)

<a id="sym-1121362"></a>

## UE::Cook::FRequestCluster::FVertexData::IsWaitingOnUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 210 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::IsWaitingOnUnreadyDependencies() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121444)

Комментарий исходника

```
Whether the vertex has already checked its dependencies once for skippability, but found some dependencies
that need to be evaluated before it can decide, and is now waiting for their evaluation to complete.
```

<a id="sym-1121363"></a>

## UE::Cook::FRequestCluster::FVertexData::SetWaitingOnUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 211 · prototype

```
void UE::Cook::FRequestCluster::FVertexData::SetWaitingOnUnreadyDependencies(bool bWaiting)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121445)

<a id="sym-1121364"></a>

## UE::Cook::FRequestCluster::FVertexData::WasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 214 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::WasMarkedSkipped() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121446)

Комментарий исходника

```
Whether the package was marked as committed for any platform by this cluster.
```

<a id="sym-1121365"></a>

## UE::Cook::FRequestCluster::FVertexData::SetWasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 215 · prototype

```
void UE::Cook::FRequestCluster::FVertexData::SetWasMarkedSkipped(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121447)

<a id="sym-1121366"></a>

## UE::Cook::FRequestCluster::FVertexData::IsOwnedButNotInProgress

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 222 · prototype

```
bool UE::Cook::FRequestCluster::FVertexData::IsOwnedButNotInProgress() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121448)

Комментарий исходника

```
Whether this package is owned by the cluster and therefore in progress, but should be subtracted from the
inprogress count because it will be removed from inprogress when the cluster completes.
Used by COTFS when displaying number of PackageDatas in each state.
```

<a id="sym-1121367"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::FQueryVertexBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 256 · prototype

```
UE::Cook::FRequestCluster::FQueryVertexBatch::FQueryVertexBatch(FGraphSearch & InGraphSearch)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121308)

<a id="sym-1121368"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::Reset

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 257 · prototype

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::Reset()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121309)

<a id="sym-1121369"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::Send

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 258 · prototype

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::Send()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121310)

<a id="sym-1121370"></a>

## UE::Cook::FRequestCluster::FQueryVertexBatch::RecordCacheResults

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 260 · prototype

```
void UE::Cook::FRequestCluster::FQueryVertexBatch::RecordCacheResults(FName PackageName,int32 PlatformIndex,FIncrementalCookAttachments && CookAttachments)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121312)

<a id="sym-1121371"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FGraphSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 336 · prototype

```
UE::Cook::FRequestCluster::FGraphSearch::FGraphSearch(FRequestCluster & InCluster)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121264)

<a id="sym-1121372"></a>

## UE::Cook::FRequestCluster::FGraphSearch::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 337 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::Initialize()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121265)

<a id="sym-1121373"></a>

## UE::Cook::FRequestCluster::FGraphSearch::~FGraphSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 338 · prototype

```
UE::Cook::FRequestCluster::FGraphSearch::~FGraphSearch()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121269)

<a id="sym-1121374"></a>

## UE::Cook::FRequestCluster::FGraphSearch::Reset

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 339 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::Reset()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121270)

<a id="sym-1121375"></a>

## UE::Cook::FRequestCluster::FGraphSearch::IsInitialized

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 340 · prototype

```
bool UE::Cook::FRequestCluster::FGraphSearch::IsInitialized() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121449)

<a id="sym-1121376"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitWithoutFetching

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 344 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitWithoutFetching()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121267)

Комментарий исходника

```
Skip the entire GraphSearch and just visit the Cluster's current ClusterPackages.
```

<a id="sym-1121377"></a>

## UE::Cook::FRequestCluster::FGraphSearch::StartSearch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 346 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::StartSearch()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121268)

Комментарий исходника

```
Start a search from the Cluster's current ClusterPackages.
```

<a id="sym-1121378"></a>

## UE::Cook::FRequestCluster::FGraphSearch::IsStarted

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 347 · prototype

```
bool UE::Cook::FRequestCluster::FGraphSearch::IsStarted() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121450)

<a id="sym-1121379"></a>

## UE::Cook::FRequestCluster::FGraphSearch::OnNewReachablePlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 348 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::OnNewReachablePlatforms(FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121271)

<a id="sym-1121380"></a>

## UE::Cook::FRequestCluster::FGraphSearch::TickExploration

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 354 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::TickExploration(bool & bOutDone)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121274)

Комментарий исходника

```
Visit newly reachable PackageDatas, queue a fetch of their dependencies, harvest new reachable PackageDatas
from the results of the fetch.
```

<a id="sym-1121381"></a>

## UE::Cook::FRequestCluster::FGraphSearch::WaitForAsyncQueue

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 356 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::WaitForAsyncQueue(double WaitTimeSeconds)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121273)

Комментарий исходника

```
Sleep (with timeout) until work is available in TickExploration
```

<a id="sym-1121382"></a>

## UE::Cook::FRequestCluster::FGraphSearch::GetGraphEdges

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 362 · prototype

```
TMap<FPackageData *,TArray<FPackageData * >> & UE::Cook::FRequestCluster::FGraphSearch::GetGraphEdges()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121313)

Комментарий исходника

```
Edges in the dependency graph found during graph search.
Only includes PackageDatas that are part of this cluster
```

<a id="sym-1121383"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::FExploreEdgesContext

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 377 · prototype

```
UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::FExploreEdgesContext(FRequestCluster & InCluster,FGraphSearch & InGraphSearch)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121280)

<a id="sym-1121384"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Explore

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 383 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Explore(FVertexData & InVertex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121281)

Комментарий исходника

```
Process the results from async edges fetch and queue the found dependencies-for-visiting. Only does
portions of the work for each FQueryPlatformData that were requested by the flags on the PlatformData.
```

<a id="sym-1121385"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 386 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::Initialize(FVertexData & InVertex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121282)

<a id="sym-1121386"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePlatformsToProcess

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 387 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePlatformsToProcess()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121283)

<a id="sym-1121387"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::TryCalculateIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 388 · prototype

```
bool UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::TryCalculateIncrementallyUnmodified()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121284)

<a id="sym-1121388"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 389 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculatePackageDataDependenciesPlatformAgnostic()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121285)

<a id="sym-1121389"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculateDependenciesAndIncrementallySkippable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 390 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::CalculateDependenciesAndIncrementallySkippable()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121287)

<a id="sym-1121390"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::QueueVisitsOfDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 391 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::QueueVisitsOfDependencies()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121289)

<a id="sym-1121391"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::MarkExploreComplete

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 392 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::MarkExploreComplete()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121290)

<a id="sym-1121392"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependency

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 394 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependency(FName DependencyName,int32 PlatformIndex,EInstigator InstigatorType)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121291)

<a id="sym-1121393"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependencyRange

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 395 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::AddPlatformDependencyRange(TConstArrayView<FName> Range,int32 PlatformIndex,EInstigator InstigatorType)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121292)

<a id="sym-1121394"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformAttachments

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 396 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformAttachments(int32 PlatformIndex,const ITargetPlatform * TargetPlatform,FFetchPlatformData & FetchPlatformData,FPackagePlatformData & PackagePlatformData,FIncrementalCookAttachments & PlatformAttachments,bool bExploreDependencies)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121293)

<a id="sym-1121395"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformDiscoveredDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 399 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::ProcessPlatformDiscoveredDependencies(int32 PlatformIndex,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121288)

<a id="sym-1121396"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyUnmodified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 401 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyUnmodified(int32 PlatformIndex,FPackagePlatformData & PackagePlatformData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121294)

<a id="sym-1121397"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 402 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FExploreEdgesContext::SetIncrementallyModified(int32 PlatformIndex,FPackagePlatformData & PackagePlatformData,bool bPreviouslyCooked,EIncrementallyModifiedReason Reason,FIncrementallyModifiedContext & Context)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121295)

<a id="sym-1121398"></a>

## UE::Cook::FRequestCluster::FGraphSearch::UpdateDisplay

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 431 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::UpdateDisplay()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121276)

Комментарий исходника

```
Log diagnostic information about the search, e.g. timeout warnings.
```

<a id="sym-1121399"></a>

## UE::Cook::FRequestCluster::FGraphSearch::QueueEdgesFetch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 434 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::QueueEdgesFetch(FVertexData & Vertex,TConstArrayView<int32> PlatformIndexes)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121272)

Комментарий исходника

```
Asynchronously fetch the dependencies and previous incremental results for a vertex
```

<a id="sym-1121400"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 436 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitVertex(FVertexData & Vertex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121277)

Комментарий исходника

```
Calculate and store the vertex's PackageData's cookability for each reachable platform. Kick off edges fetch.
```

<a id="sym-1121401"></a>

## UE::Cook::FRequestCluster::FGraphSearch::VisitVertexForPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 438 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::VisitVertexForPlatform(FVertexData & Vertex,const ITargetPlatform * Platform,EReachability ClusterReachability,FPackagePlatformData & PlatformData,ESuppressCookReason & OutSuppressCookReason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121279)

Комментарий исходника

```
Calculate and store the vertex's PackageData's cookability for the platform.
```

<a id="sym-1121402"></a>

## UE::Cook::FRequestCluster::FGraphSearch::ResolveTransitiveBuildDependencyCycle

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 441 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::ResolveTransitiveBuildDependencyCycle()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121275)

<a id="sym-1121403"></a>

## UE::Cook::FRequestCluster::FGraphSearch::AddToVisitVertexQueue

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 444 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::AddToVisitVertexQueue(FVertexData & Vertex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121301)

Комментарий исходника

```
Queue a vertex for visiting and dependency traversal
```

<a id="sym-1121404"></a>

## UE::Cook::FRequestCluster::FGraphSearch::AllocateBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 448 · prototype

```
FQueryVertexBatch * UE::Cook::FRequestCluster::FGraphSearch::AllocateBatch()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121303)

Комментарий исходника

```
Allocate memory for a new batch; returned batch is not yet constructed.
```

<a id="sym-1121405"></a>

## UE::Cook::FRequestCluster::FGraphSearch::FreeBatch

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 450 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::FreeBatch(FQueryVertexBatch * Batch)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121304)

Комментарий исходника

```
Free an allocated batch.
```

<a id="sym-1121406"></a>

## UE::Cook::FRequestCluster::FGraphSearch::CreateAvailableBatches

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 452 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::CreateAvailableBatches(bool bAllowIncompleteBatch)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121302)

Комментарий исходника

```
Pop vertices from VerticesToRead into batches, if there are enough of them.
```

<a id="sym-1121407"></a>

## UE::Cook::FRequestCluster::FGraphSearch::CreateBatchOfPoppedVertices

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 454 · prototype

```
FQueryVertexBatch * UE::Cook::FRequestCluster::FGraphSearch::CreateBatchOfPoppedVertices(int32 BatchSize)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121305)

Комментарий исходника

```
Pop a single batch vertices from VerticesToRead.
```

<a id="sym-1121408"></a>

## UE::Cook::FRequestCluster::FGraphSearch::OnBatchCompleted

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 458 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::OnBatchCompleted(FQueryVertexBatch * Batch)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121306)

Комментарий исходника

```
Notify process thread of batch completion and deallocate it.
```

<a id="sym-1121409"></a>

## UE::Cook::FRequestCluster::FGraphSearch::KickVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 460 · prototype

```
void UE::Cook::FRequestCluster::FGraphSearch::KickVertex(FVertexData * Vertex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121307)

Комментарий исходника

```
Notify process thread of vertex completion.
```

<a id="sym-1121410"></a>

## UE::Cook::FRequestCluster::FGraphSearch::GetPlatformDataArray

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 462 · prototype

```
TArrayView<FQueryPlatformData> UE::Cook::FRequestCluster::FGraphSearch::GetPlatformDataArray(FVertexData & Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121411"></a>

## UE::Cook::FRequestCluster::FRequestCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 494 · prototype

```
UE::Cook::FRequestCluster::FRequestCluster(UCookOnTheFlyServer & COTFS,EReachability ExploreReachability)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121236)

<a id="sym-1121412"></a>

## UE::Cook::FRequestCluster::EmptyClusterPackages

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 495 · prototype

```
void UE::Cook::FRequestCluster::EmptyClusterPackages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121238)

<a id="sym-1121413"></a>

## UE::Cook::FRequestCluster::ReserveInitialRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 496 · prototype

```
void UE::Cook::FRequestCluster::ReserveInitialRequests(int32 RequestNum)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121248)

<a id="sym-1121414"></a>

## UE::Cook::FRequestCluster::AddVertexCounts

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 501 · prototype

```
void UE::Cook::FRequestCluster::AddVertexCounts(FVertexData & Vertex,int32 Delta)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121249)

Комментарий исходника

```
Track the cluster's count of vertices that depend on the vertex's state. Delta indicates whether the
vertex is being added or removed from the counts.
```

<a id="sym-1121415"></a>

## UE::Cook::FRequestCluster::SetOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 502 · prototype

```
void UE::Cook::FRequestCluster::SetOwnedByCluster(FVertexData & Vertex,bool bOwnedByCluster,bool bNeedsStateChange=true)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121250)

<a id="sym-1121416"></a>

## UE::Cook::FRequestCluster::SetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 503 · prototype

```
void UE::Cook::FRequestCluster::SetSuppressReason(FVertexData & Vertex,ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121251)

<a id="sym-1121417"></a>

## UE::Cook::FRequestCluster::SetWasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 504 · prototype

```
void UE::Cook::FRequestCluster::SetWasMarkedSkipped(FVertexData & Vertex,bool bWasMarkedSkipped)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121252)

<a id="sym-1121418"></a>

## UE::Cook::FRequestCluster::FetchPackageNames

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 505 · prototype

```
void UE::Cook::FRequestCluster::FetchPackageNames(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121247)

<a id="sym-1121419"></a>

## UE::Cook::FRequestCluster::PumpExploration

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 506 · prototype

```
void UE::Cook::FRequestCluster::PumpExploration(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121261)

<a id="sym-1121420"></a>

## UE::Cook::FRequestCluster::StartAsync

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 507 · prototype

```
void UE::Cook::FRequestCluster::StartAsync(const FCookerTimer & CookerTimer,bool & bOutComplete)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121253)

<a id="sym-1121421"></a>

## UE::Cook::FRequestCluster::IsIncrementalCook

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 508 · prototype

```
bool UE::Cook::FRequestCluster::IsIncrementalCook() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121314)

<a id="sym-1121422"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 509 · prototype

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * TargetPlatform,const FPackageData & PackageData,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121316)

<a id="sym-1121423"></a>

## UE::Cook::FRequestCluster::IsRequestCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 511 · prototype

```
void UE::Cook::FRequestCluster::IsRequestCookable(const ITargetPlatform * TargetPlatform,const FPackageData & PackageData,UCookOnTheFlyServer & InCOTFS,FStringView InDLCPath,ESuppressCookReason & OutReason,bool & bOutCookable,bool & bOutExplorable)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121317)

<a id="sym-1121424"></a>

## UE::Cook::FRequestCluster::TraversalExploreRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 518 · prototype

```
bool UE::Cook::FRequestCluster::TraversalExploreRuntimeDependencies()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121243)

Комментарий исходника

```
TraversalTier property: runtime dependencies of visited vertices should be explored and their targets
added to the cluster.
```

<a id="sym-1121425"></a>

## UE::Cook::FRequestCluster::TraversalExploreIncremental

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 522 · prototype

```
bool UE::Cook::FRequestCluster::TraversalExploreIncremental()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121244)

Комментарий исходника

```
TraversalTier property: True if we need to test packages for incrementally skippable, false if we don't.
```

<a id="sym-1121426"></a>

## UE::Cook::FRequestCluster::TraversalMarkCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 527 · prototype

```
bool UE::Cook::FRequestCluster::TraversalMarkCookable()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121245)

Комментарий исходника

```
TraversalTier property: True if we are marking packages as should-be-saved for runtime, false if
we are committing packages just to record CookDependencies instead of saving them for runtime.
```

<a id="sym-1121427"></a>

## UE::Cook::FRequestCluster::GetNumFetchPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 530 · prototype

```
int32 UE::Cook::FRequestCluster::GetNumFetchPlatforms() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121457)

Комментарий исходника

```
Total number of platforms known to the cluster, including the special cases.
```

<a id="sym-1121428"></a>

## UE::Cook::FRequestCluster::GetNumSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 532 · prototype

```
int32 UE::Cook::FRequestCluster::GetNumSessionPlatforms() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121458)

Комментарий исходника

```
Total number of non-special-case platforms known to the cluster.Identical to COTFS's session platforms
```

<a id="sym-1121429"></a>

## UE::Cook::FRequestCluster::FindOrAddVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 535 · prototype

```
FVertexData & UE::Cook::FRequestCluster::FindOrAddVertex(FName PackageName,FGenerationHelper * ParentGenerationHelper=nullptr)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121299)

Комментарий исходника

```
Find or add a Vertex for PackageName. If PackageData is provided, use it, otherwise look it up.
```

<a id="sym-1121430"></a>

## UE::Cook::FRequestCluster::FindOrAddVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 536 · prototype

```
FVertexData & UE::Cook::FRequestCluster::FindOrAddVertex(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121300)

<a id="sym-1121431"></a>

## UE::Cook::FRequestCluster::AllocateVertex

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 538 · prototype

```
FVertexData * UE::Cook::FRequestCluster::AllocateVertex(FName PackageName,FPackageData * PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121297)

Комментарий исходника

```
Batched allocation for vertices.
```

<a id="sym-1121432"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 571 · function

```
FName UE::Cook::FRequestCluster::FVertexData::GetPackageName() const
```

Границы Ctags · строки 571–574

```
573 Возвращает PackageName
```

<a id="sym-1121433"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 576 · function

```
TArrayView<FRequestCluster::FQueryPlatformData> UE::Cook::FRequestCluster::FVertexData::GetPlatformData()
```

Границы Ctags · строки 576–579

```
578 Возвращает PlatformData
```

<a id="sym-1121434"></a>

## UE::Cook::FRequestCluster::FVertexData::GetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 581 · function

```
FPackageData * UE::Cook::FRequestCluster::FVertexData::GetPackageData() const
```

Границы Ctags · строки 581–584

```
583 Возвращает PackageData
```

<a id="sym-1121435"></a>

## UE::Cook::FRequestCluster::FVertexData::GetIncrementallyModifiedListeners

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 586 · function

```
TArray<FRequestCluster::FVertexData * > & UE::Cook::FRequestCluster::FVertexData::GetIncrementallyModifiedListeners()
```

Границы Ctags · строки 586–589

```
588 Возвращает IncrementallyModifiedListeners
```

<a id="sym-1121436"></a>

## UE::Cook::FRequestCluster::FVertexData::GetUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 591 · function

```
TSet<FRequestCluster::FVertexData * > UE::Cook::FRequestCluster::FVertexData::GetUnreadyDependencies()
```

Границы Ctags · строки 591–594

```
593 Возвращает UnreadyDependencies
```

<a id="sym-1121437"></a>

## UE::Cook::FRequestCluster::FVertexData::IsOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 596 · function

```
bool UE::Cook::FRequestCluster::FVertexData::IsOwnedByCluster() const
```

Границы Ctags · строки 596–599

```
598 Возвращает bOwnedByCluster
```

<a id="sym-1121438"></a>

## UE::Cook::FRequestCluster::FVertexData::SetOwnedByCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 601 · function

```
void UE::Cook::FRequestCluster::FVertexData::SetOwnedByCluster(bool bOwned)
```

Границы Ctags · строки 601–605

```
603 Записывает в bOwnedByCluster значение bOwned
604 Обновляет bHasBeenPulledIntoCluster операцией |= с bOwned
```

<a id="sym-1121439"></a>

## UE::Cook::FRequestCluster::FVertexData::HasBeenPulledIntoCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 607 · function

```
bool UE::Cook::FRequestCluster::FVertexData::HasBeenPulledIntoCluster() const
```

Границы Ctags · строки 607–610

```
609 Возвращает bHasBeenPulledIntoCluster
```

<a id="sym-1121440"></a>

## UE::Cook::FRequestCluster::FVertexData::GetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 612 · function

```
ESuppressCookReason UE::Cook::FRequestCluster::FVertexData::GetSuppressReason() const
```

Границы Ctags · строки 612–615

```
614 Возвращает SuppressCookReason
```

<a id="sym-1121441"></a>

## UE::Cook::FRequestCluster::FVertexData::SetSuppressReason

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 617 · function

```
void UE::Cook::FRequestCluster::FVertexData::SetSuppressReason(ESuppressCookReason Value)
```

Выполняет присваивание SuppressCookReason из Value. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 617–620

```
619 Записывает в SuppressCookReason значение Value
```

<a id="sym-1121442"></a>

## UE::Cook::FRequestCluster::FVertexData::IsAnyCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 622 · function

```
bool UE::Cook::FRequestCluster::FVertexData::IsAnyCookable() const
```

Границы Ctags · строки 622–625

```
624 Возвращает bAnyCookable
```

<a id="sym-1121443"></a>

## UE::Cook::FRequestCluster::FVertexData::SetAnyCookable

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 627 · function

```
void UE::Cook::FRequestCluster::FVertexData::SetAnyCookable(bool bInCookable)
```

Выполняет присваивание bAnyCookable из bInCookable. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 627–630

```
629 Записывает в bAnyCookable значение bInCookable
```

<a id="sym-1121444"></a>

## UE::Cook::FRequestCluster::FVertexData::IsWaitingOnUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 632 · function

```
bool UE::Cook::FRequestCluster::FVertexData::IsWaitingOnUnreadyDependencies() const
```

Границы Ctags · строки 632–635

```
634 Возвращает bWaitingOnUnreadyDependencies
```

<a id="sym-1121445"></a>

## UE::Cook::FRequestCluster::FVertexData::SetWaitingOnUnreadyDependencies

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 637 · function

```
void UE::Cook::FRequestCluster::FVertexData::SetWaitingOnUnreadyDependencies(bool bWaiting)
```

Выполняет присваивание bWaitingOnUnreadyDependencies из bWaiting. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 637–640

```
639 Записывает в bWaitingOnUnreadyDependencies значение bWaiting
```

<a id="sym-1121446"></a>

## UE::Cook::FRequestCluster::FVertexData::WasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 642 · function

```
bool UE::Cook::FRequestCluster::FVertexData::WasMarkedSkipped() const
```

Границы Ctags · строки 642–645

```
644 Возвращает bWasMarkedSkipped
```

<a id="sym-1121447"></a>

## UE::Cook::FRequestCluster::FVertexData::SetWasMarkedSkipped

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 647 · function

```
void UE::Cook::FRequestCluster::FVertexData::SetWasMarkedSkipped(bool bValue)
```

Выполняет присваивание bWasMarkedSkipped из bValue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 647–650

```
649 Записывает в bWasMarkedSkipped значение bValue
```

<a id="sym-1121448"></a>

## UE::Cook::FRequestCluster::FVertexData::IsOwnedButNotInProgress

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 652 · function

```
bool UE::Cook::FRequestCluster::FVertexData::IsOwnedButNotInProgress() const
```

Границы Ctags · строки 652–656

```
654 Возвращает bOwnedByCluster & ((SuppressCookReason != ESuppressCookReason::NotSuppressed) | bWasMarkedSkipped)
```

<a id="sym-1121449"></a>

## UE::Cook::FRequestCluster::FGraphSearch::IsInitialized

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 658 · function

```
bool UE::Cook::FRequestCluster::FGraphSearch::IsInitialized() const
```

Границы Ctags · строки 658–661

```
660 Возвращает bInitialized
```

<a id="sym-1121450"></a>

## UE::Cook::FRequestCluster::FGraphSearch::IsStarted

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 663 · function

```
bool UE::Cook::FRequestCluster::FGraphSearch::IsStarted() const
```

Границы Ctags · строки 663–666

```
665 Возвращает bStarted
```

<a id="sym-1121451"></a>

## UE::Cook::FRequestCluster::FGraphSearch::GetPlatformDataArray

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 668 · function

```
TArrayView<FRequestCluster::FQueryPlatformData> UE::Cook::FRequestCluster::FGraphSearch::GetPlatformDataArray(FVertexData & Vertex)
```

Возвращает результат Vertex.GetPlatformData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 668–672

```
671 Возвращает Vertex.GetPlatformData()
```

<a id="sym-1121452"></a>

## UE::Cook::FRequestCluster::FQueryPlatformData::GetAsyncQueryStatus

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 674 · function

```
FRequestCluster::EAsyncQueryStatus UE::Cook::FRequestCluster::FQueryPlatformData::GetAsyncQueryStatus()
```

Возвращает результат AsyncQueryStatus.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 674–677

```
676 Возвращает AsyncQueryStatus.load(std::memory_order_acquire)
```

<a id="sym-1121453"></a>

## UE::Cook::FRequestCluster::FQueryPlatformData::CompareExchangeAsyncQueryStatus

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 679 · function

```
bool UE::Cook::FRequestCluster::FQueryPlatformData::CompareExchangeAsyncQueryStatus(EAsyncQueryStatus & Expected,EAsyncQueryStatus Desired)
```

Границы Ctags · строки 679–691

```
682 Возвращает AsyncQueryStatus.compare_exchange_strong(Expected, Desired, // For the read operation to see whether we should set it, we need only relaxed memory order; // we don't care about the values of other related variables that depend on it when deciding whether // it is our turn to set it. // For the write operation if we decide to set it, we need release memory order to guard reads of // the variables that depend on it (e.g. CookAttachments). std::memory_order_release /* success memory order */, std::memory_order_relaxed /* failure memory order */ )
```

<a id="sym-1121454"></a>

## UE::Cook::FRequestCluster::NeedsProcessing

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 693 · function

```
bool UE::Cook::FRequestCluster::NeedsProcessing() const
```

AST · строки 693–696

```
695 Возвращает !ClusterPackages.IsEmpty() || !FilePlatformRequests.IsEmpty()
```

<a id="sym-1121455"></a>

## UE::Cook::FRequestCluster::NumPackageDatas

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 698 · function

```
int32 UE::Cook::FRequestCluster::NumPackageDatas() const
```

AST · строки 698–701

```
700 Возвращает NumOwned
```

<a id="sym-1121456"></a>

## UE::Cook::FRequestCluster::GetPackagesToMarkNotInProgress

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 703 · function

```
int32 UE::Cook::FRequestCluster::GetPackagesToMarkNotInProgress() const
```

AST · строки 703–706

```
705 Возвращает NumOwnedButNotInProgress
```

<a id="sym-1121457"></a>

## UE::Cook::FRequestCluster::GetNumFetchPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 708 · function

```
int32 UE::Cook::FRequestCluster::GetNumFetchPlatforms() const
```

AST · строки 708–711

```
710 Возвращает NumFetchPlatforms
```

<a id="sym-1121458"></a>

## UE::Cook::FRequestCluster::GetNumSessionPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequestCluster.h, строка 713 · function

```
int32 UE::Cook::FRequestCluster::GetNumSessionPlatforms() const
```

AST · строки 713–716

```
715 Возвращает NumFetchPlatforms - 2
```

<a id="sym-1121459"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 26 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator)
```

AST · строки 26–30

```
27 Инициализирует — :FFilePlatformRequest(InFilename, MoveTemp(InInstigator), TArray<const ITargetPlatform*>(), FCompletionCallback())
29 Пустое тело функции.
```

<a id="sym-1121460"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 32 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,const ITargetPlatform * InPlatform,FCompletionCallback && InCompletionCallback)
```

AST · строки 32–37

```
34 Инициализирует — :FFilePlatformRequest(InFilename, MoveTemp(InInstigator), TArrayView<const ITargetPlatform* const>({ InPlatform }), MoveTemp(InCompletionCallback))
36 Пустое тело функции.
```

<a id="sym-1121461"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 39 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,const TArrayView<const ITargetPlatform * const> & InPlatforms,FCompletionCallback && InCompletionCallback)
```

AST · строки 39–44

```
41 Инициализирует — :FFilePlatformRequest(InFilename, MoveTemp(InInstigator), TArray<const ITargetPlatform*>(InPlatforms.GetData(), InPlatforms.Num()), MoveTemp(InCompletionCallback))
43 Пустое тело функции.
```

<a id="sym-1121462"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 46 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,TArray<const ITargetPlatform * > && InPlatforms,FCompletionCallback && InCompletionCallback)
```

AST · строки 46–53

```
48 Инициализирует — : Platforms(MoveTemp(InPlatforms)) , CompletionCallback(MoveTemp(InCompletionCallback)) , Instigator(MoveTemp(InInstigator))
52 Вызывает SetFilename(InFilename.ToString())
```

<a id="sym-1121463"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 55 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FFilePlatformRequest & InFilePlatformRequest)
```

AST · строки 55–62

```
56 Инициализирует — : Filename(InFilePlatformRequest.Filename) , Platforms(InFilePlatformRequest.Platforms) , Instigator(InFilePlatformRequest.Instigator) , bUrgent(InFilePlatformRequest.bUrgent)
61 Вызывает check(!InFilePlatformRequest.CompletionCallback)
```

<a id="sym-1121464"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 64 · function

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(FFilePlatformRequest && InFilePlatformRequest)
```

AST · строки 64–71

```
65 Инициализирует — : Filename(MoveTemp(InFilePlatformRequest.Filename)) , Platforms(MoveTemp(InFilePlatformRequest.Platforms)) , CompletionCallback(MoveTemp(InFilePlatformRequest.CompletionCallback)) , Instigator(MoveTemp(InFilePlatformRequest.Instigator)) , bUrgent(InFilePlatformRequest.bUrgent)
70 Пустое тело функции.
```

<a id="sym-1121465"></a>

## UE::Cook::FFilePlatformRequest::operator =

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 73 · function

```
FFilePlatformRequest & UE::Cook::FFilePlatformRequest::operator =(FFilePlatformRequest && InFileRequest)
```

Границы Ctags · строки 73–82

```
75 Записывает в Filename значение MoveTemp(InFileRequest.Filename)
76 Записывает в Platforms значение MoveTemp(InFileRequest.Platforms)
77 Вызывает check(!CompletionCallback)
78 Записывает в CompletionCallback значение MoveTemp(InFileRequest.CompletionCallback)
79 Записывает в Instigator значение MoveTemp(InFileRequest.Instigator)
80 Записывает в bUrgent значение InFileRequest.bUrgent
81 Возвращает *this
```

<a id="sym-1121466"></a>

## UE::Cook::FFilePlatformRequest::SetFilename

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 84 · function

```
void UE::Cook::FFilePlatformRequest::SetFilename(FString InFilename)
```

AST · строки 84–87

```
86 Записывает в Filename значение FPackageDatas::GetStandardFileName(InFilename)
```

<a id="sym-1121467"></a>

## UE::Cook::FFilePlatformRequest::GetFilename

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 89 · function

```
const FName & UE::Cook::FFilePlatformRequest::GetFilename() const
```

Границы Ctags · строки 89–92

```
91 Возвращает Filename
```

<a id="sym-1121468"></a>

## UE::Cook::FFilePlatformRequest::GetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 94 · function

```
FInstigator & UE::Cook::FFilePlatformRequest::GetInstigator()
```

Границы Ctags · строки 94–97

```
96 Возвращает Instigator
```

<a id="sym-1121469"></a>

## UE::Cook::FFilePlatformRequest::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 99 · function

```
const TArray<const ITargetPlatform * > & UE::Cook::FFilePlatformRequest::GetPlatforms() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Platforms
```

<a id="sym-1121470"></a>

## UE::Cook::FFilePlatformRequest::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 104 · function

```
TArray<const ITargetPlatform * > & UE::Cook::FFilePlatformRequest::GetPlatforms()
```

Границы Ctags · строки 104–107

```
106 Возвращает Platforms
```

<a id="sym-1121471"></a>

## UE::Cook::FFilePlatformRequest::RemovePlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 109 · function

```
void UE::Cook::FFilePlatformRequest::RemovePlatform(const ITargetPlatform * Platform)
```

Передаёт управление Platforms.Remove с аргументами Platform. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Platforms.Remove(Platform)
```

<a id="sym-1121472"></a>

## UE::Cook::FFilePlatformRequest::AddPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 114 · function

```
void UE::Cook::FFilePlatformRequest::AddPlatform(const ITargetPlatform * Platform)
```

AST · строки 114–118

```
116 Вызывает check(Platform != nullptr)
117 Вызывает Platforms.Add(Platform)
```

<a id="sym-1121473"></a>

## UE::Cook::FFilePlatformRequest::HasPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 120 · function

```
bool UE::Cook::FFilePlatformRequest::HasPlatform(const ITargetPlatform * Platform) const
```

AST · строки 120–123

```
122 Возвращает Platforms.Find(Platform) != INDEX_NONE
```

<a id="sym-1121474"></a>

## UE::Cook::FFilePlatformRequest::GetCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 125 · function

```
FCompletionCallback & UE::Cook::FFilePlatformRequest::GetCompletionCallback()
```

Границы Ctags · строки 125–128

```
127 Возвращает CompletionCallback
```

<a id="sym-1121475"></a>

## UE::Cook::FFilePlatformRequest::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 130 · function

```
bool UE::Cook::FFilePlatformRequest::IsValid() const
```

Результат определяет оператор != для левого операнда Filename и правого операнда NAME_None.

AST · строки 130–133

```
132 Возвращает Filename != NAME_None
```

<a id="sym-1121476"></a>

## UE::Cook::FFilePlatformRequest::Clear

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 135 · function

```
void UE::Cook::FFilePlatformRequest::Clear()
```

AST · строки 135–139

```
137 Записывает в Filename значение TEXT("")
138 Вызывает Platforms.Empty()
```

<a id="sym-1121477"></a>

## UE::Cook::FFilePlatformRequest::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 141 · function

```
bool UE::Cook::FFilePlatformRequest::operator ==(const FFilePlatformRequest & InFileRequest) const
```

AST · строки 141–151

```
143 Если (InFileRequest.Filename == Filename)
145   Если (InFileRequest.Platforms == Platforms)
147     Возвращает true
150 Возвращает false
```

<a id="sym-1121478"></a>

## UE::Cook::FFilePlatformRequest::ToString

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 153 · function

```
FString UE::Cook::FFilePlatformRequest::ToString() const
```

AST · строки 153–162

```
155 Объявляет — FString Result = FString::Printf(TEXT("%s;"), *Filename.ToString());
157 Перебор — for (const ITargetPlatform* Platform : Platforms)
159   Обновляет Result операцией += с FString::Printf(TEXT("%s,"), *Platform->PlatformName())
161 Возвращает Result
```

<a id="sym-1121479"></a>

## UE::Cook::FFilePlatformRequest::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 164 · function

```
void UE::Cook::FFilePlatformRequest::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

Передаёт управление RemapArrayElements с аргументами Platforms, Remap. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает RemapArrayElements(Platforms, Remap)
```

<a id="sym-1121480"></a>

## UE::Cook::FExternalRequests::GetNumRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 172 · function

```
int32 UE::Cook::FExternalRequests::GetNumRequests() const
```

Возвращает результат RequestCount.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает RequestCount.load(std::memory_order_relaxed)
```

<a id="sym-1121481"></a>

## UE::Cook::FExternalRequests::HasRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 177 · function

```
bool UE::Cook::FExternalRequests::HasRequests() const
```

AST · строки 177–180

```
179 Возвращает GetNumRequests() > 0
```

<a id="sym-1121482"></a>

## UE::Cook::FExternalRequests::AddCallback

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 182 · function

```
void UE::Cook::FExternalRequests::AddCallback(FSchedulerCallback && Callback)
```

AST · строки 182–188

```
184 Объявляет — FScopeLock ScopeLock(&RequestLock);
186 Вызывает Callbacks.Add(MoveTemp(Callback))
187 Вызывает RequestCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1121483"></a>

## UE::Cook::FExternalRequests::EnqueueUnique

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 190 · function

```
void UE::Cook::FExternalRequests::EnqueueUnique(FFilePlatformRequest && FileRequest,bool bForceFrontOfQueue)
```

AST · строки 190–235

```
192 Объявляет — FScopeLock ScopeLock(&RequestLock);
193 Объявляет — FName Filename = FileRequest.GetFilename();
194 Объявляет — FFilePlatformRequest* ExistingRequest = RequestMap.Find(Filename);
195 Если (!ExistingRequest)
197   Вызывает RequestMap.Add(Filename, MoveTemp(FileRequest))
198   Если (bForceFrontOfQueue)
200     Вызывает Queue.AddFront(Filename)
202   Иначе
204     Вызывает Queue.Add(Filename)
207   Вызывает RequestCount.fetch_add(1, std::memory_order_relaxed)
209 Иначе
211   Если (FileRequest.GetCompletionCallback())
213     Вызывает check(!ExistingRequest->GetCompletionCallback())
214     Записывает в ExistingRequest->GetCompletionCallback() значение MoveTemp(FileRequest.GetCompletionCallback())
218   Перебор — for (const ITargetPlatform* Platform : FileRequest.GetPlatforms())
220     Вызывает ExistingRequest->GetPlatforms().AddUnique(Platform)
223   Если (bForceFrontOfQueue)
225     Объявляет — FName* ExistingName = Algo::Find(Queue, Filename);
226     Объявляет — int32 Index = Queue.ConvertPointerToIndex(ExistingName);
227     Вызывает check(Index != INDEX_NONE)
228     Если (Index != 0)
230       Записывает в Queue[Index] значение Queue[0]
231       Записывает в Queue[0] значение Filename
```

<a id="sym-1121484"></a>

## UE::Cook::FExternalRequests::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 237 · function

```
EExternalRequestType UE::Cook::FExternalRequests::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

AST · строки 237–261

```
239 Объявляет — FScopeLock ScopeLock(&RequestLock);
241 Если (ThreadUnsafeDequeueCallbacks(OutCallbacks))
243   Возвращает EExternalRequestType::Callback
245 Иначе
245   Если (Queue.Num())
247     Вызывает OutBuildRequests.Reserve(Queue.Num() + OutBuildRequests.Num())
248     Объявляет — int32 NumDequeued = Queue.Num();
249     Цикл с условием — while (Queue.Num())
251       Объявляет — FName Filename = Queue.PopFrontValue();
252       Вызывает OutBuildRequests.Add(RequestMap.FindAndRemoveChecked(Filename))
254     Вызывает RequestCount.fetch_add(-NumDequeued, std::memory_order_relaxed)
255     Возвращает EExternalRequestType::Cook
257   Иначе
259     Возвращает EExternalRequestType::None
```

<a id="sym-1121485"></a>

## UE::Cook::FExternalRequests::DequeueCallbacks

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 263 · function

```
bool UE::Cook::FExternalRequests::DequeueCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

AST · строки 263–267

```
265 Объявляет — FScopeLock ScopeLock(&RequestLock);
266 Возвращает ThreadUnsafeDequeueCallbacks(OutCallbacks)
```

<a id="sym-1121486"></a>

## UE::Cook::FExternalRequests::ThreadUnsafeDequeueCallbacks

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 269 · function

```
bool UE::Cook::FExternalRequests::ThreadUnsafeDequeueCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

AST · строки 269–282

```
271 Если (Callbacks.Num() > 0)
273   Записывает в OutCallbacks значение MoveTemp(Callbacks)
274   Вызывает Callbacks.Empty()
275   Вызывает RequestCount.fetch_add(-OutCallbacks.Num(), std::memory_order_relaxed)
276   Возвращает true
278 Иначе
280   Возвращает false
```

<a id="sym-1121487"></a>

## UE::Cook::FExternalRequests::EmptyRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 284 · function

```
void UE::Cook::FExternalRequests::EmptyRequests()
```

AST · строки 284–292

```
286 Объявляет — FScopeLock ScopeLock(&RequestLock);
288 Вызывает Queue.Empty()
289 Вызывает RequestMap.Empty()
290 Вызывает Callbacks.Empty()
291 Вызывает RequestCount.store(0, std::memory_order_relaxed)
```

<a id="sym-1121488"></a>

## UE::Cook::FExternalRequests::DequeueAll

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 294 · function

```
void UE::Cook::FExternalRequests::DequeueAll(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

AST · строки 294–309

```
296 Объявляет — FScopeLock ScopeLock(&RequestLock);
298 Записывает в OutCallbacks значение MoveTemp(Callbacks)
299 Вызывает Callbacks.Empty()
301 Перебор — for (TPair<FName, FFilePlatformRequest>& Request : RequestMap)
303   Вызывает OutCookRequests.Add(MoveTemp(Request.Value))
305 Вызывает RequestMap.Empty()
306 Вызывает Queue.Empty()
308 Вызывает RequestCount.store(0, std::memory_order_relaxed)
```

<a id="sym-1121489"></a>

## UE::Cook::FExternalRequests::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 311 · function

```
void UE::Cook::FExternalRequests::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 311–326

```
313 Объявляет — FScopeLock ScopeLock(&RequestLock);
317 Перебор — for (TPair<FName, FFilePlatformRequest>& kvpair : RequestMap)
319   Объявляет — FFilePlatformRequest& Request = kvpair.Value;
320   Вызывает Request.GetPlatforms().Remove(TargetPlatform)
321   Если (Request.GetPlatforms().Num() == 0)
323     Вызывает UE_LOGF(LogCook, Error, "RemovePlatform call has left an empty list of platforms requested in CookOnTheSide request.")
```

<a id="sym-1121490"></a>

## UE::Cook::FExternalRequests::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 328 · function

```
void UE::Cook::FExternalRequests::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 328–334

```
330 Перебор — for (TPair<FName, FFilePlatformRequest>& KVPair : RequestMap)
332   Вызывает KVPair.Value.RemapTargetPlatforms(Remap)
```

<a id="sym-1121491"></a>

## UE::Cook::FExternalRequests::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/CookRequests.cpp, строка 336 · function

```
void UE::Cook::FExternalRequests::LogAllRequestedFiles()
```

AST · строки 336–344

```
338 Вызывает UE_LOGF(LogCook, Display, "Listing initially requested set of files to be cooked (does not include list of transitive dependencies):")
339 Перебор — for (const TPair<FName, FFilePlatformRequest>& KVPair : RequestMap)
341   Вызывает UE_LOGF(LogCook, Display, "%ls", *KVPair.Value.ToString())
343 Вызывает UE_LOGF(LogCook, Display, "----------------------------------------------------------\n\n")
```

<a id="sym-1121492"></a>

## UE::Cook::FFreeFEvent::operator ()

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 27 · function

```
void UE::Cook::FFreeFEvent::operator ()(FEvent * Ptr) const
```

AST · строки 27–27

```
27 Если (Ptr)
27   Вызывает FPlatformProcess::ReturnSynchEventToPool(Ptr)
```

<a id="sym-1121493"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 43 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1121494"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 45 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121459)

<a id="sym-1121495"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 46 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,const ITargetPlatform * InPlatform,FCompletionCallback && InCompletionCallback=FCompletionCallback ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121460)

<a id="sym-1121496"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 48 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,const TArrayView<const ITargetPlatform * const> & InPlatforms,FCompletionCallback && InCompletionCallback=FCompletionCallback ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121461)

<a id="sym-1121497"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 50 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FName & InFilename,FInstigator && InInstigator,TArray<const ITargetPlatform * > && InPlatforms,FCompletionCallback && InCompletionCallback=FCompletionCallback ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121462)

<a id="sym-1121498"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 52 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(const FFilePlatformRequest & InFilePlatformRequest)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121463)

<a id="sym-1121499"></a>

## UE::Cook::FFilePlatformRequest::FFilePlatformRequest

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 53 · prototype

```
UE::Cook::FFilePlatformRequest::FFilePlatformRequest(FFilePlatformRequest && InFilePlatformRequest)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121464)

<a id="sym-1121500"></a>

## UE::Cook::FFilePlatformRequest::operator =

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 54 · prototype

```
FFilePlatformRequest & UE::Cook::FFilePlatformRequest::operator =(FFilePlatformRequest && InFileRequest)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121465)

<a id="sym-1121501"></a>

## UE::Cook::FFilePlatformRequest::SetFilename

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 56 · prototype

```
void UE::Cook::FFilePlatformRequest::SetFilename(FString InFilename)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121466)

<a id="sym-1121502"></a>

## UE::Cook::FFilePlatformRequest::GetFilename

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 57 · prototype

```
const FName & UE::Cook::FFilePlatformRequest::GetFilename() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121467)

<a id="sym-1121503"></a>

## UE::Cook::FFilePlatformRequest::GetInstigator

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 58 · prototype

```
FInstigator & UE::Cook::FFilePlatformRequest::GetInstigator()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121468)

<a id="sym-1121504"></a>

## UE::Cook::FFilePlatformRequest::SetUrgent

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 60 · function

```
void UE::Cook::FFilePlatformRequest::SetUrgent(bool bInUrgent)
```

Выполняет присваивание bUrgent из bInUrgent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в bUrgent значение bInUrgent
```

<a id="sym-1121505"></a>

## UE::Cook::FFilePlatformRequest::IsUrgent

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 61 · function

```
bool UE::Cook::FFilePlatformRequest::IsUrgent() const
```

AST · строки 61–61

```
61 Возвращает bUrgent
```

<a id="sym-1121506"></a>

## UE::Cook::FFilePlatformRequest::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 63 · prototype

```
const TArray<const ITargetPlatform * > & UE::Cook::FFilePlatformRequest::GetPlatforms() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121469)

<a id="sym-1121507"></a>

## UE::Cook::FFilePlatformRequest::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 64 · prototype

```
TArray<const ITargetPlatform * > & UE::Cook::FFilePlatformRequest::GetPlatforms()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121470)

<a id="sym-1121508"></a>

## UE::Cook::FFilePlatformRequest::RemovePlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 65 · prototype

```
void UE::Cook::FFilePlatformRequest::RemovePlatform(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121471)

<a id="sym-1121509"></a>

## UE::Cook::FFilePlatformRequest::AddPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 66 · prototype

```
void UE::Cook::FFilePlatformRequest::AddPlatform(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121472)

<a id="sym-1121510"></a>

## UE::Cook::FFilePlatformRequest::HasPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 67 · prototype

```
bool UE::Cook::FFilePlatformRequest::HasPlatform(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121473)

<a id="sym-1121511"></a>

## UE::Cook::FFilePlatformRequest::GetCompletionCallback

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 70 · prototype

```
FCompletionCallback & UE::Cook::FFilePlatformRequest::GetCompletionCallback()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121474)

Комментарий исходника

```
A callback that the scheduler will call after the request is processed and is cooked, fails to cook, is canceled, or is skipped because it already exists.
```

<a id="sym-1121512"></a>

## UE::Cook::FFilePlatformRequest::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 72 · prototype

```
bool UE::Cook::FFilePlatformRequest::IsValid() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121475)

<a id="sym-1121513"></a>

## UE::Cook::FFilePlatformRequest::Clear

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 73 · prototype

```
void UE::Cook::FFilePlatformRequest::Clear()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121476)

<a id="sym-1121514"></a>

## UE::Cook::FFilePlatformRequest::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 74 · prototype

```
bool UE::Cook::FFilePlatformRequest::operator ==(const FFilePlatformRequest & InFileRequest) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121477)

<a id="sym-1121515"></a>

## UE::Cook::FFilePlatformRequest::ToString

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 75 · prototype

```
FString UE::Cook::FFilePlatformRequest::ToString() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121478)

<a id="sym-1121516"></a>

## UE::Cook::FFilePlatformRequest::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 77 · prototype

```
void UE::Cook::FFilePlatformRequest::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121479)

<a id="sym-1121517"></a>

## UE::Cook::FExternalRequests::GetNumRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 97 · prototype

```
int32 UE::Cook::FExternalRequests::GetNumRequests() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121480)

Комментарий исходника

```
Lockless value for the number of External Requests in the container.
May be out of date after calling; do not assume the number of actual requests is any one of equal, greater than, or less than the returned value.
Intended usage is for the Scheduler to be the only consumer of requests, and to use this value for rough reporting of periodic progress.
```

<a id="sym-1121518"></a>

## UE::Cook::FExternalRequests::HasRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 105 · prototype

```
bool UE::Cook::FExternalRequests::HasRequests() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121481)

Комментарий исходника

```
Lockless value for the number of External Requests in the container.
May be out of date after calling; do not assume a true return value means Requests are actually present or a false value means no Requests are present.
Intended usage is for the Scheduler to be the only consumer of requests, and to use this value for periodic checking of whether there is any work that justifies the expense of taking the lock.
In a single-consumer case, HasRequests will eventually correctly return true as long as the consumer is not consuming.
```

<a id="sym-1121519"></a>

## UE::Cook::FExternalRequests::AddCallback

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 108 · prototype

```
void UE::Cook::FExternalRequests::AddCallback(FSchedulerCallback && Callback)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121482)

Комментарий исходника

```
Add a callback-type request. The scheduler will run all callbacks (in FIFO order) as soon as it completes its current task.
```

<a id="sym-1121520"></a>

## UE::Cook::FExternalRequests::EnqueueUnique

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 111 · prototype

```
void UE::Cook::FExternalRequests::EnqueueUnique(FFilePlatformRequest && FileRequest,bool bForceFrontOfQueue=false)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121483)

Комментарий исходника

```
Add the given cook-type request, merging its list of platforms with any existing request if one already exists.
```

<a id="sym-1121521"></a>

## UE::Cook::FExternalRequests::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 118 · prototype

```
EExternalRequestType UE::Cook::FExternalRequests::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121484)

Комментарий исходника

```
If this FExternalRequests has any callbacks, dequeue them all into OutCallbacks and return EExternalRequestType::Callback; Callbacks take priority over cook requests.
Otherwise, if there are any cook requests, dequeue them all into OutBuildRequests and return EExternalRequestType::Cook.
Otherwise, return EExternalRequestType::None.
```

<a id="sym-1121522"></a>

## UE::Cook::FExternalRequests::DequeueCallbacks

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 120 · prototype

```
bool UE::Cook::FExternalRequests::DequeueCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121485)

Комментарий исходника

```
Move any existing callbacks onto OutCallbacks, and return whether any were added.
```

<a id="sym-1121523"></a>

## UE::Cook::FExternalRequests::EmptyRequests

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 122 · prototype

```
void UE::Cook::FExternalRequests::EmptyRequests()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121487)

Комментарий исходника

```
Eliminate all callbacks and cook requests and free memory
```

<a id="sym-1121524"></a>

## UE::Cook::FExternalRequests::DequeueAll

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 124 · prototype

```
void UE::Cook::FExternalRequests::DequeueAll(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121488)

Комментарий исходника

```
Move all callbacks into OutCallbacks, and all cook requests into OutCookRequests. This is used when canceling a cook session.
```

<a id="sym-1121525"></a>

## UE::Cook::FExternalRequests::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 127 · prototype

```
void UE::Cook::FExternalRequests::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121489)

Комментарий исходника

```
Remove references to the given platform from all cook requests.
```

<a id="sym-1121526"></a>

## UE::Cook::FExternalRequests::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 130 · prototype

```
void UE::Cook::FExternalRequests::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121490)

Комментарий исходника

```
Swap all ITargetPlatform* stored on this instance according to the mapping in @param Remap.
```

<a id="sym-1121527"></a>

## UE::Cook::FExternalRequests::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 133 · prototype

```
void UE::Cook::FExternalRequests::LogAllRequestedFiles()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121491)

Комментарий исходника

```
Prints a list of all files in the RequestMap to the log
```

<a id="sym-1121528"></a>

## UE::Cook::FExternalRequests::ThreadUnsafeDequeueCallbacks

Source/Editor/UnrealEd/Private/Cooker/CookRequests.h, строка 140 · prototype

```
bool UE::Cook::FExternalRequests::ThreadUnsafeDequeueCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121486)

Комментарий исходника

```
Implementation for DequeueCallbacks that assumes the caller has entered the RequestLock.
```

<a id="sym-1121529"></a>

## UE::Cook::FCookSandbox::FCookSandbox

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 18 · function

```
UE::Cook::FCookSandbox::FCookSandbox(FStringView OutputDirectory,TArray<TSharedRef<IPlugin>> & InPluginsToRemap)
```

AST · строки 18–35

```
23 Записывает в SandboxFile значение FSandboxPlatformFile::Create(false)
24 Вызывает SandboxFile->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), *FString::Printf(TEXT("-sandbox=\"%.*s\""), OutputDirectory.Len(), OutputDirectory.GetData()))
27 Вызывает PluginsToRemap.Reserve(InPluginsToRemap.Num())
28 Перебор — for (TSharedRef<IPlugin>& Plugin : InPluginsToRemap)
30   Объявляет — FPluginData& Data = PluginsToRemap.Emplace_GetRef();
31   Записывает в Data.Plugin значение Plugin
32   Записывает в Data.NormalizedRootDir значение Plugin->GetBaseDir()
33   Вызывает FPaths::MakeStandardFilename(Data.NormalizedRootDir)
```

<a id="sym-1121530"></a>

## UE::Cook::FCookSandbox::GetSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 37 · function

```
const FString & UE::Cook::FCookSandbox::GetSandboxDirectory() const
```

Возвращает результат SandboxFile->GetSandboxDirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–40

```
39 Возвращает SandboxFile->GetSandboxDirectory()
```

<a id="sym-1121531"></a>

## UE::Cook::FCookSandbox::GetGameSandboxDirectoryName

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 42 · function

```
const FString & UE::Cook::FCookSandbox::GetGameSandboxDirectoryName() const
```

Возвращает результат SandboxFile->GetGameSandboxDirectoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает SandboxFile->GetGameSandboxDirectoryName()
```

<a id="sym-1121532"></a>

## UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 47 · function

```
FString UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename) const
```

Возвращает результат SandboxFile->ConvertToAbsolutePathForExternalAppForWrite с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает SandboxFile->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1121533"></a>

## UE::Cook::FCookSandbox::ConvertFromSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 52 · function

```
FString UE::Cook::FCookSandbox::ConvertFromSandboxPath(const TCHAR * Filename) const
```

AST · строки 52–55

```
54 Возвращает ConvertFromSandboxPathInPlatformRoot(Filename, GetSandboxDirectory())
```

<a id="sym-1121534"></a>

## UE::Cook::FCookSandbox::GetSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 57 · function

```
FString UE::Cook::FCookSandbox::GetSandboxDirectory(const FString & PlatformName) const
```

AST · строки 57–62

```
59 Объявляет — FString Result = SandboxFile->GetSandboxDirectory();
60 Вызывает Result.ReplaceInline(TEXT("[Platform]"), *PlatformName)
61 Возвращает Result
```

<a id="sym-1121535"></a>

## UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 64 · function

```
FString UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename,const FString & PlatformName) const
```

AST · строки 64–69

```
66 Объявляет — FString Result = SandboxFile->ConvertToAbsolutePathForExternalAppForWrite(Filename);
67 Вызывает Result.ReplaceInline(TEXT("[Platform]"), *PlatformName)
68 Возвращает Result
```

<a id="sym-1121536"></a>

## UE::Cook::FCookSandbox::ConvertFromSandboxPathInPlatformRoot

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 71 · function

```
FString UE::Cook::FCookSandbox::ConvertFromSandboxPathInPlatformRoot(const TCHAR * Filename,FStringView PlatformSandboxRootDir) const
```

AST · строки 71–77

```
73 Объявляет — FCookSandboxConvertCookedPathToPackageNameContext Context;
74 Записывает в Context.SandboxRootDir значение PlatformSandboxRootDir
75 Вызывает FillContext(Context)
76 Возвращает ConvertCookedPathToUncookedPath(Filename, Context)
```

<a id="sym-1121537"></a>

## UE::Cook::FCookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 79 · function

```
bool UE::Cook::FCookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename(FStringView FileName,FString & OutCookedFileName,FStringView PlatformSandboxRootDir) const
```

AST · строки 79–115

```
83 Если (PluginsToRemap.IsEmpty())
85   Возвращает false
87 Если (PlatformSandboxRootDir.IsEmpty())
89   Записывает в PlatformSandboxRootDir значение GetSandboxDirectory()
91 Объявляет — FString NormalizedFileName(FileName);
92 Вызывает FPaths::MakeStandardFilename(NormalizedFileName)
93 Объявляет — constexpr FStringView ContentFolderName(TEXTVIEW("Content"));
95 Перебор — for (const FPluginData& Data : PluginsToRemap)
98   Объявляет — FStringView PluginRootRelPath;
99   Если (FPathViews::TryMakeChildPathRelativeTo(NormalizedFileName, Data.NormalizedRootDir, PluginRootRelPath))
101     Объявляет — const FString& PluginName = Data.Plugin->GetName();
104     Объявляет — constexpr FStringView RemappedPluginsDirName(REMAPPED_PLUGINS);
105     Вызывает OutCookedFileName.Reserve(PlatformSandboxRootDir.Len() + RemappedPluginsDirName.Len() + PluginName.Len() + PluginRootRelPath.Len() + 3)
107     Записывает в OutCookedFileName значение PlatformSandboxRootDir
108     Обновляет OutCookedFileName операцией /= с REMAPPED_PLUGINS
109     Обновляет OutCookedFileName операцией /= с Data.Plugin->GetName()
110     Обновляет OutCookedFileName операцией /= с PluginRootRelPath
111     Возвращает true
114 Возвращает false
```

<a id="sym-1121538"></a>

## UE::Cook::FCookSandbox::GetSandboxPlatformFile

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 117 · function

```
FSandboxPlatformFile & UE::Cook::FCookSandbox::GetSandboxPlatformFile()
```

Границы Ctags · строки 117–120

```
119 Возвращает *SandboxFile
```

<a id="sym-1121539"></a>

## UE::Cook::FCookSandbox::ConvertToFullSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 122 · function

```
FString UE::Cook::FCookSandbox::ConvertToFullSandboxPath(const FString & FileName,bool bForWrite) const
```

AST · строки 122–125

```
124 Возвращает ConvertToFullSandboxPathInPlatformRoot(FileName, bForWrite, GetSandboxDirectory())
```

<a id="sym-1121540"></a>

## UE::Cook::FCookSandbox::ConvertToFullPlatformSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 127 · function

```
FString UE::Cook::FCookSandbox::ConvertToFullPlatformSandboxPath(const FString & FileName,bool bForWrite,const FString & PlatformName) const
```

AST · строки 127–133

```
130 Объявляет — FString Result = ConvertToFullSandboxPath(FileName, bForWrite);
131 Вызывает Result.ReplaceInline(TEXT("[Platform]"), *PlatformName)
132 Возвращает Result
```

<a id="sym-1121541"></a>

## UE::Cook::FCookSandbox::ConvertToFullSandboxPathInPlatformRoot

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 135 · function

```
FString UE::Cook::FCookSandbox::ConvertToFullSandboxPathInPlatformRoot(const FString & FileName,bool bForWrite,FStringView PlatformSandboxRootDir) const
```

AST · строки 135–153

```
138 Объявляет — FString Result;
139 Если (bForWrite)
141   Если (TryConvertUncookedFilenameToCookedRemappedPluginFilename(FileName, Result, PlatformSandboxRootDir))
143     Возвращает Result
145   Записывает в Result значение SandboxFile->ConvertToAbsolutePathForExternalAppForWrite(*FileName)
147 Иначе
149   Записывает в Result значение SandboxFile->ConvertToAbsolutePathForExternalAppForRead(*FileName)
152 Возвращает Result
```

<a id="sym-1121542"></a>

## UE::Cook::FCookSandbox::FillContext

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 155 · function

```
void UE::Cook::FCookSandbox::FillContext(FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

AST · строки 155–177

```
157 Если (Context.SandboxRootDir.IsEmpty())
159   Записывает в Context.SandboxRootDir значение GetSandboxDirectory()
161 Если (Context.UncookedRelativeRootDir.IsEmpty())
163   Записывает в Context.UncookedRelativeRootDir значение FPaths::GetRelativePathToRoot()
165 Если (Context.SandboxProjectDir.IsEmpty())
167   Записывает в Context.ScratchSandboxProjectDir значение FPaths::Combine(Context.SandboxRootDir, FApp::GetProjectName()) + TEXT("/")
168   Записывает в Context.SandboxProjectDir значение Context.ScratchSandboxProjectDir
170 Если (Context.UncookedRelativeProjectDir.IsEmpty())
172   Записывает в Context.ScratchUncookedRelativeProjectDir значение FPaths::ProjectDir()
173   Записывает в Context.UncookedRelativeProjectDir значение Context.ScratchUncookedRelativeProjectDir
175 Вызывает Context.ScratchFileName.Reserve(1024)
176 Вызывает Context.ScratchPackageName.Reserve(1024)
```

<a id="sym-1121543"></a>

## UE::Cook::FCookSandbox::ConvertCookedPathToPackageName

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 179 · function

```
FName UE::Cook::FCookSandbox::ConvertCookedPathToPackageName(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

AST · строки 179–189

```
182 Объявляет — FString& UncookedFileName = ConvertCookedPathToUncookedPath(CookedPath, Context);
183 Если (!FPackageName::TryConvertFilenameToLongPackageName(UncookedFileName, Context.ScratchPackageName))
185   Возвращает NAME_None
188 Возвращает FName(*Context.ScratchPackageName)
```

<a id="sym-1121544"></a>

## UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 191 · function

```
FString & UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

Границы Ctags · строки 191–257

```
194 Объявляет — FString& UncookedFileName = Context.ScratchFileName;
195 Вызывает UncookedFileName.Reset()
196 Объявляет — constexpr FStringView RemappedPluginsFolder(REMAPPED_PLUGINS);
197 Объявляет — constexpr FStringView ContentFolder(TEXTVIEW("Content/"));
200 Если (PluginsToRemap.Num() > 0)
202   Объявляет — int32 RemappedIndex = UE::String::FindFirst(CookedPath, RemappedPluginsFolder, ESearchCase::IgnoreCase);
203   Если (RemappedIndex >= 0)
206     Объявляет — FStringView PluginPath = CookedPath.RightChop(RemappedIndex + RemappedPluginsFolder.Len() + 1);
208     Объявляет — FString ExpectedRemainingRoot;
209     Перебор — for (const FPluginData& Data: PluginsToRemap)
211       Записывает в ExpectedRemainingRoot значение Data.Plugin->GetName()
212       Объявляет — FStringView RelPathFromPluginRoot;
213       Если (FPathViews::TryMakeChildPathRelativeTo(PluginPath, ExpectedRemainingRoot, RelPathFromPluginRoot))
215         Записывает в UncookedFileName значение Data.NormalizedRootDir
216         Обновляет UncookedFileName операцией /= с RelPathFromPluginRoot
217         Выходит из ближайшего цикла или switch — break;
224 Если (UncookedFileName.IsEmpty())
226   Объявляет — auto BuildUncookedPath = [&UncookedFileName](FStringView CookedPath, FStringView CookedRoot, FStringView UncookedRoot) { UncookedFileName.AppendChars(UncookedRoot.GetData(), UncookedRoot.Len()); UncookedFileName.AppendChars(CookedPath.GetData() + CookedRoot.Len(), CookedPath.Len() - CookedRoot.Len()); };
233   Если (CookedPath.StartsWith(Context.SandboxRootDir))
236     Если (CookedPath.Len() >= Context.SandboxProjectDir.Len() && 0 == FCString::Strnicmp( CookedPath.GetData() + Context.SandboxRootDir.Len(), Context.SandboxProjectDir.GetData() + Context.SandboxRootDir.Len(), Context.SandboxProjectDir.Len() - Context.SandboxRootDir.Len()))
242       Вызывает BuildUncookedPath(CookedPath, Context.SandboxProjectDir, Context.UncookedRelativeProjectDir)
244     Иначе
246       Вызывает BuildUncookedPath(CookedPath, Context.SandboxRootDir, Context.UncookedRelativeRootDir)
249   Иначе
251     Объявляет — TStringBuilder<1024> FullCookedFilename;
252     Вызывает FPathViews::ToAbsolutePath(CookedPath, FullCookedFilename)
253     Вызывает BuildUncookedPath(FullCookedFilename, Context.SandboxRootDir, Context.UncookedRelativeRootDir)
256 Возвращает Context.ScratchFileName
```

<a id="sym-1121545"></a>

## UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath::__anon7c5947420102

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 228 · function

```
UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath::__anon7c5947420102(FStringView CookedPath, FStringView CookedRoot, FStringView UncookedRoot)
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [&UncookedFileName]
229 Вызывает UncookedFileName.AppendChars(UncookedRoot.GetData(), UncookedRoot.Len())
230 Вызывает UncookedFileName.AppendChars(CookedPath.GetData() + CookedRoot.Len(), CookedPath.Len() - CookedRoot.Len())
```

<a id="sym-1121546"></a>

## UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 259 · function

```
FString UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath(FStringView PackageName,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

AST · строки 259–297

```
262 Объявляет — FString UncookedFileName;
263 Записывает в Context.ScratchPackageName значение PackageName
264 Если (!FPackageName::TryConvertLongPackageNameToFilename(Context.ScratchPackageName, UncookedFileName))
266   Возвращает TEXT("")
269 Объявляет — FString CookedFileName;
270 Если (TryConvertUncookedFilenameToCookedRemappedPluginFilename(UncookedFileName, CookedFileName, Context.SandboxRootDir))
273   Возвращает CookedFileName
276 Объявляет — auto BuildCookedPath = [&CookedFileName](FStringView UncookedPath, FStringView CookedRoot, FStringView UncookedRoot) { CookedFileName.Reset(); CookedFileName.AppendChars(CookedRoot.GetData(), CookedRoot.Len()); CookedFileName.AppendChars(UncookedPath.GetData() + UncookedRoot.Len(), UncookedPath.Len() - UncookedRoot.Len()); };
284 Если (UncookedFileName.StartsWith(Context.UncookedRelativeProjectDir))
286   Вызывает BuildCookedPath(UncookedFileName, Context.SandboxProjectDir, Context.UncookedRelativeProjectDir)
288 Иначе
288   Если (UncookedFileName.StartsWith(Context.UncookedRelativeRootDir))
290     Вызывает BuildCookedPath(UncookedFileName, Context.SandboxRootDir, Context.UncookedRelativeRootDir)
292   Иначе
294     Вызывает CookedFileName.Empty()
296 Возвращает CookedFileName
```

<a id="sym-1121547"></a>

## UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath::__anon7c5947420202

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.cpp, строка 278 · function

```
UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath::__anon7c5947420202(FStringView UncookedPath, FStringView CookedRoot, FStringView UncookedRoot)
```

Лямбда AST · строки 278–282

```
277 Захват лямбды — [&CookedFileName]
279 Вызывает CookedFileName.Reset()
280 Вызывает CookedFileName.AppendChars(CookedRoot.GetData(), CookedRoot.Len())
281 Вызывает CookedFileName.AppendChars(UncookedPath.GetData() + UncookedRoot.Len(), UncookedPath.Len() - UncookedRoot.Len())
```

<a id="sym-1121548"></a>

## UE::Cook::FCookSandbox::FCookSandbox

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 25 · prototype

```
UE::Cook::FCookSandbox::FCookSandbox(FStringView OutputDirectory,TArray<TSharedRef<IPlugin>> & InPluginsToRemap)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121529)

<a id="sym-1121549"></a>

## UE::Cook::FCookSandbox::GetSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 28 · prototype

```
const FString & UE::Cook::FCookSandbox::GetSandboxDirectory() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121530)

Комментарий исходника

```
ISandboxPlatformFile
```

<a id="sym-1121550"></a>

## UE::Cook::FCookSandbox::GetGameSandboxDirectoryName

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 29 · prototype

```
const FString & UE::Cook::FCookSandbox::GetGameSandboxDirectoryName() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121531)

<a id="sym-1121551"></a>

## UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 30 · prototype

```
FString UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121532)

<a id="sym-1121552"></a>

## UE::Cook::FCookSandbox::ConvertFromSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 31 · prototype

```
FString UE::Cook::FCookSandbox::ConvertFromSandboxPath(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121533)

<a id="sym-1121553"></a>

## UE::Cook::FCookSandbox::GetSandboxDirectory

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 34 · prototype

```
FString UE::Cook::FCookSandbox::GetSandboxDirectory(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121534)

Комментарий исходника

```
Cooker API functions that handle the Platform mapping on top of ISandboxPlatformFile
```

<a id="sym-1121554"></a>

## UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 35 · prototype

```
FString UE::Cook::FCookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename,const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121535)

<a id="sym-1121555"></a>

## UE::Cook::FCookSandbox::ConvertFromSandboxPathInPlatformRoot

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 36 · prototype

```
FString UE::Cook::FCookSandbox::ConvertFromSandboxPathInPlatformRoot(const TCHAR * Filename,FStringView PlatformSandboxRootDir) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121536)

<a id="sym-1121556"></a>

## UE::Cook::FCookSandbox::GetSandboxPlatformFile

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 39 · prototype

```
FSandboxPlatformFile & UE::Cook::FCookSandbox::GetSandboxPlatformFile()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121538)

Комментарий исходника

```
Cooker API functions on top of ISandboxPlatformFile
```

<a id="sym-1121557"></a>

## UE::Cook::FCookSandbox::ConvertToFullSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 40 · prototype

```
FString UE::Cook::FCookSandbox::ConvertToFullSandboxPath(const FString & FileName,bool bForWrite) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121539)

<a id="sym-1121558"></a>

## UE::Cook::FCookSandbox::ConvertToFullPlatformSandboxPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 41 · prototype

```
FString UE::Cook::FCookSandbox::ConvertToFullPlatformSandboxPath(const FString & FileName,bool bForWrite,const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121540)

<a id="sym-1121559"></a>

## UE::Cook::FCookSandbox::ConvertToFullSandboxPathInPlatformRoot

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 43 · prototype

```
FString UE::Cook::FCookSandbox::ConvertToFullSandboxPathInPlatformRoot(const FString & FileName,bool bForWrite,FStringView PlatformSandboxRootdir) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121541)

<a id="sym-1121560"></a>

## UE::Cook::FCookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 46 · prototype

```
bool UE::Cook::FCookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename(FStringView FileName,FString & OutCookedFileName,FStringView PlatformSandboxRootdir=FStringView ()) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121537)

<a id="sym-1121561"></a>

## UE::Cook::FCookSandbox::FillContext

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 49 · prototype

```
void UE::Cook::FCookSandbox::FillContext(FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121542)

<a id="sym-1121562"></a>

## UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 50 · prototype

```
FString & UE::Cook::FCookSandbox::ConvertCookedPathToUncookedPath(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121544)

<a id="sym-1121563"></a>

## UE::Cook::FCookSandbox::ConvertCookedPathToPackageName

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 52 · prototype

```
FName UE::Cook::FCookSandbox::ConvertCookedPathToPackageName(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121543)

<a id="sym-1121564"></a>

## UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath

Source/Editor/UnrealEd/Private/Cooker/CookSandbox.h, строка 54 · prototype

```
FString UE::Cook::FCookSandbox::ConvertPackageNameToCookedPath(FStringView PackageName,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121546)

<a id="sym-1121565"></a>

## GetOutputCookingWarnings

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 57 · prototype

```
bool GetOutputCookingWarnings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1121566"></a>

## SetOutputCookingWarnings

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 58 · prototype

```
void SetOutputCookingWarnings(bool bValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121567"></a>

## UE_TRACE_EVENT_BEGIN

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 62 · prototype

```
UE_TRACE_EVENT_BEGIN(UE_CUSTOM_COOKTIMER_LOG,SaveCookedPackage,NoSync)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1121568"></a>

## UCookOnTheFlyServer::SaveCookedPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 70 · function

```
void UCookOnTheFlyServer::SaveCookedPackage(UE::Cook::FSaveCookedPackageContext & Context)
```

AST с фрагментами · строки 70–192

```
72 Объявляет — using namespace UE::Cook;
74 Вызывает UE_SCOPED_HIERARCHICAL_CUSTOM_COOKTIMER_AND_DURATION(SaveCookedPackage, DetailedCookStats::TickCookOnTheSideSaveCookedPackageTimeSec)
75 Вызывает UE_ADD_CUSTOM_COOKTIMER_META(SaveCookedPackage, PackageName, *WriteToString<256>(Context.PackageData.GetFileName()))
76 Объявляет — double SaveStartTime = FPlatformTime::Seconds();
78 Объявляет — UPackage* Package = Context.Package;
79 Объявляет — FOnScopeExit ScopedPackageFlags([Package, OriginalPackageFlags = Package->GetPackageFlags()]() { Package->SetPackageFlagsTo(OriginalPackageFlags); });
84 Вызывает Context.SetupPackage()
86 Объявляет — TInheritedGuardValueAccessors<GetOutputCookingWarnings, SetOutputCookingWarnings> ScopedOutputCookerWarnings(IsCookFlagSet(ECookInitializationFlags::OutputVerboseCookerWarnings));
90 Объявляет — TGuardValue<UE::Cook::FPackageData*> ScopedSavingPackageData(SavingPackageData, &Context.PackageData);
91 Объявляет — TGuardValue<bool> ScopedIsSavingPackage(bIsSavingPackage, true);
94 Объявляет — TGuardValue<bool> ScopedIsCookerLoadingPackage(GIsCookerLoadingPackage, true);
96 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < Context.PlatformsForPackage.Num(); ++PlatformIndex)
98   Объявляет — const ITargetPlatform* TargetPlatform = Context.PlatformsForPackage[PlatformIndex];
99   Вызывает Context.SetupPlatform(TargetPlatform, PlatformIndex)
100   Если (Context.bPlatformSetupSuccessful)
102     Вызывает UE_SCOPED_HIERARCHICAL_COOKTIMER(GEditorSavePackage)
103     Вызывает UE_TRACK_REFERENCING_PLATFORM_SCOPED(TargetPlatform)
105     Объявляет — TMap<UObject*, FObjectSaveOverride> SaveOverrides;
106     Объявляет — FArchiveCookData CookData(*TargetPlatform, *Context.ArchiveCookContext);
107     Объявляет — FSavePackageArgs SaveArgs;
108     Записывает в SaveArgs.TopLevelFlags значение Context.FlagsToCook
109     Записывает в SaveArgs.bForceByteSwapping значение Context.bEndianSwap
110     Записывает в SaveArgs.bWarnOfLongFilename значение false
111     Записывает в SaveArgs.SaveFlags значение Context.SaveFlags
112     Записывает в SaveArgs.ArchiveCookData значение &CookData
113     Записывает в SaveArgs.bSlowTask значение false
114     Записывает в SaveArgs.SavePackageContext значение Context.SavePackageContext
115     Записывает в SaveArgs.InOutSaveOverrides значение &SaveOverrides
117     Вызывает Context.PackageWriter->UpdateSaveArguments(SaveArgs)
118     Объявляет — FSavePackageResultStruct AuthoritativeResult = ESavePackageResult::Error;
119     Объявляет — bool IsFirstPass = true;
120     Цикл — for (;;)
122       Ветка препроцессора — #if !UE_AUTORTFM
123         Фрагмент с неоднозначным синтаксисом — try
126       Вызывает LLM_SCOPE_BYTAG(Cooker_SavePackage)
127       Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(Context.PackageData.GetPackageName(), NAME_None);
128       Если (bSkipSave)
130         Записывает в Context.SavePackageResult значение ESavePackageResult::Success
132       Иначе
134         Записывает в Context.SavePackageResult значение GEditor->Save(Package, Context.World, *Context.PlatFilename, SaveArgs)
137       Ветка препроцессора — #if !UE_AUTORTFM
138         Вложенное определение — catch (std::exception&)
146       Объявляет — bool IsAnotherSaveNeeded = Context.PackageWriter->IsAnotherSaveNeeded(Context.SavePackageResult, SaveArgs);
147       Если (IsFirstPass)
149         Записывает в AuthoritativeResult значение MoveTemp(Context.SavePackageResult)
150         Записывает в IsFirstPass значение false
152       Если (IsAnotherSaveNeeded)
157         Вызывает UPackage::WaitForAsyncFileWrites()
159       Иначе
161         Выходит из ближайшего цикла или switch — break;
164     Записывает в Context.SavePackageResult значение MoveTemp(AuthoritativeResult)
168     Если (Context.SavePackageResult == ESavePackageResult::Success)
170       Вызывает UE_SCOPED_HIERARCHICAL_COOKTIMER(VerifyCanCookPackage)
171       Если (!UAssetManager::Get().VerifyCanCookPackage(this, Package->GetFName()))
173         Записывает в Context.SavePackageResult значение ESavePackageResult::Error
177     Операция — ++this->StatSavedPackageCount
180   Вызывает Context.FinishPlatform()
184 Вызывает ScopedPackageFlags.ExitEarly()
185 Вызывает Context.FinishPackage()
187 Объявляет — constexpr double SavePackageMinDurationLogTimeSeconds = 600.;
188 Объявляет — float SaveDurationSeconds = static_cast<float>(FPlatformTime::Seconds() - SaveStartTime);
189 Вызывает UE_CLOGF(SaveDurationSeconds >= SavePackageMinDurationLogTimeSeconds, LogCook, Display, "SavePackagePerformance: Package %ls took %.0fs to save.", *WriteToString<256>(Package->GetFName()), SaveDurationSeconds)
```

<a id="sym-1121569"></a>

## UCookOnTheFlyServer::SaveCookedPackage::__anon2afd808e0102

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 80 · function

```
UCookOnTheFlyServer::SaveCookedPackage::__anon2afd808e0102()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [Package, OriginalPackageFlags = Package->GetPackageFlags()]
81 Вызывает Package->SetPackageFlagsTo(OriginalPackageFlags)
```

<a id="sym-1121570"></a>

## UCookOnTheFlyServer::CommitUncookedPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 194 · function

```
void UCookOnTheFlyServer::CommitUncookedPackage(UE::Cook::FSaveCookedPackageContext & Context)
```

AST · строки 194–214

```
196 Объявляет — using namespace UE::Cook;
198 Объявляет — UPackage* Package = Context.Package;
199 Объявляет — FOnScopeExit ScopedPackageFlags([Package, OriginalPackageFlags = Package->GetPackageFlags()]() { Package->SetPackageFlagsTo(OriginalPackageFlags); });
203 Вызывает Context.SetupPackage()
205 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < Context.PlatformsForPackage.Num(); ++PlatformIndex)
207   Объявляет — const ITargetPlatform* TargetPlatform = Context.PlatformsForPackage[PlatformIndex];
208   Вызывает Context.SetupPlatform(TargetPlatform, PlatformIndex)
209   Записывает в Context.SavePackageResult значение ESavePackageResult::Canceled
210   Вызывает Context.FinishPlatform()
213 Вызывает Context.FinishPackage()
```

<a id="sym-1121571"></a>

## UCookOnTheFlyServer::CommitUncookedPackage::__anon2afd808e0202

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 200 · function

```
UCookOnTheFlyServer::CommitUncookedPackage::__anon2afd808e0202()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [Package, OriginalPackageFlags = Package->GetPackageFlags()]
201 Вызывает Package->SetPackageFlagsTo(OriginalPackageFlags)
```

<a id="sym-1121572"></a>

## UE::Cook::FSaveCookedPackageContext::FSaveCookedPackageContext

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 219 · function

```
UE::Cook::FSaveCookedPackageContext::FSaveCookedPackageContext(UCookOnTheFlyServer & InCOTFS,UE::Cook::FPackageData & InPackageData,TArrayView<const ITargetPlatform * > InPlatformsForPackage,UE::Cook::FTickStackData & InStackData,EReachability InCommitType)
```

AST · строки 219–233

```
222 Инициализирует — : COTFS(InCOTFS) , PackageData(InPackageData) , PlatformsForPackage(InPlatformsForPackage) , StackData(InStackData) , Package(PackageData.GetPackage()) , PackageName(Package ? Package->GetName() : FString()) , Filename(PackageData.GetFileName().ToString()) , CommitType(InCommitType)
231 Вызывает PlatformDependencies.SetNum(InPlatformsForPackage.Num())
232 Вызывает check(CommitType == EReachability::Runtime || CommitType == EReachability::Build)
```

<a id="sym-1121573"></a>

## UE::Cook::FSaveCookedPackageContext::SetupPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 235 · function

```
void UE::Cook::FSaveCookedPackageContext::SetupPackage()
```

AST · строки 235–260

```
237 Вызывает check(Package && Package->IsFullyLoaded())
238 Вызывает check(Package->GetPathName().Equals(PackageName))
239 Вызывает check(!Filename.IsEmpty())
241 Записывает в Filename значение COTFS.ConvertToFullSandboxPath(*Filename, true)
243 Если (CommitType == EReachability::Runtime)
245   Если (Package->HasAnyPackageFlags(PKG_ReloadingForCooker))
247     Вызывает UE_LOGF(LogCook, Warning, "Package %ls marked as reloading for cook was requested to save", *PackageName)
248     Вызывает UE_LOGF(LogCook, Fatal, "Package %ls marked as reloading for cook was requested to save", *PackageName)
251   Записывает в SaveFlags значение SAVE_Async | (COTFS.IsCookFlagSet(ECookInitializationFlags::Unversioned) ? SAVE_Unversioned : 0)
253   Обновляет SaveFlags операцией |= с COTFS.IsCookFlagSet(ECookInitializationFlags::CookEditorOptional) ? SAVE_Optional : SAVE_None
255   Если (COTFS.CookByTheBookOptions->bCookSoftPackageReferences)
257     Обновляет SaveFlags операцией |= с SAVE_CookSoftPackageReferences
```

<a id="sym-1121574"></a>

## UE::Cook::FSaveCookedPackageContext::SetupPlatform

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 262 · function

```
void UE::Cook::FSaveCookedPackageContext::SetupPlatform(const ITargetPlatform * InTargetPlatform,int32 InPlatformIndex)
```

AST · строки 262–435

```
264 Записывает в PlatformIndex значение InPlatformIndex
265 Записывает в TargetPlatform значение InTargetPlatform
266 Записывает в PlatFilename значение Filename.Replace(TEXT("[Platform]"), *TargetPlatform->PlatformName())
267 Записывает в bPlatformSetupSuccessful значение false
270 Записывает в CookContext значение &COTFS.FindOrCreateSaveContext(TargetPlatform)
271 Записывает в SavePackageContext значение &CookContext->SaveContext
272 Записывает в PackageWriter значение CookContext->PackageWriter
274 Вызывает ArchiveCookContext.Emplace(Package, COTFS.IsDirectorCookByTheBook() ? UE::Cook::ECookType::ByTheBook : UE::Cook::ECookType::OnTheFly, COTFS.GetCookingDLC(), TargetPlatform, &COTFS)
279 Если (CommitType == EReachability::Runtime)
283   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData.GetGenerationHelper();
284   Если (GenerationHelper && !GenerationHelper->IsSaveGenerator())
286     Записывает в SavePackageResult значение ESavePackageResult::ContainsEditorOnlyData
287     Объявляет — const TCHAR* RejectedReason = TEXT("!bCookSaveGeneratorPackage");
288     Если (GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators)
290       Вызывает UE_LOGF(LogCook, Display, "Cooking %ls, Instigator: { %ls } -> Rejected %ls", *PackageName, *(PackageData.GetInstigator(EReachability::Runtime).ToString()), RejectedReason)
293     Иначе
295       Вызывает UE_LOGF(LogCook, Display, "Cooking %ls -> Rejected %ls", *PackageName, RejectedReason)
297     Завершает вызов без значения
300   Иначе
300     Если (COTFS.IsCookFlagSet(ECookInitializationFlags::SkipEditorContent) && (PackageName.StartsWith(TEXT("/Engine/Editor")) || PackageName.StartsWith(TEXT("/Engine/VREditor"))) && !TargetPlatform->HasEditorOnlyData())
304       Записывает в SavePackageResult значение ESavePackageResult::ContainsEditorOnlyData
305       Объявляет — const TCHAR* RejectedReason = TEXT("EngineEditorContent");
306       Если (GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators)
308         Вызывает UE_LOGF(LogCook, Display, "Cooking %ls, Instigator: { %ls } -> Rejected %ls", *PackageName, *(PackageData.GetInstigator(EReachability::Runtime).ToString()), RejectedReason)
311       Иначе
313         Вызывает UE_LOGF(LogCook, Display, "Cooking %ls -> Rejected %ls", *PackageName, RejectedReason)
315       Завершает вызов без значения
318     Иначе
318       Если (!UAssetManager::Get().ShouldCookForPlatform(Package, TargetPlatform))
320         Записывает в SavePackageResult значение ESavePackageResult::ContainsEditorOnlyData
321         Объявляет — const TCHAR* RejectedReason = TEXT("NotAssetManagerShouldCookForPlatform");
322         Если (GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators)
324           Вызывает UE_LOGF(LogCook, Display, "Cooking %ls, Instigator: { %ls } -> Rejected %ls", *PackageName, *(PackageData.GetInstigator(EReachability::Runtime).ToString()), RejectedReason)
327         Иначе
329           Вызывает UE_LOGF(LogCook, Display, "Cooking %ls -> Rejected %ls", *PackageName, RejectedReason)
331         Завершает вызов без значения
334       Иначе
336         Если (TSet<FName>* NeverCookPackages = COTFS.PackageTracker->PlatformSpecificNeverCookPackages.Find(TargetPlatform))
338           Объявляет — FGenerationHelper* ParentGenerationHelper = PackageData.IsGenerated() ? PackageData.GetParentGenerationHelper().GetReference() : nullptr;
341           Если (NeverCookPackages->Find(Package->GetFName()) || (ParentGenerationHelper && NeverCookPackages->Find(ParentGenerationHelper->GetOwner().GetPackageName())))
344             Записывает в SavePackageResult значение ESavePackageResult::ContainsEditorOnlyData
345             Объявляет — const TCHAR* RejectedReason = TEXT("PlatformSpecificNeverCook");
346             Если (GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators)
348               Вызывает UE_LOGF(LogCook, Display, "Cooking %ls, Instigator: { %ls } -> Rejected %ls", *PackageName, *(PackageData.GetInstigator(EReachability::Runtime).ToString()), RejectedReason)
351             Иначе
353               Вызывает UE_LOGF(LogCook, Display, "Cooking %ls -> Rejected %ls", *PackageName, RejectedReason)
355             Завершает вызов без значения
360   Если (!PackageWriter->GetCookCapabilities().bIgnorePathLengthLimits)
362     Объявляет — const FString FullFilename = FPaths::ConvertRelativePathToFull(PlatFilename);
363     Если (FullFilename.Len() >= FPlatformMisc::GetMaxPathLength())
365       Вызывает LogCookerMessage(FString::Printf(TEXT("Couldn't save package, filename is too long (%d >= %d): %s"), FullFilename.Len(), FPlatformMisc::GetMaxPathLength(), *FullFilename), EMessageSeverity::Error)
367       Записывает в SavePackageResult значение ESavePackageResult::Error
368       Завершает вызов без значения
372   Записывает в bEndianSwap значение (!TargetPlatform->IsLittleEndian()) ^ (!PLATFORM_LITTLE_ENDIAN)
374   Если (!TargetPlatform->HasEditorOnlyData())
376     Вызывает Package->SetPackageFlags(PKG_FilterEditorOnly)
378   Иначе
380     Вызывает Package->ClearPackageFlags(PKG_FilterEditorOnly)
384   Объявляет — FPackagePlatformData& PlatformData = PackageData.FindOrAddPlatformData(TargetPlatform);
385   Объявляет — uint32 PlatformSaveFlagsMask = SAVE_AllowTimeout;
386   Записывает в SaveFlags значение (SaveFlags & ~PlatformSaveFlagsMask)
387   Если (!PlatformData.IsSaveTimedOut())
390     Обновляет SaveFlags операцией |= с SAVE_AllowTimeout
394 Если (!bHasDelayLoaded)
397   Записывает в World значение UWorld::FindWorldInPackage(Package)
398   Если (World)
400     Записывает в FlagsToCook значение RF_NoFlags
402   Записывает в bContainsMap значение Package->ContainsMap()
403   Записывает в bHasDelayLoaded значение true
406 Если (CommitType == EReachability::Runtime)
408   Вызывает UE_CLOGF((GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators) && PlatformIndex == 0, LogCook, Display, "Cooking %ls, Instigator: { %ls }", *PackageName, *(PackageData.GetInstigator(EReachability::Runtime).ToString()))
411   Вызывает UE_CLOGF(GCookProgressDisplay & (int32)ECookProgressDisplayMode::PackageNames, LogCook, Display, "Cooking %ls", *PackageName)
414 Иначе
416   Вызывает UE_CLOGF((GCookProgressDisplay & (int32)ECookProgressDisplayMode::Instigators) && PlatformIndex == 0, LogCook, Display, "Committing BuildDependencies for %ls, Instigator: { %ls }", *PackageName, *(PackageData.GetInstigator(EReachability::Build).ToString()))
419   Вызывает UE_CLOGF(GCookProgressDisplay & (int32)ECookProgressDisplayMode::PackageNames, LogCook, Display, "Committing BuildDependencies for %ls", *PackageName)
423 Объявляет — ICookedPackageWriter::FBeginPackageInfo Info;
424 Записывает в Info.PackageName значение Package->GetFName()
425 Записывает в Info.LooseFilePath значение PlatFilename
426 Вызывает PackageWriter->BeginPackage(Info)
427 Если (CookContext->DeterminismManager)
429   Вызывает CookContext->DeterminismManager->BeginPackage(Package, TargetPlatform, PackageWriter)
433 Записывает в bPlatformSetupSuccessful значение true
434 Записывает в SavePackageResult значение ESavePackageResult::Success
```

<a id="sym-1121575"></a>

## UE::Cook::IsRetryErrorCode

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 437 · function

```
bool UE::Cook::IsRetryErrorCode(ESavePackageResult Result)
```

Результат определяет оператор == для левого операнда Result и правого операнда ESavePackageResult::Timeout.

AST · строки 437–440

```
439 Возвращает Result == ESavePackageResult::Timeout
```

<a id="sym-1121576"></a>

## UE::Cook::FSaveCookedPackageContext::FinishPlatform

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 442 · function

```
void UE::Cook::FSaveCookedPackageContext::FinishPlatform()
```

AST · строки 442–587

```
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSaveCookedPackageContext::FinishPlatform)
445 Вызывает check(PlatformIndex >= 0 && PlatformDependencies.IsValidIndex(PlatformIndex))
447 Объявляет — bool bSuccessful = HasSavePackageResult() ? SavePackageResult.IsSuccessful() : false;
448 Объявляет — ECookResult CookResult;
451 Объявляет — TOptional<TArray<FAssetDependency>> OverridePackageDependencies;
452 Объявляет — TOptional<FBuildResultDependenciesMap> GeneratedPackageBuildResultDependencies;
453 Объявляет — TOptional<FAssetPackageData> AssetPackageDataBuffer;
454 Объявляет — TOptional<FAssetPackageData> OverrideAssetPackageData;
455 Объявляет — const FAssetPackageData* AssetPackageData = nullptr;
456 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper;
457 Объявляет — bool bGenerated = false;
458 Если (CommitType == EReachability::Runtime)
460   Записывает в CookResult значение bSuccessful ? ECookResult::Succeeded : ECookResult::Failed
462   Если (GenerationHelper = PackageData.GetGenerationHelper(); GenerationHelper)
464     Вызывает OverridePackageDependencies.Emplace()
465     Вызывает GenerationHelper->FinishGeneratorPlatformSave(PackageData, PlatformIndex == 0, *OverridePackageDependencies)
467   Иначе
467     Если (GenerationHelper = PackageData.GetParentGenerationHelper(); GenerationHelper)
469       Записывает в bGenerated значение true
470       Вызывает OverrideAssetPackageData.Emplace()
471       Вызывает OverridePackageDependencies.Emplace()
472       Вызывает GeneratedPackageBuildResultDependencies.Emplace()
473       Вызывает GenerationHelper->FinishGeneratedPlatformSave(PackageData, TargetPlatform, *OverrideAssetPackageData, *OverridePackageDependencies, *GeneratedPackageBuildResultDependencies)
475       Записывает в AssetPackageData значение OverrideAssetPackageData.GetPtrOrNull()
477   Если (!AssetPackageData)
479     Записывает в AssetPackageDataBuffer значение COTFS.AssetRegistry->GetAssetPackageDataCopy(Package->GetFName())
480     Записывает в AssetPackageData значение AssetPackageDataBuffer.GetPtrOrNull()
483 Иначе
485   Записывает в CookResult значение ECookResult::NotAttempted
489 Если (bPlatformSetupSuccessful || (GenerationHelper && !GenerationHelper->IsSaveGenerator()))
494   Вызывает COTFS.ProcessUnsolicitedPackages()
497   Вызывает COTFS.LogHandler->FlushIncrementalCookLogs()
500   Вызывает CalculatePlatformAgnosticRuntimeDependencies()
501   Вызывает CalculatePlatformRuntimeDependencies()
503   Вызывает CalculateCookDependencies(GenerationHelper.GetReference(), bGenerated, OverridePackageDependencies.GetPtrOrNull() /** const, not modified */, GeneratedPackageBuildResultDependencies.GetPtrOrNull() /** non-const, function sets it to empty */)
506   Вызывает RecordPlatformBuildDependencies()
507   Вызывает RecordCookImportsCheckerData()
510 Если (bPlatformSetupSuccessful)
512   Объявляет — ICookedPackageWriter::FCommitPackageInfo Info;
513   Записывает в Info.Attachments значение GetCommitAttachments()
514   Записывает в Info.Status значение HasSavePackageResult() ? PackageResultToCommitStatus(SavePackageResult.Result) : IPackageWriter::ECommitStatus::NothingToCook
516   Записывает в Info.PackageName значение Package->GetFName()
517   Записывает в Info.PackageHash значение AssetPackageData ? AssetPackageData->GetPackageSavedHash() : FIoHash()
518   Записывает в Info.WriteOptions значение GetCommitWriteOptions()
520   Вызывает PackageWriter->CommitPackage(MoveTemp(Info))
521   Если (CookContext->DeterminismManager)
523     Вызывает CookContext->DeterminismManager->EndPackage()
528 Если (COTFS.IsDirectorCookByTheBook())
530   Объявляет — FPlatformData* PlatformData = COTFS.PlatformManager->GetPlatformData(TargetPlatform);
531   Объявляет — IAssetRegistryReporter& Reporter = *(PlatformData->RegistryReporter);
532   Объявляет — TOptional<TArray<FAssetData>> AssetDatasFromSave;
533   Если (bSuccessful)
535     Вызывает AssetDatasFromSave.Emplace(MoveTemp(SavePackageResult.SavedAssets))
538     Перебор — for (FAssetData& AssetData : *AssetDatasFromSave)
540       Вызывает FAssetRegistryState::FilterTags(AssetData, PlatformData->AssetRegistryDevelopmentSaveOptions)
543   Вызывает Reporter.UpdateAssetRegistryData(Package->GetFName(), Package, CookResult, &SavePackageResult, MoveTemp(AssetDatasFromSave), MoveTemp(OverrideAssetPackageData), MoveTemp(OverridePackageDependencies), COTFS)
548 Если (CommitType == EReachability::Runtime)
551   Объявляет — bool bIsRetryErrorCode = IsRetryErrorCode(SavePackageResult.Result);
552   Если (!bIsRetryErrorCode)
554     Вызывает PackageData.SetPlatformCooked(TargetPlatform, CookResult)
558   Если (bSuccessful)
560     Если (bContainsMap)
562       Обновляет StackData.ResultFlags операцией |= с UCookOnTheFlyServer::COSR_CookedMap
564     Иначе
566       Обновляет StackData.ResultFlags операцией |= с UCookOnTheFlyServer::COSR_CookedPackage
568     Операция — ++COTFS.CookedPackageCountSinceLastGC
572   Если (SavePackageResult.Result == ESavePackageResult::Timeout)
574     Вызывает PackageData.FindOrAddPlatformData(TargetPlatform).SetSaveTimedOut(true)
575     Записывает в bHasTimeOut значение true
577   Обновляет bAnySaveSucceeded операцией |= с bSuccessful
579   Обновляет bHasRetryErrorCode операцией |= с bIsRetryErrorCode
581 Иначе
583   Вызывает PackageData.SetPlatformCommitted(TargetPlatform)
585 Вызывает ArchiveCookContext.Reset()
586 Записывает в PlatformIndex значение -1
```

<a id="sym-1121577"></a>

## UE::Cook::FSaveCookedPackageContext::FinishPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 589 · function

```
void UE::Cook::FSaveCookedPackageContext::FinishPackage()
```

AST · строки 589–703

```
592 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData.GetGenerationHelper();
593 Объявляет — bool bGenerationSkippedSave = GenerationHelper && !GenerationHelper->IsSaveGenerator();
594 Объявляет — bool bAddBuildReferences = CommitType == EReachability::Build || bAnySaveSucceeded;
595 Объявляет — bool bAddRuntimeReferences = CommitType == EReachability::Runtime && (bAnySaveSucceeded || bGenerationSkippedSave) && !COTFS.CookByTheBookOptions->bSkipSoftReferences;
596 Операция — ;
597 Если (bAddBuildReferences || bAddRuntimeReferences)
599   Объявляет — FName PackageFName = Package->GetFName();
600   Если (PlatformsForPackage.Num() == 1)
602     Объявляет — TConstArrayView<const ITargetPlatform*> ReachablePlatforms(&TargetPlatform, 1);
603     Если (bAddRuntimeReferences)
605       Перебор — for (const TPair<FPackageData*, EInstigator>& DependencyPair : PlatformDependencies[0].RuntimeDependencies)
607         Вызывает COTFS.QueueDiscoveredPackage(*DependencyPair.Key, FInstigator(DependencyPair.Value, PackageFName), FDiscoveredPlatformSet(ReachablePlatforms))
611     Если (bAddBuildReferences)
613       Перебор — for (FPackageData* BuildDependency : PlatformDependencies[0].BuildDependencies)
615         Вызывает COTFS.QueueDiscoveredPackage(*BuildDependency, FInstigator(EInstigator::BuildDependency, PackageFName), FDiscoveredPlatformSet(ReachablePlatforms))
620   Иначе
622     Объявляет — TMap<FPackageData*, TMap<EInstigator, TArray<const ITargetPlatform*>>> PackagePlatformsForInstigator;
623     Цикл — for (int32 LocalIndex = 0; LocalIndex < PlatformsForPackage.Num(); ++LocalIndex)
625       Объявляет — const FPlatformDiscoveryData& DData = PlatformDependencies[LocalIndex];
626       Объявляет — const ITargetPlatform* CurrentPlatform = PlatformsForPackage[LocalIndex];
628       Если (bAddRuntimeReferences)
633         Перебор — for (const TPair<FPackageData*, EInstigator>& PackagePlatformPair : DData.RuntimeDependencies)
635           Объявляет — TMap<EInstigator, TArray<const ITargetPlatform*>>& TargetMap = PackagePlatformsForInstigator.FindOrAdd(PackagePlatformPair.Key);
637           Вызывает TargetMap.FindOrAdd(PackagePlatformPair.Value).Add(CurrentPlatform)
641       Если (bAddBuildReferences)
644         Перебор — for (FPackageData* BuildDependency : DData.BuildDependencies)
646           Объявляет — TMap<EInstigator, TArray<const ITargetPlatform*>>& TargetMap = PackagePlatformsForInstigator.FindOrAdd(BuildDependency);
648           Вызывает TargetMap.FindOrAdd(EInstigator::BuildDependency).Add(CurrentPlatform)
652     Перебор — for (const TPair<FPackageData*, TMap<EInstigator, TArray<const ITargetPlatform*>>>& PackagePair : PackagePlatformsForInstigator)
655       Перебор — for (const TPair<EInstigator, TArray<const ITargetPlatform*>>& InstigatorPair : PackagePair.Value)
657         Вызывает COTFS.QueueDiscoveredPackage(*PackagePair.Key, UE::Cook::FInstigator(InstigatorPair.Key, PackageFName), FDiscoveredPlatformSet(InstigatorPair.Value))
665 Если (CommitType == EReachability::Runtime)
667   Если (COTFS.IsDebugRecordUnsolicited())
669     Объявляет — TMap<FPackageData*, EInstigator> AllPlatformDependenciesBuffer;
670     Объявляет — TMap<FPackageData*, EInstigator>* AllPlatformDependencies = &PlatformDependencies[0].RuntimeDependencies;
671     Если (PlatformsForPackage.Num() > 1)
673       Записывает в AllPlatformDependencies значение &AllPlatformDependenciesBuffer
674       Цикл — for (int32 LocalIndex = 0; LocalIndex < PlatformsForPackage.Num(); ++LocalIndex)
676         Вызывает AllPlatformDependenciesBuffer.Append(PlatformDependencies[LocalIndex].RuntimeDependencies)
680     Вызывает FDiagnostics::AnalyzeHiddenDependencies(COTFS, PackageData, PackageData.GetDiscoveredDependencies(nullptr /* PlatformAgnostic TargetPlatform*/), *AllPlatformDependencies, PlatformsForPackage, COTFS.bOnlyEditorOnlyDebug, COTFS.bHiddenDependenciesDebug)
685   Если (!bHasRetryErrorCode)
687     Если (COTFS.IsCookOnTheFlyMode() && PackageData.GetUrgency() != EUrgency::Blocking && (!COTFS.CookOnTheFlyRequestManager || COTFS.CookOnTheFlyRequestManager->ShouldUseLegacyScheduling()))
691       Если (FPaths::FileExists(Filename))
693         Вызывает COTFS.PackageTracker->UnsolicitedCookedPackages.AddCookedPackage( FFilePlatformRequest(PackageData.GetFileName(), EInstigator::Unspecified, PlatformsForPackage))
696         Ветка препроцессора — #if DEBUG_COOKONTHEFLY
697           Вызывает UE_LOGF(LogCook, Display, "UnsolicitedCookedPackages: %ls", *Filename)
```

<a id="sym-1121578"></a>

## UE::Cook::FSaveCookedPackageContext::CalculatePlatformAgnosticRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 705 · function

```
void UE::Cook::FSaveCookedPackageContext::CalculatePlatformAgnosticRuntimeDependencies()
```

AST · строки 705–774

```
707 Если (bPlatformAgnosticDependenciesCalculated)
709   Завершает вызов без значения
711 Записывает в bPlatformAgnosticDependenciesCalculated значение true
713 Объявляет — FName PackageFName = PackageData.GetPackageName();
714 Перебор — for (FName LocalizedPackageName : FRequestCluster::GetLocalizationReferences(PackageFName, COTFS))
716   Объявляет — UE::Cook::FPackageData* LocalizedPackageData = COTFS.PackageDatas->TryAddPackageDataByPackageName(LocalizedPackageName);
717   Если (LocalizedPackageData)
719     Вызывает AddDependency(PlatformAgnosticDependencies, LocalizedPackageData, false /* bHard */)
723 Перебор — for (FName AMPackageName : FRequestCluster::GetAssetManagerReferences(PackageFName))
725   Объявляет — UE::Cook::FPackageData* AMPackageData = COTFS.PackageDatas->TryAddPackageDataByPackageName(AMPackageName);
726   Если (AMPackageData)
728     Вызывает AddDependency(PlatformAgnosticDependencies, AMPackageData, false /* bHard */)
734 Объявляет — TSet<FName> SoftObjectPackages;
735 Вызывает GRedirectCollector.ProcessSoftObjectPathPackageList(PackageFName, false /* bGetEditorOnly */, SoftObjectPackages)
736 Перебор — for (FName SoftObjectPackage : SoftObjectPackages)
738   Объявляет — TMap<FSoftObjectPath, FSoftObjectPath> RedirectedPaths;
741   Если (COTFS.ContainsRedirector(SoftObjectPackage, RedirectedPaths))
743     Перебор — for (TPair<FSoftObjectPath, FSoftObjectPath>& RedirectedPath : RedirectedPaths)
745       Вызывает GRedirectCollector.AddAssetPathRedirection(RedirectedPath.Key, RedirectedPath.Value)
749   Объявляет — UE::Cook::FPackageData* SoftObjectPackageData = COTFS.PackageDatas->TryAddPackageDataByPackageName(SoftObjectPackage);
750   Если (SoftObjectPackageData)
752     Если (!COTFS.bSkipOnlyEditorOnly)
754       Вызывает AddDependency(PlatformAgnosticDependencies, SoftObjectPackageData, false /* bHard */)
757     Если (COTFS.IsDebugRecordUnsolicited())
759       Вызывает PackageData.AddDiscoveredDependency(EDiscoveredPlatformSet::CopyFromInstigator, SoftObjectPackageData, EInstigator::Unspecified)
766 Объявляет — TMap<FPackageData*, EInstigator>* DiscoveredDependencies = PackageData.GetDiscoveredDependencies(nullptr /* PlatformAgnostic */);
767 Если (DiscoveredDependencies)
769   Перебор — for (TPair<FPackageData*, EInstigator>& Pair : *DiscoveredDependencies)
771     Вызывает AddDependency(PlatformAgnosticDependencies, Pair.Key, false /* bHard */)
```

<a id="sym-1121579"></a>

## UE::Cook::FSaveCookedPackageContext::CalculatePlatformRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 776 · function

```
void UE::Cook::FSaveCookedPackageContext::CalculatePlatformRuntimeDependencies()
```

AST · строки 776–812

```
778 Вызывает check(PlatformDependencies.IsValidIndex(PlatformIndex))
779 Объявляет — TMap<FPackageData*, EInstigator>& CurrentDependencies = PlatformDependencies[PlatformIndex].RuntimeDependencies;
780 Вызывает CurrentDependencies.Reset()
782 Вызывает CurrentDependencies.Append(PlatformAgnosticDependencies)
785 Объявляет — FName PackageFName = Package->GetFName();
786 Если (HasSavePackageResult())
788   Объявляет — TConstArrayView<const ITargetPlatform*> ReachablePlatforms(&TargetPlatform, 1);
789   Перебор — for (const TArray<FName>* DependencyNames : { &SavePackageResult.ImportPackages, &SavePackageResult.SoftPackageReferences })
791     Объявляет — bool bHard = DependencyNames == &SavePackageResult.ImportPackages;
792     Перебор — for (FName DependencyName : *DependencyNames)
794       Объявляет — UE::Cook::FPackageData* DependencyData = COTFS.PackageDatas->TryAddPackageDataByPackageName(DependencyName);
795       Если (DependencyData)
797         Вызывает AddDependency(CurrentDependencies, DependencyData, bHard)
804 Объявляет — TMap<FPackageData*, EInstigator>* DiscoveredDependencies = PackageData.GetDiscoveredDependencies(TargetPlatform);
805 Если (DiscoveredDependencies)
807   Перебор — for (TPair<FPackageData*, EInstigator>& Pair : *DiscoveredDependencies)
809     Вызывает AddDependency(CurrentDependencies, Pair.Key, false /* bHard */)
```

<a id="sym-1121580"></a>

## UE::Cook::FSaveCookedPackageContext::GetPlatformRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 814 · function

```
TArray<FName> UE::Cook::FSaveCookedPackageContext::GetPlatformRuntimeDependencies() const
```

AST · строки 814–823

```
816 Объявляет — TArray<FName> PlatformDependencyNames;
817 Вызывает PlatformDependencyNames.Reserve(PlatformDependencies[PlatformIndex].RuntimeDependencies.Num())
818 Перебор — for (const TPair<FPackageData*, EInstigator>& DependencyPair : PlatformDependencies[PlatformIndex].RuntimeDependencies)
820   Вызывает PlatformDependencyNames.Add(DependencyPair.Key->GetPackageName())
822 Возвращает PlatformDependencyNames
```

<a id="sym-1121581"></a>

## UE::Cook::FBuildDependencyHarvestArchive::FBuildDependencyHarvestArchive

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 829 · function

```
UE::Cook::FBuildDependencyHarvestArchive::FBuildDependencyHarvestArchive(UPackage * InPackage,FArchiveCookContext & ArchiveCookContext,FObjectSaveContextData & InObjectSaveContextData)
```

AST · строки 829–838

```
831 Инициализирует — : ObjectSaveContextData(InObjectSaveContextData) , ObjectSavePackageSerializeContext(ObjectSaveContextData) , ArchiveSavePackageData(ObjectSavePackageSerializeContext, InObjectSaveContextData.TargetPlatform, &ArchiveCookContext)
836 Вызывает SetArchiveFlags(ArchiveSavePackageData, InPackage->HasAnyPackageFlags(PKG_FilterEditorOnly), (ObjectSaveContextData.SaveFlags & SAVE_Unversioned) != 0, true /* bCooking */)
```

<a id="sym-1121582"></a>

## UE::Cook::FSaveCookedPackageContext::CalculateCookDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 851 · function

```
void UE::Cook::FSaveCookedPackageContext::CalculateCookDependencies(FGenerationHelper * GenerationHelper,bool bGenerated,const TArray<FAssetDependency> * ExtraArDependencies,FBuildResultDependenciesMap * ExtraBuildResultDependencies)
```

AST · строки 851–943

```
854 Если (!COTFS.bDependencyTrackingEnabled)
856   Завершает вызов без значения
859 Вызывает UE_SCOPED_HIERARCHICAL_COOKTIMER(TargetDomainDependencies)
860 Объявляет — FBuildResultDependenciesMap BuildResultDependencies;
861 Объявляет — TArray<FName> PlatformRuntimeDependencies;
862 Объявляет — TConstArrayView<FName> UntrackedSoftPackageReferences;
863 Объявляет — TConstArrayView<UObject*> Imports;
864 Объявляет — TConstArrayView<UObject*> Exports;
865 Объявляет — TConstArrayView<UE::SavePackageUtilities::FPreloadDependency> PreloadDependencies;
867 Записывает в PlatformRuntimeDependencies значение GetPlatformRuntimeDependencies()
868 Если (ExtraArDependencies)
870   Вызывает PlatformRuntimeDependencies.Reserve(PlatformRuntimeDependencies.Num() + ExtraArDependencies->Num())
871   Перебор — for (const FAssetDependency& Dependency : *ExtraArDependencies)
873     Вызывает PlatformRuntimeDependencies.Add(Dependency.AssetId.PackageName)
876 Если (ExtraBuildResultDependencies)
878   Вызывает BuildResultDependencies.Append(MoveTemp(*ExtraBuildResultDependencies))
880 Объявляет — bool bHasSavePackageResult = HasSavePackageResult();
881 Объявляет — FSavePackageResultStruct* LocalSavePackageResult = bHasSavePackageResult ? &SavePackageResult : nullptr;
883 Если (!bHasSavePackageResult)
892   Объявляет — FObjectSaveContextData ObjectSaveContextData;
893   Вызывает ObjectSaveContextData.Set(Package, TargetPlatform, FPackagePath(), SaveFlags)
894   Записывает в ObjectSaveContextData.CookType значение COTFS.GetCookType()
895   Записывает в ObjectSaveContextData.CookingDLC значение COTFS.GetCookingDLC()
896   Записывает в ObjectSaveContextData.CookInfo значение &COTFS
897   Записывает в ObjectSaveContextData.ObjectSaveContextPhase значение EObjectSaveContextPhase::CookDependencyHarvest
899   Объявляет — UE::Cook::FCookEventContext CookEventContext(ObjectSaveContextData);
900   Объявляет — FBuildDependencyHarvestArchive Harvester(Package, *ArchiveCookContext, ObjectSaveContextData);
902   Перебор — for (FCachedObjectInOuter& CachedObjectInOuter : PackageData.GetCachedObjectsInOuter())
904     Объявляет — UObject* Object = CachedObjectInOuter.Object.Get();
904     Операция — ;
905     Записывает в ObjectSaveContextData.Object значение Object
906     Если (Object)
908       Вызывает Object->OnCookEvent(ECookEvent::PlatformCookDependencies, CookEventContext)
909       Вызывает Object->Serialize(Harvester)
913   Записывает в BuildResultDependencies значение MoveTemp(ObjectSaveContextData.BuildResultDependencies)
914   Перебор — for (FSoftObjectPath& RuntimeDependency : ObjectSaveContextData.CookRuntimeDependencies)
916     Объявляет — FName PackageDependency = RuntimeDependency.GetLongPackageFName();
917     Если (!PackageDependency.IsNone())
919       Вызывает PlatformRuntimeDependencies.Add(PackageDependency)
924 Если (bHasSavePackageResult)
926   Вызывает BuildResultDependencies.Append(MoveTemp(LocalSavePackageResult->BuildResultDependencies))
927   Вызывает PlatformRuntimeDependencies.Append(MoveTemp(LocalSavePackageResult->SoftPackageReferences))
928   Записывает в UntrackedSoftPackageReferences значение LocalSavePackageResult->UntrackedSoftPackageReferences
929   Записывает в Imports значение LocalSavePackageResult->Imports
930   Записывает в Exports значение LocalSavePackageResult->Exports
931   Записывает в PreloadDependencies значение LocalSavePackageResult->PreloadDependencies
933 Объявляет — const FBuildResultDependenciesMap* LoadDependencies = PackageData.GetLoadDependencies();
934 Вызывает checkf(LoadDependencies, TEXT("LoadDependencies not found during save of package %s. LoadDependencies are supposted to be created by LoadPackageInQueue before entering the Save state."), *PackageData.GetPackageName().ToString())
937 Вызывает BuildResultDependencies.Append(*LoadDependencies)
939 Записывает в PlatformCookAttachments значение FIncrementalCookAttachments::Collect(Package, TargetPlatform, MoveTemp(BuildResultDependencies), bHasSavePackageResult, UntrackedSoftPackageReferences, GenerationHelper, bGenerated, MoveTemp(PlatformRuntimeDependencies), Imports, Exports, PreloadDependencies, PackageData.GetLogMessages())
```

<a id="sym-1121583"></a>

## UE::Cook::FSaveCookedPackageContext::RecordPlatformBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 945 · function

```
void UE::Cook::FSaveCookedPackageContext::RecordPlatformBuildDependencies()
```

AST · строки 945–963

```
947 Если (!COTFS.bDependencyTrackingEnabled)
949   Завершает вызов без значения
952 Объявляет — TSet<FPackageData*>& CurrentDependencies = PlatformDependencies[PlatformIndex].BuildDependencies;
953 Объявляет — TArray<FName, TInlineAllocator<10>> TransitiveBuildDependencies;
954 Вызывает PlatformCookAttachments.Artifacts.GetTransitiveBuildDependencies(TransitiveBuildDependencies)
955 Перебор — for (FName TransitivePackageName : TransitiveBuildDependencies)
957   Объявляет — FPackageData* BuildPackageData = COTFS.PackageDatas->TryAddPackageDataByPackageName(TransitivePackageName);
958   Если (BuildPackageData)
960     Вызывает CurrentDependencies.Add(BuildPackageData)
```

<a id="sym-1121584"></a>

## UE::Cook::FSaveCookedPackageContext::RecordCookImportsCheckerData

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 965 · function

```
void UE::Cook::FSaveCookedPackageContext::RecordCookImportsCheckerData()
```

AST · строки 965–984

```
967 Если (HasSavePackageResult())
969   Объявляет — FEDLCookCheckerThreadState& CookChecker = FEDLCookCheckerThreadState::Get();
970   Перебор — for (UObject* Import : SavePackageResult.Imports)
972     Вызывает CookChecker.AddImport(Import, Package)
974   Перебор — for (UObject* Export : SavePackageResult.Exports)
976     Вызывает CookChecker.AddExport(Export)
978   Перебор — for (UE::SavePackageUtilities::FPreloadDependency& PreloadDependency : SavePackageResult.PreloadDependencies)
980     Вызывает CookChecker.AddArc(PreloadDependency.TargetObject, PreloadDependency.bTargetIsSerialize, PreloadDependency.SourceObject, PreloadDependency.bSourceIsSerialize)
```

<a id="sym-1121585"></a>

## UE::Cook::FSaveCookedPackageContext::GetCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 986 · function

```
TArray<IPackageWriter::FCommitAttachmentInfo> UE::Cook::FSaveCookedPackageContext::GetCommitAttachments()
```

AST · строки 986–1016

```
988 Объявляет — using namespace UE::Cook::Artifact;
989 Объявляет — FAppendPackageMetaDataContext Context;
990 Записывает в Context.Package значение Package
992 Перебор — for (const TRefCountPtr<UE::Cook::ICookArtifact>& Artifact : COTFS.CookArtifacts)
994   Вызывает Artifact->AppendPackageMetadata(Context)
997 Если (!COTFS.bLegacyBuildDependencies)
999   Вызывает PlatformCookAttachments.AppendCommitAttachments(Context)
1001 Если (CookContext->DeterminismManager)
1003   Вызывает CookContext->DeterminismManager->AppendCommitAttachments(Context)
1006 Объявляет — TArray<IPackageWriter::FCommitAttachmentInfo> Result;
1007 Вызывает Result.Reserve(Context.Entries.Num())
1008 Перебор — for (FAppendPackageMetaDataContext::FEntry& PackageMetaEntry : Context.Entries)
1010   Объявляет — IPackageWriter::FCommitAttachmentInfo& Info = Result.Emplace_GetRef();
1011   Записывает в Info.Key значение PackageMetaEntry.Key
1012   Записывает в Info.Value значение MoveTemp(PackageMetaEntry.Value)
1013   Записывает в Info.FieldStorage значение PackageMetaEntry.FieldStorage
1015 Возвращает Result
```

<a id="sym-1121586"></a>

## UE::Cook::FSaveCookedPackageContext::GetCommitWriteOptions

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 1018 · function

```
IPackageWriter::EWriteOptions UE::Cook::FSaveCookedPackageContext::GetCommitWriteOptions() const
```

AST · строки 1018–1031

```
1020 Объявляет — IPackageWriter::EWriteOptions Result = IPackageWriter::EWriteOptions::None;
1021 Если (!COTFS.bSkipSave)
1023   Обновляет Result операцией |= с IPackageWriter::EWriteOptions::Write
1025   Если (COTFS.IsDirectorCookByTheBook())
1027     Обновляет Result операцией |= с IPackageWriter::EWriteOptions::ComputeHash
1030 Возвращает Result
```

<a id="sym-1121587"></a>

## UE::Cook::FSaveCookedPackageContext::AddDependency

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 1033 · function

```
void UE::Cook::FSaveCookedPackageContext::AddDependency(TMap<FPackageData *,EInstigator> & InDependencies,FPackageData * PackageData,bool bHard)
```

AST · строки 1033–1045

```
1036 Объявляет — EInstigator& Existing = InDependencies.FindOrAdd(PackageData, EInstigator::Unspecified);
1037 Если (bHard)
1039   Записывает в Existing значение EInstigator::SaveTimeHardDependency
1041 Иначе
1041   Если (Existing == EInstigator::Unspecified)
1043     Записывает в Existing значение EInstigator::SoftDependency
```

<a id="sym-1121588"></a>

## UE::Cook::FSaveCookedPackageContext::HasSavePackageResult

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.cpp, строка 1047 · function

```
bool UE::Cook::FSaveCookedPackageContext::HasSavePackageResult() const
```

Результат определяет оператор == для левого операнда CommitType и правого операнда EReachability::Runtime.

AST · строки 1047–1050

```
1049 Возвращает CommitType == EReachability::Runtime
```

<a id="sym-1121589"></a>

## UE::Cook::FSaveCookedPackageContext::FSaveCookedPackageContext

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 39 · prototype

```
UE::Cook::FSaveCookedPackageContext::FSaveCookedPackageContext(UCookOnTheFlyServer & InCOTFS,UE::Cook::FPackageData & InPackageData,TArrayView<const ITargetPlatform * > InPlatformsForPackage,UE::Cook::FTickStackData & StackData,EReachability InCommitType)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121572)

<a id="sym-1121590"></a>

## UE::Cook::FSaveCookedPackageContext::SetupPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 44 · prototype

```
void UE::Cook::FSaveCookedPackageContext::SetupPackage()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121573)

Комментарий исходника

```
Hooks used by friends
```

<a id="sym-1121591"></a>

## UE::Cook::FSaveCookedPackageContext::SetupPlatform

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 45 · prototype

```
void UE::Cook::FSaveCookedPackageContext::SetupPlatform(const ITargetPlatform * InTargetPlatform,int32 InPlatformIndex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121574)

<a id="sym-1121592"></a>

## UE::Cook::FSaveCookedPackageContext::FinishPlatform

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 46 · prototype

```
void UE::Cook::FSaveCookedPackageContext::FinishPlatform()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121576)

<a id="sym-1121593"></a>

## UE::Cook::FSaveCookedPackageContext::FinishPackage

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 47 · prototype

```
void UE::Cook::FSaveCookedPackageContext::FinishPackage()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121577)

<a id="sym-1121594"></a>

## UE::Cook::FSaveCookedPackageContext::CalculatePlatformAgnosticRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 50 · prototype

```
void UE::Cook::FSaveCookedPackageContext::CalculatePlatformAgnosticRuntimeDependencies()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121578)

Комментарий исходника

```
private helper functions
```

<a id="sym-1121595"></a>

## UE::Cook::FSaveCookedPackageContext::CalculatePlatformRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 51 · prototype

```
void UE::Cook::FSaveCookedPackageContext::CalculatePlatformRuntimeDependencies()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121579)

<a id="sym-1121596"></a>

## UE::Cook::FSaveCookedPackageContext::GetPlatformRuntimeDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 52 · prototype

```
TArray<FName> UE::Cook::FSaveCookedPackageContext::GetPlatformRuntimeDependencies() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121580)

<a id="sym-1121597"></a>

## UE::Cook::FSaveCookedPackageContext::CalculateCookDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 53 · prototype

```
void UE::Cook::FSaveCookedPackageContext::CalculateCookDependencies(FGenerationHelper * GenerationHelper,bool bGenerated,const TArray<FAssetDependency> * ExtraARDependencies,FBuildResultDependenciesMap * ExtraBuildResultDependencies)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121582)

<a id="sym-1121598"></a>

## UE::Cook::FSaveCookedPackageContext::RecordPlatformBuildDependencies

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 55 · prototype

```
void UE::Cook::FSaveCookedPackageContext::RecordPlatformBuildDependencies()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121583)

<a id="sym-1121599"></a>

## UE::Cook::FSaveCookedPackageContext::RecordCookImportsCheckerData

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 56 · prototype

```
void UE::Cook::FSaveCookedPackageContext::RecordCookImportsCheckerData()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121584)

<a id="sym-1121600"></a>

## UE::Cook::FSaveCookedPackageContext::HasSavePackageResult

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 57 · prototype

```
bool UE::Cook::FSaveCookedPackageContext::HasSavePackageResult() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121588)

<a id="sym-1121601"></a>

## UE::Cook::FSaveCookedPackageContext::GetCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 59 · prototype

```
TArray<IPackageWriter::FCommitAttachmentInfo> UE::Cook::FSaveCookedPackageContext::GetCommitAttachments()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121585)

<a id="sym-1121602"></a>

## UE::Cook::FSaveCookedPackageContext::GetCommitWriteOptions

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 60 · prototype

```
IPackageWriter::EWriteOptions UE::Cook::FSaveCookedPackageContext::GetCommitWriteOptions() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121586)

<a id="sym-1121603"></a>

## UE::Cook::FSaveCookedPackageContext::AddDependency

Source/Editor/UnrealEd/Private/Cooker/CookSavePackage.h, строка 61 · prototype

```
void UE::Cook::FSaveCookedPackageContext::AddDependency(TMap<FPackageData *,EInstigator> & InDependencies,FPackageData * PackageData,bool bHard)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121587)

<a id="sym-1121604"></a>

## UE::Cook::Sockets::CloseSocket

Source/Editor/UnrealEd/Private/Cooker/CookSockets.cpp, строка 16 · function

```
void UE::Cook::Sockets::CloseSocket(FSocket * & Socket)
```

AST · строки 16–24

```
18 Если (Socket)
20   Вызывает Socket->Close()
21   Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
22   Записывает в Socket значение nullptr
```

<a id="sym-1121605"></a>

## UE::Cook::Sockets::CreateListenSocket

Source/Editor/UnrealEd/Private/Cooker/CookSockets.cpp, строка 26 · function

```
FSocket * UE::Cook::Sockets::CreateListenSocket(int32 & InOutPort,TSharedPtr<FInternetAddr> & OutAddr,FString & OutConnectAuthority,const TCHAR * SocketDebugName,FString & OutErrorReason)
```

AST с фрагментами · строки 26–73

```
29 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
30 Записывает в OutAddr значение SocketSubsystem->GetLocalBindAddr(*GLog)
34 Объявляет — TSharedPtr<FInternetAddr> ConnectAuthorityAddr = SocketSubsystem->GetAddressFromString(TEXT("127.0.0.1"));
36 Вызывает OutAddr->SetPort(InOutPort)
37 Объявляет — FSocket* LocalSocket = SocketSubsystem->CreateSocket(NAME_Stream, SocketDebugName, OutAddr->GetProtocolType());
38 Если (!LocalSocket)
40   Записывает в OutErrorReason значение TEXT("Could not create listen socket")
41   Возвращает nullptr
44 Операция — ON_SCOPE_EXIT { CloseSocket(LocalSocket); }
49 Вызывает LocalSocket->SetReuseAddr(false)
50 Вызывает LocalSocket->SetNoDelay(true)
51 Вызывает LocalSocket->SetNonBlocking(true)
53 Если (!LocalSocket->Bind(*OutAddr))
55   Записывает в OutErrorReason значение FString::Printf(TEXT("Failed to bind listen socket %s"), *OutAddr->ToString(true /* bAppendPort */))
56   Возвращает nullptr
58 Объявляет — int32 MaxBacklog = 16;
59 Если (!LocalSocket->Listen(MaxBacklog))
61   Записывает в OutErrorReason значение FString::Printf(TEXT("Failed to listen to socket %s"), *OutAddr->ToString(true /* bAppendPort */))
62   Возвращает nullptr
65 Записывает в InOutPort значение LocalSocket->GetPortNo()
66 Вызывает OutAddr->SetPort(InOutPort)
67 Вызывает ConnectAuthorityAddr->SetPort(InOutPort)
68 Записывает в OutConnectAuthority значение ConnectAuthorityAddr->ToString(true /* bAppendPort */)
70 Объявляет — FSocket* OutSocket = LocalSocket;
71 Записывает в LocalSocket значение nullptr
72 Возвращает OutSocket
```

<a id="sym-1121606"></a>

## UE::Cook::Sockets::ConnectToHost

Source/Editor/UnrealEd/Private/Cooker/CookSockets.cpp, строка 75 · function

```
FSocket * UE::Cook::Sockets::ConnectToHost(FInternetAddr & HostAddr,const TCHAR * SocketDebugName)
```

AST · строки 75–91

```
77 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
78 Объявляет — FSocket* Socket = SocketSubsystem->CreateSocket(NAME_Stream, SocketDebugName, HostAddr.GetProtocolType());
79 Если (Socket == nullptr)
81   Возвращает nullptr
84 Вызывает Socket->SetNonBlocking(true)
85 Если (!Socket->Connect(HostAddr))
87   Вызывает CloseSocket(Socket)
88   Возвращает nullptr
90 Возвращает Socket
```

<a id="sym-1121607"></a>

## UE::Cook::Sockets::GetAddressFromStringWithPort

Source/Editor/UnrealEd/Private/Cooker/CookSockets.cpp, строка 93 · function

```
TSharedPtr<FInternetAddr> UE::Cook::Sockets::GetAddressFromStringWithPort(FStringView Text)
```

AST · строки 93–124

```
95 Объявляет — int32 PortValue = -1;
96 Объявляет — int32 PortStartIndex;
97 Если (Text.FindLastChar(':', PortStartIndex))
99   Если (PortStartIndex == 0)
101     Вызывает UE_LOGF(LogSockets, Warning, "Could not serialize %.*ls, it is missing the <Addr>: prefix.", Text.Len(), Text.GetData())
103     Возвращает TSharedPtr<FInternetAddr>()
105   Если (!LexTryParseString(PortValue, *WriteToString<16>(Text.RightChop(PortStartIndex + 1))))
107     Записывает в PortValue значение -1
110 Если (PortValue < 0)
112   Вызывает UE_LOGF(LogSockets, Warning, "Could not serialize %.*ls, it is missing the :<Port> suffix.", Text.Len(), Text.GetData())
114   Возвращает TSharedPtr<FInternetAddr>()
117 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
118 Объявляет — TSharedPtr<FInternetAddr> Result = SocketSubsystem->GetAddressFromString(FString(Text.Mid(0, PortStartIndex)));
119 Если (Result)
121   Вызывает Result->SetPort(PortValue)
123 Возвращает Result
```

<a id="sym-1121608"></a>

## UE::Cook::Sockets::CloseSocket

Source/Editor/UnrealEd/Private/Cooker/CookSockets.h, строка 18 · prototype

```
void UE::Cook::Sockets::CloseSocket(FSocket * & Socket)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121604)

Комментарий исходника

```
Destruct Socket as gracefully as possible. Sets Socket to nullptr. Early exits if Socket is already null.
```

<a id="sym-1121609"></a>

## UE::Cook::Sockets::CreateListenSocket

Source/Editor/UnrealEd/Private/Cooker/CookSockets.h, строка 32 · prototype

```
FSocket * UE::Cook::Sockets::CreateListenSocket(int32 & InOutPort,TSharedPtr<FInternetAddr> & OutAddr,FString & OutConnectAuthority,const TCHAR * SocketDebugName,FString & OutErrorReason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121605)

Комментарий исходника

```
Create a socket to listen for incoming connections on the given port.

@param InOutPort: On input, the desired listening port.
    On output, the selected port if desired listening port was 0, otherwise unchanged.
@param OutAddr: The address being listened to at the OS socket level, e.g. 0.0.0.0:<port>. 
@param OutConnectAuthority: The URI authority other processes should connect to, e.g. 192.168.1.10:<port>.
@param SocketDebugName: String used in logs sent for the socket.
@param OutErrorReason: Reason why creation failed if return value is nullptr.

@return Valid socket or nullptr on failure.
```

<a id="sym-1121610"></a>

## UE::Cook::Sockets::ConnectToHost

Source/Editor/UnrealEd/Private/Cooker/CookSockets.h, строка 36 · prototype

```
FSocket * UE::Cook::Sockets::ConnectToHost(FInternetAddr & Host,const TCHAR * SocketDebugName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121606)

Комментарий исходника

```
Create a socket to create to a Host using an InternetAddr created from e.g. OutConnectURI from CreateListenSocket.
```

<a id="sym-1121611"></a>

## UE::Cook::Sockets::GetAddressFromStringWithPort

Source/Editor/UnrealEd/Private/Cooker/CookSockets.h, строка 39 · prototype

```
TSharedPtr<FInternetAddr> UE::Cook::Sockets::GetAddressFromStringWithPort(FStringView Text)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121607)

Комментарий исходника

```
Convert "<addr>:<port>"" into InternetAddr, e.g. "192.168.1.10:48000" or "2001:0db8:85a3:0000:0000:8a2e:0370:7334:48000"
```

<a id="sym-1121612"></a>

## LLM_DEFINE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 25 · prototype

```
LLM_DEFINE_TAG(Cooker_CachedPlatformData)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1121613"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogCookGenerationHelper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1121614"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 31 · function

```
const TCHAR * UE::Cook::LexToString(EStateChangeReason Reason)
```

AST · строки 31–55

```
33 Выбор ветви — switch (Reason)
35   Ветка EStateChangeReason::Completed
35     Возвращает TEXT("Completed")
36   Ветка EStateChangeReason::DoneForNow
36     Возвращает TEXT("DoneForNow")
37   Ветка EStateChangeReason::SaveError
37     Возвращает TEXT("SaveError")
38   Ветка EStateChangeReason::RecreateObjectCache
38     Возвращает TEXT("RecreateObjectCache")
39   Ветка EStateChangeReason::CookerShutdown
39     Возвращает TEXT("CookerShutdown")
40   Ветка EStateChangeReason::ReassignAbortedPackages
40     Возвращает TEXT("ReassignAbortedPackages")
41   Ветка EStateChangeReason::Retraction
41     Возвращает TEXT("Retraction")
42   Ветка EStateChangeReason::Discovered
42     Возвращает TEXT("Discovered")
43   Ветка EStateChangeReason::Requested
43     Возвращает TEXT("Requested")
44   Ветка EStateChangeReason::RequestCluster
44     Возвращает TEXT("RequestCluster")
45   Ветка EStateChangeReason::DirectorRequest
45     Возвращает TEXT("DirectorRequest")
46   Ветка EStateChangeReason::Loaded
46     Возвращает TEXT("Loaded")
47   Ветка EStateChangeReason::Saved
47     Возвращает TEXT("Saved")
48   Ветка EStateChangeReason::CookSuppressed
48     Возвращает TEXT("CookSuppressed")
49   Ветка EStateChangeReason::GarbageCollected
49     Возвращает TEXT("GarbageCollected")
50   Ветка EStateChangeReason::GeneratorPreGarbageCollected
50     Возвращает TEXT("GeneratorPreGarbageCollected")
51   Ветка EStateChangeReason::ForceRecook
51     Возвращает TEXT("ForceRecook")
52   Ветка EStateChangeReason::UrgencyUpdated
52     Возвращает TEXT("UrgencyUpdated")
53   Ветка default
53     Возвращает TEXT("Invalid")
```

<a id="sym-1121615"></a>

## UE::Cook::IsTerminalStateChange

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 57 · function

```
bool UE::Cook::IsTerminalStateChange(EStateChangeReason Reason)
```

AST · строки 57–67

```
59 Выбор ветви — switch (Reason)
61   Ветка EStateChangeReason::Completed
61     Возвращает true
62   Ветка EStateChangeReason::SaveError
62     Возвращает true
63   Ветка EStateChangeReason::CookerShutdown
63     Возвращает true
64   Ветка EStateChangeReason::CookSuppressed
64     Возвращает true
65   Ветка default
65     Возвращает false
```

<a id="sym-1121616"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 69 · function

```
const TCHAR * UE::Cook::LexToString(ESuppressCookReason Reason)
```

AST · строки 69–94

```
71 Выбор ветви — switch (Reason)
73   Ветка ESuppressCookReason::Invalid
73     Возвращает TEXT("Invalid")
74   Ветка ESuppressCookReason::NotSuppressed
74     Возвращает TEXT("NotSuppressed")
75   Ветка ESuppressCookReason::AlreadyCooked
75     Возвращает TEXT("AlreadyCooked")
76   Ветка ESuppressCookReason::NeverCook
76     Возвращает TEXT("NeverCook")
77   Ветка ESuppressCookReason::DoesNotExistInWorkspaceDomain
77     Возвращает TEXT("DoesNotExistInWorkspaceDomain")
78   Ветка ESuppressCookReason::ScriptPackage
78     Возвращает TEXT("ScriptPackage")
79   Ветка ESuppressCookReason::NotInCurrentPlugin
79     Возвращает TEXT("NotInCurrentPlugin")
80   Ветка ESuppressCookReason::Redirected
80     Возвращает TEXT("Redirected")
81   Ветка ESuppressCookReason::OrphanedGenerated
81     Возвращает TEXT("OrphanedGenerated")
82   Ветка ESuppressCookReason::LoadError
82     Возвращает TEXT("LoadError")
83   Ветка ESuppressCookReason::ValidationError
83     Возвращает TEXT("ValidationError")
84   Ветка ESuppressCookReason::SaveError
84     Возвращает TEXT("SaveError")
85   Ветка ESuppressCookReason::OnlyEditorOnly
85     Возвращает TEXT("OnlyEditorOnly")
86   Ветка ESuppressCookReason::CookCanceled
86     Возвращает TEXT("CookCanceled")
87   Ветка ESuppressCookReason::MultiprocessAssignmentError
87     Возвращает TEXT("MultiprocessAssignmentError")
88   Ветка ESuppressCookReason::RetractedByCookDirector
88     Возвращает TEXT("RetractedByCookDirector")
89   Ветка ESuppressCookReason::CookFilter
89     Возвращает TEXT("CookFilter")
90   Ветка ESuppressCookReason::NotYetReadyForRequest
90     Возвращает TEXT("NotYetReadyForRequest")
91   Ветка ESuppressCookReason::GeneratedPackageNeedsRequestUpdate
91     Возвращает TEXT("GeneratedPackageNeedsRequestUpdate")
92   Ветка default
92     Возвращает TEXT("Invalid")
```

<a id="sym-1121617"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 96 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EPackageState Reason)
```

AST · строки 96–110

```
98 Операция — static_assert(static_cast<int>(EPackageState::Count) == 7);
99 Выбор ветви — switch (Reason)
101   Ветка EPackageState::Idle
101     Возвращает TEXT("Idle")
102   Ветка EPackageState::Request
102     Возвращает TEXT("Request")
103   Ветка EPackageState::AssignedToWorker
103     Возвращает TEXT("AssignedToWorker")
104   Ветка EPackageState::Load
104     Возвращает TEXT("Load")
105   Ветка EPackageState::SaveActive
105     Возвращает TEXT("SaveActive")
106   Ветка EPackageState::SaveStalledRetracted
106     Возвращает TEXT("SaveStalledRetracted")
107   Ветка EPackageState::SaveStalledAssignedToWorker
107     Возвращает TEXT("SaveStalledAssignedToWorker")
108   Ветка default
108     Возвращает TEXT("Invalid")
```

<a id="sym-1121618"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 112 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EPreloaderState State)
```

AST · строки 112–123

```
114 Операция — static_assert(static_cast<int>(EPreloaderState::Count) == 4);
115 Выбор ветви — switch (State)
117   Ветка EPreloaderState::Inactive
117     Возвращает TEXT("Inactive")
118   Ветка EPreloaderState::PendingKick
118     Возвращает TEXT("PendingKick")
119   Ветка EPreloaderState::ActivePreload
119     Возвращает TEXT("ActivePreload")
120   Ветка EPreloaderState::ReadyForLoad
120     Возвращает TEXT("ReadyForLoad")
121   Ветка default
121     Возвращает TEXT("Invalid")
```

<a id="sym-1121619"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 125 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::ESaveSubState State)
```

AST · строки 125–149

```
127 Операция — static_assert(static_cast<int>(ESaveSubState::Count) == 17);
128 Выбор ветви — switch (State)
130   Ветка ESaveSubState::StartSave
130     Возвращает TEXT("StartSave")
131   Ветка ESaveSubState::FirstCookedPlatformData_CreateObjectCache
131     Возвращает TEXT("FirstCookedPlatformData_CreateObjectCache")
132   Ветка ESaveSubState::FirstCookedPlatformData_CallingBegin
132     Возвращает TEXT("FirstCookedPlatformData_CallingBegin")
133   Ветка ESaveSubState::FirstCookedPlatformData_CheckForGenerator
133     Возвращает TEXT("FirstCookedPlatformData_CheckForGenerator")
134   Ветка ESaveSubState::FirstCookedPlatformData_CheckForGeneratorAfterWaitingForIsLoaded
134     Возвращает TEXT("FirstCookedPlatformData_CheckForGeneratorAfterWaitingForIsLoaded")
135   Ветка ESaveSubState::Generation_TryReportGenerationManifest
135     Возвращает TEXT("Generation_TryReportGenerationManifest")
136   Ветка ESaveSubState::Generation_QueueGeneratedPackages
136     Возвращает TEXT("Generation_QueueGeneratedPackages")
137   Ветка ESaveSubState::CheckForIsGenerated
137     Возвращает TEXT("CheckForIsGenerated")
138   Ветка ESaveSubState::Generation_PreMoveCookedPlatformData_WaitingForIsLoaded
138     Возвращает TEXT("Generation_PreMoveCookedPlatformData_WaitingForIsLoaded")
139   Ветка ESaveSubState::Generation_CallObjectsToMove
139     Возвращает TEXT("Generation_CallObjectsToMove")
140   Ветка ESaveSubState::Generation_BeginCacheObjectsToMove
140     Возвращает TEXT("Generation_BeginCacheObjectsToMove")
141   Ветка ESaveSubState::Generation_FinishCacheObjectsToMove
141     Возвращает TEXT("Generation_FinishCacheObjectsToMove")
142   Ветка ESaveSubState::Generation_CallPreSave
142     Возвращает TEXT("Generation_CallPreSave")
143   Ветка ESaveSubState::Generation_CallGetPostMoveObjects
143     Возвращает TEXT("Generation_CallGetPostMoveObjects")
144   Ветка ESaveSubState::LastCookedPlatformData_CallingBegin
144     Возвращает TEXT("LastCookedPlatformData_CallingBegin")
145   Ветка ESaveSubState::LastCookedPlatformData_WaitingForIsLoaded
145     Возвращает TEXT("LastCookedPlatformData_WaitingForIsLoaded")
146   Ветка ESaveSubState::ReadyForSave
146     Возвращает TEXT("ReadyForSave")
147   Ветка default
147     Возвращает TEXT("Invalid")
```

<a id="sym-1121620"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 151 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EUrgency Urgency)
```

AST · строки 151–161

```
153 Операция — static_assert(static_cast<int>(EUrgency::Count) == 3);
154 Выбор ветви — switch (Urgency)
156   Ветка EUrgency::Normal
156     Возвращает TEXT("Normal")
157   Ветка EUrgency::High
157     Возвращает TEXT("High")
158   Ветка EUrgency::Blocking
158     Возвращает TEXT("Blocking")
159   Ветка default
159     Возвращает TEXT("Invalid")
```

<a id="sym-1121621"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 163 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::ECookPhase Phase)
```

AST · строки 163–172

```
165 Операция — static_assert(static_cast<int>(ECookPhase::Count) == 2);
166 Выбор ветви — switch (Phase)
168   Ветка ECookPhase::Cook
168     Возвращает TEXT("Cook")
169   Ветка ECookPhase::BuildDependencies
169     Возвращает TEXT("BuildDependencies")
170   Ветка default
170     Возвращает TEXT("Invalid")
```

<a id="sym-1121622"></a>

## UE::Cook::ConvertToStateChangeReason

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 175 · function

```
EStateChangeReason UE::Cook::ConvertToStateChangeReason(ESuppressCookReason Reason)
```

AST · строки 175–190

```
177 Выбор ветви — switch (Reason)
179   Ветка ESuppressCookReason::OrphanedGenerated
179     Возвращает EStateChangeReason::SaveError
180   Ветка ESuppressCookReason::LoadError
180     Возвращает EStateChangeReason::SaveError
181   Ветка ESuppressCookReason::ValidationError
181     Возвращает EStateChangeReason::SaveError
182   Ветка ESuppressCookReason::SaveError
182     Возвращает EStateChangeReason::SaveError
183   Ветка ESuppressCookReason::CookCanceled
183     Возвращает EStateChangeReason::CookerShutdown
184   Ветка ESuppressCookReason::MultiprocessAssignmentError
184     Возвращает EStateChangeReason::ReassignAbortedPackages
185   Ветка ESuppressCookReason::RetractedByCookDirector
185     Возвращает EStateChangeReason::Retraction
186   Ветка ESuppressCookReason::NotYetReadyForRequest
186     Возвращает EStateChangeReason::Retraction
187   Ветка ESuppressCookReason::GeneratedPackageNeedsRequestUpdate
187     Возвращает EStateChangeReason::Retraction
188   Ветка default
188     Возвращает EStateChangeReason::CookSuppressed
```

<a id="sym-1121623"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 192 · function

```
UE::Cook::FCookerTimer::FCookerTimer(float InTimeSlice)
```

AST · строки 192–196

```
193 Инициализирует — : TickStartTime(FPlatformTime::Seconds()), ActionStartTime(TickStartTime) , TickTimeSlice(InTimeSlice), ActionTimeSlice(InTimeSlice)
195 Пустое тело функции.
```

<a id="sym-1121624"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 198 · function

```
UE::Cook::FCookerTimer::FCookerTimer(EForever)
```

AST · строки 198–201

```
199 Инициализирует — : FCookerTimer(MAX_flt)
200 Пустое тело функции.
```

<a id="sym-1121625"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 203 · function

```
UE::Cook::FCookerTimer::FCookerTimer(ENoWait)
```

AST · строки 203–206

```
204 Инициализирует — : FCookerTimer(0.0f)
205 Пустое тело функции.
```

<a id="sym-1121626"></a>

## UE::Cook::FCookerTimer::GetTickTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 208 · function

```
float UE::Cook::FCookerTimer::GetTickTimeSlice() const
```

AST · строки 208–211

```
210 Возвращает TickTimeSlice
```

<a id="sym-1121627"></a>

## UE::Cook::FCookerTimer::GetTickEndTimeSeconds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 213 · function

```
double UE::Cook::FCookerTimer::GetTickEndTimeSeconds() const
```

Возвращает результат FMath::Min с аргументами TickStartTime + TickTimeSlice, MAX_flt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает FMath::Min(TickStartTime + TickTimeSlice, MAX_flt)
```

<a id="sym-1121628"></a>

## UE::Cook::FCookerTimer::IsTickTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 218 · function

```
bool UE::Cook::FCookerTimer::IsTickTimeUp() const
```

AST · строки 218–221

```
220 Возвращает IsTickTimeUp(FPlatformTime::Seconds())
```

<a id="sym-1121629"></a>

## UE::Cook::FCookerTimer::IsTickTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 223 · function

```
bool UE::Cook::FCookerTimer::IsTickTimeUp(double CurrentTimeSeconds) const
```

AST · строки 223–226

```
225 Возвращает CurrentTimeSeconds - TickStartTime > TickTimeSlice
```

<a id="sym-1121630"></a>

## UE::Cook::FCookerTimer::GetTickTimeRemain

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 228 · function

```
double UE::Cook::FCookerTimer::GetTickTimeRemain() const
```

AST · строки 228–231

```
230 Возвращает TickTimeSlice - (FPlatformTime::Seconds() - TickStartTime)
```

<a id="sym-1121631"></a>

## UE::Cook::FCookerTimer::GetTickTimeTillNow

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 233 · function

```
double UE::Cook::FCookerTimer::GetTickTimeTillNow() const
```

AST · строки 233–236

```
235 Возвращает FPlatformTime::Seconds() - TickStartTime
```

<a id="sym-1121632"></a>

## UE::Cook::FCookerTimer::GetActionTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 238 · function

```
float UE::Cook::FCookerTimer::GetActionTimeSlice() const
```

AST · строки 238–241

```
240 Возвращает ActionTimeSlice
```

<a id="sym-1121633"></a>

## UE::Cook::FCookerTimer::SetActionTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 243 · function

```
void UE::Cook::FCookerTimer::SetActionTimeSlice(float InTimeSlice)
```

AST · строки 243–247

```
245 Объявляет — double TickEndTime = GetTickEndTimeSeconds();
246 Записывает в ActionTimeSlice значение FMath::Min(InTimeSlice, FMath::Max(0, TickEndTime - ActionStartTime))
```

<a id="sym-1121634"></a>

## UE::Cook::FCookerTimer::SetActionStartTime

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 249 · function

```
void UE::Cook::FCookerTimer::SetActionStartTime()
```

AST · строки 249–252

```
251 Вызывает SetActionStartTime(FPlatformTime::Seconds())
```

<a id="sym-1121635"></a>

## UE::Cook::FCookerTimer::SetActionStartTime

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 254 · function

```
void UE::Cook::FCookerTimer::SetActionStartTime(double CurrentTimeSeconds)
```

AST · строки 254–259

```
256 Записывает в ActionStartTime значение CurrentTimeSeconds
257 Объявляет — double TickEndTime = GetTickEndTimeSeconds();
258 Записывает в ActionTimeSlice значение FMath::Min(ActionTimeSlice, FMath::Max(0, TickEndTime - ActionStartTime))
```

<a id="sym-1121636"></a>

## UE::Cook::FCookerTimer::GetActionEndTimeSeconds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 261 · function

```
double UE::Cook::FCookerTimer::GetActionEndTimeSeconds() const
```

Возвращает результат FMath::Min с аргументами ActionStartTime + ActionTimeSlice, MAX_flt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FMath::Min(ActionStartTime + ActionTimeSlice, MAX_flt)
```

<a id="sym-1121637"></a>

## UE::Cook::FCookerTimer::IsActionTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 266 · function

```
bool UE::Cook::FCookerTimer::IsActionTimeUp() const
```

AST · строки 266–269

```
268 Возвращает IsActionTimeUp(FPlatformTime::Seconds())
```

<a id="sym-1121638"></a>

## UE::Cook::FCookerTimer::IsActionTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 271 · function

```
bool UE::Cook::FCookerTimer::IsActionTimeUp(double CurrentTimeSeconds) const
```

AST · строки 271–274

```
273 Возвращает CurrentTimeSeconds - ActionStartTime > ActionTimeSlice
```

<a id="sym-1121639"></a>

## UE::Cook::FCookerTimer::GetActionTimeRemain

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 276 · function

```
double UE::Cook::FCookerTimer::GetActionTimeRemain() const
```

AST · строки 276–279

```
278 Возвращает ActionTimeSlice - (FPlatformTime::Seconds() - ActionStartTime)
```

<a id="sym-1121640"></a>

## UE::Cook::FCookerTimer::GetActionTimeTillNow

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 281 · function

```
double UE::Cook::FCookerTimer::GetActionTimeTillNow() const
```

AST · строки 281–284

```
283 Возвращает FPlatformTime::Seconds() - ActionStartTime
```

<a id="sym-1121641"></a>

## UE::Cook::InitializeTls

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 287 · function

```
void UE::Cook::InitializeTls()
```

AST · строки 287–294

```
289 Если (!FPlatformTLS::IsValidTlsSlot(SchedulerThreadTlsSlot))
291   Записывает в SchedulerThreadTlsSlot значение FPlatformTLS::AllocTlsSlot()
292   Вызывает SetIsSchedulerThread(true)
```

<a id="sym-1121642"></a>

## UE::Cook::IsSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 296 · function

```
bool UE::Cook::IsSchedulerThread()
```

AST · строки 296–299

```
298 Возвращает FPlatformTLS::GetTlsValue(SchedulerThreadTlsSlot) != 0
```

<a id="sym-1121643"></a>

## UE::Cook::SetIsSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 301 · function

```
void UE::Cook::SetIsSchedulerThread(bool bValue)
```

AST · строки 301–304

```
303 Вызывает FPlatformTLS::SetTlsValue(SchedulerThreadTlsSlot, bValue ? (void*)0x1 : (void*)0x0)
```

<a id="sym-1121644"></a>

## UE::Cook::FCookSavePackageContext::FCookSavePackageContext

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 306 · function

```
UE::Cook::FCookSavePackageContext::FCookSavePackageContext(const ITargetPlatform * InTargetPlatform,TSharedPtr<ICookArtifactReader> InCookArtifactReader,ICookedPackageWriter * InPackageWriter,FStringView InWriterDebugName,FSavePackageSettings InSettings,TUniquePtr<FDeterminismManager> && InDeterminismManager)
```

AST · строки 306–316

```
309 Инициализирует — : SaveContext(InTargetPlatform, InPackageWriter, MoveTemp(InSettings)) , WriterDebugName(InWriterDebugName) , ArtifactReader(InCookArtifactReader) , PackageWriter(InPackageWriter) , DeterminismManager(MoveTemp(InDeterminismManager))
315 Записывает в PackageWriterCapabilities значение InPackageWriter->GetCookCapabilities()
```

<a id="sym-1121645"></a>

## UE::Cook::FCookSavePackageContext::~FCookSavePackageContext

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 318 · function

```
UE::Cook::FCookSavePackageContext::~FCookSavePackageContext()
```

AST · строки 318–325

```
321 Если (!SaveContext.PackageWriter)
323   Операция — delete PackageWriter
```

<a id="sym-1121646"></a>

## UE::Cook::FBuildDefinitions::FBuildDefinitions

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 327 · function

```
UE::Cook::FBuildDefinitions::FBuildDefinitions()
```

AST · строки 327–330

```
329 Записывает в bTestPendingBuilds значение FParse::Param(FCommandLine::Get(), TEXT("CookTestPendingBuilds"))
```

<a id="sym-1121647"></a>

## UE::Cook::FBuildDefinitions::~FBuildDefinitions

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 332 · function

```
UE::Cook::FBuildDefinitions::~FBuildDefinitions()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Cancel()
```

<a id="sym-1121648"></a>

## UE::Cook::FBuildDefinitions::AddBuildDefinitionList

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 337 · function

```
void UE::Cook::FBuildDefinitions::AddBuildDefinitionList(FName PackageName,const ITargetPlatform * TargetPlatform,TConstArrayView<UE::DerivedData::FBuildDefinition> BuildDefinitionList)
```

AST · строки 337–349

```
339 Объявляет — using namespace UE::DerivedData;
342 Если (!bTestPendingBuilds)
344   Завершает вызов без значения
347 Объявляет — FPendingBuildData& BuildData = PendingBuilds.FindOrAdd(PackageName);
348 Записывает в BuildData.bTryRemoved значение false
```

<a id="sym-1121649"></a>

## UE::Cook::FBuildDefinitions::TryRemovePendingBuilds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 351 · function

```
bool UE::Cook::FBuildDefinitions::TryRemovePendingBuilds(FName PackageName)
```

AST · строки 351–369

```
353 Объявляет — FPendingBuildData* BuildData = PendingBuilds.Find(PackageName);
354 Если (BuildData)
356   Если (!bTestPendingBuilds || BuildData->bTryRemoved)
358     Вызывает PendingBuilds.Remove(PackageName)
359     Возвращает true
361   Иначе
363     Записывает в BuildData->bTryRemoved значение true
364     Возвращает false
368 Возвращает true
```

<a id="sym-1121650"></a>

## UE::Cook::FBuildDefinitions::Wait

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 371 · function

```
void UE::Cook::FBuildDefinitions::Wait()
```

Передаёт управление PendingBuilds.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает PendingBuilds.Empty()
```

<a id="sym-1121651"></a>

## UE::Cook::FBuildDefinitions::Cancel

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 376 · function

```
void UE::Cook::FBuildDefinitions::Cancel()
```

Передаёт управление PendingBuilds.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает PendingBuilds.Empty()
```

<a id="sym-1121652"></a>

## UE::Cook::IsCookIgnoreTimeouts

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 381 · function

```
bool UE::Cook::IsCookIgnoreTimeouts()
```

AST · строки 381–385

```
383 Объявляет — static bool bIsIgnoreCookTimeouts = FParse::Param(FCommandLine::Get(), TEXT("CookIgnoreTimeouts"));
384 Возвращает bIsIgnoreCookTimeouts
```

<a id="sym-1121653"></a>

## UE::Cook::GetCommandLineDelimiterStrs

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 387 · function

```
TConstArrayView<const TCHAR * > UE::Cook::GetCommandLineDelimiterStrs()
```

AST · строки 387–391

```
389 Объявляет — static const TCHAR* Delimiters[] = { TEXT(","), TEXT("+"), TEXT(";") };
390 Возвращает TConstArrayView<const TCHAR*>(Delimiters, UE_ARRAY_COUNT(Delimiters))
```

<a id="sym-1121654"></a>

## UE::Cook::GetCommandLineDelimiterChars

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 393 · function

```
TConstArrayView<const TCHAR> UE::Cook::GetCommandLineDelimiterChars()
```

AST · строки 393–397

```
395 Объявляет — static const TCHAR Delimiters[] = { ',', '+', ';' };
396 Возвращает TConstArrayView<TCHAR>(Delimiters, UE_ARRAY_COUNT(Delimiters))
```

<a id="sym-1121655"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 399 · function

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(EDiscoveredPlatformSet InSource)
```

AST · строки 399–403

```
400 Инициализирует — : Source(InSource)
402 Вызывает ConstructUnion()
```

<a id="sym-1121656"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 405 · function

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(TConstArrayView<const ITargetPlatform * > InPlatforms)
```

AST · строки 405–409

```
406 Инициализирует — : FDiscoveredPlatformSet(EDiscoveredPlatformSet::EmbeddedList)
408 Вызывает Platforms.Append(InPlatforms)
```

<a id="sym-1121657"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 411 · function

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(const TBitArray<> & InOrderedPlatformBits)
```

AST · строки 411–415

```
412 Инициализирует — : FDiscoveredPlatformSet(EDiscoveredPlatformSet::EmbeddedBitField)
414 Записывает в OrderedPlatformBits значение InOrderedPlatformBits
```

<a id="sym-1121658"></a>

## UE::Cook::FDiscoveredPlatformSet::~FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 417 · function

```
UE::Cook::FDiscoveredPlatformSet::~FDiscoveredPlatformSet()
```

Передаёт управление DestructUnion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает DestructUnion()
```

<a id="sym-1121659"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 422 · function

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(const FDiscoveredPlatformSet & Other)
```

AST · строки 422–426

```
423 Инициализирует — : FDiscoveredPlatformSet(Other.Source)
425 Записывает в *this значение Other
```

<a id="sym-1121660"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 428 · function

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(FDiscoveredPlatformSet && Other)
```

AST · строки 428–432

```
429 Инициализирует — : FDiscoveredPlatformSet(Other.Source)
431 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1121661"></a>

## UE::Cook::FDiscoveredPlatformSet::operator =

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 434 · function

```
FDiscoveredPlatformSet & UE::Cook::FDiscoveredPlatformSet::operator =(const FDiscoveredPlatformSet & Other)
```

Границы Ctags · строки 434–452

```
436 Если (Source != Other.Source)
438   Вызывает DestructUnion()
439   Записывает в Source значение Other.Source
440   Вызывает ConstructUnion()
442 Выбор ветви — switch (Source)
444   Ветка EDiscoveredPlatformSet::EmbeddedBitField
445     Записывает в OrderedPlatformBits значение Other.OrderedPlatformBits
446     Выходит из ближайшего цикла или switch — break;
447   Ветка default
448     Записывает в Platforms значение Other.Platforms
449     Выходит из ближайшего цикла или switch — break;
451 Возвращает *this
```

<a id="sym-1121662"></a>

## UE::Cook::FDiscoveredPlatformSet::operator =

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 454 · function

```
FDiscoveredPlatformSet & UE::Cook::FDiscoveredPlatformSet::operator =(FDiscoveredPlatformSet && Other)
```

Границы Ctags · строки 454–472

```
456 Если (Source != Other.Source)
458   Вызывает DestructUnion()
459   Записывает в Source значение Other.Source
460   Вызывает ConstructUnion()
462 Выбор ветви — switch (Other.Source)
464   Ветка EDiscoveredPlatformSet::EmbeddedBitField
465     Записывает в OrderedPlatformBits значение MoveTemp(Other.OrderedPlatformBits)
466     Выходит из ближайшего цикла или switch — break;
467   Ветка default
468     Записывает в Platforms значение MoveTemp(Other.Platforms)
469     Выходит из ближайшего цикла или switch — break;
471 Возвращает *this
```

<a id="sym-1121663"></a>

## UE::Cook::FDiscoveredPlatformSet::ConstructUnion

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 474 · function

```
void UE::Cook::FDiscoveredPlatformSet::ConstructUnion()
```

AST · строки 474–485

```
476 Выбор ветви — switch (Source)
478   Ветка EDiscoveredPlatformSet::EmbeddedBitField
479     Операция — new (&OrderedPlatformBits) TBitArray<>()
480     Выходит из ближайшего цикла или switch — break;
481   Ветка default
482     Операция — new (&Platforms) TArray<const ITargetPlatform*>()
483     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121664"></a>

## UE::Cook::FDiscoveredPlatformSet::DestructUnion

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 487 · function

```
void UE::Cook::FDiscoveredPlatformSet::DestructUnion()
```

AST с фрагментами · строки 487–498

```
489 Выбор ветви — switch (Source)
491   Ветка EDiscoveredPlatformSet::EmbeddedBitField
492     Операция — OrderedPlatformBits.~TBitArray
493     Выходит из ближайшего цикла или switch — break;
494   Ветка default
495     Операция — Platforms.~TArray<const ITargetPlatform
496     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121665"></a>

## UE::Cook::FDiscoveredPlatformSet::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 500 · function

```
void UE::Cook::FDiscoveredPlatformSet::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

AST · строки 500–509

```
502 Если (Source != EDiscoveredPlatformSet::EmbeddedBitField)
504   Перебор — for (const ITargetPlatform*& Existing : Platforms)
506     Записывает в Existing значение Remap[Existing]
```

<a id="sym-1121666"></a>

## UE::Cook::FDiscoveredPlatformSet::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 511 · function

```
void UE::Cook::FDiscoveredPlatformSet::OnRemoveSessionPlatform(const ITargetPlatform * Platform,int32 RemovedIndex)
```

AST · строки 511–533

```
513 Если (Source == EDiscoveredPlatformSet::EmbeddedBitField)
515   Объявляет — int32 OldNumPlatforms = OrderedPlatformBits.Num();
516   Вызывает check(OldNumPlatforms > RemovedIndex)
517   Объявляет — TBitArray<> NewBits(false, OldNumPlatforms - 1);
518   Объявляет — int32 ReadIndex;
519   Цикл — for (ReadIndex = 0; ReadIndex < RemovedIndex; ++ReadIndex)
521     Записывает в NewBits[ReadIndex] значение OrderedPlatformBits[ReadIndex]
523   Цикл — for (++ReadIndex; ReadIndex < OldNumPlatforms; ++ReadIndex)
525     Записывает в NewBits[ReadIndex - 1] значение OrderedPlatformBits[ReadIndex]
527   Записывает в OrderedPlatformBits значение MoveTemp(NewBits)
529 Иначе
531   Вызывает Platforms.Remove(Platform)
```

<a id="sym-1121667"></a>

## UE::Cook::FDiscoveredPlatformSet::OnPlatformAddedToSession

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 535 · function

```
void UE::Cook::FDiscoveredPlatformSet::OnPlatformAddedToSession(const ITargetPlatform * Platform)
```

AST · строки 535–541

```
537 Если (Source == EDiscoveredPlatformSet::EmbeddedBitField)
539   Вызывает OrderedPlatformBits.Add(false)
```

<a id="sym-1121668"></a>

## UE::Cook::FDiscoveredPlatformSet::ConvertFromBitfield

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 543 · function

```
void UE::Cook::FDiscoveredPlatformSet::ConvertFromBitfield(TConstArrayView<const ITargetPlatform * > OrderedPlatforms)
```

AST · строки 543–562

```
545 Если (Source == EDiscoveredPlatformSet::EmbeddedBitField)
547   Объявляет — TArray<const ITargetPlatform*> LocalPlatforms;
548   Объявляет — int32 NumPlatforms = OrderedPlatformBits.Num();
549   Вызывает check(NumPlatforms == OrderedPlatforms.Num())
550   Цикл — for (int32 Index = 0; Index < NumPlatforms; ++Index)
552     Если (OrderedPlatformBits[Index])
554       Вызывает LocalPlatforms.Add(OrderedPlatforms[Index])
557   Вызывает DestructUnion()
558   Записывает в Source значение EDiscoveredPlatformSet::EmbeddedList
559   Вызывает ConstructUnion()
560   Записывает в Platforms значение MoveTemp(LocalPlatforms)
```

<a id="sym-1121669"></a>

## UE::Cook::FDiscoveredPlatformSet::ConvertToBitfield

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 564 · function

```
void UE::Cook::FDiscoveredPlatformSet::ConvertToBitfield(TConstArrayView<const ITargetPlatform * > OrderedPlatforms)
```

AST · строки 564–583

```
566 Если (Source == EDiscoveredPlatformSet::EmbeddedBitField)
568   Вызывает check(OrderedPlatformBits.Num() == OrderedPlatforms.Num())
570 Иначе
570   Если (Source == EDiscoveredPlatformSet::EmbeddedList)
572     Объявляет — TArray<const ITargetPlatform*> LocalPlatforms = MoveTemp(Platforms);
573     Вызывает DestructUnion()
574     Записывает в Source значение EDiscoveredPlatformSet::EmbeddedBitField
575     Вызывает ConstructUnion()
576     Объявляет — int32 NumPlatforms = OrderedPlatforms.Num();
577     Вызывает OrderedPlatformBits.Init(false, NumPlatforms)
578     Цикл — for (int32 Index = 0; Index < NumPlatforms; ++Index)
580       Записывает в OrderedPlatformBits[Index] значение LocalPlatforms.Contains(OrderedPlatforms[Index])
```

<a id="sym-1121670"></a>

## UE::Cook::FDiscoveredPlatformSet::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 585 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FDiscoveredPlatformSet::GetPlatforms(UCookOnTheFlyServer & COTFS,FInstigator * Instigator,TConstArrayView<const ITargetPlatform * > OrderedPlatforms,EReachability Reachability,TArray<const ITargetPlatform *,TInlineAllocator<ExpectedMaxNumPlatforms>> & OutBuffer) const
```

AST · строки 585–617

```
589 Выбор ветви — switch (Source)
591   Ветка EDiscoveredPlatformSet::EmbeddedList
592     Возвращает Platforms
593   Ветка EDiscoveredPlatformSet::EmbeddedBitField
595     Вызывает OutBuffer.Reset()
596     Объявляет — int32 NumPlatforms = OrderedPlatformBits.Num();
597     Вызывает check(NumPlatforms == OrderedPlatforms.Num())
598     Цикл — for (int32 Index = 0; Index < NumPlatforms; ++Index)
600       Если (OrderedPlatformBits[Index])
602         Вызывает OutBuffer.Add(OrderedPlatforms[Index])
605     Возвращает OutBuffer
607   Ветка EDiscoveredPlatformSet::CopyFromInstigator
608     Вызывает OutBuffer.Reset()
609     Вызывает check(Instigator)
610     Вызывает FPackageData::GetReachablePlatformsForInstigator(Reachability, COTFS, Instigator->Referencer, OutBuffer)
611     Возвращает OutBuffer
612   Ветка default
613     Вызывает checkNoEntry()
614     Вызывает OutBuffer.Reset()
615     Возвращает OutBuffer
```

<a id="sym-1121671"></a>

## UE::Cook::WriteToCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 619 · function

```
void UE::Cook::WriteToCompactBinary(FCbWriter & Writer,const FDiscoveredPlatformSet & Value,TConstArrayView<const ITargetPlatform * > OrderedReplicationPlatforms)
```

AST · строки 619–664

```
622 Вызывает Writer.BeginArray()
623 Операция — Writer << static_cast<uint8>(Value.Source)
624 Выбор ветви — switch (Value.Source)
626   Ветка EDiscoveredPlatformSet::EmbeddedList
628     Объявляет — TArray<uint8, TInlineAllocator<ExpectedMaxNumPlatforms>> PlatformIntegers;
629     Перебор — for (const ITargetPlatform* Platform : Value.Platforms)
631       Если (Platform == CookerLoadingPlatformKey)
633         Вызывает PlatformIntegers.Add(MAX_uint8)
635       Иначе
637         Объявляет — int32 PlatformIndex = OrderedReplicationPlatforms.IndexOfByKey(Platform);
638         Вызывает check(0 <= PlatformIndex && PlatformIndex < MAX_uint8)
639         Вызывает PlatformIntegers.Add(static_cast<uint8>(PlatformIndex))
642     Операция — Writer << PlatformIntegers
643     Выходит из ближайшего цикла или switch — break;
645   Ветка EDiscoveredPlatformSet::EmbeddedBitField
647     Объявляет — int32 NumPlatforms = Value.OrderedPlatformBits.Num();
648     Вызывает check(OrderedReplicationPlatforms.Num() == NumPlatforms)
649     Вызывает Writer.BeginArray()
650     Цикл — for (int32 Index = 0; Index < NumPlatforms; ++Index)
652       Вызывает Writer.AddBool(Value.OrderedPlatformBits[Index])
654     Вызывает Writer.EndArray()
655     Выходит из ближайшего цикла или switch — break;
657   Ветка EDiscoveredPlatformSet::CopyFromInstigator
658     Выходит из ближайшего цикла или switch — break;
659   Ветка default
660     Вызывает checkNoEntry()
661     Выходит из ближайшего цикла или switch — break;
663 Вызывает Writer.EndArray()
```

<a id="sym-1121672"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 666 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FDiscoveredPlatformSet & OutValue,TConstArrayView<const ITargetPlatform * > OrderedReplicationPlatforms)
```

AST · строки 666–740

```
669 Объявляет — FCbArrayView FieldAsArray = Field.AsArrayView();
670 Если (Field.HasError())
672   Возвращает false
674 Объявляет — FCbFieldViewIterator It = FieldAsArray.CreateViewIterator();
675 Объявляет — uint8 SourceAsInt;
676 Если (!LoadFromCompactBinary(*It++, SourceAsInt) || SourceAsInt >= static_cast<uint8>(EDiscoveredPlatformSet::Count))
678   Возвращает false
680 Записывает в OutValue значение FDiscoveredPlatformSet(static_cast<EDiscoveredPlatformSet>(SourceAsInt))
682 Объявляет — bool bOk = true;
683 Выбор ветви — switch (OutValue.Source)
685   Ветка EDiscoveredPlatformSet::EmbeddedList
687     Объявляет — TArray<uint8, TInlineAllocator<ExpectedMaxNumPlatforms>> PlatformIntegers;
688     Если (!LoadFromCompactBinary(*It++, PlatformIntegers))
690       Записывает в bOk значение false
692     Вызывает OutValue.Platforms.Reserve(PlatformIntegers.Num())
693     Перебор — for (uint8 PlatformInteger : PlatformIntegers)
695       Если (PlatformInteger == MAX_uint8)
697         Вызывает OutValue.Platforms.Add(CookerLoadingPlatformKey)
699       Иначе
701         Если (PlatformInteger < OrderedReplicationPlatforms.Num())
703           Вызывает OutValue.Platforms.Add(OrderedReplicationPlatforms[PlatformInteger])
705         Иначе
707           Записывает в bOk значение false
711     Выходит из ближайшего цикла или switch — break;
713   Ветка EDiscoveredPlatformSet::EmbeddedBitField
715     Объявляет — FCbArrayView BitArrayField = (*It++).AsArrayView();
716     Объявляет — int32 NumPlatforms = BitArrayField.Num();
717     Если (NumPlatforms != OrderedReplicationPlatforms.Num())
719       Записывает в bOk значение false
720       Записывает в OutValue значение FDiscoveredPlatformSet(EDiscoveredPlatformSet::EmbeddedList)
722     Иначе
724       Вызывает OutValue.OrderedPlatformBits.Init(false, NumPlatforms)
725       Объявляет — int32 Index = 0;
726       Перебор — for (FCbFieldView BoolField : BitArrayField)
728         Записывает в OutValue.OrderedPlatformBits[Index++] значение BoolField.AsBool(false)
731     Выходит из ближайшего цикла или switch — break;
733   Ветка EDiscoveredPlatformSet::CopyFromInstigator
734     Выходит из ближайшего цикла или switch — break;
735   Ветка default
736     Вызывает checkNoEntry()
737     Выходит из ближайшего цикла или switch — break;
739 Возвращает bOk
```

<a id="sym-1121673"></a>

## UE::Cook::InstigatorChainToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 742 · function

```
FString UE::Cook::InstigatorChainToString(TConstArrayView<FInstigator> Chain,FStringView FinalTargetToAppend)
```

AST · строки 742–764

```
744 Объявляет — TStringBuilder<256> ChainText;
745 Если (Chain.Num() == 0)
747   Операция — ChainText << TEXT("<NoInstigator>")
749 Иначе
751   Объявляет — bool bFirst = true;
752   Перебор — for (const FInstigator& Instigator : ReverseIterate(Chain))
754     Если (!bFirst)
754       Операция — ChainText << TEXT(" -> ")
755     Операция — ChainText << TEXT("{ ") << Instigator.ToString() << TEXT(" }")
756     Записывает в bFirst значение false
759 Если (!FinalTargetToAppend.IsEmpty())
761   Операция — ChainText << TEXT(" -> ") << FinalTargetToAppend
763 Возвращает ChainText.ToString()
```

<a id="sym-1121674"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 768 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FInitializeConfigSettings & Value)
```

Границы Ctags · строки 768–795

```
770 Вызывает Writer.BeginObject()
771 Операция — Writer << "OutputDirectoryOverride" << Value.OutputDirectoryOverride
772 Операция — Writer << "MaxPrecacheShaderJobs" << Value.MaxPrecacheShaderJobs
773 Операция — Writer << "MaxConcurrentShaderJobs" << Value.MaxConcurrentShaderJobs
774 Операция — Writer << "PackagesPerGC" << Value.PackagesPerGC
775 Операция — Writer << "MemoryExpectedFreedToSpreadRatio" << Value.MemoryExpectedFreedToSpreadRatio
776 Операция — Writer << "IdleTimeToGC" << Value.IdleTimeToGC
777 Операция — Writer << "MemoryMaxUsedVirtual" << Value.MemoryMaxUsedVirtual
778 Операция — Writer << "MemoryMaxUsedPhysical" << Value.MemoryMaxUsedPhysical
779 Операция — Writer << "MemoryMinFreeVirtual" << Value.MemoryMinFreeVirtual
780 Операция — Writer << "MemoryMinFreePhysical" << Value.MemoryMinFreePhysical
781 Операция — Writer << "MemoryTriggerGCAtPressureLevel" << static_cast<uint8>(Value.MemoryTriggerGCAtPressureLevel)
782 Операция — Writer << "bUseSoftGC" << Value.bUseSoftGC
783 Операция — Writer << "SoftGCStartNumerator" << Value.SoftGCStartNumerator
784 Операция — Writer << "SoftGCDenominator" << Value.SoftGCDenominator
785 Операция — Writer << "SoftGCTimeFractionBudget" << Value.SoftGCTimeFractionBudget
786 Операция — Writer << "SoftGCMinimumPeriodSeconds" << Value.SoftGCMinimumPeriodSeconds
787 Операция — Writer << "MinFreeUObjectIndicesBeforeGC" << Value.MinFreeUObjectIndicesBeforeGC
788 Операция — Writer << "MaxNumPackagesBeforePartialGC" << Value.MaxNumPackagesBeforePartialGC
789 Операция — Writer << "ConfigSettingDenyList" << Value.ConfigSettingDenyList
790 Операция — Writer << "MaxAsyncCacheForType" << Value.MaxAsyncCacheForType
791 Операция — Writer << "bRandomizeCookOrder" << Value.bRandomizeCookOrder
793 Вызывает Writer.EndObject()
794 Возвращает Writer
```

<a id="sym-1121675"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 797 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FInitializeConfigSettings & OutValue)
```

AST · строки 797–832

```
799 Объявляет — bool bOk = Field.IsObject();
800 Записывает в bOk значение LoadFromCompactBinary(Field["OutputDirectoryOverride"], OutValue.OutputDirectoryOverride) & bOk
801 Записывает в bOk значение LoadFromCompactBinary(Field["MaxPrecacheShaderJobs"], OutValue.MaxPrecacheShaderJobs) & bOk
802 Записывает в bOk значение LoadFromCompactBinary(Field["MaxConcurrentShaderJobs"], OutValue.MaxConcurrentShaderJobs) & bOk
803 Записывает в bOk значение LoadFromCompactBinary(Field["PackagesPerGC"], OutValue.PackagesPerGC) & bOk
804 Записывает в bOk значение LoadFromCompactBinary(Field["MemoryExpectedFreedToSpreadRatio"], OutValue.MemoryExpectedFreedToSpreadRatio) & bOk
805 Записывает в bOk значение LoadFromCompactBinary(Field["IdleTimeToGC"], OutValue.IdleTimeToGC) & bOk
806 Записывает в bOk значение LoadFromCompactBinary(Field["MemoryMaxUsedVirtual"], OutValue.MemoryMaxUsedVirtual) & bOk
807 Записывает в bOk значение LoadFromCompactBinary(Field["MemoryMaxUsedPhysical"], OutValue.MemoryMaxUsedPhysical) & bOk
808 Записывает в bOk значение LoadFromCompactBinary(Field["MemoryMinFreeVirtual"], OutValue.MemoryMinFreeVirtual) & bOk
809 Записывает в bOk значение LoadFromCompactBinary(Field["MemoryMinFreePhysical"], OutValue.MemoryMinFreePhysical) & bOk
810 Объявляет — uint8 PressureLevelAsInt;
811 Если (LoadFromCompactBinary(Field["MemoryTriggerGCAtPressureLevel"], PressureLevelAsInt))
813   Записывает в OutValue.MemoryTriggerGCAtPressureLevel значение static_cast<FGenericPlatformMemoryStats::EMemoryPressureStatus>(PressureLevelAsInt)
815 Иначе
817   Записывает в OutValue.MemoryTriggerGCAtPressureLevel значение FGenericPlatformMemoryStats::EMemoryPressureStatus::Unknown
818   Записывает в bOk значение false
820 Записывает в bOk значение LoadFromCompactBinary(Field["bUseSoftGC"], OutValue.bUseSoftGC) & bOk
821 Записывает в bOk значение LoadFromCompactBinary(Field["SoftGCStartNumerator"], OutValue.SoftGCStartNumerator) & bOk
822 Записывает в bOk значение LoadFromCompactBinary(Field["SoftGCDenominator"], OutValue.SoftGCDenominator) & bOk
823 Записывает в bOk значение LoadFromCompactBinary(Field["SoftGCTimeFractionBudget"], OutValue.SoftGCTimeFractionBudget) & bOk
824 Записывает в bOk значение LoadFromCompactBinary(Field["SoftGCMinimumPeriodSeconds"], OutValue.SoftGCMinimumPeriodSeconds) & bOk
825 Записывает в bOk значение LoadFromCompactBinary(Field["MinFreeUObjectIndicesBeforeGC"], OutValue.MinFreeUObjectIndicesBeforeGC) & bOk
826 Записывает в bOk значение LoadFromCompactBinary(Field["MaxNumPackagesBeforePartialGC"], OutValue.MaxNumPackagesBeforePartialGC) & bOk
827 Записывает в bOk значение LoadFromCompactBinary(Field["ConfigSettingDenyList"], OutValue.ConfigSettingDenyList) & bOk
828 Записывает в bOk значение LoadFromCompactBinary(Field["MaxAsyncCacheForType"], OutValue.MaxAsyncCacheForType) & bOk
829 Записывает в bOk значение LoadFromCompactBinary(Field["bRandomizeCookOrder"], OutValue.bRandomizeCookOrder) & bOk
831 Возвращает bOk
```

<a id="sym-1121676"></a>

## UE::Cook::FInitializeConfigSettings::MoveOrCopy

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 838 · function

```
void UE::Cook::FInitializeConfigSettings::MoveOrCopy(SourceType && Source,TargetType && Target)
```

AST с фрагментами · строки 838–866

```
840 Записывает в Target.OutputDirectoryOverride значение MoveTempIfPossible(Source.OutputDirectoryOverride)
841 Записывает в Target.MaxPrecacheShaderJobs значение Source.MaxPrecacheShaderJobs
842 Записывает в Target.MaxConcurrentShaderJobs значение Source.MaxConcurrentShaderJobs
843 Записывает в Target.PackagesPerGC значение Source.PackagesPerGC
844 Записывает в Target.MemoryExpectedFreedToSpreadRatio значение Source.MemoryExpectedFreedToSpreadRatio
845 Записывает в Target.IdleTimeToGC значение Source.IdleTimeToGC
847 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Target.MemoryMaxUsedVirtual = Source.MemoryMaxUsedVirtual;
849 Записывает в Target.MemoryMaxUsedPhysical значение Source.MemoryMaxUsedPhysical
850 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Target.MemoryMinFreeVirtual = Source.MemoryMinFreeVirtual;
853 Записывает в Target.MemoryMinFreePhysical значение Source.MemoryMinFreePhysical
854 Записывает в Target.MemoryTriggerGCAtPressureLevel значение Source.MemoryTriggerGCAtPressureLevel
855 Записывает в Target.bUseSoftGC значение Source.bUseSoftGC
856 Записывает в Target.SoftGCStartNumerator значение Source.SoftGCStartNumerator
857 Записывает в Target.SoftGCDenominator значение Source.SoftGCDenominator
858 Записывает в Target.SoftGCTimeFractionBudget значение Source.SoftGCTimeFractionBudget
859 Записывает в Target.SoftGCMinimumPeriodSeconds значение Source.SoftGCMinimumPeriodSeconds
860 Записывает в Target.MinFreeUObjectIndicesBeforeGC значение Source.MinFreeUObjectIndicesBeforeGC
861 Записывает в Target.MaxNumPackagesBeforePartialGC значение Source.MaxNumPackagesBeforePartialGC
862 Записывает в Target.ConfigSettingDenyList значение MoveTempIfPossible(Source.ConfigSettingDenyList)
863 Записывает в Target.MaxAsyncCacheForType значение MoveTempIfPossible(Source.MaxAsyncCacheForType)
864 Записывает в Target.bRandomizeCookOrder значение Source.bRandomizeCookOrder
```

<a id="sym-1121677"></a>

## UE::Cook::FInitializeConfigSettings::CopyFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 868 · function

```
void UE::Cook::FInitializeConfigSettings::CopyFromLocal(const UCookOnTheFlyServer & COTFS)
```

Передаёт управление MoveOrCopy с аргументами COTFS, *this. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает MoveOrCopy(COTFS, *this)
```

<a id="sym-1121678"></a>

## UE::Cook::FInitializeConfigSettings::MoveToLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 873 · function

```
void UE::Cook::FInitializeConfigSettings::MoveToLocal(UCookOnTheFlyServer & COTFS)
```

AST · строки 873–876

```
875 Вызывает MoveOrCopy(MoveTemp(*this), COTFS)
```

<a id="sym-1121679"></a>

## UE::Cook::FBeginCookConfigSettings::CopyFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 878 · function

```
void UE::Cook::FBeginCookConfigSettings::CopyFromLocal(const UCookOnTheFlyServer & COTFS)
```

AST · строки 878–890

```
880 Записывает в bLegacyBuildDependencies значение COTFS.bLegacyBuildDependencies
881 Записывает в bLegacyBuildDependenciesDueToNoZenStore значение COTFS.bLegacyBuildDependenciesDueToNoZenStore
882 Записывает в bDependencyTrackingEnabled значение COTFS.bDependencyTrackingEnabled
883 Записывает в bCookIncrementalAllowAllClasses значение COTFS.bCookIncrementalAllowAllClasses
884 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-CookShowInstigator="), CookShowInstigator)
885 Объявляет — TSet<FName> COTFSNeverCookPackageList;
886 Вызывает COTFS.PackageTracker->NeverCookPackageList.GetValues(COTFSNeverCookPackageList)
887 Записывает в NeverCookPackageList значение COTFSNeverCookPackageList.Array()
888 Записывает в PlatformSpecificNeverCookPackages значение COTFS.PackageTracker->PlatformSpecificNeverCookPackages
```

<a id="sym-1121680"></a>

## LexTryParseString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 894 · function

```
bool LexTryParseString(FPlatformMemoryStats::EMemoryPressureStatus & OutValue,FStringView Text)
```

AST · строки 894–902

```
896 Если (Text == TEXTVIEW("None"))
896   Записывает в OutValue значение FPlatformMemoryStats::EMemoryPressureStatus::Unknown
896   Возвращает true
897 Если (Text == TEXTVIEW("Unknown"))
897   Записывает в OutValue значение FPlatformMemoryStats::EMemoryPressureStatus::Unknown
897   Возвращает true
898 Если (Text == TEXTVIEW("Nominal"))
898   Записывает в OutValue значение FPlatformMemoryStats::EMemoryPressureStatus::Nominal
898   Возвращает true
899 Если (Text == TEXTVIEW("Critical"))
899   Записывает в OutValue значение FPlatformMemoryStats::EMemoryPressureStatus::Critical
899   Возвращает true
900 Записывает в OutValue значение FPlatformMemoryStats::EMemoryPressureStatus::Unknown
901 Возвращает false
```

<a id="sym-1121681"></a>

## LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 904 · function

```
FString LexToString(FPlatformMemoryStats::EMemoryPressureStatus Value)
```

AST · строки 904–913

```
906 Выбор ветви — switch (Value)
908   Ветка FPlatformMemoryStats::EMemoryPressureStatus::Unknown
908     Возвращает FString(TEXTVIEW("None"))
909   Ветка FPlatformMemoryStats::EMemoryPressureStatus::Nominal
909     Возвращает FString(TEXTVIEW("Nominal"))
910   Ветка FPlatformMemoryStats::EMemoryPressureStatus::Critical
910     Возвращает FString(TEXTVIEW("Critical"))
911   Ветка default
911     Возвращает FString(TEXTVIEW("None"))
```

<a id="sym-1121682"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 915 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FBeginCookConfigSettings & Value)
```

Границы Ctags · строки 915–937

```
917 Вызывает Writer.BeginObject()
918 Операция — Writer << "LegacyBuildDependencies" << Value.bLegacyBuildDependencies
919 Операция — Writer << "LegacyBuildDependenciesDueToNoZenStore" << Value.bLegacyBuildDependenciesDueToNoZenStore
920 Операция — Writer << "DependencyTrackingEnabled" << Value.bDependencyTrackingEnabled
921 Операция — Writer << "CookIncrementalAllowAllClasses" << Value.bCookIncrementalAllowAllClasses
922 Операция — Writer << "CookShowInstigator" << Value.CookShowInstigator
923 Операция — Writer << "NeverCookPackageList" << Value.NeverCookPackageList
925 Вызывает Writer.BeginArray("PlatformSpecificNeverCookPackages")
926 Перебор — for (const TPair<const ITargetPlatform*, TSet<FName>>& Pair : Value.PlatformSpecificNeverCookPackages)
928   Вызывает Writer.BeginObject()
929   Операция — Writer << "K" << Pair.Key->PlatformName()
930   Операция — Writer << "V" << Pair.Value
931   Вызывает Writer.EndObject()
933 Вызывает Writer.EndArray()
934 Вызывает Writer.EndObject()
936 Возвращает Writer
```

<a id="sym-1121683"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 939 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FBeginCookConfigSettings & OutValue)
```

AST · строки 939–982

```
941 Объявляет — bool bOk = Field.IsObject();
942 Записывает в bOk значение LoadFromCompactBinary(Field["LegacyBuildDependencies"], OutValue.bLegacyBuildDependencies) & bOk
943 Записывает в bOk значение LoadFromCompactBinary(Field["LegacyBuildDependenciesDueToNoZenStore"], OutValue.bLegacyBuildDependenciesDueToNoZenStore) & bOk
944 Записывает в bOk значение LoadFromCompactBinary(Field["DependencyTrackingEnabled"], OutValue.bDependencyTrackingEnabled) & bOk
945 Записывает в bOk значение LoadFromCompactBinary(Field["CookIncrementalAllowAllClasses"], OutValue.bCookIncrementalAllowAllClasses) & bOk
946 Записывает в bOk значение LoadFromCompactBinary(Field["CookShowInstigator"], OutValue.CookShowInstigator) & bOk
947 Записывает в bOk значение LoadFromCompactBinary(Field["NeverCookPackageList"], OutValue.NeverCookPackageList) & bOk
949 Объявляет — ITargetPlatformManagerModule& TPM(GetTargetPlatformManagerRef());
950 Объявляет — FCbFieldView PlatformNeverCookField = Field["PlatformSpecificNeverCookPackages"];
952 Записывает в bOk значение PlatformNeverCookField.IsArray() & bOk
953 Вызывает OutValue.PlatformSpecificNeverCookPackages.Reset()
954 Вызывает OutValue.PlatformSpecificNeverCookPackages.Reserve(PlatformNeverCookField.AsArrayView().Num())
955 Перебор — for (FCbFieldView PairField : PlatformNeverCookField)
957   Обновляет bOk операцией &= с PairField.IsObject()
958   Объявляет — TStringBuilder<128> KeyName;
959   Если (LoadFromCompactBinary(PairField["K"], KeyName))
961     Объявляет — const ITargetPlatform* TargetPlatform = TPM.FindTargetPlatform(KeyName.ToView());
962     Если (TargetPlatform)
964       Объявляет — TSet<FName>& Value = OutValue.PlatformSpecificNeverCookPackages.FindOrAdd(TargetPlatform);
965       Записывает в bOk значение LoadFromCompactBinary(PairField["V"], Value) & bOk
967     Иначе
969       Вызывает UE_LOGF(LogCook, Error, "Could not find TargetPlatform \"%.*ls\" received from CookDirector.", KeyName.Len(), KeyName.GetData())
971       Записывает в bOk значение false
974   Иначе
976     Записывает в bOk значение false
981 Возвращает bOk
```

<a id="sym-1121684"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 984 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FCookByTheBookOptions & Value)
```

Границы Ctags · строки 984–1012

```
986 Вызывает Writer.BeginObject()
989 Операция — Writer << "DlcName" << Value.DlcName
990 Операция — Writer << "BasedOnReleaseVersion" << Value.BasedOnReleaseVersion
991 Операция — Writer << "CreateReleaseVersion" << Value.CreateReleaseVersion
992 Операция — Writer << "SourceToLocalizedPackageVariants" << Value.SourceToLocalizedPackageVariants
993 Операция — Writer << "AllCulturesToCook" << Value.AllCulturesToCook
998 Операция — Writer << "StartupOptions" << static_cast<int32>(Value.StartupOptions)
999 Операция — Writer << "GenerateStreamingInstallManifests" << Value.bGenerateStreamingInstallManifests
1000 Операция — Writer << "ErrorOnEngineContentUse" << Value.bErrorOnEngineContentUse
1001 Операция — Writer << "AllowUncookedAssetReferences" << Value.bAllowUncookedAssetReferences
1002 Операция — Writer << "SkipHardReferences" << Value.bSkipHardReferences
1003 Операция — Writer << "SkipSoftReferences" << Value.bSkipSoftReferences
1004 Операция — Writer << "CookAgainstFixedBase" << Value.bCookAgainstFixedBase
1005 Операция — Writer << "DlcLoadMainAssetRegistry" << Value.bDlcLoadMainAssetRegistry
1009 Операция — Writer << "CookSoftPackageReferences" << Value.bCookSoftPackageReferences
1010 Вызывает Writer.EndObject()
1011 Возвращает Writer
```

<a id="sym-1121685"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1014 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FCookByTheBookOptions & OutValue)
```

AST · строки 1014–1042

```
1016 Объявляет — bool bOk = Field.IsObject();
1017 Вызывает OutValue.StartupPackages.Empty()
1018 Вызывает OutValue.SessionStartupObjects.Empty()
1020 Записывает в bOk значение LoadFromCompactBinary(Field["DlcName"], OutValue.DlcName) & bOk
1021 Записывает в bOk значение LoadFromCompactBinary(Field["BasedOnReleaseVersion"], OutValue.BasedOnReleaseVersion) & bOk
1022 Записывает в bOk значение LoadFromCompactBinary(Field["CreateReleaseVersion"], OutValue.CreateReleaseVersion) & bOk
1023 Записывает в bOk значение LoadFromCompactBinary(Field["SourceToLocalizedPackageVariants"], OutValue.SourceToLocalizedPackageVariants) & bOk
1024 Записывает в bOk значение LoadFromCompactBinary(Field["AllCulturesToCook"], OutValue.AllCulturesToCook) & bOk
1026 Записывает в OutValue.CookTime значение 0.
1027 Записывает в OutValue.CookStartTime значение 0.
1029 Объявляет — int32 LocalStartupOptions;
1030 Записывает в bOk значение LoadFromCompactBinary(Field["StartupOptions"], LocalStartupOptions) & bOk
1031 Записывает в OutValue.StartupOptions значение static_cast<ECookByTheBookOptions>(LocalStartupOptions)
1032 Записывает в bOk значение LoadFromCompactBinary(Field["GenerateStreamingInstallManifests"], OutValue.bGenerateStreamingInstallManifests) & bOk
1033 Записывает в bOk значение LoadFromCompactBinary(Field["ErrorOnEngineContentUse"], OutValue.bErrorOnEngineContentUse) & bOk
1034 Записывает в bOk значение LoadFromCompactBinary(Field["AllowUncookedAssetReferences"], OutValue.bAllowUncookedAssetReferences) & bOk
1035 Записывает в bOk значение LoadFromCompactBinary(Field["SkipHardReferences"], OutValue.bSkipHardReferences) & bOk
1036 Записывает в bOk значение LoadFromCompactBinary(Field["SkipSoftReferences"], OutValue.bSkipSoftReferences) & bOk
1037 Записывает в bOk значение LoadFromCompactBinary(Field["CookAgainstFixedBase"], OutValue.bCookAgainstFixedBase) & bOk
1038 Записывает в bOk значение LoadFromCompactBinary(Field["DlcLoadMainAssetRegistry"], OutValue.bDlcLoadMainAssetRegistry) & bOk
1039 Записывает в bOk значение LoadFromCompactBinary(Field["CookSoftPackageReferences"], OutValue.bCookSoftPackageReferences) & bOk
1041 Возвращает bOk
```

<a id="sym-1121686"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1044 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FCookOnTheFlyOptions & Value)
```

Границы Ctags · строки 1044–1051

```
1046 Вызывает Writer.BeginObject()
1047 Операция — Writer << "Port" << Value.Port
1048 Операция — Writer << "PlatformProtocol" << Value.bPlatformProtocol
1049 Вызывает Writer.EndObject()
1050 Возвращает Writer
```

<a id="sym-1121687"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1053 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FCookOnTheFlyOptions & OutValue)
```

AST · строки 1053–1059

```
1055 Объявляет — bool bOk = Field.IsObject();
1056 Записывает в bOk значение LoadFromCompactBinary(Field["Port"], OutValue.Port) & bOk
1057 Записывает в bOk значение LoadFromCompactBinary(Field["PlatformProtocol"], OutValue.bPlatformProtocol) & bOk
1058 Возвращает bOk
```

<a id="sym-1121688"></a>

## FBeginCookContextForWorkerPlatform::Set

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1061 · function

```
void FBeginCookContextForWorkerPlatform::Set(const FBeginCookContextPlatform & InContext)
```

AST · строки 1061–1065

```
1063 Записывает в bFullBuild значение InContext.bFullBuild
1064 Записывает в TargetPlatform значение InContext.TargetPlatform
```

<a id="sym-1121689"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1067 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FBeginCookContextForWorkerPlatform & Value)
```

Границы Ctags · строки 1067–1074

```
1069 Вызывает Writer.BeginObject()
1070 Операция — Writer << "Platform" << (Value.TargetPlatform ? Value.TargetPlatform->PlatformName() : FString())
1071 Операция — Writer << "FullBuild" << Value.bFullBuild
1072 Вызывает Writer.EndObject()
1073 Возвращает Writer
```

<a id="sym-1121690"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1076 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FBeginCookContextForWorkerPlatform & OutValue)
```

AST · строки 1076–1090

```
1078 Объявляет — bool bOk = true;
1079 Объявляет — FString PlatformName;
1080 Вызывает LoadFromCompactBinary(Field["Platform"], PlatformName)
1081 Записывает в OutValue.TargetPlatform значение nullptr
1082 Если (!PlatformName.IsEmpty())
1084   Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
1085   Записывает в OutValue.TargetPlatform значение TPM.FindTargetPlatform(*PlatformName)
1086   Записывает в bOk значение (OutValue.TargetPlatform != nullptr) & bOk
1088 Записывает в bOk значение LoadFromCompactBinary(Field["FullBuild"], OutValue.bFullBuild) & bOk
1089 Возвращает bOk
```

<a id="sym-1121691"></a>

## FBeginCookContextForWorker::Set

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1092 · function

```
void FBeginCookContextForWorker::Set(const FBeginCookContext & InContext)
```

AST · строки 1092–1099

```
1094 Вызывает PlatformContexts.SetNum(InContext.PlatformContexts.Num())
1095 Цикл — for (int32 Index = 0; Index < InContext.PlatformContexts.Num(); ++Index)
1097   Вызывает PlatformContexts[Index].Set(InContext.PlatformContexts[Index])
```

<a id="sym-1121692"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1101 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FBeginCookContextForWorker & Value)
```

Границы Ctags · строки 1101–1105

```
1103 Операция — Writer << Value.PlatformContexts
1104 Возвращает Writer
```

<a id="sym-1121693"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1107 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FBeginCookContextForWorker & OutValue)
```

Возвращает результат LoadFromCompactBinary с аргументами Field, OutValue.PlatformContexts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1110

```
1109 Возвращает LoadFromCompactBinary(Field, OutValue.PlatformContexts)
```

<a id="sym-1121694"></a>

## GetSaveExportsAndImports

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1112 · function

```
FMultiPackageReaderResults GetSaveExportsAndImports(UPackage * Package,UObject * Asset,FSavePackageArgs SaveArgs)
```

AST с фрагментами · строки 1112–1157

```
1114 Объявляет — uint32 OriginalPackageFlags = Package->GetPackageFlags();
1115 Операция — ON_SCOPE_EXIT{ Package->SetPackageFlagsTo(OriginalPackageFlags); }
1117 Объявляет — FPackageWriterToRecord* PackageWriter = new FPackageWriterToRecord();
1118 Объявляет — const ITargetPlatform* TargetPlatform = SaveArgs.SavePackageContext ? SaveArgs.SavePackageContext->TargetPlatform : nullptr;
1119 Объявляет — FSavePackageContext SavePackageContext(TargetPlatform, PackageWriter);
1120 Записывает в SaveArgs.SavePackageContext значение &SavePackageContext
1122 Объявляет — IPackageWriter::FBeginPackageInfo BeginInfo;
1123 Записывает в BeginInfo.PackageName значение Package->GetFName()
1124 Вызывает PackageWriter->BeginPackage(BeginInfo)
1126 Объявляет — FString FileName = Package->GetName();
1127 Объявляет — FSavePackageResultStruct SaveResult = GEditor->Save(Package, Asset, *FileName, SaveArgs);
1128 Объявляет — FMultiPackageReaderResults Result;
1129 Записывает в Result.Result значение SaveResult.Result
1130 Если (Result.Result != ESavePackageResult::Success)
1132   Возвращает Result
1135 Объявляет — ICookedPackageWriter::FCommitPackageInfo Info;
1136 Записывает в Info.Status значение IPackageWriter::ECommitStatus::Success
1137 Записывает в Info.PackageName значение Package->GetFName()
1138 Записывает в Info.WriteOptions значение IPackageWriter::EWriteOptions::Write
1139 Вызывает PackageWriter->CommitPackage(MoveTemp(Info))
1141 Цикл — for (int32 MultiOutputIndex = 0; MultiOutputIndex < PackageWriter->SavedRecord.Packages.Num(); ++MultiOutputIndex)
1143   Если (MultiOutputIndex >= UE_ARRAY_COUNT(Result.Realms))
1145     Выходит из ближайшего цикла или switch — break;
1147   Объявляет — FPackageReaderResults& Realm = Result.Realms[MultiOutputIndex];
1149   Объявляет — FMemoryReaderView HeaderArchive(PackageWriter->SavedRecord.Packages[MultiOutputIndex].Buffer.GetView());
1150   Объявляет — FPackageReader PackageReader;
1152   Записывает в Realm.bValid значение PackageReader.OpenPackageFile(&HeaderArchive) && PackageReader.ReadLinkerObjects(Realm.Exports, Realm.Imports, Realm.SoftPackageReferences)
1156 Возвращает Result
```

<a id="sym-1121695"></a>

## PackageResultToCommitStatus

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1159 · function

```
IPackageWriter::ECommitStatus PackageResultToCommitStatus(ESavePackageResult Result)
```

AST · строки 1159–1177

```
1161 Если (IsSuccessful(Result))
1163   Возвращает IPackageWriter::ECommitStatus::Success
1165 Иначе
1165   Если (Result == ESavePackageResult::Timeout)
1167     Возвращает IPackageWriter::ECommitStatus::Canceled
1169   Иначе
1169     Если (Result == ESavePackageResult::ContainsEditorOnlyData)
1171       Возвращает IPackageWriter::ECommitStatus::NothingToCook
1173     Иначе
1175       Возвращает IPackageWriter::ECommitStatus::Error
```

<a id="sym-1121696"></a>

## LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1179 · function

```
const TCHAR * LexToString(UE::Cook::ECookResult CookResult)
```

AST · строки 1179–1197

```
1181 Объявляет — using namespace UE::Cook;
1182 Выбор ветви — switch (CookResult)
1184   Ветка ECookResult::NotAttempted
1185     Возвращает TEXT("NotAttempted")
1186   Ветка ECookResult::Succeeded
1187     Возвращает TEXT("Succeeded")
1188   Ветка ECookResult::Failed
1189     Возвращает TEXT("Failed")
1190   Ветка ECookResult::NeverCookPlaceholder
1191     Возвращает TEXT("NeverCookPlaceholder")
1192   Ветка ECookResult::Invalid
1193     Операция — [[fallthrough]];
1194   Ветка default
1195     Возвращает TEXT("Invalid")
```

<a id="sym-1121697"></a>

## ParseBoolParamOrValue

Source/Editor/UnrealEd/Private/Cooker/CookTypes.cpp, строка 1199 · function

```
void ParseBoolParamOrValue(const TCHAR * CommandLine,const TCHAR * ParamNameNoDashOrEquals,bool & bInOutValue)
```

AST · строки 1199–1214

```
1201 Объявляет — FString ParamText;
1202 Объявляет — TStringBuilder<256> ParamStr(InPlace, TEXT("-"), ParamNameNoDashOrEquals, TEXT("="));
1203 Если (FParse::Value(CommandLine, *ParamStr, ParamText))
1205   Вызывает LexFromString(bInOutValue, *ParamText)
1206   Завершает вызов без значения
1208 Объявляет — bool bParamWithNoValuePresent = FParse::Param(CommandLine, ParamNameNoDashOrEquals);
1209 Если (bParamWithNoValuePresent)
1211   Записывает в bInOutValue значение true
1212   Завершает вызов без значения
```

<a id="sym-1121698"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 44 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FBeginCookConfigSettings & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121682)

<a id="sym-1121699"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 45 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FBeginCookConfigSettings & OutValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121683)

<a id="sym-1121700"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 46 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FCookByTheBookOptions & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121684)

<a id="sym-1121701"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 47 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FCookByTheBookOptions & OutValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121685)

<a id="sym-1121702"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 48 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FCookOnTheFlyOptions & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121686)

<a id="sym-1121703"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 49 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FCookOnTheFlyOptions & OutValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121687)

<a id="sym-1121704"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 50 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::Cook::FInitializeConfigSettings & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121674)

<a id="sym-1121705"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 51 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::Cook::FInitializeConfigSettings & OutValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121675)

<a id="sym-1121706"></a>

## LLM_DECLARE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 56 · prototype

```
LLM_DECLARE_TAG(Cooker_CachedPlatformData)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1121707"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 57 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookGenerationHelper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1121708"></a>

## UE::Cook::IsTerminalStateChange

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 121 · prototype

```
bool UE::Cook::IsTerminalStateChange(EStateChangeReason Reason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121615)

<a id="sym-1121709"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 122 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EStateChangeReason Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121710"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 148 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::ESuppressCookReason Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121711"></a>

## UE::Cook::ConvertToStateChangeReason

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 149 · prototype

```
EStateChangeReason UE::Cook::ConvertToStateChangeReason(ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121622)

<a id="sym-1121712"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 197 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EPackageState State)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121617)

<a id="sym-1121713"></a>

## UE::Cook::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 217 · prototype

```
UE::Cook::ENUM_CLASS_FLAGS(EPackageStateProperty)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1121714"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 232 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EPreloaderState State)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121618)

<a id="sym-1121715"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 263 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::ESaveSubState State)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121619)

<a id="sym-1121716"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 277 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EUrgency Urgency)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121620)

<a id="sym-1121717"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 302 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::ECookPhase Phase)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121621)

<a id="sym-1121718"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 317 · prototype

```
UE::Cook::FCookerTimer::FCookerTimer(float InTimeSlice)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121623)

<a id="sym-1121719"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 318 · prototype

```
UE::Cook::FCookerTimer::FCookerTimer(EForever)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121624)

<a id="sym-1121720"></a>

## UE::Cook::FCookerTimer::FCookerTimer

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 319 · prototype

```
UE::Cook::FCookerTimer::FCookerTimer(ENoWait)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121625)

<a id="sym-1121721"></a>

## UE::Cook::FCookerTimer::GetTickTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 321 · prototype

```
float UE::Cook::FCookerTimer::GetTickTimeSlice() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121626)

<a id="sym-1121722"></a>

## UE::Cook::FCookerTimer::GetTickEndTimeSeconds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 322 · prototype

```
double UE::Cook::FCookerTimer::GetTickEndTimeSeconds() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121627)

<a id="sym-1121723"></a>

## UE::Cook::FCookerTimer::IsTickTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 323 · prototype

```
bool UE::Cook::FCookerTimer::IsTickTimeUp() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121628)

<a id="sym-1121724"></a>

## UE::Cook::FCookerTimer::IsTickTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 324 · prototype

```
bool UE::Cook::FCookerTimer::IsTickTimeUp(double CurrentTimeSeconds) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121629)

<a id="sym-1121725"></a>

## UE::Cook::FCookerTimer::GetTickTimeRemain

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 325 · prototype

```
double UE::Cook::FCookerTimer::GetTickTimeRemain() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121630)

<a id="sym-1121726"></a>

## UE::Cook::FCookerTimer::GetTickTimeTillNow

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 326 · prototype

```
double UE::Cook::FCookerTimer::GetTickTimeTillNow() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121631)

<a id="sym-1121727"></a>

## UE::Cook::FCookerTimer::GetActionTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 328 · prototype

```
float UE::Cook::FCookerTimer::GetActionTimeSlice() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121632)

<a id="sym-1121728"></a>

## UE::Cook::FCookerTimer::SetActionTimeSlice

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 329 · prototype

```
void UE::Cook::FCookerTimer::SetActionTimeSlice(float InTimeSlice)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121633)

<a id="sym-1121729"></a>

## UE::Cook::FCookerTimer::SetActionStartTime

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 330 · prototype

```
void UE::Cook::FCookerTimer::SetActionStartTime()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121634)

<a id="sym-1121730"></a>

## UE::Cook::FCookerTimer::SetActionStartTime

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 331 · prototype

```
void UE::Cook::FCookerTimer::SetActionStartTime(double CurrentTimeSeconds)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121635)

<a id="sym-1121731"></a>

## UE::Cook::FCookerTimer::GetActionEndTimeSeconds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 332 · prototype

```
double UE::Cook::FCookerTimer::GetActionEndTimeSeconds() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121636)

<a id="sym-1121732"></a>

## UE::Cook::FCookerTimer::IsActionTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 333 · prototype

```
bool UE::Cook::FCookerTimer::IsActionTimeUp() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121637)

<a id="sym-1121733"></a>

## UE::Cook::FCookerTimer::IsActionTimeUp

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 334 · prototype

```
bool UE::Cook::FCookerTimer::IsActionTimeUp(double CurrentTimeSeconds) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121638)

<a id="sym-1121734"></a>

## UE::Cook::FCookerTimer::GetActionTimeRemain

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 335 · prototype

```
double UE::Cook::FCookerTimer::GetActionTimeRemain() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121639)

<a id="sym-1121735"></a>

## UE::Cook::FCookerTimer::GetActionTimeTillNow

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 336 · prototype

```
double UE::Cook::FCookerTimer::GetActionTimeTillNow() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121640)

<a id="sym-1121736"></a>

## UE::Cook::FTickStackData::FTickStackData

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 363 · function

```
UE::Cook::FTickStackData::FTickStackData(float TimeSlice,ECookTickFlags InTickFlags)
```

AST · строки 363–366

```
364 Инициализирует — :Timer(TimeSlice), TickFlags(InTickFlags)
365 Пустое тело функции.
```

<a id="sym-1121737"></a>

## UE::Cook::FCookSavePackageContext::FCookSavePackageContext

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 375 · prototype

```
UE::Cook::FCookSavePackageContext::FCookSavePackageContext(const ITargetPlatform * InTargetPlatform,TSharedPtr<ICookArtifactReader> InCookArtifactReader,ICookedPackageWriter * InPackageWriter,FStringView InWriterDebugName,FSavePackageSettings InSettings,TUniquePtr<FDeterminismManager> && InDeterminismManager)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121644)

<a id="sym-1121738"></a>

## UE::Cook::FCookSavePackageContext::~FCookSavePackageContext

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 378 · prototype

```
UE::Cook::FCookSavePackageContext::~FCookSavePackageContext()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121645)

<a id="sym-1121739"></a>

## UE::Cook::InitializeTls

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 428 · prototype

```
void UE::Cook::InitializeTls()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121641)

Комментарий исходника

```
Thread Local Storage access to identify which thread is the SchedulerThread for cooking.
```

<a id="sym-1121740"></a>

## UE::Cook::IsSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 429 · prototype

```
bool UE::Cook::IsSchedulerThread()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121642)

<a id="sym-1121741"></a>

## UE::Cook::SetIsSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 430 · prototype

```
void UE::Cook::SetIsSchedulerThread(bool bValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121643)

<a id="sym-1121742"></a>

## UE::Cook::FBuildDefinitions::FBuildDefinitions

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 437 · prototype

```
UE::Cook::FBuildDefinitions::FBuildDefinitions()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121646)

<a id="sym-1121743"></a>

## UE::Cook::FBuildDefinitions::~FBuildDefinitions

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 438 · prototype

```
UE::Cook::FBuildDefinitions::~FBuildDefinitions()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121647)

<a id="sym-1121744"></a>

## UE::Cook::FBuildDefinitions::AddBuildDefinitionList

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 440 · prototype

```
void UE::Cook::FBuildDefinitions::AddBuildDefinitionList(FName PackageName,const ITargetPlatform * TargetPlatform,TConstArrayView<UE::DerivedData::FBuildDefinition> BuildDefinitionList)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121648)

<a id="sym-1121745"></a>

## UE::Cook::FBuildDefinitions::TryRemovePendingBuilds

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 442 · prototype

```
bool UE::Cook::FBuildDefinitions::TryRemovePendingBuilds(FName PackageName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121649)

<a id="sym-1121746"></a>

## UE::Cook::FBuildDefinitions::Wait

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 443 · prototype

```
void UE::Cook::FBuildDefinitions::Wait()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121650)

<a id="sym-1121747"></a>

## UE::Cook::FBuildDefinitions::Cancel

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 444 · prototype

```
void UE::Cook::FBuildDefinitions::Cancel()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121651)

<a id="sym-1121748"></a>

## UE::Cook::FInitializeConfigSettings::LoadLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 458 · prototype

```
void UE::Cook::FInitializeConfigSettings::LoadLocal(const FString & InOutputDirectoryOverride)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118819)

<a id="sym-1121749"></a>

## UE::Cook::FInitializeConfigSettings::CopyFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 459 · prototype

```
void UE::Cook::FInitializeConfigSettings::CopyFromLocal(const UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121677)

<a id="sym-1121750"></a>

## UE::Cook::FInitializeConfigSettings::MoveToLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 460 · prototype

```
void UE::Cook::FInitializeConfigSettings::MoveToLocal(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121678)

<a id="sym-1121751"></a>

## UE::Cook::FInitializeConfigSettings::MoveOrCopy

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 463 · prototype

```
void UE::Cook::FInitializeConfigSettings::MoveOrCopy(SourceType && Source,TargetType && Target)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121676)

<a id="sym-1121752"></a>

## UE::Cook::FBeginCookConfigSettings::LoadLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 496 · prototype

```
void UE::Cook::FBeginCookConfigSettings::LoadLocal(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118926)

Комментарий исходника

```
Initialize NeverCookPackageList from packaging settings and platform-specific sources.
```

<a id="sym-1121753"></a>

## UE::Cook::FBeginCookConfigSettings::LoadNeverCookLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 497 · prototype

```
void UE::Cook::FBeginCookConfigSettings::LoadNeverCookLocal(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118928)

<a id="sym-1121754"></a>

## UE::Cook::FBeginCookConfigSettings::CopyFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 498 · prototype

```
void UE::Cook::FBeginCookConfigSettings::CopyFromLocal(const UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121679)

<a id="sym-1121755"></a>

## UE::Cook::IsCookIgnoreTimeouts

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 513 · prototype

```
bool UE::Cook::IsCookIgnoreTimeouts()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121652)

Комментарий исходника

```
Report whether commandline/config has disabled use of timeouts throughout the cooker, useful for debugging.
```

<a id="sym-1121756"></a>

## UE::Cook::GetCommandLineDelimiterStrs

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 515 · prototype

```
TConstArrayView<const TCHAR * > UE::Cook::GetCommandLineDelimiterStrs()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121653)

<a id="sym-1121757"></a>

## UE::Cook::GetCommandLineDelimiterChars

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 516 · prototype

```
TConstArrayView<TCHAR> UE::Cook::GetCommandLineDelimiterChars()
```

Реализация для этой записи пока не установлена.

<a id="sym-1121758"></a>

## LexTryParseString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 524 · prototype

```
bool LexTryParseString(FPlatformMemoryStats::EMemoryPressureStatus & OutValue,FStringView Text)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121680)

<a id="sym-1121759"></a>

## LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 525 · prototype

```
FString LexToString(FPlatformMemoryStats::EMemoryPressureStatus Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121681)

<a id="sym-1121760"></a>

## UE::Cook::FCookByTheBookOptions::ClearSessionData

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 589 · function

```
void UE::Cook::FCookByTheBookOptions::ClearSessionData()
```

AST · строки 589–595

```
591 Объявляет — FCookByTheBookOptions EmptyOptions;
593 Записывает в EmptyOptions.StartupPackages значение MoveTemp(StartupPackages)
594 Записывает в *this значение MoveTemp(EmptyOptions)
```

<a id="sym-1121761"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 632 · prototype

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(EDiscoveredPlatformSet InSource=EDiscoveredPlatformSet::EmbeddedList)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121655)

<a id="sym-1121762"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 633 · prototype

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(TConstArrayView<const ITargetPlatform * > InPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121656)

<a id="sym-1121763"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 634 · prototype

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(const TBitArray<> & InOrderedPlatformBits)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121657)

<a id="sym-1121764"></a>

## UE::Cook::FDiscoveredPlatformSet::~FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 635 · prototype

```
UE::Cook::FDiscoveredPlatformSet::~FDiscoveredPlatformSet()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121658)

<a id="sym-1121765"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 636 · prototype

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(const FDiscoveredPlatformSet & Other)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121659)

<a id="sym-1121766"></a>

## UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 637 · prototype

```
UE::Cook::FDiscoveredPlatformSet::FDiscoveredPlatformSet(FDiscoveredPlatformSet && Other)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121660)

<a id="sym-1121767"></a>

## UE::Cook::FDiscoveredPlatformSet::operator =

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 638 · prototype

```
FDiscoveredPlatformSet & UE::Cook::FDiscoveredPlatformSet::operator =(const FDiscoveredPlatformSet & Other)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121661)

<a id="sym-1121768"></a>

## UE::Cook::FDiscoveredPlatformSet::operator =

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 639 · prototype

```
FDiscoveredPlatformSet & UE::Cook::FDiscoveredPlatformSet::operator =(FDiscoveredPlatformSet && Other)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121662)

<a id="sym-1121769"></a>

## UE::Cook::FDiscoveredPlatformSet::GetSource

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 641 · function

```
EDiscoveredPlatformSet UE::Cook::FDiscoveredPlatformSet::GetSource() const
```

AST · строки 641–641

```
641 Возвращает Source
```

<a id="sym-1121770"></a>

## UE::Cook::FDiscoveredPlatformSet::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 643 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121665)

<a id="sym-1121771"></a>

## UE::Cook::FDiscoveredPlatformSet::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 644 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::OnRemoveSessionPlatform(const ITargetPlatform * Platform,int32 RemovedIndex)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121666)

<a id="sym-1121772"></a>

## UE::Cook::FDiscoveredPlatformSet::OnPlatformAddedToSession

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 645 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::OnPlatformAddedToSession(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121667)

<a id="sym-1121773"></a>

## UE::Cook::FDiscoveredPlatformSet::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 646 · prototype

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FDiscoveredPlatformSet::GetPlatforms(UCookOnTheFlyServer & COTFS,FInstigator * Instigator,TConstArrayView<const ITargetPlatform * > OrderedPlatforms,EReachability Reachability,TArray<const ITargetPlatform *,TInlineAllocator<ExpectedMaxNumPlatforms>> & OutBuffer) const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121670)

<a id="sym-1121774"></a>

## UE::Cook::FDiscoveredPlatformSet::ConvertFromBitfield

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 650 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::ConvertFromBitfield(TConstArrayView<const ITargetPlatform * > OrderedPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121668)

Комментарий исходника

```
If the current type is EmbeddedBitField, change it to EmbeddedList.
```

<a id="sym-1121775"></a>

## UE::Cook::FDiscoveredPlatformSet::ConvertToBitfield

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 655 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::ConvertToBitfield(TConstArrayView<const ITargetPlatform * > OrderedPlatforms)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121669)

Комментарий исходника

```
If the current type is EmbeddedList, change it to EmbeddedBitfield. Asserts if the type is already
EmbeddedBitfield.
```

<a id="sym-1121776"></a>

## UE::Cook::FDiscoveredPlatformSet::DestructUnion

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 658 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::DestructUnion()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121664)

<a id="sym-1121777"></a>

## UE::Cook::FDiscoveredPlatformSet::ConstructUnion

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 659 · prototype

```
void UE::Cook::FDiscoveredPlatformSet::ConstructUnion()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121663)

<a id="sym-1121778"></a>

## UE::Cook::InstigatorChainToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 680 · prototype

```
FString UE::Cook::InstigatorChainToString(TConstArrayView<FInstigator> Chain,FStringView FinalTargetToAppend=FStringView ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121673)

<a id="sym-1121779"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 719 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const FBeginCookContextPlatform & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121780"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 720 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FBeginCookContextPlatform & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1121781"></a>

## FBeginCookContext::FBeginCookContext

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 728 · function

```
FBeginCookContext::FBeginCookContext(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 728–731

```
729 Инициализирует — : COTFS(InCOTFS)
730 Пустое тело функции.
```

<a id="sym-1121782"></a>

## FBeginCookContextForWorkerPlatform::Set

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 744 · prototype

```
void FBeginCookContextForWorkerPlatform::Set(const FBeginCookContextPlatform & InContext)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121688)

<a id="sym-1121783"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 753 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const FBeginCookContextForWorkerPlatform & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121689)

<a id="sym-1121784"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 754 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FBeginCookContextForWorkerPlatform & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121690)

<a id="sym-1121785"></a>

## FBeginCookContextForWorker::Set

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 759 · prototype

```
void FBeginCookContextForWorker::Set(const FBeginCookContext & InContext)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121691)

<a id="sym-1121786"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 764 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const FBeginCookContextForWorker & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121692)

<a id="sym-1121787"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 765 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FBeginCookContextForWorker & Value)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121693)

<a id="sym-1121788"></a>

## LLM_DECLARE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 767 · prototype

```
LLM_DECLARE_TAG(Cooker)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1121789"></a>

## FOnScopeExit::FOnScopeExit

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 781 · function

```
FOnScopeExit::FOnScopeExit(TUniqueFunction<void ()> && InExitFunction)
```

AST · строки 781–784

```
782 Инициализирует — :ExitFunction(MoveTemp(InExitFunction))
783 Пустое тело функции.
```

<a id="sym-1121790"></a>

## FOnScopeExit::~FOnScopeExit

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 785 · function

```
FOnScopeExit::~FOnScopeExit()
```

Передаёт управление ExitEarly без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 785–788

```
787 Вызывает ExitEarly()
```

<a id="sym-1121791"></a>

## FOnScopeExit::ExitEarly

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 789 · function

```
void FOnScopeExit::ExitEarly()
```

AST · строки 789–796

```
791 Если (ExitFunction)
793   Вызывает ExitFunction()
794   Вызывает ExitFunction.Reset()
```

<a id="sym-1121792"></a>

## FOnScopeExit::Abandon

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 797 · function

```
void FOnScopeExit::Abandon()
```

Передаёт управление ExitFunction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает ExitFunction.Reset()
```

<a id="sym-1121793"></a>

## GetSaveExportsAndImports

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 824 · prototype

```
FMultiPackageReaderResults GetSaveExportsAndImports(UPackage * Package,UObject * Asset,FSavePackageArgs SaveArgs)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121694)

Комментарий исходника

```
Save the package and read the LinkerTables of its saved data.
```

<a id="sym-1121794"></a>

## PackageResultToCommitStatus

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 826 · prototype

```
IPackageWriter::ECommitStatus PackageResultToCommitStatus(ESavePackageResult Result)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121695)

<a id="sym-1121795"></a>

## LexToString

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 830 · prototype

```
const TCHAR * LexToString(UE::Cook::ECookResult CookResult)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121696)

<a id="sym-1121796"></a>

## LogCookerMessage

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 838 · prototype

```
void LogCookerMessage(const FString & MessageText,EMessageSeverity::Type Severity)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118621)

Комментарий исходника

```
Uses the FMessageLog to log a message

@param Message to log
@param Severity of the message
```

<a id="sym-1121797"></a>

## ParseBoolParamOrValue

Source/Editor/UnrealEd/Private/Cooker/CookTypes.h, строка 847 · prototype

```
void ParseBoolParamOrValue(const TCHAR * CommandLine,const TCHAR * ParamNameNoDashOrEquals,bool & bInOutValue)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121697)

Комментарий исходника

```
Parses commandline for -Param or -Param=<1|0|true|false|on|off>.
If -Param=<CoercableToBoolValue> is found, bInOutValue is set to the value.
Else If -Param is found, bInOutValue is set to true.
If multiple occurrences of -Param= are found, the first value is used.
If neither -Param nor -Param= is found, bInOutValue is unchanged.
```

<a id="sym-1121798"></a>

## UE::Cook::FCookWorkerClient::FCookWorkerClient

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 33 · function

```
UE::Cook::FCookWorkerClient::FCookWorkerClient(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 33–55

```
34 Инициализирует — : COTFS(InCOTFS)
36 Записывает в LogMessageHandler значение new FLogMessagesMessageHandler(*COTFS.LogHandler)
37 Вызывает Register(LogMessageHandler)
38 Вызывает Register(new TMPCollectorClientMessageCallback<FRetractionRequestMessage>([this] (FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FRetractionRequestMessage&& Message) { HandleRetractionMessage(Context, bReadSuccessful, MoveTemp(Message)); }))
43 Вызывает Register(new TMPCollectorClientMessageCallback<FAbortPackagesMessage>([this] (FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FAbortPackagesMessage&& Message) { HandleAbortPackagesMessage(Context, bReadSuccessful, MoveTemp(Message)); }))
48 Вызывает Register(new TMPCollectorClientMessageCallback<FHeartbeatMessage>([this] (FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FHeartbeatMessage&& Message) { HandleHeartbeatMessage(Context, bReadSuccessful, MoveTemp(Message)); }))
53 Вызывает Register(new FAssetRegistryMPCollector(COTFS))
54 Вызывает Register(new FPackageWriterMPCollector(COTFS))
```

<a id="sym-1121799"></a>

## UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0102

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 40 · function

```
UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0102(FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FRetractionRequestMessage&& Message)
```

Лямбда AST · строки 40–42

```
38 Захват лямбды — [this]
41 Вызывает HandleRetractionMessage(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1121800"></a>

## UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0202

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 45 · function

```
UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0202(FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FAbortPackagesMessage&& Message)
```

Лямбда AST · строки 45–47

```
43 Захват лямбды — [this]
46 Вызывает HandleAbortPackagesMessage(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1121801"></a>

## UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0302

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 50 · function

```
UE::Cook::FCookWorkerClient::FCookWorkerClient::__anon4cda838c0302(FMPCollectorClientMessageContext& Context, bool bReadSuccessful, FHeartbeatMessage&& Message)
```

Лямбда AST · строки 50–52

```
48 Захват лямбды — [this]
51 Вызывает HandleHeartbeatMessage(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1121802"></a>

## UE::Cook::FCookWorkerClient::~FCookWorkerClient

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 57 · function

```
UE::Cook::FCookWorkerClient::~FCookWorkerClient()
```

AST · строки 57–81

```
59 Если (ConnectStatus == EConnectStatus::Connected || (EConnectStatus::FlushAndAbortFirst <= ConnectStatus && ConnectStatus <= EConnectStatus::FlushAndAbortLast))
62   Вызывает UE_LOGF(LogCook, Warning, "CookWorker was destroyed before it finished Disconnect. The CookDirector may be missing some information.")
65 Вызывает Sockets::CloseSocket(ServerSocket)
68 Объявляет — TArray<FPendingResultNeedingAsyncWork> LocalPendingResultsNeedingAsyncWork;
70 Объявляет — FScopeLock PendingResultsScopeLock(&PendingResultsLock);
71 Перебор — for (TPair<FPackageRemoteResult*, FPendingResultNeedingAsyncWork>& Pair : PendingResultsNeedingAsyncWork)
73   Вызывает LocalPendingResultsNeedingAsyncWork.Add(MoveTemp(Pair.Value))
75 Вызывает PendingResultsNeedingAsyncWork.Empty()
77 Перебор — for (FPendingResultNeedingAsyncWork& PendingResult : LocalPendingResultsNeedingAsyncWork)
79   Вызывает PendingResult.CompletionFuture.Get()
```

<a id="sym-1121803"></a>

## UE::Cook::FCookWorkerClient::TryConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 83 · function

```
bool UE::Cook::FCookWorkerClient::TryConnect(FDirectorConnectionInfo && ConnectInfo)
```

AST · строки 83–97

```
85 Объявляет — EPollStatus Status;
86 Цикл — for (;;)
88   Записывает в Status значение PollTryConnect(ConnectInfo)
89   Если (Status != EPollStatus::Incomplete)
91     Выходит из ближайшего цикла или switch — break;
93   Объявляет — constexpr float SleepTime = 0.01f;
94   Вызывает FPlatformProcess::Sleep(SleepTime)
96 Возвращает Status == EPollStatus::Success
```

<a id="sym-1121804"></a>

## UE::Cook::FCookWorkerClient::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 99 · function

```
void UE::Cook::FCookWorkerClient::TickFromSchedulerThread(FTickStackData & StackData)
```

AST · строки 99–115

```
101 Если (ConnectStatus == EConnectStatus::Connected)
103   Вызывает PumpReceiveMessages()
104   Если (ConnectStatus == EConnectStatus::Connected)
106     Вызывает SendPendingMessages()
107     Вызывает PumpSendBuffer()
108     Вызывает TickCollectors(StackData, false /* bFlush */)
111 Иначе
113   Вызывает PumpDisconnect(StackData)
```

<a id="sym-1121805"></a>

## UE::Cook::FCookWorkerClient::IsDisconnecting

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 117 · function

```
bool UE::Cook::FCookWorkerClient::IsDisconnecting() const
```

AST · строки 117–121

```
119 Возвращает ConnectStatus == EConnectStatus::LostConnection || (EConnectStatus::FlushAndAbortFirst <= ConnectStatus && ConnectStatus <= EConnectStatus::FlushAndAbortLast)
```

<a id="sym-1121806"></a>

## UE::Cook::FCookWorkerClient::IsDisconnectComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 123 · function

```
bool UE::Cook::FCookWorkerClient::IsDisconnectComplete() const
```

Результат определяет оператор == для левого операнда ConnectStatus и правого операнда EConnectStatus::LostConnection.

AST · строки 123–126

```
125 Возвращает ConnectStatus == EConnectStatus::LostConnection
```

<a id="sym-1121807"></a>

## UE::Cook::FCookWorkerClient::GetCookInitializationFlags

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 128 · function

```
ECookInitializationFlags UE::Cook::FCookWorkerClient::GetCookInitializationFlags()
```

AST · строки 128–132

```
130 Вызывает check(InitialConfigMessage)
131 Возвращает InitialConfigMessage->GetCookInitializationFlags()
```

<a id="sym-1121808"></a>

## UE::Cook::FCookWorkerClient::GetInitializationIsZenStore

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 134 · function

```
bool UE::Cook::FCookWorkerClient::GetInitializationIsZenStore()
```

AST · строки 134–138

```
136 Вызывает check(InitialConfigMessage)
137 Возвращает InitialConfigMessage->IsZenStore()
```

<a id="sym-1121809"></a>

## UE::Cook::FCookWorkerClient::ConsumeInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 140 · function

```
FInitializeConfigSettings && UE::Cook::FCookWorkerClient::ConsumeInitializeConfigSettings()
```

Границы Ctags · строки 140–144

```
142 Вызывает check(InitialConfigMessage)
143 Возвращает InitialConfigMessage->ConsumeInitializeConfigSettings()
```

<a id="sym-1121810"></a>

## UE::Cook::FCookWorkerClient::ConsumeBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 145 · function

```
FBeginCookConfigSettings && UE::Cook::FCookWorkerClient::ConsumeBeginCookConfigSettings()
```

Границы Ctags · строки 145–149

```
147 Вызывает check(InitialConfigMessage)
148 Возвращает InitialConfigMessage->ConsumeBeginCookConfigSettings()
```

<a id="sym-1121811"></a>

## UE::Cook::FCookWorkerClient::ConsumeCookByTheBookOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 150 · function

```
FCookByTheBookOptions && UE::Cook::FCookWorkerClient::ConsumeCookByTheBookOptions()
```

Границы Ctags · строки 150–154

```
152 Вызывает check(InitialConfigMessage)
153 Возвращает InitialConfigMessage->ConsumeCookByTheBookOptions()
```

<a id="sym-1121812"></a>

## UE::Cook::FCookWorkerClient::GetBeginCookContext

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 155 · function

```
const FBeginCookContextForWorker & UE::Cook::FCookWorkerClient::GetBeginCookContext()
```

Границы Ctags · строки 155–159

```
157 Вызывает check(InitialConfigMessage)
158 Возвращает InitialConfigMessage->GetBeginCookContext()
```

<a id="sym-1121813"></a>

## UE::Cook::FCookWorkerClient::ConsumeCookOnTheFlyOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 160 · function

```
FCookOnTheFlyOptions && UE::Cook::FCookWorkerClient::ConsumeCookOnTheFlyOptions()
```

Границы Ctags · строки 160–164

```
162 Вызывает check(InitialConfigMessage)
163 Возвращает InitialConfigMessage->ConsumeCookOnTheFlyOptions()
```

<a id="sym-1121814"></a>

## UE::Cook::FCookWorkerClient::GetTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 165 · function

```
const TArray<ITargetPlatform * > & UE::Cook::FCookWorkerClient::GetTargetPlatforms() const
```

Границы Ctags · строки 165–168

```
167 Возвращает OrderedSessionPlatforms
```

<a id="sym-1121815"></a>

## UE::Cook::FCookWorkerClient::DoneWithInitialSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 169 · function

```
void UE::Cook::FCookWorkerClient::DoneWithInitialSettings()
```

AST · строки 169–174

```
171 Вызывает InitialConfigMessage.Reset()
173 Вызывает HandleReceiveMessages(MoveTemp(DeferredInitializationMessages))
```

<a id="sym-1121816"></a>

## UE::Cook::FCookWorkerClient::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 176 · function

```
void UE::Cook::FCookWorkerClient::ReportDemotion(const FPackageData & PackageData,ESuppressCookReason Reason)
```

AST · строки 176–190

```
178 Если (Reason == ESuppressCookReason::RetractedByCookDirector)
180   Завершает вызов без значения
182 Объявляет — TUniquePtr<FPackageRemoteResult> ResultOwner(new FPackageRemoteResult());
183 Объявляет — FName PackageName = PackageData.GetPackageName();
184 Вызывает ResultOwner->SetPackageName(PackageName)
185 Вызывает ResultOwner->SetSuppressCookReason(Reason)
187 Вызывает ResultOwner->SetPlatforms(OrderedSessionPlatforms)
189 Вызывает ReportPackageMessage(PackageName, MoveTemp(ResultOwner))
```

<a id="sym-1121817"></a>

## UE::Cook::FCookWorkerClient::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 192 · function

```
void UE::Cook::FCookWorkerClient::ReportPromoteToSaveComplete(FPackageData & PackageData)
```

AST · строки 192–228

```
194 Объявляет — TUniquePtr<FPackageRemoteResult> ResultOwner(new FPackageRemoteResult());
195 Объявляет — FPackageRemoteResult* Result = ResultOwner.Get();
197 Объявляет — FName PackageName = PackageData.GetPackageName();
198 Вызывает Result->SetPackageName(PackageName)
199 Вызывает Result->SetSuppressCookReason(ESuppressCookReason::NotSuppressed)
200 Вызывает Result->SetPlatforms(OrderedSessionPlatforms)
201 Если (TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData.GetGenerationHelper(); GenerationHelper)
203   Вызывает Result->SetExternalActorDependencies(GenerationHelper->ReleaseExternalActorDependencies())
206 Объявляет — int32 NumPlatforms = OrderedSessionPlatforms.Num();
207 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < NumPlatforms; ++PlatformIndex)
209   Объявляет — ITargetPlatform* TargetPlatform = OrderedSessionPlatforms[PlatformIndex];
210   Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResults = Result->GetPlatforms()[PlatformIndex];
211   Объявляет — FPackagePlatformData& PackagePlatformData = PackageData.FindOrAddPlatformData(TargetPlatform);
212   Если (!PackagePlatformData.IsCommitted() || PackagePlatformData.IsReportedToDirector())
216     Вызывает PlatformResults.SetWasCommitted(false)
217     Вызывает PlatformResults.SetCookResults(ECookResult::Invalid)
219   Иначе
221     Вызывает PlatformResults.SetWasCommitted(true)
222     Вызывает PlatformResults.SetCookResults(PackagePlatformData.GetCookResults())
223     Вызывает PackagePlatformData.SetReportedToDirector(true)
227 Вызывает ReportPackageMessage(PackageName, MoveTemp(ResultOwner))
```

<a id="sym-1121818"></a>

## UE::Cook::FCookWorkerClient::ReportPackageMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 230 · function

```
void UE::Cook::FCookWorkerClient::ReportPackageMessage(FName PackageName,TUniquePtr<FPackageRemoteResult> && ResultOwner)
```

AST · строки 230–314

```
232 Объявляет — FPackageRemoteResult* Result = ResultOwner.Get();
234 Объявляет — TArray<FMPCollectorClientTickPackageContext::FPlatformData, TInlineAllocator<1>> ContextPlatformDatas;
235 Вызывает ContextPlatformDatas.Reserve(Result->GetPlatforms().Num())
236 Перебор — for (FPackageRemoteResult::FPlatformResult& PlatformResult : Result->GetPlatforms())
238   Вызывает ContextPlatformDatas.Add(FMPCollectorClientTickPackageContext::FPlatformData { PlatformResult.GetPlatform(), PlatformResult.GetCookResults() })
241 Объявляет — FMPCollectorClientTickPackageContext Context;
242 Записывает в Context.PackageName значение PackageName
243 Записывает в Context.Platforms значение OrderedSessionPlatforms
244 Записывает в Context.PlatformDatas значение ContextPlatformDatas
246 Перебор — for (const TPair<FGuid, TRefCountPtr<IMPCollector>>& CollectorPair : Collectors)
248   Объявляет — IMPCollector* Collector = CollectorPair.Value.GetReference();
249   Вызывает Collector->ClientTickPackage(Context)
250   Объявляет — const FGuid& MessageType = CollectorPair.Key;
251   Перебор — for (TPair<const ITargetPlatform*, FCbObject>& MessagePair : Context.Messages)
253     Объявляет — const ITargetPlatform* TargetPlatform = MessagePair.Key;
254     Объявляет — FCbObject Object = MoveTemp(MessagePair.Value);
255     Если (!TargetPlatform)
257       Вызывает Result->AddPackageMessage(MessageType, MoveTemp(Object))
259     Иначе
261       Вызывает Result->AddPlatformMessage(TargetPlatform, MessageType, MoveTemp(Object))
264   Вызывает Context.Messages.Reset()
265   Перебор — for (TPair<const ITargetPlatform*, TFuture<FCbObject>>& MessagePair : Context.AsyncMessages)
267     Объявляет — const ITargetPlatform* TargetPlatform = MessagePair.Key;
268     Объявляет — TFuture<FCbObject> ObjectFuture = MoveTemp(MessagePair.Value);
269     Если (!TargetPlatform)
271       Вызывает Result->AddAsyncPackageMessage(MessageType, MoveTemp(ObjectFuture))
273     Иначе
275       Вызывает Result->AddAsyncPlatformMessage(TargetPlatform, MessageType, MoveTemp(ObjectFuture))
278   Вызывает Context.AsyncMessages.Reset()
281 Операция — ++(Result->GetUserRefCount())
282 Объявляет — TFuture<void> CompletionFuture = Result->GetCompletionFuture().Then( [this, Result](TFuture<int>&& OldFuture) { FScopeLock PendingResultsScopeLock(&PendingResultsLock); FPendingResultNeedingAsyncWork PendingResult; PendingResultsNeedingAsyncWork.RemoveAndCopyValue(Result, PendingResult); // Result might have not been added into PendingResultsNeedingAsyncWork yet, and also could have // been removed by cancellation from e.g. CookWorkerClient destructor. if (PendingResult.PendingResult) { PendingResults.Add(MoveTemp(PendingResult.PendingResult)); } --(Result->GetUserRefCount()); });
299 Объявляет — FScopeLock PendingResultsScopeLock(&PendingResultsLock);
300 Если (Result->GetUserRefCount() == 0)
303   Вызывает check(Result->IsComplete())
304   Вызывает PendingResults.Add(MoveTemp(ResultOwner))
306 Иначе
308   Объявляет — FPendingResultNeedingAsyncWork Work;
309   Записывает в Work.PendingResult значение MoveTemp(ResultOwner)
310   Записывает в Work.CompletionFuture значение MoveTemp(CompletionFuture)
311   Вызывает PendingResultsNeedingAsyncWork.Add(Result, MoveTemp(Work))
```

<a id="sym-1121819"></a>

## UE::Cook::FCookWorkerClient::ReportPackageMessage::__anon4cda838c0402

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 284 · function

```
UE::Cook::FCookWorkerClient::ReportPackageMessage::__anon4cda838c0402(TFuture<int>&& OldFuture)
```

Лямбда AST · строки 284–296

```
283 Захват лямбды — [this, Result]
285 Объявляет — FScopeLock PendingResultsScopeLock(&PendingResultsLock);
286 Объявляет — FPendingResultNeedingAsyncWork PendingResult;
287 Вызывает PendingResultsNeedingAsyncWork.RemoveAndCopyValue(Result, PendingResult)
291 Если (PendingResult.PendingResult)
293   Вызывает PendingResults.Add(MoveTemp(PendingResult.PendingResult))
295 Операция — --(Result->GetUserRefCount())
```

<a id="sym-1121820"></a>

## UE::Cook::FCookWorkerClient::ReportDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 316 · function

```
void UE::Cook::FCookWorkerClient::ReportDiscoveredPackage(const FPackageData & PackageData,const FInstigator & Instigator,FDiscoveredPlatformSet && ReachablePlatforms,FGenerationHelper * ParentGenerationHelper,EUrgency Urgency)
```

AST · строки 316–335

```
319 Объявляет — FDiscoveredPackageReplication& Discovered = PendingDiscoveredPackages.Emplace_GetRef();
320 Записывает в Discovered.PackageName значение PackageData.GetPackageName()
321 Записывает в Discovered.NormalizedFileName значение PackageData.GetFileName()
322 Записывает в Discovered.ParentGenerator значение PackageData.GetParentGenerator()
323 Записывает в Discovered.Instigator значение Instigator
324 Записывает в Discovered.Platforms значение MoveTemp(ReachablePlatforms)
325 Вызывает Discovered.Platforms.ConvertToBitfield(OrderedSessionAndSpecialPlatforms)
326 Записывает в Discovered.DoesGeneratedRequireGenerator значение PackageData.DoesGeneratedRequireGenerator()
327 Записывает в Discovered.Urgency значение Urgency
328 Если (ParentGenerationHelper)
330   Если (FCookGenerationInfo* Info = ParentGenerationHelper->FindInfo(PackageData))
332     Записывает в Discovered.GeneratedPackageHash значение Info->PackageHash
```

<a id="sym-1121821"></a>

## UE::Cook::FCookWorkerClient::ReportLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 337 · function

```
void UE::Cook::FCookWorkerClient::ReportLogMessage(const FReplicatedLogData & LogData)
```

Передаёт управление LogMessageHandler->ClientReportLogMessage с аргументами LogData. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает LogMessageHandler->ClientReportLogMessage(LogData)
```

<a id="sym-1121822"></a>

## UE::Cook::FCookWorkerClient::ReportFileTransfer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 342 · function

```
void UE::Cook::FCookWorkerClient::ReportFileTransfer(FStringView TempFileName,FStringView TargetFileName)
```

AST · строки 342–348

```
344 Объявляет — FScopeLock FileTransferScopeLock(&FileTransferLock);
345 Объявляет — FFileTransferMessage& Message = PendingFileTransfers.Emplace_GetRef();
346 Записывает в Message.TempFileName значение TempFileName
347 Записывает в Message.TargetFileName значение TargetFileName
```

<a id="sym-1121823"></a>

## UE::Cook::FCookWorkerClient::ReportGeneratorQueuedGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 350 · function

```
void UE::Cook::FCookWorkerClient::ReportGeneratorQueuedGeneratedPackages(FGenerationHelper & GenerationHelper)
```

AST · строки 350–354

```
352 Вызывает PendingGeneratorEvents.Add(FGeneratorEventMessage(EGeneratorEvent::QueuedGeneratedPackages, GenerationHelper.GetOwner().GetPackageName()))
```

<a id="sym-1121824"></a>

## UE::Cook::FCookWorkerClient::HandleDirectorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 356 · function

```
void UE::Cook::FCookWorkerClient::HandleDirectorMessage(FDirectorEventMessage && DirectorMessage)
```

AST · строки 356–367

```
358 Выбор ветви — switch (DirectorMessage.Event)
360   Ветка EDirectorEvent::KickBuildDependencies
361     Записывает в COTFS.bKickedBuildDependencies значение true
362     Выходит из ближайшего цикла или switch — break;
363   Ветка default
364     Вызывает checkNoEntry()
365     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121825"></a>

## UE::Cook::FCookWorkerClient::HandleGeneratorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 369 · function

```
void UE::Cook::FCookWorkerClient::HandleGeneratorMessage(FGeneratorEventMessage && GeneratorMessage)
```

AST · строки 369–394

```
371 Объявляет — FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(GeneratorMessage.PackageName);
372 Если (PackageData)
374   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
375   Если (GenerationHelper)
377     Выбор ветви — switch (GeneratorMessage.Event)
379       Ветка EGeneratorEvent::SkipSaveExistingGenerator
380         Вызывает GenerationHelper->OnSkipSaveExistingGenerator()
381         Выходит из ближайшего цикла или switch — break;
382       Ветка EGeneratorEvent::QueuedGeneratedPackagesFencePassed
383         Вызывает GenerationHelper->OnQueuedGeneratedPackagesFencePassed(COTFS)
384         Выходит из ближайшего цикла или switch — break;
385       Ветка EGeneratorEvent::AllSavesCompleted
386         Вызывает GenerationHelper->OnAllSavesCompleted(COTFS)
387         Выходит из ближайшего цикла или switch — break;
388       Ветка default
390         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121826"></a>

## UE::Cook::FCookWorkerClient::PollTryConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 396 · function

```
EPollStatus UE::Cook::FCookWorkerClient::PollTryConnect(const FDirectorConnectionInfo & ConnectInfo)
```

AST · строки 396–427

```
398 Цикл — for (;;)
400   Выбор ветви — switch (ConnectStatus)
402     Ветка EConnectStatus::Connected
403       Возвращает EPollStatus::Success
404     Ветка EConnectStatus::Uninitialized
405       Вызывает CreateServerSocket(ConnectInfo)
406       Выходит из ближайшего цикла или switch — break;
407     Ветка EConnectStatus::PollWriteConnectMessage
408       Вызывает PollWriteConnectMessage()
409       Если (ConnectStatus == EConnectStatus::PollWriteConnectMessage)
411         Возвращает EPollStatus::Incomplete
413       Выходит из ближайшего цикла или switch — break;
414     Ветка EConnectStatus::PollReceiveConfigMessage
415       Вызывает PollReceiveConfigMessage()
416       Если (ConnectStatus == EConnectStatus::PollReceiveConfigMessage)
418         Возвращает EPollStatus::Incomplete
420       Выходит из ближайшего цикла или switch — break;
421     Ветка EConnectStatus::LostConnection
422       Возвращает EPollStatus::Error
423     Ветка default
424       Возвращает EPollStatus::Error
```

<a id="sym-1121827"></a>

## UE::Cook::FCookWorkerClient::CreateServerSocket

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 429 · function

```
void UE::Cook::FCookWorkerClient::CreateServerSocket(const FDirectorConnectionInfo & ConnectInfo)
```

AST · строки 429–496

```
431 Объявляет — using namespace CompactBinaryTCP;
433 Записывает в ConnectStartTimeSeconds значение FPlatformTime::Seconds()
434 Записывает в DirectorURI значение ConnectInfo.HostURI
436 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
437 Если (!SocketSubsystem)
439   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: platform does not support network sockets, cannot connect to CookDirector.")
441   Вызывает SendToState(EConnectStatus::LostConnection)
442   Завершает вызов без значения
445 Записывает в DirectorAddr значение Sockets::GetAddressFromStringWithPort(DirectorURI)
446 Если (!DirectorAddr)
448   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: could not convert -CookDirectorHost=%ls into an address, cannot connect to CookDirector.", *DirectorURI)
451   Вызывает SendToState(EConnectStatus::LostConnection)
452   Завершает вызов без значения
455 Вызывает UE_LOGF(LogCook, Display, "Connecting to CookDirector at %ls...", *DirectorURI)
457 Записывает в ServerSocket значение Sockets::ConnectToHost(*DirectorAddr, TEXT("FCookWorkerClient-WorkerConnect"))
458 Если (!ServerSocket)
460   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: Could not connect to CookDirector.")
461   Вызывает SendToState(EConnectStatus::LostConnection)
462   Завершает вызов без значения
465 Объявляет — constexpr float WaitForConnectTimeout = 60.f * 10;
466 Объявляет — float ConditionalTimeoutSeconds = IsCookIgnoreTimeouts() ? MAX_flt : WaitForConnectTimeout;
467 Объявляет — bool bServerSocketReady = ServerSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(ConditionalTimeoutSeconds));
469 Если (!bServerSocketReady)
471   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: Timed out after %.0f seconds trying to connect to CookDirector.", ConditionalTimeoutSeconds)
474   Вызывает SendToState(EConnectStatus::LostConnection)
475   Завершает вызов без значения
478 Объявляет — FWorkerConnectMessage ConnectMessage;
479 Записывает в ConnectMessage.RemoteIndex значение ConnectInfo.RemoteIndex
480 Объявляет — EConnectionStatus Status = TryWritePacket(ServerSocket, SendBuffer, MarshalToCompactBinaryTCP(ConnectMessage));
481 Вызывает UpdateSocketSendDiagnostics(Status)
482 Если (Status == EConnectionStatus::Incomplete)
484   Вызывает SendToState(EConnectStatus::PollWriteConnectMessage)
485   Завершает вызов без значения
487 Иначе
487   Если (Status != EConnectionStatus::Okay)
489     Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: could not send ConnectMessage.")
490     Вызывает SendToState(EConnectStatus::LostConnection)
491     Завершает вызов без значения
493 Вызывает LogConnected()
495 Вызывает SendToState(EConnectStatus::PollReceiveConfigMessage)
```

<a id="sym-1121828"></a>

## UE::Cook::FCookWorkerClient::PollWriteConnectMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 498 · function

```
void UE::Cook::FCookWorkerClient::PollWriteConnectMessage()
```

AST · строки 498–524

```
500 Объявляет — using namespace CompactBinaryTCP;
502 Объявляет — EConnectionStatus Status = TryFlushBuffer(ServerSocket, SendBuffer);
503 Вызывает UpdateSocketSendDiagnostics(Status)
504 Если (Status == EConnectionStatus::Incomplete)
506   Если (FPlatformTime::Seconds() - ConnectStartTimeSeconds > CookWorkerClient::WaitForConnectReplyTimeout && !IsCookIgnoreTimeouts())
509     Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: timed out waiting for %fs to send ConnectMessage.", CookWorkerClient::WaitForConnectReplyTimeout)
512     Вызывает SendToState(EConnectStatus::LostConnection)
514   Завершает вызов без значения
516 Иначе
516   Если (Status != EConnectionStatus::Okay)
518     Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: could not send ConnectMessage.")
519     Вызывает SendToState(EConnectStatus::LostConnection)
520     Завершает вызов без значения
522 Вызывает LogConnected()
523 Вызывает SendToState(EConnectStatus::PollReceiveConfigMessage)
```

<a id="sym-1121829"></a>

## UE::Cook::FCookWorkerClient::PollReceiveConfigMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 526 · function

```
void UE::Cook::FCookWorkerClient::PollReceiveConfigMessage()
```

AST · строки 526–637

```
528 Объявляет — using namespace UE::CompactBinaryTCP;
529 Объявляет — TArray<FMarshalledMessage> Messages;
530 Объявляет — EConnectionStatus SocketStatus = TryReadPacket(ServerSocket, ReceiveBuffer, Messages);
531 Вызывает UpdateSocketSendDiagnostics(SocketStatus)
532 Если (SocketStatus != EConnectionStatus::Okay && SocketStatus != EConnectionStatus::Incomplete)
534   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: failed to read from socket.")
535   Вызывает SendToState(EConnectStatus::LostConnection)
536   Завершает вызов без значения
538 Если (Messages.Num() == 0)
540   Если (FPlatformTime::Seconds() - ConnectStartTimeSeconds > CookWorkerClient::WaitForConnectReplyTimeout && !IsCookIgnoreTimeouts())
543     Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: timed out waiting for %fs to receive InitialConfigMessage.", CookWorkerClient::WaitForConnectReplyTimeout)
546     Вызывает SendToState(EConnectStatus::LostConnection)
548   Завершает вызов без значения
551 Если (Messages[0].MessageType != FInitialConfigMessage::MessageType)
553   Вызывает UE_LOGF(LogCook, Warning, "CookWorker initialization failure: Director sent a different message before sending an InitialConfigMessage. MessageType: %ls.", *Messages[0].MessageType.ToString())
556   Вызывает SendToState(EConnectStatus::LostConnection)
557   Завершает вызов без значения
559 Вызывает check(!InitialConfigMessage)
560 Записывает в InitialConfigMessage значение MakeUnique<FInitialConfigMessage>()
561 Если (!InitialConfigMessage->TryRead(Messages[0].Object))
563   Вызывает UE_LOGF(LogCook, Warning, "CookWorker initialization failure: Director sent an invalid InitialConfigMessage.")
565   Вызывает SendToState(EConnectStatus::LostConnection)
566   Завершает вызов без значения
568 Записывает в DirectorCookMode значение InitialConfigMessage->GetDirectorCookMode()
569 Записывает в OrderedSessionPlatforms значение InitialConfigMessage->GetOrderedSessionPlatforms()
570 Вызывает OrderedSessionAndSpecialPlatforms.Reset(OrderedSessionPlatforms.Num() + 1)
571 Вызывает OrderedSessionAndSpecialPlatforms.Append(OrderedSessionPlatforms)
572 Вызывает OrderedSessionAndSpecialPlatforms.Add(CookerLoadingPlatformKey)
573 Объявляет — const TArray<ITargetPlatform*>& ActiveTargetPlatforms = GetTargetPlatformManagerRef().GetActiveTargetPlatforms();
575 Объявляет — auto GetPlatformDetails = [this, &ActiveTargetPlatforms](TStringBuilder<512>& StringBuilder) { StringBuilder << TEXT("ActiveTargetPlatforms(") << ActiveTargetPlatforms.Num() << TEXT("): "); for (int32 PlatformIndex = 0; PlatformIndex < ActiveTargetPlatforms.Num(); ++PlatformIndex) { ITargetPlatform* Platform = ActiveTargetPlatforms[PlatformIndex]; StringBuilder << Platform->PlatformName(); if (PlatformIndex < (ActiveTargetPlatforms.Num() - 1)) { StringBuilder << TEXT(", "); } } StringBuilder << TEXT("\n"); StringBuilder << TEXT("OrderedSessionPlatforms(") << OrderedSessionPlatforms.Num() << TEXT("): "); for (int32 PlatformIndex = 0; PlatformIndex < OrderedSessionPlatforms.Num(); ++PlatformIndex) { ITargetPlatform* Platform = OrderedSessionPlatforms[PlatformIndex]; StringBuilder << Platform->PlatformName(); if (PlatformIndex < (OrderedSessionPlatforms.Num() - 1)) { StringBuilder << TEXT(", "); } } };
601 Если (OrderedSessionPlatforms.Num() != ActiveTargetPlatforms.Num())
603   Объявляет — TStringBuilder<512> StringBuilder;
604   Вызывает GetPlatformDetails(StringBuilder)
605   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: Director sent a mismatch in session platform quantity.\n%ls", *StringBuilder)
607   Вызывает SendToState(EConnectStatus::LostConnection)
608   Завершает вызов без значения
611 Объявляет — bool bPlatformMismatch = false;
612 Перебор — for (ITargetPlatform* Platform : ActiveTargetPlatforms)
614   Если (!OrderedSessionPlatforms.Contains(Platform))
616     Записывает в bPlatformMismatch значение true
617     Выходит из ближайшего цикла или switch — break;
621 Если (bPlatformMismatch)
623   Объявляет — TStringBuilder<512> StringBuilder;
624   Вызывает GetPlatformDetails(StringBuilder)
625   Вызывает UE_LOGF(LogCook, Error, "CookWorker initialization failure: Director sent a mismatch in session platform contents.\n%ls", *StringBuilder)
627   Вызывает SendToState(EConnectStatus::LostConnection)
628   Завершает вызов без значения
631 Вызывает HandleReceiveMessages(InitialConfigMessage->ConsumeCollectorMessages())
633 Вызывает UE_LOGF(LogCook, Display, "Initialization from CookDirector complete.")
634 Вызывает SendToState(EConnectStatus::Connected)
635 Вызывает Messages.RemoveAt(0)
636 Вызывает HandleReceiveMessages(MoveTemp(Messages))
```

<a id="sym-1121830"></a>

## UE::Cook::FCookWorkerClient::PollReceiveConfigMessage::__anon4cda838c0502

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 576 · function

```
UE::Cook::FCookWorkerClient::PollReceiveConfigMessage::__anon4cda838c0502(TStringBuilder<512>& StringBuilder)
```

Лямбда AST · строки 576–599

```
575 Захват лямбды — [this, &ActiveTargetPlatforms]
577 Операция — StringBuilder << TEXT("ActiveTargetPlatforms(") << ActiveTargetPlatforms.Num() << TEXT("): ")
578 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < ActiveTargetPlatforms.Num(); ++PlatformIndex)
580   Объявляет — ITargetPlatform* Platform = ActiveTargetPlatforms[PlatformIndex];
581   Операция — StringBuilder << Platform->PlatformName()
582   Если (PlatformIndex < (ActiveTargetPlatforms.Num() - 1))
584     Операция — StringBuilder << TEXT(", ")
587 Операция — StringBuilder << TEXT("\n")
589 Операция — StringBuilder << TEXT("OrderedSessionPlatforms(") << OrderedSessionPlatforms.Num() << TEXT("): ")
590 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < OrderedSessionPlatforms.Num(); ++PlatformIndex)
592   Объявляет — ITargetPlatform* Platform = OrderedSessionPlatforms[PlatformIndex];
593   Операция — StringBuilder << Platform->PlatformName()
594   Если (PlatformIndex < (OrderedSessionPlatforms.Num() - 1))
596     Операция — StringBuilder << TEXT(", ")
```

<a id="sym-1121831"></a>

## UE::Cook::FCookWorkerClient::LogConnected

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 639 · function

```
void UE::Cook::FCookWorkerClient::LogConnected()
```

Передаёт управление UE_LOGF с аргументами LogCook, Display, "Connection to CookDirector successful.". Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает UE_LOGF(LogCook, Display, "Connection to CookDirector successful.")
```

<a id="sym-1121832"></a>

## UE::Cook::FCookWorkerClient::PumpSendBuffer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 644 · function

```
void UE::Cook::FCookWorkerClient::PumpSendBuffer()
```

AST · строки 644–654

```
646 Объявляет — UE::CompactBinaryTCP::EConnectionStatus Status = UE::CompactBinaryTCP::TryFlushBuffer(ServerSocket, SendBuffer);
647 Вызывает UpdateSocketSendDiagnostics(Status)
648 Если (Status == UE::CompactBinaryTCP::EConnectionStatus::Failed)
650   Вызывает UE_LOGF(LogCook, Error, "CookWorkerClient failed to write message to Director. We will abort the CookAsCookWorker commandlet.")
652   Вызывает SendToState(EConnectStatus::LostConnection)
```

<a id="sym-1121833"></a>

## UE::Cook::FCookWorkerClient::SendPendingMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 656 · function

```
void UE::Cook::FCookWorkerClient::SendPendingMessages()
```

AST · строки 656–711

```
658 Объявляет — TArray<UE::CompactBinaryTCP::FMarshalledMessage> LocalCopyQueuedMessages;
659 Объявляет — FPackageResultsMessage Message;
661 Объявляет — FScopeLock PendingResultsScopeLock(&PendingResultsLock);
662 Если (!PendingResults.IsEmpty())
664   Вызывает Message.Results.Reserve(PendingResults.Num())
665   Перебор — for (TUniquePtr<FPackageRemoteResult>& Result : PendingResults)
667     Вызывает Message.Results.Add(MoveTemp(*Result))
669   Вызывает PendingResults.Reset()
671 Записывает в LocalCopyQueuedMessages значение MoveTemp(QueuedMessages)
672 Вызывает QueuedMessages.Empty()
674 Если (!Message.Results.IsEmpty())
676   Вызывает SendMessage(Message)
679 Если (!PendingDiscoveredPackages.IsEmpty())
681   Объявляет — FDiscoveredPackagesMessage DiscoveredMessage;
682   Записывает в DiscoveredMessage.OrderedSessionAndSpecialPlatforms значение OrderedSessionAndSpecialPlatforms
683   Записывает в DiscoveredMessage.Packages значение MoveTemp(PendingDiscoveredPackages)
684   Вызывает SendMessage(DiscoveredMessage)
685   Вызывает PendingDiscoveredPackages.Reset()
688 Если (!PendingGeneratorEvents.IsEmpty())
690   Перебор — for (FGeneratorEventMessage& GeneratorMessage : PendingGeneratorEvents)
692     Вызывает SendMessage(GeneratorMessage)
694   Вызывает PendingGeneratorEvents.Reset()
697 Объявляет — TArray<FFileTransferMessage> LocalPendingFileTransfers;
699 Объявляет — FScopeLock FileTransferScopeLock(&FileTransferLock);
700 Вызывает Swap(LocalPendingFileTransfers, PendingFileTransfers)
702 Перебор — for (FFileTransferMessage& FileTransferMessage : LocalPendingFileTransfers)
704   Вызывает SendMessage(FileTransferMessage)
707 Перебор — for (UE::CompactBinaryTCP::FMarshalledMessage& QueuedMessage: LocalCopyQueuedMessages)
709   Вызывает SendMessage(MoveTemp(QueuedMessage))
```

<a id="sym-1121834"></a>

## UE::Cook::FCookWorkerClient::PumpReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 713 · function

```
void UE::Cook::FCookWorkerClient::PumpReceiveMessages()
```

AST · строки 713–743

```
715 Объявляет — using namespace UE::CompactBinaryTCP;
716 Объявляет — TArray<FMarshalledMessage> Messages;
719 Цикл — for (;;)
721   Если (ServerSocket == nullptr)
725     Выходит из ближайшего цикла или switch — break;
727   Вызывает Messages.Reset()
728   Объявляет — EConnectionStatus SocketStatus = TryReadPacket(ServerSocket, ReceiveBuffer, Messages);
729   Вызывает UpdateSocketSendDiagnostics(SocketStatus)
730   Если (SocketStatus != EConnectionStatus::Okay && SocketStatus != EConnectionStatus::Incomplete)
732     Вызывает UE_LOGF(LogCook, Error, "CookWorkerClient failed to read from Director. We will abort the CookAsCookWorker commandlet.")
734     Вызывает SendToState(EConnectStatus::LostConnection)
735     Завершает вызов без значения
737   Если (Messages.IsEmpty())
739     Выходит из ближайшего цикла или switch — break;
741   Вызывает HandleReceiveMessages(MoveTemp(Messages))
```

<a id="sym-1121835"></a>

## UE::Cook::FCookWorkerClient::HandleReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 745 · function

```
void UE::Cook::FCookWorkerClient::HandleReceiveMessages(TArray<UE::CompactBinaryTCP::FMarshalledMessage> && Messages,FName OptionalPackageName)
```

AST · строки 745–853

```
747 Перебор — for (UE::CompactBinaryTCP::FMarshalledMessage& Message : Messages)
749   Если (EConnectStatus::FlushAndAbortFirst <= ConnectStatus && ConnectStatus <= EConnectStatus::FlushAndAbortLast)
751     Если (Message.MessageType == FAbortWorkerMessage::MessageType)
753       Вызывает UE_LOGF(LogCook, Display, "CookWorkerClient received AbortWorker message from Director. Terminating flush and shutting down.")
755       Вызывает SendToState(EConnectStatus::LostConnection)
756       Выходит из ближайшего цикла или switch — break;
758     Вызывает UE_LOGF(LogCook, Error, "CookWorkerClient received message %ls from Director after receiving Abort message. Message will be ignored.", *Message.MessageType.ToString())
762   Иначе
764     Если (Message.MessageType == FAbortWorkerMessage::MessageType)
766       Объявляет — FAbortWorkerMessage AbortMessage;
767       Вызывает AbortMessage.TryRead(Message.Object)
768       Если (AbortMessage.Type == FAbortWorkerMessage::EType::CookComplete)
770         Вызывает UE_LOGF(LogCook, Display, "CookWorkerClient received CookComplete message from Director. Flushing messages and shutting down.")
772         Вызывает SendToState(EConnectStatus::FlushAndAbortFirst)
774       Иначе
776         Вызывает UE_LOGF(LogCook, Display, "CookWorkerClient received AbortWorker message from Director. Shutting down.")
778         Вызывает SendToState(EConnectStatus::LostConnection)
779         Выходит из ближайшего цикла или switch — break;
782     Иначе
782       Если (Message.MessageType == FInitialConfigMessage::MessageType)
784         Вызывает UE_LOGF(LogCook, Warning, "CookWorkerClient received unexpected repeat of InitialConfigMessage. Ignoring it.")
787       Иначе
787         Если (Message.MessageType == FAssignPackagesMessage::MessageType)
789           Объявляет — FAssignPackagesMessage AssignPackagesMessage;
790           Записывает в AssignPackagesMessage.OrderedSessionPlatforms значение OrderedSessionPlatforms
791           Если (!AssignPackagesMessage.TryRead(Message.Object))
793             Вызывает LogInvalidMessage(TEXT("FAssignPackagesMessage"))
795           Иначе
797             Вызывает AssignPackages(AssignPackagesMessage)
800         Иначе
800           Если (Message.MessageType == FDirectorEventMessage::MessageType)
802             Объявляет — FDirectorEventMessage DirectorMessage;
803             Если (!DirectorMessage.TryRead(Message.Object))
805               Вызывает LogInvalidMessage(TEXT("FDirectorEventMessage"))
807             Иначе
809               Вызывает HandleDirectorMessage(MoveTemp(DirectorMessage))
812           Иначе
812             Если (Message.MessageType == FGeneratorEventMessage::MessageType)
814               Объявляет — FGeneratorEventMessage GeneratorMessage;
815               Если (!GeneratorMessage.TryRead(Message.Object))
817                 Вызывает LogInvalidMessage(TEXT("FGeneratorEventMessage"))
819               Иначе
821                 Вызывает HandleGeneratorMessage(MoveTemp(GeneratorMessage))
824             Иначе
826               Объявляет — TRefCountPtr<IMPCollector>* Collector = Collectors.Find(Message.MessageType);
827               Если (Collector)
829                 Вызывает check(*Collector)
830                 Объявляет — FMPCollectorClientMessageContext Context;
831                 Записывает в Context.Platforms значение OrderedSessionPlatforms
832                 Записывает в Context.PackageName значение OptionalPackageName
833                 Вызывает (*Collector)->ClientReceiveMessage(Context, Message.Object)
835               Иначе
835                 Если (InitialConfigMessage.IsValid())
837                   Вызывает ensureMsgf(Messages.GetData() != DeferredInitializationMessages.GetData(), TEXT("HandleReceiveMessages may not be called with the deferred initialization message array until after calling DoneWithInitialSettings()"))
842                   Вызывает DeferredInitializationMessages.Add(Message)
844                 Иначе
846                   Вызывает UE_LOGF(LogCook, Error, "CookWorkerClient received message of unknown type %ls from CookDirector. Ignoring it.", *Message.MessageType.ToString())
```

<a id="sym-1121836"></a>

## UE::Cook::FCookWorkerClient::PumpDisconnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 855 · function

```
void UE::Cook::FCookWorkerClient::PumpDisconnect(FTickStackData & StackData)
```

AST · строки 855–912

```
857 Цикл — for (;;)
859   Выбор ветви — switch (ConnectStatus)
861     Ветка EConnectStatus::FlushAndAbortFirst
863       Вызывает TickCollectors(StackData, true /* bFlush */)
865       Вызывает COTFS.CookAsCookWorkerFinished()
866       Вызывает SendMessage(FAbortWorkerMessage(FAbortWorkerMessage::EType::Abort))
867       Вызывает SendToState(EConnectStatus::WaitForAbortAcknowledge)
868       Выходит из ближайшего цикла или switch — break;
870     Ветка EConnectStatus::WaitForAbortAcknowledge
872       Объявляет — using namespace UE::CompactBinaryTCP;
873       Вызывает PumpReceiveMessages()
874       Если (ConnectStatus == EConnectStatus::WaitForAbortAcknowledge)
876         Вызывает PumpSendBuffer()
878         Объявляет — constexpr float WaitForDisconnectTimeout = 60.f;
879         Если (FPlatformTime::Seconds() - ConnectStartTimeSeconds > WaitForDisconnectTimeout && !IsCookIgnoreTimeouts())
882           Вызывает UE_LOGF(LogCook, Warning, "Timedout after %.0fs waiting to send disconnect message to CookDirector.", WaitForDisconnectTimeout)
885           Вызывает SendToState(EConnectStatus::LostConnection)
886           Вызывает check(ConnectStatus == EConnectStatus::LostConnection)
888           Выходит из ближайшего цикла или switch — break;
890         Иначе
892           Завершает вызов без значения
895       Иначе
897         Вызывает check(ConnectStatus == EConnectStatus::LostConnection)
899         Выходит из ближайшего цикла или switch — break;
902     Ветка EConnectStatus::LostConnection
904       Записывает в StackData.bCookCancelled значение true
905       Обновляет StackData.ResultFlags операцией |= с UCookOnTheFlyServer::COSR_YieldTick
906       Завершает вызов без значения
908     Ветка default
909       Завершает вызов без значения
```

<a id="sym-1121837"></a>

## UE::Cook::FCookWorkerClient::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 914 · function

```
void UE::Cook::FCookWorkerClient::SendMessage(const IMPCollectorMessage & Message)
```

AST · строки 914–917

```
916 Вызывает SendMessage(MarshalToCompactBinaryTCP(Message))
```

<a id="sym-1121838"></a>

## UE::Cook::FCookWorkerClient::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 919 · function

```
void UE::Cook::FCookWorkerClient::SendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

AST · строки 919–923

```
921 Объявляет — UE::CompactBinaryTCP::EConnectionStatus Status = TryWritePacket(ServerSocket, SendBuffer, MoveTemp(Message));
922 Вызывает UpdateSocketSendDiagnostics(Status)
```

<a id="sym-1121839"></a>

## UE::Cook::FCookWorkerClient::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 925 · function

```
void UE::Cook::FCookWorkerClient::QueueMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

AST · строки 925–929

```
927 Объявляет — FScopeLock PendingResultsScopeLock(&PendingResultsLock);
928 Вызывает QueuedMessages.Add(MoveTemp(Message))
```

<a id="sym-1121840"></a>

## UE::Cook::FCookWorkerClient::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 931 · function

```
void UE::Cook::FCookWorkerClient::SendToState(EConnectStatus TargetStatus)
```

AST · строки 931–943

```
933 Выбор ветви — switch (TargetStatus)
935   Ветка EConnectStatus::FlushAndAbortFirst
936     Записывает в ConnectStartTimeSeconds значение FPlatformTime::Seconds()
937     Выходит из ближайшего цикла или switch — break;
938   Ветка EConnectStatus::LostConnection
939     Вызывает Sockets::CloseSocket(ServerSocket)
940     Выходит из ближайшего цикла или switch — break;
942 Записывает в ConnectStatus значение TargetStatus
```

<a id="sym-1121841"></a>

## UE::Cook::FCookWorkerClient::LogInvalidMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 945 · function

```
void UE::Cook::FCookWorkerClient::LogInvalidMessage(const TCHAR * MessageTypeName)
```

Передаёт управление UE_LOGF с аргументами LogCook, Error, "CookWorkerClient received invalidly formatted message for type %ls from CookDirector. Ignoring it.", MessageTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 945–950

```
947 Вызывает UE_LOGF(LogCook, Error, "CookWorkerClient received invalidly formatted message for type %ls from CookDirector. Ignoring it.", MessageTypeName)
```

<a id="sym-1121842"></a>

## UE::Cook::FCookWorkerClient::UpdateSocketSendDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 952 · function

```
void UE::Cook::FCookWorkerClient::UpdateSocketSendDiagnostics(UE::CompactBinaryTCP::EConnectionStatus Status)
```

AST · строки 952–979

```
954 Объявляет — using namespace UE::CompactBinaryTCP;
955 Если (Status != EConnectionStatus::Incomplete)
957   Записывает в LastTimeOfCompleteSocketStatusSeconds значение 0.0
958   Записывает в LastTimeOfWarningOfSocketStatusSeconds значение 0.0
959   Завершает вызов без значения
962 Если (LastTimeOfCompleteSocketStatusSeconds <= 0.0)
964   Записывает в LastTimeOfCompleteSocketStatusSeconds значение FPlatformTime::Seconds()
965   Записывает в LastTimeOfWarningOfSocketStatusSeconds значение LastTimeOfCompleteSocketStatusSeconds
967 Иначе
969   Объявляет — constexpr double WarningTimePeriod = 60.;
970   Объявляет — double CurrentTime = FPlatformTime::Seconds();
971   Если (CurrentTime - LastTimeOfWarningOfSocketStatusSeconds >= WarningTimePeriod)
973     Вызывает UE_LOGF(LogCook, Display, "CookWorkerClient has been unable to send messages to the CookDirector for the past %.1f seconds. Continuing cooking locally and attempting to send...", (float)(CurrentTime - LastTimeOfCompleteSocketStatusSeconds))
976     Записывает в LastTimeOfWarningOfSocketStatusSeconds значение CurrentTime
```

<a id="sym-1121843"></a>

## UE::Cook::FCookWorkerClient::AssignPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 981 · function

```
void UE::Cook::FCookWorkerClient::AssignPackages(FAssignPackagesMessage & Message)
```

AST с фрагментами · строки 981–1092

```
983 Если (!Message.ExistenceInfos.IsEmpty())
985   Перебор — for (FPackageDataExistenceInfo& ExistenceInfo : Message.ExistenceInfos)
987     Объявляет — FPackageData& PackageData = COTFS.PackageDatas->FindOrAddPackageData(ExistenceInfo.ConstructData.PackageName, ExistenceInfo.ConstructData.NormalizedFileName);
989     Если (!ExistenceInfo.ParentGenerator.IsNone())
991       Вызывает PackageData.SetGenerated(ExistenceInfo.ParentGenerator)
995 Если (!Message.PackageDatas.IsEmpty())
997   Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> NeedCommitPlatformsBuffer;
998   Перебор — for (FAssignPackageData& AssignData : Message.PackageDatas)
1000     Объявляет — FPackageData& PackageData = COTFS.PackageDatas->FindOrAddPackageData(AssignData.ConstructData.PackageName, AssignData.ConstructData.NormalizedFileName);
1002     Если (!AssignData.ParentGenerator.IsNone())
1004       Вызывает PackageData.SetGenerated(AssignData.ParentGenerator)
1005       Вызывает PackageData.SetDoesGeneratedRequireGenerator(AssignData.DoesGeneratedRequireGenerator)
1007     Если (!AssignData.GeneratorPerPlatformPreviousGeneratedPackages.IsEmpty() || AssignData.bSkipSaveExistingGenerator || AssignData.bQueuedGeneratedPackagesFencePassed)
1010       Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData.CreateUninitializedGenerationHelper();
1011       Перебор — for (TPair<uint8, TMap<FName, FAssetPackageData>>& PlatformPair : AssignData.GeneratorPerPlatformPreviousGeneratedPackages)
1014         Объявляет — const ITargetPlatform* TargetPlatform = OrderedSessionPlatforms[PlatformPair.Key];
1015         Вызывает GenerationHelper->SetPreviousGeneratedPackages(TargetPlatform, MoveTemp(PlatformPair.Value))
1017       Если (AssignData.bSkipSaveExistingGenerator)
1021         Вызывает GenerationHelper->OnSkipSaveExistingGenerator()
1023       Если (AssignData.bQueuedGeneratedPackagesFencePassed)
1025         Вызывает GenerationHelper->OnQueuedGeneratedPackagesFencePassed(COTFS)
1028     Если (!AssignData.PerPackageCollectorMessages.IsEmpty())
1030       Вызывает HandleReceiveMessages(MoveTemp(AssignData.PerPackageCollectorMessages), AssignData.ConstructData.PackageName)
1032     Объявляет — EReachability Reachability = AssignData.Reachability;
1033     Объявляет — TConstArrayView<const ITargetPlatform*> NeedCommitPlatforms = AssignData.NeedCommitPlatforms.GetPlatforms(COTFS, nullptr, OrderedSessionPlatforms, Reachability, NeedCommitPlatformsBuffer);
1036     Если (PackageData.IsInProgress())
1039       Перебор — for (const ITargetPlatform* TargetPlatform : NeedCommitPlatforms)
1041         Вызывает check(TargetPlatform != CookerLoadingPlatformKey)
1042         Если (!PackageData.FindOrAddPlatformData(TargetPlatform).IsReachable(Reachability))
1044           Если (PackageData.IsInStateProperty(EPackageStateProperty::Saving))
1046             Вызывает UE_LOGF(LogCook, Display, "Package %ls is in the save state, but the CookDirector updated the requested platforms to include the new platform %ls. Restarting the package's save.", *PackageData.GetPackageName().ToString(), *TargetPlatform->PlatformName())
1049             Вызывает PackageData.SendToState(EPackageState::Load, ESendFlags::QueueAddAndRemove, EStateChangeReason::DirectorRequest)
1054       Вызывает PackageData.UnStall(ESendFlags::QueueAddAndRemove)
1055       Вызывает PackageData.RaiseUrgency(AssignData.Urgency, ESendFlags::QueueAddAndRemove)
1056       Переходит к следующей итерации — continue;
1061     Перебор — for (const ITargetPlatform* TargetPlatform : NeedCommitPlatforms)
1063       Вызывает PackageData.FindOrAddPlatformData(TargetPlatform).MarkCommittableForWorker(Reachability, *this)
1065     Если (Reachability == EReachability::Runtime)
1067       Вызывает checkf(COTFS.GetCookPhase() == ECookPhase::Cook, TEXT("CookDirector has assigned a package for EReachability::Runtime cooking after the CookWorker has entered ECookPhase::BuildDependencies.") TEXT(" This would soft-lock the cook so we assert instead.") TEXT(" Package: %s"), *PackageData.GetPackageName().ToString())
1072       Вызывает PackageData.FindOrAddPlatformData(CookerLoadingPlatformKey).MarkCommittableForWorker(EReachability::Runtime, *this)
1074     Иначе
1076       Вызывает checkf(COTFS.GetCookPhase() == ECookPhase::BuildDependencies, TEXT("CookDirector has assigned a package for EReachability::Build committing before the CookWorker has entered ECookPhase::BuildDependencies.") TEXT(" This would soft-lock the cook so we assert instead.") TEXT(" Package: %s"), *PackageData.GetPackageName().ToString())
1082     Вызывает PackageData.SetInstigator(*this, Reachability, FInstigator(AssignData.Instigator))
1083     Вызывает PackageData.RaiseUrgency(AssignData.Urgency, ESendFlags::QueueAddAndRemove, true /* bAllowUrgencyInIdle */)
1084     Вызывает PackageData.SendToState(EPackageState::Request, ESendFlags::QueueAddAndRemove, EStateChangeReason::DirectorRequest)
1090   Вызывает COTFS.PackageTracker->ClearExpectedNeverLoadPackages()
```

<a id="sym-1121844"></a>

## UE::Cook::FCookWorkerClient::Register

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1094 · function

```
void UE::Cook::FCookWorkerClient::Register(IMPCollector * Collector)
```

AST · строки 1094–1105

```
1096 Объявляет — TRefCountPtr<IMPCollector>& Existing = Collectors.FindOrAdd(Collector->GetMessageType());
1097 Если (Existing)
1099   Вызывает UE_LOGF(LogCook, Error, "Duplicate IMPCollectors registered. Guid: %ls, Existing: %ls, Registering: %ls. Keeping the Existing.", *Collector->GetMessageType().ToString(), Existing->GetDebugName(), Collector->GetDebugName())
1102   Завершает вызов без значения
1104 Записывает в Existing значение Collector
```

<a id="sym-1121845"></a>

## UE::Cook::FCookWorkerClient::Unregister

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1107 · function

```
void UE::Cook::FCookWorkerClient::Unregister(IMPCollector * Collector)
```

AST · строки 1107–1118

```
1109 Объявляет — TRefCountPtr<IMPCollector> Existing;
1110 Вызывает Collectors.RemoveAndCopyValue(Collector->GetMessageType(), Existing)
1111 Если (Existing && Existing.GetReference() != Collector)
1113   Вызывает UE_LOGF(LogCook, Error, "Duplicate IMPCollector during Unregister. Guid: %ls, Existing: %ls, Unregistering: %ls. Ignoring the Unregister.", *Collector->GetMessageType().ToString(), Existing->GetDebugName(), Collector->GetDebugName())
1116   Вызывает Collectors.Add(Collector->GetMessageType(), MoveTemp(Existing))
```

<a id="sym-1121846"></a>

## UE::Cook::FCookWorkerClient::FlushLogs

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1120 · function

```
void UE::Cook::FCookWorkerClient::FlushLogs()
```

AST · строки 1120–1124

```
1122 Объявляет — FTickStackData TickData(MAX_flt, ECookTickFlags::None);
1123 Вызывает TickCollectors(TickData, true, LogMessageHandler)
```

<a id="sym-1121847"></a>

## UE::Cook::FCookWorkerClient::TickCollectors

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1126 · function

```
void UE::Cook::FCookWorkerClient::TickCollectors(FTickStackData & StackData,bool bFlush,IMPCollector * SingleCollector)
```

AST · строки 1126–1176

```
1128 Если (StackData.LoopStartTime < NextTickCollectorsTimeSeconds && !bFlush)
1130   Завершает вызов без значения
1133 Если (!Collectors.IsEmpty())
1135   Объявляет — FMPCollectorClientTickContext Context;
1136   Записывает в Context.Platforms значение OrderedSessionPlatforms
1137   Записывает в Context.bFlush значение bFlush
1138   Объявляет — TArray<UE::CompactBinaryTCP::FMarshalledMessage> MarshalledMessages;
1140   Объявляет — auto TickCollector = [&MarshalledMessages, &Context](IMPCollector* Collector) { Collector->ClientTick(Context); if (!Context.Messages.IsEmpty()) { FGuid MessageType = Collector->GetMessageType(); for (FCbObject& Object : Context.Messages) { MarshalledMessages.Add({ MessageType, MoveTemp(Object) }); } Context.Messages.Reset(); } };
1154   Если (SingleCollector)
1156     Вызывает TickCollector(SingleCollector)
1158   Иначе
1160     Перебор — for (const TPair<FGuid, TRefCountPtr<IMPCollector>>& Pair : Collectors)
1162       Вызывает TickCollector(Pair.Value.GetReference())
1166   Если (!MarshalledMessages.IsEmpty())
1168     Объявляет — UE::CompactBinaryTCP::EConnectionStatus Status = UE::CompactBinaryTCP::TryWritePacket(ServerSocket, SendBuffer, MoveTemp(MarshalledMessages));
1170     Вызывает UpdateSocketSendDiagnostics(Status)
1174 Объявляет — constexpr float TickCollectorsPeriodSeconds = 10.f;
1175 Записывает в NextTickCollectorsTimeSeconds значение FPlatformTime::Seconds() + TickCollectorsPeriodSeconds
```

<a id="sym-1121848"></a>

## UE::Cook::FCookWorkerClient::TickCollectors::__anon4cda838c0602

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1141 · function

```
UE::Cook::FCookWorkerClient::TickCollectors::__anon4cda838c0602(IMPCollector* Collector)
```

Лямбда AST · строки 1141–1152

```
1140 Захват лямбды — [&MarshalledMessages, &Context]
1142 Вызывает Collector->ClientTick(Context)
1143 Если (!Context.Messages.IsEmpty())
1145   Объявляет — FGuid MessageType = Collector->GetMessageType();
1146   Перебор — for (FCbObject& Object : Context.Messages)
1148     Вызывает MarshalledMessages.Add({ MessageType, MoveTemp(Object) })
1150   Вызывает Context.Messages.Reset()
```

<a id="sym-1121849"></a>

## UE::Cook::FCookWorkerClient::HandleAbortPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1178 · function

```
void UE::Cook::FCookWorkerClient::HandleAbortPackagesMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FAbortPackagesMessage && Message)
```

AST · строки 1178–1196

```
1181 Если (!bReadSuccessful)
1183   Вызывает LogInvalidMessage(TEXT("AbortPackagesMessage"))
1184   Завершает вызов без значения
1187 Перебор — for (FName PackageName : Message.PackageNames)
1189   Объявляет — FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(PackageName);
1190   Если (PackageData)
1192     Вызывает COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector)
```

<a id="sym-1121850"></a>

## UE::Cook::FCookWorkerClient::HandleRetractionMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1198 · function

```
void UE::Cook::FCookWorkerClient::HandleRetractionMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FRetractionRequestMessage && Message)
```

AST · строки 1198–1249

```
1201 Если (!bReadSuccessful)
1203   Вызывает LogInvalidMessage(TEXT("RetractionRequestMessage"))
1204   Завершает вызов без значения
1207 Объявляет — TArray<FName> PackageNames;
1208 Вызывает COTFS.GetPackagesToRetract(Message.RequestedCount, PackageNames)
1209 Перебор — for (FName PackageName : PackageNames)
1211   Объявляет — FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(PackageName);
1212   Вызывает check(PackageData)
1213   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
1214   Если (!GenerationHelper)
1216     Записывает в GenerationHelper значение PackageData->GetParentGenerationHelper()
1218   Объявляет — bool bShouldStall = false;
1219   Если (GenerationHelper)
1221     Записывает в bShouldStall значение GenerationHelper->ShouldRetractionStallRatherThanDemote(*PackageData)
1223   Если (bShouldStall)
1225     Вызывает UE_LOGF(LogCook, Display, "Retracting generated package %ls; it will remain in memory on this worker until the generator finishes saving.", *WriteToString<256>(PackageData->GetPackageName()))
1227     Вызывает PackageData->Stall(EPackageState::SaveStalledRetracted, ESendFlags::QueueAddAndRemove)
1229   Иначе
1231     Вызывает COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector)
1233     Вызывает PackageData->ResetReachable(EReachability::All)
1237 Вызывает UE_LOGF(LogCook, Display, "Retraction message received from director. %d packages retracted.", PackageNames.Num())
1246 Объявляет — FRetractionResultsMessage ResultsMessage;
1247 Записывает в ResultsMessage.ReturnedPackages значение MoveTemp(PackageNames)
1248 Вызывает QueueMessage(MarshalToCompactBinaryTCP(ResultsMessage))
```

<a id="sym-1121851"></a>

## UE::Cook::FCookWorkerClient::HandleHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.cpp, строка 1251 · function

```
void UE::Cook::FCookWorkerClient::HandleHeartbeatMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FHeartbeatMessage && Message)
```

AST · строки 1251–1263

```
1254 Если (!bReadSuccessful)
1256   Вызывает LogInvalidMessage(TEXT("HeartbeatMessage"))
1257   Завершает вызов без значения
1260 Вызывает UE_LOGF(LogCook, Display, "%.*ls %d", HeartbeatCategoryText.Len(), HeartbeatCategoryText.GetData(), Message.HeartbeatNumber)
1262 Вызывает SendMessage(FHeartbeatMessage(Message.HeartbeatNumber))
```

<a id="sym-1121852"></a>

## UE::Cook::FCookWorkerClient::FCookWorkerClient

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 39 · prototype

```
UE::Cook::FCookWorkerClient::FCookWorkerClient(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121798)

<a id="sym-1121853"></a>

## UE::Cook::FCookWorkerClient::~FCookWorkerClient

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 40 · prototype

```
UE::Cook::FCookWorkerClient::~FCookWorkerClient()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121802)

<a id="sym-1121854"></a>

## UE::Cook::FCookWorkerClient::TryConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 43 · prototype

```
bool UE::Cook::FCookWorkerClient::TryConnect(FDirectorConnectionInfo && ConnectInfo)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121803)

Комментарий исходника

```
Blocking operation: open the socket to the Director, send the Connected message, receive the setup message.
```

<a id="sym-1121855"></a>

## UE::Cook::FCookWorkerClient::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 45 · prototype

```
void UE::Cook::FCookWorkerClient::TickFromSchedulerThread(FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121804)

Комментарий исходника

```
Periodic Tick function to send and receive messages to the Server.
```

<a id="sym-1121856"></a>

## UE::Cook::FCookWorkerClient::IsDisconnecting

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 47 · prototype

```
bool UE::Cook::FCookWorkerClient::IsDisconnecting() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121805)

Комментарий исходника

```
Is this either shutting down or completed shutdown of communications with the Director?
```

<a id="sym-1121857"></a>

## UE::Cook::FCookWorkerClient::IsDisconnectComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 49 · prototype

```
bool UE::Cook::FCookWorkerClient::IsDisconnectComplete() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121806)

Комментарий исходника

```
Is this not yet or no longer connected to the Director?
```

<a id="sym-1121858"></a>

## UE::Cook::FCookWorkerClient::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 52 · function

```
ECookMode::Type UE::Cook::FCookWorkerClient::GetDirectorCookMode() const
```

AST · строки 52–52

```
52 Возвращает DirectorCookMode
```

<a id="sym-1121859"></a>

## UE::Cook::FCookWorkerClient::GetTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 54 · prototype

```
const TArray<ITargetPlatform * > & UE::Cook::FCookWorkerClient::GetTargetPlatforms() const
```

[Разбор связанной реализации](symbols-1122.md#sym-1121814)

Комментарий исходника

```
Reads the OrderedSessionPlatforms received from the Director.
```

<a id="sym-1121860"></a>

## UE::Cook::FCookWorkerClient::GetCookInitializationFlags

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 56 · prototype

```
ECookInitializationFlags UE::Cook::FCookWorkerClient::GetCookInitializationFlags()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121807)

Комментарий исходника

```
Consumes the initialization settings from the Director. Only available during initialization.
```

<a id="sym-1121861"></a>

## UE::Cook::FCookWorkerClient::GetInitializationIsZenStore

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 57 · prototype

```
bool UE::Cook::FCookWorkerClient::GetInitializationIsZenStore()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121808)

<a id="sym-1121862"></a>

## UE::Cook::FCookWorkerClient::ConsumeInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 58 · prototype

```
FInitializeConfigSettings && UE::Cook::FCookWorkerClient::ConsumeInitializeConfigSettings()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121809)

<a id="sym-1121863"></a>

## UE::Cook::FCookWorkerClient::ConsumeBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 59 · prototype

```
FBeginCookConfigSettings && UE::Cook::FCookWorkerClient::ConsumeBeginCookConfigSettings()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121810)

<a id="sym-1121864"></a>

## UE::Cook::FCookWorkerClient::ConsumeCookByTheBookOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 60 · prototype

```
FCookByTheBookOptions && UE::Cook::FCookWorkerClient::ConsumeCookByTheBookOptions()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121811)

<a id="sym-1121865"></a>

## UE::Cook::FCookWorkerClient::GetBeginCookContext

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 61 · prototype

```
const FBeginCookContextForWorker & UE::Cook::FCookWorkerClient::GetBeginCookContext()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121812)

<a id="sym-1121866"></a>

## UE::Cook::FCookWorkerClient::ConsumeCookOnTheFlyOptions

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 62 · prototype

```
FCookOnTheFlyOptions && UE::Cook::FCookWorkerClient::ConsumeCookOnTheFlyOptions()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121813)

<a id="sym-1121867"></a>

## UE::Cook::FCookWorkerClient::DoneWithInitialSettings

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 64 · prototype

```
void UE::Cook::FCookWorkerClient::DoneWithInitialSettings()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121815)

Комментарий исходника

```
Mark that initialization is complete and we can free the memory for initialization settings.
```

<a id="sym-1121868"></a>

## UE::Cook::FCookWorkerClient::HasRunFinished

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 65 · function

```
bool UE::Cook::FCookWorkerClient::HasRunFinished() const
```

AST · строки 65–65

```
65 Возвращает bHasRunFinished
```

<a id="sym-1121869"></a>

## UE::Cook::FCookWorkerClient::SetHasRunFinished

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 66 · function

```
void UE::Cook::FCookWorkerClient::SetHasRunFinished(bool Value)
```

Выполняет присваивание bHasRunFinished из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в bHasRunFinished значение Value
```

<a id="sym-1121870"></a>

## UE::Cook::FCookWorkerClient::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 69 · prototype

```
void UE::Cook::FCookWorkerClient::ReportDemotion(const FPackageData & PackageData,ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121816)

Комментарий исходника

```
Queue a message to the server that the Package was cook-suppressed. Will be sent during Tick.
```

<a id="sym-1121871"></a>

## UE::Cook::FCookWorkerClient::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 71 · prototype

```
void UE::Cook::FCookWorkerClient::ReportPromoteToSaveComplete(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121817)

Комментарий исходника

```
Queue a message to the server that the Package was saved. Will be sent during Tick.
```

<a id="sym-1121872"></a>

## UE::Cook::FCookWorkerClient::ReportDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 73 · prototype

```
void UE::Cook::FCookWorkerClient::ReportDiscoveredPackage(const FPackageData & PackageData,const FInstigator & Instigator,FDiscoveredPlatformSet && ReachablePlatforms,FGenerationHelper * ParentGenerationHelper,EUrgency Urgency)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121820)

Комментарий исходника

```
Queue a message to the server that a package was discovered as needed in the cook. Will be sent during Tick.
```

<a id="sym-1121873"></a>

## UE::Cook::FCookWorkerClient::ReportLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 75 · prototype

```
void UE::Cook::FCookWorkerClient::ReportLogMessage(const FReplicatedLogData & LogData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121821)

<a id="sym-1121874"></a>

## UE::Cook::FCookWorkerClient::ReportFileTransfer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 76 · prototype

```
void UE::Cook::FCookWorkerClient::ReportFileTransfer(FStringView TempFileName,FStringView TargetFileName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121822)

<a id="sym-1121875"></a>

## UE::Cook::FCookWorkerClient::ReportGeneratorQueuedGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 82 · prototype

```
void UE::Cook::FCookWorkerClient::ReportGeneratorQueuedGeneratedPackages(FGenerationHelper & GenerationHelper)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121823)

Комментарий исходника

```
Queue a message to the server that a PackageGenerator queued its generated packages for cooking, and will
keep itself in memory until it receives an EGeneratorEvent::QueuedGeneratedPackagesFencePassed.
```

<a id="sym-1121876"></a>

## UE::Cook::FCookWorkerClient::Register

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 85 · prototype

```
void UE::Cook::FCookWorkerClient::Register(IMPCollector * Collector)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121844)

Комментарий исходника

```
Register a Collector for periodic ticking that sends messages to the Director.
```

<a id="sym-1121877"></a>

## UE::Cook::FCookWorkerClient::Unregister

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 87 · prototype

```
void UE::Cook::FCookWorkerClient::Unregister(IMPCollector * Collector)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121845)

Комментарий исходника

```
Unegister a Collector that was registered.
```

<a id="sym-1121878"></a>

## UE::Cook::FCookWorkerClient::FlushLogs

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 90 · prototype

```
void UE::Cook::FCookWorkerClient::FlushLogs()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121846)

Комментарий исходника

```
Called on worker cook process shutdown to flush any remaining log messages.
```

<a id="sym-1121879"></a>

## UE::Cook::FCookWorkerClient::PollTryConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 107 · prototype

```
EPollStatus UE::Cook::FCookWorkerClient::PollTryConnect(const FDirectorConnectionInfo & ConnectInfo)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121826)

Комментарий исходника

```
Reentrant helper for TryConnect which early exits if currently blocked.
```

<a id="sym-1121880"></a>

## UE::Cook::FCookWorkerClient::CreateServerSocket

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 109 · prototype

```
void UE::Cook::FCookWorkerClient::CreateServerSocket(const FDirectorConnectionInfo & ConnectInfo)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121827)

Комментарий исходника

```
Helper for PollTryConnect: create the ServerSocket
```

<a id="sym-1121881"></a>

## UE::Cook::FCookWorkerClient::PollWriteConnectMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 111 · prototype

```
void UE::Cook::FCookWorkerClient::PollWriteConnectMessage()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121828)

Комментарий исходника

```
Try to send the Connect Message, switch state when it succeeds or fails.
```

<a id="sym-1121882"></a>

## UE::Cook::FCookWorkerClient::PollReceiveConfigMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 113 · prototype

```
void UE::Cook::FCookWorkerClient::PollReceiveConfigMessage()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121829)

Комментарий исходника

```
Wait for the Config Message, switch state when it succeeds or fails.
```

<a id="sym-1121883"></a>

## UE::Cook::FCookWorkerClient::LogConnected

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 114 · prototype

```
void UE::Cook::FCookWorkerClient::LogConnected()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121831)

<a id="sym-1121884"></a>

## UE::Cook::FCookWorkerClient::SendPendingMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 119 · prototype

```
void UE::Cook::FCookWorkerClient::SendPendingMessages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121833)

Комментарий исходника

```
Helper for Tick. Gather messages from pending package results, queued messages, and any other sources, and add
them to the SendBuffer.
```

<a id="sym-1121885"></a>

## UE::Cook::FCookWorkerClient::PumpSendBuffer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 121 · prototype

```
void UE::Cook::FCookWorkerClient::PumpSendBuffer()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121832)

Комментарий исходника

```
Helper for Tick, pump the messages that have been added to the buffer to send to the Server.
```

<a id="sym-1121886"></a>

## UE::Cook::FCookWorkerClient::PumpReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 123 · prototype

```
void UE::Cook::FCookWorkerClient::PumpReceiveMessages()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121834)

Комментарий исходника

```
Helper for Tick, pump receive messages from the Server.
```

<a id="sym-1121887"></a>

## UE::Cook::FCookWorkerClient::HandleReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 125 · prototype

```
void UE::Cook::FCookWorkerClient::HandleReceiveMessages(TArray<UE::CompactBinaryTCP::FMarshalledMessage> && Messages,FName OptionalPackageName=NAME_None)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121835)

Комментарий исходника

```
Helper for PumpReceiveMessages: dispatch the messages received from the socket.
```

<a id="sym-1121888"></a>

## UE::Cook::FCookWorkerClient::PumpDisconnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 127 · prototype

```
void UE::Cook::FCookWorkerClient::PumpDisconnect(FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121836)

Комментарий исходника

```
Helper for Tick, pump Send/Receive and check for whether we are done shutting down.
```

<a id="sym-1121889"></a>

## UE::Cook::FCookWorkerClient::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 129 · prototype

```
void UE::Cook::FCookWorkerClient::SendMessage(const IMPCollectorMessage & Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121837)

Комментарий исходника

```
Send the message immediately to the Socket. If cannot complete immediately, it will be finished during Tick.
```

<a id="sym-1121890"></a>

## UE::Cook::FCookWorkerClient::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 130 · prototype

```
void UE::Cook::FCookWorkerClient::SendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121838)

<a id="sym-1121891"></a>

## UE::Cook::FCookWorkerClient::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 135 · prototype

```
void UE::Cook::FCookWorkerClient::QueueMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121839)

Комментарий исходника

```
Queue a message for sending during the next SendPendingMessages. @see QueuedMessages for how it is ordered
with other messages.
```

<a id="sym-1121892"></a>

## UE::Cook::FCookWorkerClient::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 137 · prototype

```
void UE::Cook::FCookWorkerClient::SendToState(EConnectStatus TargetStatus)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121840)

Комментарий исходника

```
Send this into the given state. Update any state-dependent variables.
```

<a id="sym-1121893"></a>

## UE::Cook::FCookWorkerClient::LogInvalidMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 138 · prototype

```
void UE::Cook::FCookWorkerClient::LogInvalidMessage(const TCHAR * MessageTypeName)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121841)

<a id="sym-1121894"></a>

## UE::Cook::FCookWorkerClient::UpdateSocketSendDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 139 · prototype

```
void UE::Cook::FCookWorkerClient::UpdateSocketSendDiagnostics(UE::CompactBinaryTCP::EConnectionStatus Status)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121842)

<a id="sym-1121895"></a>

## UE::Cook::FCookWorkerClient::AssignPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 141 · prototype

```
void UE::Cook::FCookWorkerClient::AssignPackages(FAssignPackagesMessage & Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121843)

Комментарий исходника

```
Send packages assigned from the server into the request state.
```

<a id="sym-1121896"></a>

## UE::Cook::FCookWorkerClient::TickCollectors

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 143 · prototype

```
void UE::Cook::FCookWorkerClient::TickCollectors(FTickStackData & StackData,bool bFlush,IMPCollector * SingleCollector=nullptr)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121847)

Комментарий исходника

```
Tick the registered collectors, or the single given collector if non-null.
```

<a id="sym-1121897"></a>

## UE::Cook::FCookWorkerClient::ReportPackageMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 145 · prototype

```
void UE::Cook::FCookWorkerClient::ReportPackageMessage(FName PackageName,TUniquePtr<FPackageRemoteResult> && ResultOwner)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121818)

Комментарий исходника

```
Helper for ReportDemote/ReportPromote: Collect IMPCollectors and asynchronously add the message to pending.
```

<a id="sym-1121898"></a>

## UE::Cook::FCookWorkerClient::HandleAbortPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 147 · prototype

```
void UE::Cook::FCookWorkerClient::HandleAbortPackagesMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FAbortPackagesMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121849)

<a id="sym-1121899"></a>

## UE::Cook::FCookWorkerClient::HandleRetractionMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 149 · prototype

```
void UE::Cook::FCookWorkerClient::HandleRetractionMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FRetractionRequestMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121850)

<a id="sym-1121900"></a>

## UE::Cook::FCookWorkerClient::HandleHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 151 · prototype

```
void UE::Cook::FCookWorkerClient::HandleHeartbeatMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,FHeartbeatMessage && Message)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121851)

<a id="sym-1121901"></a>

## UE::Cook::FCookWorkerClient::HandleDirectorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 153 · prototype

```
void UE::Cook::FCookWorkerClient::HandleDirectorMessage(FDirectorEventMessage && GeneratorMessage)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121824)

<a id="sym-1121902"></a>

## UE::Cook::FCookWorkerClient::HandleGeneratorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 154 · prototype

```
void UE::Cook::FCookWorkerClient::HandleGeneratorMessage(FGeneratorEventMessage && GeneratorMessage)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121825)

<a id="sym-1121903"></a>

## UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::FPendingResultNeedingAsyncWork

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 163 · prototype

```
UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::FPendingResultNeedingAsyncWork()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1121904"></a>

## UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::FPendingResultNeedingAsyncWork

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 164 · prototype

```
UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::FPendingResultNeedingAsyncWork(FPendingResultNeedingAsyncWork &&)
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1121905"></a>

## UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::operator =

Source/Editor/UnrealEd/Private/Cooker/CookWorkerClient.h, строка 165 · prototype

```
FPendingResultNeedingAsyncWork & UE::Cook::FCookWorkerClient::FPendingResultNeedingAsyncWork::operator =(FPendingResultNeedingAsyncWork &&)
```

Явное объявление · строки 165–165

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1121906"></a>

## UE::Cook::FCookWorkerServer::FCookWorkerServer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 31 · function

```
UE::Cook::FCookWorkerServer::FCookWorkerServer(FCookDirector & InDirector,int32 InProfileId,FWorkerId InWorkerId)
```

AST · строки 31–37

```
32 Инициализирует — : Director(InDirector) , COTFS(InDirector.COTFS) , ProfileId(InProfileId) , WorkerId(InWorkerId)
36 Пустое тело функции.
```

<a id="sym-1121907"></a>

## UE::Cook::FCookWorkerServer::~FCookWorkerServer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 39 · function

```
UE::Cook::FCookWorkerServer::~FCookWorkerServer()
```

AST · строки 39–54

```
41 Объявляет — FCommunicationScopeLock ScopeLock(this, ECookDirectorThread::CommunicateThread, ETickAction::Queue);
43 Вызывает checkf(PendingPackages.IsEmpty() && PackagesToAssign.IsEmpty(), TEXT("CookWorkerServer still has assigned packages when it is being destroyed; we will leak them and block the cook."))
46 Если (ConnectStatus == EConnectStatus::Connected || ConnectStatus == EConnectStatus::PumpingCookComplete || ConnectStatus == EConnectStatus::WaitForDisconnect)
49   Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer %d was destroyed before it finished Disconnect. The remote process may linger and may interfere with writes of future packages.", ProfileId)
53 Вызывает DetachFromRemoteProcess(EWorkerDetachType::StillRunning)
```

<a id="sym-1121908"></a>

## UE::Cook::FCookWorkerServer::DetachFromRemoteProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 56 · function

```
void UE::Cook::FCookWorkerServer::DetachFromRemoteProcess(EWorkerDetachType DetachType)
```

AST · строки 56–73

```
58 Если (Socket != nullptr)
60   Вызывает FCoreDelegates::OnMultiprocessWorkerDetached.Broadcast({WorkerId.GetMultiprocessId(), DetachType != EWorkerDetachType::Dismissed})
62 Вызывает Sockets::CloseSocket(Socket)
63 Записывает в CookWorkerHandle значение FProcHandle()
64 Записывает в CookWorkerProcessId значение 0
65 Записывает в bTerminateImmediately значение false
66 Вызывает SendBuffer.Reset()
67 Вызывает ReceiveBuffer.Reset()
69 Если (bNeedCrashDiagnostics)
71   Вызывает SendCrashDiagnostics()
```

<a id="sym-1121909"></a>

## UE::Cook::TryParseLogCategoryVerbosityMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 75 · function

```
bool UE::Cook::TryParseLogCategoryVerbosityMessage(FStringView Line,FName & OutCategory,ELogVerbosity::Type & OutVerbosity,FStringView & OutMessage)
```

AST · строки 75–145

```
78 Объявляет — TPair<FStringView, ELogVerbosity::Type> VerbosityMarkers[]{ { TEXTVIEW(": Fatal:"), ELogVerbosity::Fatal }, { TEXTVIEW(": Error:"), ELogVerbosity::Error }, { TEXTVIEW(": Warning:"), ELogVerbosity::Warning}, { TEXTVIEW(": Display:"), ELogVerbosity::Display }, { TEXTVIEW(":"), ELogVerbosity::Log }, };
92 Объявляет — int32 FirstColon = INDEX_NONE;
93 Объявляет — int32 SubExpressionLevel = 0;
94 Цикл — for (int32 Index = 0; Index < Line.Len(); ++Index)
96   Выбор ветви — switch (Line[Index])
98     Ветка '['
99       Операция — ++SubExpressionLevel
100       Выходит из ближайшего цикла или switch — break;
101     Ветка ']'
102       Если (SubExpressionLevel > 0)
104         Операция — --SubExpressionLevel
106       Выходит из ближайшего цикла или switch — break;
107     Ветка ':'
108       Если (SubExpressionLevel == 0)
110         Записывает в FirstColon значение Index
112       Выходит из ближайшего цикла или switch — break;
113     Ветка default
114       Выходит из ближайшего цикла или switch — break;
116   Если (FirstColon != INDEX_NONE)
118     Выходит из ближайшего цикла или switch — break;
121 Если (FirstColon == INDEX_NONE)
123   Возвращает false
126 Объявляет — FStringView RestOfLine = FStringView(Line).RightChop(FirstColon);
127 Перебор — for (TPair<FStringView, ELogVerbosity::Type>& VerbosityPair : VerbosityMarkers)
129   Если (RestOfLine.StartsWith(VerbosityPair.Key, ESearchCase::IgnoreCase))
131     Объявляет — int32 CategoryEndIndex = FirstColon;
132     Цикл с условием — while (CategoryEndIndex > 0 && FChar::IsWhitespace(Line[CategoryEndIndex - 1]))
132       Операция — --CategoryEndIndex
133     Объявляет — int32 CategoryStartIndex = CategoryEndIndex > 0 ? CategoryEndIndex - 1 : CategoryEndIndex;
134     Цикл с условием — while (CategoryStartIndex > 0 && FChar::IsAlnum(Line[CategoryStartIndex - 1]))
134       Операция — --CategoryStartIndex
135     Объявляет — int32 MessageStartIndex = CategoryEndIndex + VerbosityPair.Key.Len();
136     Цикл с условием — while (MessageStartIndex < Line.Len() && FChar::IsWhitespace(Line[MessageStartIndex]))
136       Операция — ++MessageStartIndex
138     Записывает в OutCategory значение FName(FStringView(Line).SubStr(CategoryStartIndex, CategoryEndIndex - CategoryStartIndex))
139     Записывает в OutVerbosity значение VerbosityPair.Value
140     Записывает в OutMessage значение FStringView(Line).SubStr(MessageStartIndex, Line.Len() - MessageStartIndex)
141     Возвращает true
144 Возвращает false
```

<a id="sym-1121910"></a>

## UE::Cook::FCookWorkerServer::SendCrashDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 147 · function

```
void UE::Cook::FCookWorkerServer::SendCrashDiagnostics()
```

AST · строки 147–231

```
149 Объявляет — FString LogFileName = Director.GetWorkerLogFileName(ProfileId);
150 Вызывает UE_LOGF(LogCook, Display, "LostConnection to CookWorker %d. Log messages written after communication loss:", ProfileId)
152 Объявляет — FString LogText;
155 Объявляет — int32 ReadFlags = FILEREAD_AllowWrite;
156 Объявляет — bool bLoggedErrorMessage = false;
157 Если (!FFileHelper::LoadFileToString(LogText, *LogFileName, FFileHelper::EHashOptions::None, ReadFlags))
159   Вызывает UE_LOGF(LogCook, Warning, "No log file found for CookWorker %d.", ProfileId)
161 Иначе
163   Объявляет — FString LastSentHeartbeat = FString::Printf(TEXT("%.*s %d"), HeartbeatCategoryText.Len(), HeartbeatCategoryText.GetData(), LastReceivedHeartbeatNumber);
165   Объявляет — int32 StartIndex = INDEX_NONE;
166   Перебор — for (FStringView MarkerText : { FStringView(LastSentHeartbeat), HeartbeatCategoryText, TEXTVIEW("Connection to CookDirector successful") })
169     Записывает в StartIndex значение UE::String::FindLast(LogText, MarkerText)
170     Если (StartIndex >= 0)
172       Выходит из ближайшего цикла или switch — break;
175   Объявляет — const TCHAR* StartText = *LogText;
176   Объявляет — FString Line;
177   Если (StartIndex != INDEX_NONE)
180     Записывает в StartText значение *LogText + StartIndex
181     Вызывает FParse::Line(&StartText, Line)
182     Если (*StartText == '\0')
185       Записывает в StartText значение *LogText + StartIndex
189   Цикл с условием — while (FParse::Line(&StartText, Line))
193     Объявляет — FName Category;
194     Объявляет — ELogVerbosity::Type Verbosity;
195     Объявляет — FStringView Message;
196     Если (!TryParseLogCategoryVerbosityMessage(Line, Category, Verbosity, Message))
198       Записывает в Category значение LogCook.GetCategoryName()
199       Записывает в Verbosity значение ELogVerbosity::Display
200       Записывает в Message значение Line
203     Если (Verbosity == ELogVerbosity::Fatal)
205       Записывает в Verbosity значение ELogVerbosity::Error
207     Обновляет bLoggedErrorMessage операцией |= с Verbosity == ELogVerbosity::Error
211     Вызывает FMsg::Logf(__FILE__, __LINE__, UE_FNAME_TO_LOG_CATEGORY_NAME(Category), Verbosity, TEXT("[CookWorker %d]: %.*s"), ProfileId, Message.Len(), Message.GetData())
215 Если (!CrashDiagnosticsError.IsEmpty())
217   Если (!bLoggedErrorMessage)
219     Вызывает UE_LOGF(LogCook, Error, "%ls", *CrashDiagnosticsError)
221   Иначе
225     Вызывает UE_LOGF(LogCook, Warning, "%ls", *CrashDiagnosticsError)
229 Записывает в bNeedCrashDiagnostics значение false
230 Вызывает CrashDiagnosticsError.Empty()
```

<a id="sym-1121911"></a>

## UE::Cook::FCookWorkerServer::ShutdownRemoteProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 233 · function

```
void UE::Cook::FCookWorkerServer::ShutdownRemoteProcess()
```

AST · строки 233–242

```
235 Объявляет — EWorkerDetachType DetachType = EWorkerDetachType::Dismissed;
236 Если (CookWorkerHandle.IsValid())
238   Вызывает FPlatformProcess::TerminateProc(CookWorkerHandle, /* bKillTree */true)
239   Записывает в DetachType значение EWorkerDetachType::ForceTerminated
241 Вызывает DetachFromRemoteProcess(DetachType)
```

<a id="sym-1121912"></a>

## UE::Cook::FCookWorkerServer::AppendAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 244 · function

```
void UE::Cook::FCookWorkerServer::AppendAssignments(TArrayView<FPackageData * > Assignments,TMap<FPackageData *,FAssignPackageExtraData> && ExtraDatas,TArrayView<FPackageData * > InfoPackages,ECookDirectorThread TickThread)
```

AST · строки 244–253

```
248 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Queue);
249 Операция — ++PackagesAssignedFenceMarker
250 Вызывает PackagesToAssign.Append(Assignments)
251 Вызывает PackagesToAssignExtraDatas.Append(MoveTemp(ExtraDatas))
252 Вызывает PackagesToAssignInfoPackages.Append(InfoPackages)
```

<a id="sym-1121913"></a>

## UE::Cook::FCookWorkerServer::AbortAllAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 255 · function

```
void UE::Cook::FCookWorkerServer::AbortAllAssignments(TSet<FPackageData * > & OutPendingPackages,ECookDirectorThread TickThread,int32 CurrentHeartbeat)
```

AST · строки 255–260

```
258 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Queue);
259 Вызывает AbortAllAssignmentsInLock(OutPendingPackages, CurrentHeartbeat)
```

<a id="sym-1121914"></a>

## UE::Cook::FCookWorkerServer::AbortAllAssignmentsInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 262 · function

```
void UE::Cook::FCookWorkerServer::AbortAllAssignmentsInLock(TSet<FPackageData * > & OutPendingPackages,int32 CurrentHeartbeat)
```

AST · строки 262–284

```
264 Если (PendingPackages.Num())
266   Если (ConnectStatus == EConnectStatus::Connected)
268     Объявляет — TArray<FName> PackageNames;
269     Вызывает PackageNames.Reserve(PendingPackages.Num())
270     Перебор — for (FPackageData* PackageData : PendingPackages)
272       Вызывает PackageNames.Add(PackageData->GetPackageName())
274     Вызывает SendMessageInLock(FAbortPackagesMessage(MoveTemp(PackageNames)))
276   Вызывает OutPendingPackages.Append(MoveTemp(PendingPackages))
277   Вызывает PendingPackages.Empty()
279 Вызывает OutPendingPackages.Append(PackagesToAssign)
280 Вызывает PackagesToAssign.Empty()
281 Вызывает PackagesToAssignExtraDatas.Empty()
282 Вызывает PackagesToAssignInfoPackages.Empty()
283 Операция — ++PackagesRetiredFenceMarker
```

<a id="sym-1121915"></a>

## UE::Cook::FCookWorkerServer::AbortAssignment

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 286 · function

```
void UE::Cook::FCookWorkerServer::AbortAssignment(FPackageData & PackageData,ECookDirectorThread TickThread,int32 CurrentHeartbeat,ENotifyRemote NotifyRemote)
```

AST · строки 286–291

```
289 Объявляет — FPackageData* PackageDataPtr = &PackageData;
290 Вызывает AbortAssignments(TConstArrayView<FPackageData*>(&PackageDataPtr, 1), TickThread, CurrentHeartbeat, NotifyRemote)
```

<a id="sym-1121916"></a>

## UE::Cook::FCookWorkerServer::AbortAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 293 · function

```
void UE::Cook::FCookWorkerServer::AbortAssignments(TConstArrayView<FPackageData * > PackageDatas,ECookDirectorThread TickThread,int32 CurrentHeartbeat,ENotifyRemote NotifyRemote)
```

AST · строки 293–321

```
296 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Queue);
298 Объявляет — TArray<FName> PackageNamesToMessage;
299 Объявляет — bool bSignalRemote = ConnectStatus == EConnectStatus::Connected && NotifyRemote == ENotifyRemote::NotifyRemote;
300 Перебор — for (FPackageData* PackageData : PackageDatas)
302   Если (PendingPackages.Remove(PackageData))
304     Если (bSignalRemote)
306       Вызывает PackageNamesToMessage.Add(PackageData->GetPackageName())
310   Вызывает PackagesToAssign.Remove(PackageData)
311   Вызывает PackagesToAssignExtraDatas.Remove(PackageData)
315 Операция — ++PackagesRetiredFenceMarker
316 Если (!PackageNamesToMessage.IsEmpty())
318   Вызывает SendMessageInLock(FAbortPackagesMessage(MoveTemp(PackageNamesToMessage)))
320 Записывает в LastAbortHeartbeatNumber значение CurrentHeartbeat
```

<a id="sym-1121917"></a>

## UE::Cook::FCookWorkerServer::AbortWorker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 323 · function

```
void UE::Cook::FCookWorkerServer::AbortWorker(TSet<FPackageData * > & OutPendingPackages,ECookDirectorThread TickThread,int32 CurrentHeartbeat)
```

AST · строки 323–345

```
326 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
328 Вызывает AbortAllAssignmentsInLock(OutPendingPackages, CurrentHeartbeat)
329 Выбор ветви — switch (ConnectStatus)
331   Ветка EConnectStatus::Uninitialized
332   Ветка EConnectStatus::WaitForConnect
333     Вызывает SendToState(EConnectStatus::LostConnection)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка EConnectStatus::Connected
336   Ветка EConnectStatus::PumpingCookComplete
338     Вызывает SendMessageInLock(FAbortWorkerMessage(FAbortWorkerMessage::EType::Abort))
339     Вызывает SendToState(EConnectStatus::WaitForDisconnect)
340     Выходит из ближайшего цикла или switch — break;
342   Ветка default
343     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121918"></a>

## UE::Cook::FCookWorkerServer::SendToState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 347 · function

```
void UE::Cook::FCookWorkerServer::SendToState(EConnectStatus TargetStatus)
```

AST · строки 347–370

```
349 Выбор ветви — switch (TargetStatus)
351   Ветка EConnectStatus::WaitForConnect
352     Записывает в ConnectStartTimeSeconds значение FPlatformTime::Seconds()
353     Записывает в ConnectTestStartTimeSeconds значение ConnectStartTimeSeconds
354     Выходит из ближайшего цикла или switch — break;
355   Ветка EConnectStatus::WaitForDisconnect
356     Записывает в ConnectStartTimeSeconds значение FPlatformTime::Seconds()
357     Записывает в ConnectTestStartTimeSeconds значение ConnectStartTimeSeconds
358     Выходит из ближайшего цикла или switch — break;
359   Ветка EConnectStatus::PumpingCookComplete
360     Записывает в ConnectStartTimeSeconds значение FPlatformTime::Seconds()
361     Записывает в ConnectTestStartTimeSeconds значение ConnectStartTimeSeconds
362     Выходит из ближайшего цикла или switch — break;
363   Ветка EConnectStatus::LostConnection
364     Вызывает DetachFromRemoteProcess(bNeedCrashDiagnostics ? EWorkerDetachType::Crashed : EWorkerDetachType::Dismissed)
365     Выходит из ближайшего цикла или switch — break;
366   Ветка default
367     Выходит из ближайшего цикла или switch — break;
369 Записывает в ConnectStatus значение TargetStatus
```

<a id="sym-1121919"></a>

## UE::Cook::FCookWorkerServer::IsConnected

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 372 · function

```
bool UE::Cook::FCookWorkerServer::IsConnected() const
```

AST · строки 372–376

```
374 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
375 Возвращает ConnectStatus == EConnectStatus::Connected
```

<a id="sym-1121920"></a>

## UE::Cook::FCookWorkerServer::IsShuttingDown

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 378 · function

```
bool UE::Cook::FCookWorkerServer::IsShuttingDown() const
```

AST · строки 378–383

```
380 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
381 Возвращает ConnectStatus == EConnectStatus::PumpingCookComplete || ConnectStatus == EConnectStatus::WaitForDisconnect || ConnectStatus == EConnectStatus::LostConnection
```

<a id="sym-1121921"></a>

## UE::Cook::FCookWorkerServer::IsFlushingBeforeShutdown

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 385 · function

```
bool UE::Cook::FCookWorkerServer::IsFlushingBeforeShutdown() const
```

AST · строки 385–389

```
387 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
388 Возвращает ConnectStatus == EConnectStatus::PumpingCookComplete
```

<a id="sym-1121922"></a>

## UE::Cook::FCookWorkerServer::IsShutdownComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 391 · function

```
bool UE::Cook::FCookWorkerServer::IsShutdownComplete() const
```

AST · строки 391–395

```
393 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
394 Возвращает ConnectStatus == EConnectStatus::LostConnection
```

<a id="sym-1121923"></a>

## UE::Cook::FCookWorkerServer::NumAssignments

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 397 · function

```
int32 UE::Cook::FCookWorkerServer::NumAssignments() const
```

AST · строки 397–401

```
399 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
400 Возвращает PackagesToAssign.Num() + PendingPackages.Num()
```

<a id="sym-1121924"></a>

## UE::Cook::FCookWorkerServer::HasMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 403 · function

```
bool UE::Cook::FCookWorkerServer::HasMessages() const
```

AST · строки 403–407

```
405 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
406 Возвращает !ReceiveMessages.IsEmpty()
```

<a id="sym-1121925"></a>

## UE::Cook::FCookWorkerServer::GetLastReceivedHeartbeatNumber

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 409 · function

```
int32 UE::Cook::FCookWorkerServer::GetLastReceivedHeartbeatNumber() const
```

AST · строки 409–414

```
411 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
412 Возвращает LastReceivedHeartbeatNumber
```

<a id="sym-1121926"></a>

## UE::Cook::FCookWorkerServer::SetLastReceivedHeartbeatNumberInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 415 · function

```
void UE::Cook::FCookWorkerServer::SetLastReceivedHeartbeatNumberInLock(int32 InHeartbeatNumber)
```

Выполняет присваивание LastReceivedHeartbeatNumber из InHeartbeatNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 415–418

```
417 Записывает в LastReceivedHeartbeatNumber значение InHeartbeatNumber
```

<a id="sym-1121927"></a>

## UE::Cook::FCookWorkerServer::GetPackagesAssignedFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 420 · function

```
int32 UE::Cook::FCookWorkerServer::GetPackagesAssignedFenceMarker() const
```

AST · строки 420–424

```
422 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
423 Возвращает PackagesAssignedFenceMarker
```

<a id="sym-1121928"></a>

## UE::Cook::FCookWorkerServer::GetPackagesRetiredFenceMarker

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 426 · function

```
int32 UE::Cook::FCookWorkerServer::GetPackagesRetiredFenceMarker() const
```

AST · строки 426–430

```
428 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
429 Возвращает PackagesRetiredFenceMarker
```

<a id="sym-1121929"></a>

## UE::Cook::FCookWorkerServer::TryHandleConnectMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 432 · function

```
bool UE::Cook::FCookWorkerServer::TryHandleConnectMessage(FWorkerConnectMessage & Message,FSocket * InSocket,TArray<UE::CompactBinaryTCP::FMarshalledMessage> && OtherPacketMessages,ECookDirectorThread TickThread)
```

AST · строки 432–459

```
435 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
437 Если (ConnectStatus != EConnectStatus::WaitForConnect)
439   Возвращает false
441 Вызывает check(!Socket)
442 Записывает в Socket значение InSocket
444 Вызывает SendToState(EConnectStatus::Connected)
445 Вызывает UE_LOGF(LogCook, Display, "CookWorker %d connected after %.3fs.", ProfileId, static_cast<float>(FPlatformTime::Seconds() - ConnectStartTimeSeconds))
447 Перебор — for (UE::CompactBinaryTCP::FMarshalledMessage& OtherMessage : OtherPacketMessages)
449   Вызывает ReceiveMessages.Add(MoveTemp(OtherMessage))
451 Вызывает HandleReceiveMessagesInternal()
452 Объявляет — const FInitialConfigMessage& InitialConfigMessage = Director.GetInitialConfigMessage();
453 Записывает в OrderedSessionPlatforms значение InitialConfigMessage.GetOrderedSessionPlatforms()
454 Вызывает OrderedSessionAndSpecialPlatforms.Reset(OrderedSessionPlatforms.Num() + 1)
455 Вызывает OrderedSessionAndSpecialPlatforms.Append(OrderedSessionPlatforms)
456 Вызывает OrderedSessionAndSpecialPlatforms.Add(CookerLoadingPlatformKey)
457 Вызывает SendMessageInLock(InitialConfigMessage)
458 Возвращает true
```

<a id="sym-1121930"></a>

## UE::Cook::FCookWorkerServer::TickCommunication

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 461 · function

```
void UE::Cook::FCookWorkerServer::TickCommunication(ECookDirectorThread TickThread)
```

AST · строки 461–522

```
463 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
465 Цикл — for (;;)
467   Выбор ветви — switch (ConnectStatus)
469     Ветка EConnectStatus::Uninitialized
470       Вызывает LaunchProcess()
471       Выходит из ближайшего цикла или switch — break;
472     Ветка EConnectStatus::WaitForConnect
473       Вызывает TickWaitForConnect()
474       Если (ConnectStatus == EConnectStatus::WaitForConnect)
476         Завершает вызов без значения
478       Выходит из ближайшего цикла или switch — break;
479     Ветка EConnectStatus::Connected
480       Вызывает PumpReceiveMessages()
481       Если (ConnectStatus == EConnectStatus::Connected)
483         Вызывает SendPendingMessages()
484         Вызывает PumpSendMessages()
485         Завершает вызов без значения
487       Выходит из ближайшего цикла или switch — break;
488     Ветка EConnectStatus::PumpingCookComplete
490       Вызывает PumpReceiveMessages()
491       Если (ConnectStatus == EConnectStatus::PumpingCookComplete)
493         Вызывает PumpSendMessages()
494         Объявляет — constexpr float WaitForPumpCompleteTimeout = 10.f * 60;
495         Если (FPlatformTime::Seconds() - ConnectStartTimeSeconds <= WaitForPumpCompleteTimeout || IsCookIgnoreTimeouts())
498           Завершает вызов без значения
500         Вызывает UE_LOGF(LogCook, Error, "CookWorker process of CookWorkerServer %d failed to finalize its cook within %.0f seconds; we will tell it to shutdown.", ProfileId, WaitForPumpCompleteTimeout)
503         Вызывает SendMessageInLock(FAbortWorkerMessage(FAbortWorkerMessage::EType::Abort))
504         Вызывает SendToState(EConnectStatus::WaitForDisconnect)
506       Выходит из ближайшего цикла или switch — break;
508     Ветка EConnectStatus::WaitForDisconnect
509       Вызывает TickWaitForDisconnect()
510       Если (ConnectStatus == EConnectStatus::WaitForDisconnect)
512         Завершает вызов без значения
514       Выходит из ближайшего цикла или switch — break;
515     Ветка EConnectStatus::LostConnection
516       Завершает вызов без значения
517     Ветка default
518       Вызывает checkNoEntry()
519       Завершает вызов без значения
```

<a id="sym-1121931"></a>

## UE::Cook::FCookWorkerServer::SignalHeartbeat

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 524 · function

```
void UE::Cook::FCookWorkerServer::SignalHeartbeat(ECookDirectorThread TickThread,int32 HeartbeatNumber)
```

AST · строки 524–536

```
526 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
528 Выбор ветви — switch (ConnectStatus)
530   Ветка EConnectStatus::Connected
531     Вызывает SendMessageInLock(FHeartbeatMessage(HeartbeatNumber))
532     Выходит из ближайшего цикла или switch — break;
533   Ветка default
534     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121932"></a>

## UE::Cook::FCookWorkerServer::SignalCookComplete

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 538 · function

```
void UE::Cook::FCookWorkerServer::SignalCookComplete(ECookDirectorThread TickThread)
```

AST · строки 538–555

```
540 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
542 Выбор ветви — switch (ConnectStatus)
544   Ветка EConnectStatus::Uninitialized
545   Ветка EConnectStatus::WaitForConnect
546     Вызывает SendToState(EConnectStatus::LostConnection)
547     Выходит из ближайшего цикла или switch — break;
548   Ветка EConnectStatus::Connected
549     Вызывает SendMessageInLock(FAbortWorkerMessage(FAbortWorkerMessage::EType::CookComplete))
550     Вызывает SendToState(EConnectStatus::PumpingCookComplete)
551     Выходит из ближайшего цикла или switch — break;
552   Ветка default
553     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121933"></a>

## UE::Cook::FCookWorkerServer::LaunchProcess

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 557 · function

```
void UE::Cook::FCookWorkerServer::LaunchProcess()
```

AST · строки 557–583

```
559 Объявляет — FCookDirector::FLaunchInfo LaunchInfo = Director.GetLaunchInfo(WorkerId, ProfileId);
560 Объявляет — bool bShowCookWorkers = LaunchInfo.ShowWorkerOption == FCookDirector::EShowWorker::SeparateWindows;
562 Записывает в CookWorkerHandle значение FPlatformProcess::CreateProc(*LaunchInfo.CommandletExecutable, *LaunchInfo.WorkerCommandLine, true /* bLaunchDetached */, !bShowCookWorkers /* bLaunchHidden */, !bShowCookWorkers /* bLaunchReallyHidden */, &CookWorkerProcessId, 0 /* PriorityModifier */, *FPaths::GetPath(LaunchInfo.CommandletExecutable), nullptr /* PipeWriteChild */)
566 Если (CookWorkerHandle.IsValid())
568   Вызывает UE_LOGF(LogCook, Display, "CookWorkerServer %d launched CookWorker as WorkerId %d and PID %u with commandline \"%ls\".", ProfileId, WorkerId.GetRemoteIndex(), CookWorkerProcessId, *LaunchInfo.WorkerCommandLine)
571   Вызывает FCoreDelegates::OnMultiprocessWorkerCreated.Broadcast({WorkerId.GetMultiprocessId()})
572   Вызывает SendToState(EConnectStatus::WaitForConnect)
574 Иначе
577   Записывает в CrashDiagnosticsError значение FString::Printf( TEXT("CookWorkerCrash: Failed to create process for CookWorker %d. Assigned packages will be returned to the director."), ProfileId)
580   Записывает в bNeedCrashDiagnostics значение true
581   Вызывает SendToState(EConnectStatus::LostConnection)
```

<a id="sym-1121934"></a>

## UE::Cook::FCookWorkerServer::TickWaitForConnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 585 · function

```
void UE::Cook::FCookWorkerServer::TickWaitForConnect()
```

AST · строки 585–618

```
587 Объявляет — constexpr float TestProcessExistencePeriod = 1.f;
588 Объявляет — constexpr float WaitForConnectTimeout = 60.f * 20;
591 Вызывает check(!Socket)
593 Объявляет — double CurrentTime = FPlatformTime::Seconds();
594 Если (CurrentTime - ConnectTestStartTimeSeconds > TestProcessExistencePeriod)
596   Если (!FPlatformProcess::IsProcRunning(CookWorkerHandle))
598     Записывает в CrashDiagnosticsError значение FString::Printf( TEXT("CookWorkerCrash: CookWorker %d process terminated before connecting. Assigned packages will be returned to the director."), ProfileId)
601     Записывает в bNeedCrashDiagnostics значение true
602     Вызывает SendToState(EConnectStatus::LostConnection)
603     Завершает вызов без значения
605   Записывает в ConnectTestStartTimeSeconds значение FPlatformTime::Seconds()
608 Если (CurrentTime - ConnectStartTimeSeconds > WaitForConnectTimeout && !IsCookIgnoreTimeouts())
610   Записывает в CrashDiagnosticsError значение FString::Printf( TEXT("CookWorkerCrash: CookWorker %d process failed to connect within %.0f seconds. Assigned packages will be returned to the director."), ProfileId, WaitForConnectTimeout)
613   Записывает в bNeedCrashDiagnostics значение true
614   Вызывает ShutdownRemoteProcess()
615   Вызывает SendToState(EConnectStatus::LostConnection)
616   Завершает вызов без значения
```

<a id="sym-1121935"></a>

## UE::Cook::FCookWorkerServer::TickWaitForDisconnect

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 620 · function

```
void UE::Cook::FCookWorkerServer::TickWaitForDisconnect()
```

AST · строки 620–651

```
622 Объявляет — constexpr float TestProcessExistencePeriod = 1.f;
623 Объявляет — constexpr float WaitForDisconnectTimeout = 60.f * 10;
625 Объявляет — double CurrentTime = FPlatformTime::Seconds();
626 Если (CurrentTime - ConnectTestStartTimeSeconds > TestProcessExistencePeriod)
628   Если (!FPlatformProcess::IsProcRunning(CookWorkerHandle))
630     Вызывает SendToState(EConnectStatus::LostConnection)
631     Завершает вызов без значения
633   Записывает в ConnectTestStartTimeSeconds значение FPlatformTime::Seconds()
637 Вызывает UE::CompactBinaryTCP::TryFlushBuffer(Socket, SendBuffer)
638 Объявляет — TArray<UE::CompactBinaryTCP::FMarshalledMessage> Messages;
639 Вызывает TryReadPacket(Socket, ReceiveBuffer, Messages)
641 Если (bTerminateImmediately || (CurrentTime - ConnectStartTimeSeconds > WaitForDisconnectTimeout && !IsCookIgnoreTimeouts()))
644   Вызывает UE_CLOGF(!bTerminateImmediately, LogCook, Warning, "CookWorker process of CookWorkerServer %d failed to disconnect within %.0f seconds; we will terminate it.", ProfileId, WaitForDisconnectTimeout)
647   Записывает в bNeedCrashDiagnostics значение true
648   Вызывает ShutdownRemoteProcess()
649   Вызывает SendToState(EConnectStatus::LostConnection)
```

<a id="sym-1121936"></a>

## UE::Cook::FCookWorkerServer::PumpSendMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 653 · function

```
void UE::Cook::FCookWorkerServer::PumpSendMessages()
```

AST · строки 653–665

```
655 Объявляет — UE::CompactBinaryTCP::EConnectionStatus Status = UE::CompactBinaryTCP::TryFlushBuffer(Socket, SendBuffer);
656 Если (Status == UE::CompactBinaryTCP::EConnectionStatus::Failed)
658   Вызывает UE_LOGF(LogCook, Error, "CookWorkerCrash: CookWorker %d failed to write to socket, we will shutdown the remote process. Assigned packages will be returned to the director.", ProfileId)
661   Записывает в bNeedCrashDiagnostics значение true
662   Вызывает SendToState(EConnectStatus::WaitForDisconnect)
663   Записывает в bTerminateImmediately значение true
```

<a id="sym-1121937"></a>

## UE::Cook::FCookWorkerServer::SendPendingMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 667 · function

```
void UE::Cook::FCookWorkerServer::SendPendingMessages()
```

AST · строки 667–686

```
675 Если (LastReceivedHeartbeatNumber <= LastAbortHeartbeatNumber)
677   Завершает вызов без значения
680 Вызывает SendPendingPackages()
681 Перебор — for (UE::CompactBinaryTCP::FMarshalledMessage& MarshalledMessage : QueuedMessagesToSendAfterPackagesToAssign)
683   Вызывает UE::CompactBinaryTCP::QueueMessage(SendBuffer, MoveTemp(MarshalledMessage))
685 Вызывает QueuedMessagesToSendAfterPackagesToAssign.Empty()
```

<a id="sym-1121938"></a>

## UE::Cook::FCookWorkerServer::SendPendingPackages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 688 · function

```
void UE::Cook::FCookWorkerServer::SendPendingPackages()
```

AST · строки 688–791

```
690 Если (PackagesToAssign.IsEmpty())
692   Вызывает PackagesToAssignExtraDatas.Empty()
693   Вызывает PackagesToAssignInfoPackages.Empty()
694   Завершает вызов без значения
696 Вызывает LLM_SCOPE_BYTAG(Cooker_MPCook)
698 Объявляет — TArray<FAssignPackageData> AssignDatas;
699 Вызывает AssignDatas.Reserve(PackagesToAssign.Num())
700 Объявляет — TBitArray<> SessionPlatformNeedsCommit;
701 Объявляет — TArray<FPackageDataExistenceInfo> ExistenceInfos;
702 Вызывает ExistenceInfos.Reserve(PackagesToAssignInfoPackages.Num())
704 Объявляет — ECookPhase CookPhase = Director.COTFS.GetCookPhase();
705 Объявляет — EReachability Reachability = CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build;
707 Перебор — for (FPackageData* PackageData : PackagesToAssign)
709   Вызывает SessionPlatformNeedsCommit.Init(false, OrderedSessionPlatforms.Num())
710   Объявляет — int32 PlatformIndex = 0;
711   Объявляет — int32 NumNeedCommitPlatforms = 0;
712   Перебор — for (const ITargetPlatform* SessionPlatform : OrderedSessionPlatforms)
714     Объявляет — FPackagePlatformData* PlatformData = PackageData->FindPlatformData(SessionPlatform);
715     Если (PlatformData && PlatformData->NeedsCommit(SessionPlatform, CookPhase))
717       Записывает в SessionPlatformNeedsCommit[PlatformIndex] значение true
718       Операция — ++NumNeedCommitPlatforms
720     Операция — ++PlatformIndex
723   Если (NumNeedCommitPlatforms == 0)
725     Объявляет — TStringBuilder<256> PlatformDataText;
726     Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& PlatformPair : PackageData->GetPlatformDatas())
728       Вызывает PlatformDataText.Appendf(TEXT("{ %s: Reachable=%s, Committed=%s }, "), PlatformPair.Key == CookerLoadingPlatformKey ? TEXT("CookerLoadingPlatform") : *PlatformPair.Key->PlatformName(), PlatformPair.Value.IsReachable(CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build) ? TEXT("true") : TEXT("false"), PlatformPair.Value.IsCommitted() ? TEXT("true") : TEXT("false"))
734     Вызывает UE_LOGF(LogCook, Warning, "Package %ls was assigned to worker, but at sendmessage time it has no platforms needing commit. State = %ls. CookPhase = %ls. [ %ls ]", *PackageData->GetPackageName().ToString(), LexToString(PackageData->GetState()), LexToString(CookPhase), *PlatformDataText)
740     Объявляет — FPackageResultsMessage DemoteMessage;
741     Объявляет — FPackageRemoteResult& DemoteResult = DemoteMessage.Results.Emplace_GetRef();
742     Вызывает DemoteResult.SetPackageName(PackageData->GetPackageName())
743     Вызывает DemoteResult.SetSuppressCookReason(ESuppressCookReason::AlreadyCooked)
744     Вызывает DemoteResult.SetPlatforms(OrderedSessionPlatforms)
745     Вызывает ReceiveMessages.Add(MarshalToCompactBinaryTCP(DemoteMessage))
746     Переходит к следующей итерации — continue;
749   Объявляет — FAssignPackageData& AssignData = AssignDatas.Emplace_GetRef();
750   Записывает в AssignData.ConstructData значение PackageData->CreateConstructData()
751   Записывает в AssignData.ParentGenerator значение PackageData->GetParentGenerator()
752   Записывает в AssignData.DoesGeneratedRequireGenerator значение PackageData->DoesGeneratedRequireGenerator()
753   Записывает в AssignData.Reachability значение Reachability
754   Записывает в AssignData.Instigator значение PackageData->GetInstigator(Reachability)
755   Записывает в AssignData.Urgency значение PackageData->GetUrgency()
757   Записывает в AssignData.NeedCommitPlatforms значение FDiscoveredPlatformSet(SessionPlatformNeedsCommit)
758   Объявляет — FAssignPackageExtraData* ExtraData = PackagesToAssignExtraDatas.Find(PackageData);
759   Если (ExtraData)
761     Записывает в AssignData.bSkipSaveExistingGenerator значение ExtraData->bSkipSaveExistingGenerator
762     Записывает в AssignData.bQueuedGeneratedPackagesFencePassed значение ExtraData->bQueuedGeneratedPackagesFencePassed
763     Вызывает AssignData.GeneratorPerPlatformPreviousGeneratedPackages.Reserve( ExtraData->GeneratorPerPlatformPreviousGeneratedPackages.Num())
765     Перебор — for (TPair<const ITargetPlatform*, TMap<FName, FAssetPackageData>>& PlatformPair : ExtraData->GeneratorPerPlatformPreviousGeneratedPackages)
768       Объявляет — int32 PlatformIdInt = OrderedSessionPlatforms.IndexOfByKey(PlatformPair.Key);
769       Вызывает check(0 <= PlatformIdInt && PlatformIdInt <= MAX_uint8)
770       Объявляет — uint8 PlatformId = static_cast<uint8>(PlatformIdInt);
771       Объявляет — TMap<FName, FAssetPackageData>& DestMap = AssignData.GeneratorPerPlatformPreviousGeneratedPackages.Add(PlatformId);
773       Записывает в DestMap значение MoveTemp(PlatformPair.Value)
775     Записывает в AssignData.PerPackageCollectorMessages значение MoveTemp(ExtraData->PerPackageCollectorMessages)
778 Перебор — for (FPackageData* PackageData : PackagesToAssignInfoPackages)
780   Объявляет — FPackageDataExistenceInfo& ExistenceInfo = ExistenceInfos.Emplace_GetRef();
781   Записывает в ExistenceInfo.ConstructData значение PackageData->CreateConstructData()
782   Записывает в ExistenceInfo.ParentGenerator значение PackageData->GetParentGenerator()
784 Вызывает PendingPackages.Append(PackagesToAssign)
785 Вызывает PackagesToAssign.Empty()
786 Вызывает PackagesToAssignExtraDatas.Empty()
787 Вызывает PackagesToAssignInfoPackages.Empty()
788 Объявляет — FAssignPackagesMessage AssignPackagesMessage(MoveTemp(AssignDatas), MoveTemp(ExistenceInfos));
789 Записывает в AssignPackagesMessage.OrderedSessionPlatforms значение OrderedSessionPlatforms
790 Вызывает SendMessageInLock(MoveTemp(AssignPackagesMessage))
```

<a id="sym-1121939"></a>

## UE::Cook::FCookWorkerServer::PumpReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 793 · function

```
void UE::Cook::FCookWorkerServer::PumpReceiveMessages()
```

AST · строки 793–815

```
795 Объявляет — using namespace UE::CompactBinaryTCP;
796 Вызывает LLM_SCOPE_BYTAG(Cooker_MPCook)
797 Объявляет — TArray<FMarshalledMessage> Messages;
798 Объявляет — EConnectionStatus SocketStatus = TryReadPacket(Socket, ReceiveBuffer, Messages);
799 Если (SocketStatus != EConnectionStatus::Okay && SocketStatus != EConnectionStatus::Incomplete)
801   Записывает в CrashDiagnosticsError значение FString::Printf( TEXT("CookWorkerCrash: CookWorker %d failed to read from socket with description: %s. we will shutdown the remote process. Assigned packages will be returned to the director."), ProfileId, DescribeStatus(SocketStatus))
805   Записывает в bNeedCrashDiagnostics значение true
806   Вызывает SendToState(EConnectStatus::WaitForDisconnect)
807   Записывает в bTerminateImmediately значение true
808   Завершает вызов без значения
810 Перебор — for (FMarshalledMessage& Message : Messages)
812   Вызывает ReceiveMessages.Add(MoveTemp(Message))
814 Вызывает HandleReceiveMessagesInternal()
```

<a id="sym-1121940"></a>

## UE::Cook::FCookWorkerServer::HandleReceiveMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 817 · function

```
void UE::Cook::FCookWorkerServer::HandleReceiveMessages(ECookDirectorThread TickThread)
```

AST · строки 817–821

```
819 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Queue);
820 Вызывает HandleReceiveMessagesInternal()
```

<a id="sym-1121941"></a>

## UE::Cook::FCookWorkerServer::HandleReceiveMessagesInternal

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 823 · function

```
void UE::Cook::FCookWorkerServer::HandleReceiveMessagesInternal()
```

AST · строки 823–925

```
825 Цикл с условием — while (!ReceiveMessages.IsEmpty())
827   Объявляет — UE::CompactBinaryTCP::FMarshalledMessage& PeekMessage = ReceiveMessages[0];
829   Если (PeekMessage.MessageType == FAbortWorkerMessage::MessageType)
831     Объявляет — UE::CompactBinaryTCP::FMarshalledMessage Message = ReceiveMessages.PopFrontValue();
832     Если (ConnectStatus != EConnectStatus::PumpingCookComplete && ConnectStatus != EConnectStatus::WaitForDisconnect)
835       Записывает в CrashDiagnosticsError значение FString::Printf( TEXT("CookWorkerCrash: CookWorker %d remote process shut down unexpectedly. Assigned packages will be returned to the director."), ProfileId)
838       Записывает в bNeedCrashDiagnostics значение true
840     Вызывает SendMessageInLock(FAbortWorkerMessage(FAbortWorkerMessage::AbortAcknowledge))
841     Вызывает SendToState(EConnectStatus::WaitForDisconnect)
842     Вызывает ReceiveMessages.Reset()
843     Выходит из ближайшего цикла или switch — break;
846   Если (TickState.TickThread != ECookDirectorThread::SchedulerThread)
848     Выходит из ближайшего цикла или switch — break;
851   Объявляет — UE::CompactBinaryTCP::FMarshalledMessage Message = ReceiveMessages.PopFrontValue();
852   Если (Message.MessageType == FPackageResultsMessage::MessageType)
854     Объявляет — FPackageResultsMessage ResultsMessage;
855     Если (!ResultsMessage.TryRead(Message.Object))
857       Вызывает LogInvalidMessage(TEXT("FPackageResultsMessage"))
859     Иначе
861       Вызывает RecordResults(ResultsMessage)
864   Иначе
864     Если (Message.MessageType == FDiscoveredPackagesMessage::MessageType)
866       Объявляет — FDiscoveredPackagesMessage DiscoveredMessage;
867       Записывает в DiscoveredMessage.OrderedSessionAndSpecialPlatforms значение OrderedSessionAndSpecialPlatforms
868       Если (!DiscoveredMessage.TryRead(Message.Object))
870         Вызывает LogInvalidMessage(TEXT("FDiscoveredPackagesMessage"))
872       Иначе
874         Перебор — for (FDiscoveredPackageReplication& DiscoveredPackage : DiscoveredMessage.Packages)
876           Вызывает QueueDiscoveredPackage(MoveTemp(DiscoveredPackage))
880     Иначе
880       Если (Message.MessageType == FGeneratorEventMessage::MessageType)
882         Объявляет — FGeneratorEventMessage GeneratorMessage;
883         Если (!GeneratorMessage.TryRead(Message.Object))
885           Вызывает LogInvalidMessage(TEXT("FGeneratorEventMessage"))
887         Иначе
889           Вызывает HandleGeneratorMessage(GeneratorMessage)
892       Иначе
892         Если (Message.MessageType == FFileTransferMessage::MessageType)
894           Объявляет — FFileTransferMessage FileTransferMessage;
895           Если (!FileTransferMessage.TryRead(Message.Object))
897             Вызывает LogInvalidMessage(TEXT("FFileTransferMessage"))
899           Иначе
901             Вызывает Director.HandleFileTransferMessage(*this, MoveTemp(FileTransferMessage))
904         Иначе
906           Объявляет — TRefCountPtr<IMPCollector>* Collector = Director.Collectors.Find(Message.MessageType);
907           Если (Collector)
909             Вызывает check(*Collector)
910             Объявляет — FMPCollectorServerMessageContext Context;
911             Записывает в Context.Server значение this
912             Записывает в Context.Platforms значение OrderedSessionPlatforms
913             Записывает в Context.WorkerId значение WorkerId
914             Записывает в Context.ProfileId значение ProfileId
915             Вызывает (*Collector)->ServerReceiveMessage(Context, Message.Object)
917           Иначе
919             Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer received message of unknown type %ls from CookWorker. Ignoring it.", *Message.MessageType.ToString())
```

<a id="sym-1121942"></a>

## UE::Cook::FCookWorkerServer::HandleReceivedPackagePlatformMessages

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 927 · function

```
void UE::Cook::FCookWorkerServer::HandleReceivedPackagePlatformMessages(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,TArray<UE::CompactBinaryTCP::FMarshalledMessage> && Messages)
```

AST · строки 927–959

```
930 Вызывает check(TickState.TickThread == ECookDirectorThread::SchedulerThread)
931 Если (Messages.IsEmpty())
933   Завершает вызов без значения
936 Объявляет — FMPCollectorServerMessageContext Context;
937 Записывает в Context.Platforms значение OrderedSessionPlatforms
938 Записывает в Context.PackageName значение PackageData.GetPackageName()
939 Записывает в Context.TargetPlatform значение TargetPlatform
940 Записывает в Context.Server значение this
941 Записывает в Context.ProfileId значение ProfileId
942 Записывает в Context.WorkerId значение WorkerId
944 Перебор — for (UE::CompactBinaryTCP::FMarshalledMessage& Message : Messages)
946   Объявляет — TRefCountPtr<IMPCollector>* Collector = Director.Collectors.Find(Message.MessageType);
947   Если (Collector)
949     Вызывает check(*Collector)
950     Вызывает (*Collector)->ServerReceiveMessage(Context, Message.Object)
952   Иначе
954     Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer received PackageMessage of unknown type %ls from CookWorker. Ignoring it.", *Message.MessageType.ToString())
```

<a id="sym-1121943"></a>

## UE::Cook::FCookWorkerServer::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 961 · function

```
void UE::Cook::FCookWorkerServer::SendMessage(const IMPCollectorMessage & Message,ECookDirectorThread TickThread)
```

AST · строки 961–964

```
963 Вызывает SendMessage(MarshalToCompactBinaryTCP(Message), TickThread)
```

<a id="sym-1121944"></a>

## UE::Cook::FCookWorkerServer::SendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 966 · function

```
void UE::Cook::FCookWorkerServer::SendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookDirectorThread TickThread)
```

AST · строки 966–971

```
969 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Tick);
970 Вызывает SendMessageInLock(MoveTemp(Message))
```

<a id="sym-1121945"></a>

## UE::Cook::FCookWorkerServer::AppendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 973 · function

```
void UE::Cook::FCookWorkerServer::AppendMessage(const IMPCollectorMessage & Message,ECookDirectorThread TickThread)
```

AST · строки 973–976

```
975 Вызывает AppendMessage(MarshalToCompactBinaryTCP(Message), TickThread)
```

<a id="sym-1121946"></a>

## UE::Cook::FCookWorkerServer::AppendMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 978 · function

```
void UE::Cook::FCookWorkerServer::AppendMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookDirectorThread TickThread)
```

AST · строки 978–983

```
981 Объявляет — FCommunicationScopeLock ScopeLock(this, TickThread, ETickAction::Queue);
982 Вызывает QueuedMessagesToSendAfterPackagesToAssign.Add(MoveTemp(Message))
```

<a id="sym-1121947"></a>

## UE::Cook::FCookWorkerServer::SendMessageInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 985 · function

```
void UE::Cook::FCookWorkerServer::SendMessageInLock(const IMPCollectorMessage & Message)
```

AST · строки 985–988

```
987 Вызывает SendMessageInLock(MarshalToCompactBinaryTCP(Message))
```

<a id="sym-1121948"></a>

## UE::Cook::FCookWorkerServer::SendMessageInLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 990 · function

```
void UE::Cook::FCookWorkerServer::SendMessageInLock(UE::CompactBinaryTCP::FMarshalledMessage && Message)
```

AST · строки 990–1001

```
992 Если (TickState.TickAction == ETickAction::Tick)
994   Вызывает UE::CompactBinaryTCP::TryWritePacket(Socket, SendBuffer, MoveTemp(Message))
996 Иначе
998   Вызывает check(TickState.TickAction == ETickAction::Queue)
999   Вызывает UE::CompactBinaryTCP::QueueMessage(SendBuffer, MoveTemp(Message))
```

<a id="sym-1121949"></a>

## UE::Cook::WriteCookStatus

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1003 · function

```
FString UE::Cook::WriteCookStatus(FPackageData & PackageData,TConstArrayView<const ITargetPlatform * > SessionPlatforms)
```

AST · строки 1003–1027

```
1005 Объявляет — FString Result;
1006 Вызывает Result.Reserve(256)
1007 Объявляет — auto BoolToString = [](bool bValue) { return bValue ? TEXT("true") : TEXT("false"); };
1011 Перебор — for (const ITargetPlatform* TargetPlatform : SessionPlatforms)
1013   Объявляет — FPackagePlatformData* PlatformData = PackageData.FindPlatformData(TargetPlatform);
1014   Вызывает Result.Appendf(TEXT("[ %s: { Reachable: %s, Cookable: %s, CookResult: %s }, "), *TargetPlatform->PlatformName(), BoolToString(PlatformData && PlatformData->IsReachable(EReachability::Runtime)), BoolToString(PlatformData && PlatformData->IsCookable()), (PlatformData ? ::LexToString(PlatformData->GetCookResults()) : TEXT("<NotCooked>")))
1020 Если (Result.Len() >= 2)
1022   Вызывает Result.LeftChopInline(2)
1023   Вызывает Result.Append(TEXT(" ]"))
1026 Возвращает Result
```

<a id="sym-1121950"></a>

## UE::Cook::WriteCookStatus::__anonb3e864a40102

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1008 · function

```
UE::Cook::WriteCookStatus::__anonb3e864a40102(bool bValue)
```

Лямбда AST · строки 1008–1010

```
1007 Захват лямбды — []
1009 Возвращает bValue ? TEXT("true") : TEXT("false")
```

<a id="sym-1121951"></a>

## UE::Cook::GetCommittedPlatformListFromPlatformResults

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1029 · function

```
TArray<const ITargetPlatform * > UE::Cook::GetCommittedPlatformListFromPlatformResults(TConstArrayView<const ITargetPlatform * > OrderedPlatforms,TConstArrayView<FPackageRemoteResult::FPlatformResult> PlatformResults)
```

AST · строки 1029–1048

```
1033 Объявляет — TArray<const ITargetPlatform*> PlatformList;
1034 Объявляет — int32 NumPlatforms = OrderedPlatforms.Num();
1035 Если (NumPlatforms != PlatformResults.Num())
1037   Возвращает PlatformList
1039 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < NumPlatforms; ++PlatformIndex)
1041   Объявляет — const FPackageRemoteResult::FPlatformResult& PlatformResult = PlatformResults[PlatformIndex];
1042   Если (PlatformResult.WasCommitted())
1044     Вызывает PlatformList.Add(OrderedPlatforms[PlatformIndex])
1047 Возвращает PlatformList
```

<a id="sym-1121952"></a>

## UE::Cook::PlatformListToString

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1050 · function

```
FString UE::Cook::PlatformListToString(TConstArrayView<const ITargetPlatform * > Platforms)
```

AST · строки 1050–1062

```
1052 Объявляет — TStringBuilder<256> Result;
1053 Перебор — for (const ITargetPlatform* TargetPlatform : Platforms)
1055   Операция — Result << TargetPlatform->PlatformName() << TEXT(", ")
1057 Если (Result.Len() > 0)
1059   Вызывает Result.RemoveSuffix(2)
1061 Возвращает FString(Result)
```

<a id="sym-1121953"></a>

## UE::Cook::FCookWorkerServer::RecordResults

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1064 · function

```
void UE::Cook::FCookWorkerServer::RecordResults(FPackageResultsMessage & Message)
```

AST · строки 1064–1274

```
1066 Вызывает check(TickState.TickThread == ECookDirectorThread::SchedulerThread)
1068 Объявляет — bool bRetiredAnyPackages = false;
1069 Перебор — for (FPackageRemoteResult& Result : Message.Results)
1071   Объявляет — FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(Result.GetPackageName());
1072   Если (!PackageData)
1074     Вызывает UE_LOGF(LogCook, Warning, "CookWorkerServer %d received FPackageResultsMessage for invalid package %ls. Ignoring it.", ProfileId, *Result.GetPackageName().ToString())
1077     Переходит к следующей итерации — continue;
1079   Если (PendingPackages.Remove(PackageData) != 1)
1081     Вызывает UE_LOGF(LogCook, Display, "CookWorkerServer %d received FPackageResultsMessage for package %ls which is not a pending package. Ignoring it." "\n\tState = %ls, WorkerId = %ls, CookResults = { %ls }, Result.GetSuppressCookReason = %ls", ProfileId, *Result.GetPackageName().ToString(), LexToString(PackageData->GetState()), *Director.GetDisplayName(PackageData->GetWorkerAssignment()), *WriteCookStatus(*PackageData, COTFS.GetSessionPlatforms()), LexToString(Result.GetSuppressCookReason()))
1086     Переходит к следующей итерации — continue;
1088   Объявляет — int32 NumPlatforms = OrderedSessionPlatforms.Num();
1089   Если (Result.GetPlatforms().Num() != NumPlatforms)
1091     Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer %d received FPackageResultsMessage for package %ls with an invalid number of platform results: expected %d, actual %d. Ignoring it.", ProfileId, *Result.GetPackageName().ToString(), NumPlatforms, Result.GetPlatforms().Num())
1094     Переходит к следующей итерации — continue;
1096   Записывает в bRetiredAnyPackages значение true
1098   Объявляет — bool bResultIsSaveResult = Result.GetSuppressCookReason() == ESuppressCookReason::NotSuppressed;
1099   Объявляет — EStateChangeReason StateChangeReason;
1100   Объявляет — bool bTerminalStateChange;
1101   Если (bResultIsSaveResult)
1103     Записывает в StateChangeReason значение EStateChangeReason::Saved
1104     Записывает в bTerminalStateChange значение true
1106   Иначе
1108     Записывает в StateChangeReason значение ConvertToStateChangeReason(Result.GetSuppressCookReason())
1109     Записывает в bTerminalStateChange значение IsTerminalStateChange(StateChangeReason)
1114   Если (bResultIsSaveResult)
1116     Вызывает HandleReceivedPackagePlatformMessages(*PackageData, nullptr, Result.ReleaseMessages())
1117     Цикл — for (int32 PlatformIndex = 0; PlatformIndex < NumPlatforms; ++PlatformIndex)
1119       Объявляет — ITargetPlatform* TargetPlatform = OrderedSessionPlatforms[PlatformIndex];
1120       Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResult = Result.GetPlatforms()[PlatformIndex];
1121       Объявляет — FPackagePlatformData& ExistingData = PackageData->FindOrAddPlatformData(TargetPlatform);
1122       Если (ExistingData.IsCommitted())
1124         Если (PlatformResult.WasCommitted())
1126           Вызывает UE_LOGF(LogCook, Display, "CookWorkerServer %d received FPackageResultsMessage for package %ls, platform %ls, but that platform has already been committed. Ignoring the results for that platform.", ProfileId, *Result.GetPackageName().ToString(), *TargetPlatform->PlatformName())
1131       Иначе
1133         Объявляет — bool bWasCooked = PlatformResult.GetCookResults() != ECookResult::Invalid && PlatformResult.GetCookResults() != ECookResult::NotAttempted;
1135         Если (!ExistingData.NeedsCooking(TargetPlatform) && bWasCooked)
1137           Вызывает UE_LOGF(LogCook, Display, "CookWorkerServer %d received FPackageResultsMessage for package %ls, platform %ls, but that platform has already been cooked. Ignoring the results for that platform.", ProfileId, *Result.GetPackageName().ToString(), *TargetPlatform->PlatformName())
1141         Иначе
1143           Если (bWasCooked)
1145             Вызывает PackageData->SetPlatformCooked(TargetPlatform, PlatformResult.GetCookResults())
1147           Иначе
1147             Если (PlatformResult.WasCommitted())
1149               Вызывает PackageData->SetPlatformCommitted(TargetPlatform)
1151           Вызывает HandleReceivedPackagePlatformMessages(*PackageData, TargetPlatform, PlatformResult.ReleaseMessages())
1156     Вызывает COTFS.RecordExternalActorDependencies(Result.GetExternalActorDependencies())
1166   Объявляет — TOptional<FGenerationHelper::FScopeDeferEvents> DeferGenerationHelperEvents;
1169   Если (PackageData->IsGenerated() && bTerminalStateChange)
1171     Объявляет — TRefCountPtr<FGenerationHelper> ParentGenerationHelper = PackageData->GetOrFindParentGenerationHelper();
1172     Если (!ParentGenerationHelper)
1174       Вызывает UE_LOGF(LogCook, Warning, "RecordResults received for generated package %ls, but its ParentGenerationHelper has already been destructed so we can not update the save flag. Leaving the save flag unupdated; this might cause workers to run out of memory due to keeping the Generator referenced.", *PackageData->GetPackageName().ToString())
1178     Иначе
1180       Вызывает DeferGenerationHelperEvents.Emplace(ParentGenerationHelper)
1181       Цикл — for (int32 PlatformIndex = 0; PlatformIndex < NumPlatforms; ++PlatformIndex)
1183         Объявляет — ITargetPlatform* TargetPlatform = OrderedSessionPlatforms[PlatformIndex];
1184         Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResult = Result.GetPlatforms()[PlatformIndex];
1185         Если (!bResultIsSaveResult || PlatformResult.WasCommitted())
1187           Вызывает ParentGenerationHelper->MarkPackageSavedRemotely(COTFS, *PackageData, TargetPlatform, GetWorkerId())
1196       Вызывает COTFS.ReleaseCookedPlatformData(*PackageData, EStateChangeReason::DoneForNow, EPackageState::AssignedToWorker)
1198       Вызывает PackageData->SetParentGenerationHelper(nullptr, StateChangeReason)
1201   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
1202   Если (GenerationHelper)
1204     Вызывает DeferGenerationHelperEvents.Emplace(GenerationHelper)
1205     Если (bTerminalStateChange)
1207       Цикл — for (int32 PlatformIndex = 0; PlatformIndex < NumPlatforms; ++PlatformIndex)
1209         Объявляет — ITargetPlatform* TargetPlatform = OrderedSessionPlatforms[PlatformIndex];
1210         Объявляет — FPackageRemoteResult::FPlatformResult& PlatformResult = Result.GetPlatforms()[PlatformIndex];
1211         Если (!bResultIsSaveResult || PlatformResult.WasCommitted())
1213           Вызывает GenerationHelper->MarkPackageSavedRemotely(COTFS, *PackageData, TargetPlatform, GetWorkerId())
1217     Вызывает GenerationHelper.SafeRelease()
1221   Вызывает PackageData->SetWorkerAssignment(FWorkerId::Invalid(), ESendFlags::QueueNone)
1222   Если (bResultIsSaveResult)
1224     Объявляет — ECookPhase CookPhase = COTFS.GetCookPhase();
1225     Если (PackageData->GetPlatformsNeedingCommitNum(CookPhase) > 0)
1227       Объявляет — TArray<const ITargetPlatform*> Remaining;
1228       Вызывает PackageData->GetPlatformsNeedingCommit(Remaining, CookPhase)
1229       Вызывает UE_LOGF(LogCook, Display, "Package %ls was completed by CookWorker %d for platforms { %ls }, but it still needs to commit platforms { %ls }." " Sending it back to the request state.", *PackageData->GetPackageName().ToString(), ProfileId, *PlatformListToString(GetCommittedPlatformListFromPlatformResults(OrderedSessionPlatforms, Result.GetPlatforms())), *PlatformListToString(Remaining))
1235       Вызывает PackageData->SendToState(EPackageState::Request, ESendFlags::QueueAddAndRemove, EStateChangeReason::Discovered)
1237     Иначе
1239       Вызывает COTFS.PromoteToSaveComplete(*PackageData, ESendFlags::QueueAddAndRemove)
1242   Иначе
1242     Если (Result.GetSuppressCookReason() == ESuppressCookReason::RetractedByCookDirector)
1244       Вызывает UE_LOGF(LogCook, Error, "Package %ls was retracted by CookWorker %d, but it still sent a RecordResults message for the package which is supposed to be omitted for RetractedByCookDirector suppressions.", *PackageData->GetPackageName().ToString(), ProfileId)
1247       Если (PackageData->GetWorkerAssignment() == GetWorkerId())
1249         Вызывает PackageData->SendToState(EPackageState::Request, ESendFlags::QueueAddAndRemove, EStateChangeReason::Retraction)
1252     Иначе
1252       Если (!bTerminalStateChange)
1256         Вызывает COTFS.DemoteToRequest(*PackageData, ESendFlags::QueueAddAndRemove, Result.GetSuppressCookReason())
1258       Иначе
1262         Вызывает COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, Result.GetSuppressCookReason())
1266   Вызывает DeferGenerationHelperEvents.Reset()
1269 Вызывает Director.ResetFinalIdleHeartbeatFence()
1270 Если (bRetiredAnyPackages)
1272   Операция — ++PackagesRetiredFenceMarker
```

<a id="sym-1121954"></a>

## UE::Cook::FCookWorkerServer::LogInvalidMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1276 · function

```
void UE::Cook::FCookWorkerServer::LogInvalidMessage(const TCHAR * MessageTypeName)
```

Передаёт управление UE_LOGF с аргументами LogCook, Error, "CookWorkerServer received invalidly formatted message for type %ls from CookWorker. Ignoring it.", MessageTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1281

```
1278 Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer received invalidly formatted message for type %ls from CookWorker. Ignoring it.", MessageTypeName)
```

<a id="sym-1121955"></a>

## UE::Cook::FCookWorkerServer::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1283 · function

```
void UE::Cook::FCookWorkerServer::QueueDiscoveredPackage(FDiscoveredPackageReplication && DiscoveredPackage)
```

AST · строки 1283–1361

```
1285 Вызывает check(TickState.TickThread == ECookDirectorThread::SchedulerThread)
1287 Объявляет — FPackageDatas& PackageDatas = *COTFS.PackageDatas;
1288 Объявляет — FInstigator& Instigator = DiscoveredPackage.Instigator;
1289 Объявляет — FDiscoveredPlatformSet& Platforms = DiscoveredPackage.Platforms;
1290 Объявляет — FPackageData& PackageData = PackageDatas.FindOrAddPackageData(DiscoveredPackage.PackageName, DiscoveredPackage.NormalizedFileName);
1293 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<ExpectedMaxNumPlatforms>> BufferPlatforms;
1294 Объявляет — TConstArrayView<const ITargetPlatform*> DiscoveredPlatforms;
1295 Объявляет — EReachability DiscoveredReachability = Instigator.Category == EInstigator::BuildDependency ? EReachability::Build : EReachability::Runtime;
1297 Если (!COTFS.bSkipOnlyEditorOnly)
1299   Записывает в DiscoveredPlatforms значение OrderedSessionAndSpecialPlatforms
1301 Иначе
1303   Записывает в DiscoveredPlatforms значение Platforms.GetPlatforms(COTFS, &Instigator, OrderedSessionAndSpecialPlatforms, DiscoveredReachability, BufferPlatforms)
1307 Если (Instigator.Category != EInstigator::ForceExplorableSaveTimeSoftDependency && PackageData.HasReachablePlatforms(DiscoveredReachability, DiscoveredPlatforms))
1312   Завершает вызов без значения
1315 Если (COTFS.bSkipOnlyEditorOnly && Instigator.Category == EInstigator::Unsolicited && Platforms.GetSource() == EDiscoveredPlatformSet::CopyFromInstigator && PackageData.FindOrAddPlatformData(CookerLoadingPlatformKey).IsReachable(EReachability::Runtime))
1328   Завершает вызов без значения
1331 Если (!DiscoveredPackage.ParentGenerator.IsNone())
1338   Вызывает PackageData.SetGenerated(DiscoveredPackage.ParentGenerator)
1339   Вызывает PackageData.SetDoesGeneratedRequireGenerator(DiscoveredPackage.DoesGeneratedRequireGenerator)
1340   Объявляет — FPackageData* GeneratorPackageData = PackageDatas.FindPackageDataByPackageName( DiscoveredPackage.ParentGenerator);
1342   Если (GeneratorPackageData)
1344     Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = GeneratorPackageData->CreateUninitializedGenerationHelper();
1346     Вызывает GenerationHelper->NotifyStartQueueGeneratedPackages(COTFS, WorkerId)
1347     Вызывает GenerationHelper->TrackGeneratedPackageListedRemotely(COTFS, PackageData, DiscoveredPackage.GeneratedPackageHash)
1351 Если (PackageData.IsGenerated() && (PackageData.DoesGeneratedRequireGenerator() >= ICookPackageSplitter::EGeneratedRequiresGenerator::Save || COTFS.MPCookGeneratorSplit == EMPCookGeneratorSplit::AllOnSameWorker))
1355   Вызывает PackageData.SetWorkerAssignmentConstraint(GetWorkerId())
1357 Вызывает Director.ResetFinalIdleHeartbeatFence()
1358 Вызывает Platforms.ConvertFromBitfield(OrderedSessionAndSpecialPlatforms)
1359 Вызывает COTFS.QueueDiscoveredPackageOnDirector(PackageData, MoveTemp(Instigator), MoveTemp(Platforms), DiscoveredPackage.Urgency)
```

<a id="sym-1121956"></a>

## UE::Cook::FCookWorkerServer::HandleGeneratorMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1363 · function

```
void UE::Cook::FCookWorkerServer::HandleGeneratorMessage(FGeneratorEventMessage & GeneratorMessage)
```

AST · строки 1363–1389

```
1365 Объявляет — FPackageData* PackageData = COTFS.PackageDatas->FindPackageDataByPackageName(GeneratorMessage.PackageName);
1366 Если (!PackageData)
1369   Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer received unexpected GeneratorMessage for package %ls. The PackageData %ls does not exist on the CookDirector. " "\n\tCook of this generator package and its generated packages will be invalid.", *GeneratorMessage.PackageName.ToString(), (!PackageData ? TEXT("does not exist") : TEXT("is not a valid generator")))
1373   Завершает вызов без значения
1376 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper;
1377 Записывает в GenerationHelper значение PackageData->CreateUninitializedGenerationHelper()
1378 Вызывает check(GenerationHelper)
1380 Выбор ветви — switch (GeneratorMessage.Event)
1382   Ветка EGeneratorEvent::QueuedGeneratedPackages
1383     Вызывает GenerationHelper->EndQueueGeneratedPackagesOnDirector(COTFS, GetWorkerId())
1384     Выходит из ближайшего цикла или switch — break;
1385   Ветка default
1387     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1121957"></a>

## UE::Cook::FCookWorkerServer::FTickState::FTickState

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1391 · function

```
UE::Cook::FCookWorkerServer::FTickState::FTickState()
```

Границы Ctags · строки 1391–1395

```
1393 Записывает в TickThread значение ECookDirectorThread::Invalid
1394 Записывает в TickAction значение ETickAction::Invalid
```

<a id="sym-1121958"></a>

## UE::Cook::FCookWorkerServer::FCommunicationScopeLock::FCommunicationScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1397 · function

```
UE::Cook::FCookWorkerServer::FCommunicationScopeLock::FCommunicationScopeLock(FCookWorkerServer * InServer,ECookDirectorThread TickThread,ETickAction TickAction)
```

Границы Ctags · строки 1397–1407

```
1402 Вызывает check(TickThread != ECookDirectorThread::Invalid)
1403 Вызывает check(TickAction != ETickAction::Invalid)
1404 Вызывает check(Server.TickState.TickThread == ECookDirectorThread::Invalid)
1405 Записывает в Server.TickState.TickThread значение TickThread
1406 Записывает в Server.TickState.TickAction значение TickAction
```

<a id="sym-1121959"></a>

## UE::Cook::FCookWorkerServer::FCommunicationScopeLock::~FCommunicationScopeLock

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1409 · function

```
UE::Cook::FCookWorkerServer::FCommunicationScopeLock::~FCommunicationScopeLock()
```

Границы Ctags · строки 1409–1414

```
1411 Вызывает check(Server.TickState.TickThread != ECookDirectorThread::Invalid)
1412 Записывает в Server.TickState.TickThread значение ECookDirectorThread::Invalid
1413 Записывает в Server.TickState.TickAction значение ETickAction::Invalid
```

<a id="sym-1121960"></a>

## UE::Cook::MarshalToCompactBinaryTCP

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1416 · function

```
UE::CompactBinaryTCP::FMarshalledMessage UE::Cook::MarshalToCompactBinaryTCP(const IMPCollectorMessage & Message)
```

AST · строки 1416–1426

```
1418 Объявляет — UE::CompactBinaryTCP::FMarshalledMessage Marshalled;
1419 Записывает в Marshalled.MessageType значение Message.GetMessageType()
1420 Объявляет — FCbWriter Writer;
1421 Вызывает Writer.BeginObject()
1422 Вызывает Message.Write(Writer)
1423 Вызывает Writer.EndObject()
1424 Записывает в Marshalled.Object значение Writer.Save().AsObject()
1425 Возвращает Marshalled
```

<a id="sym-1121961"></a>

## UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1428 · function

```
UE::Cook::FAssignPackagesMessage::FAssignPackagesMessage(TArray<FAssignPackageData> && InPackageDatas,TArray<FPackageDataExistenceInfo> && InExistenceInfos)
```

AST · строки 1428–1433

```
1430 Инициализирует — : PackageDatas(MoveTemp(InPackageDatas)) , ExistenceInfos(MoveTemp(InExistenceInfos))
1432 Пустое тело функции.
```

<a id="sym-1121962"></a>

## UE::Cook::FAssignPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1435 · function

```
void UE::Cook::FAssignPackagesMessage::Write(FCbWriter & Writer) const
```

AST · строки 1435–1449

```
1437 Вызывает Writer.BeginArray("P")
1438 Перебор — for (const FAssignPackageData& PackageData : PackageDatas)
1440   Вызывает WriteToCompactBinary(Writer, PackageData, OrderedSessionPlatforms)
1442 Вызывает Writer.EndArray()
1443 Вызывает Writer.BeginArray("I")
1444 Перебор — for (const FPackageDataExistenceInfo& ExistenceInfo : ExistenceInfos)
1446   Операция — Writer << ExistenceInfo
1448 Вызывает Writer.EndArray()
```

<a id="sym-1121963"></a>

## UE::Cook::FAssignPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1451 · function

```
bool UE::Cook::FAssignPackagesMessage::TryRead(FCbObjectView Object)
```

AST · строки 1451–1475

```
1453 Объявляет — bool bOk = true;
1454 Вызывает PackageDatas.Reset()
1455 Перебор — for (FCbFieldView PackageField : Object["P"])
1457   Объявляет — FAssignPackageData& PackageData = PackageDatas.Emplace_GetRef();
1458   Если (!LoadFromCompactBinary(PackageField, PackageData, OrderedSessionPlatforms))
1460     Вызывает PackageDatas.Pop()
1461     Записывает в bOk значение false
1464 Вызывает ExistenceInfos.Reset()
1465 Перебор — for (FCbFieldView PackageField : Object["I"])
1467   Объявляет — FPackageDataExistenceInfo& ExistenceInfo = ExistenceInfos.Emplace_GetRef();
1468   Если (!LoadFromCompactBinary(PackageField, ExistenceInfo))
1470     Вызывает ExistenceInfos.Pop()
1471     Записывает в bOk значение false
1474 Возвращает bOk
```

<a id="sym-1121964"></a>

## UE::Cook::FAssignPackageData::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1479 · function

```
void UE::Cook::FAssignPackageData::Write(FCbWriter & Writer,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms) const
```

AST · строки 1479–1517

```
1482 Вызывает Writer.BeginArray()
1483 Операция — Writer << ConstructData
1484 Операция — Writer << ParentGenerator
1485 Операция — Writer << Instigator
1486 Операция — Writer << static_cast<uint8>(Urgency)
1487 Операция — static_assert(sizeof(EUrgency) <= sizeof(uint8), "We are storing it in a uint8");
1488 Операция — Writer << static_cast<uint8>(Reachability)
1489 Операция — static_assert(sizeof(EReachability) <= sizeof(uint8), "We are storing it in a uint8");
1490 Операция — Writer << bSkipSaveExistingGenerator
1491 Операция — Writer << bQueuedGeneratedPackagesFencePassed
1492 Вызывает WriteToCompactBinary(Writer, NeedCommitPlatforms, OrderedSessionPlatforms)
1494 Вызывает Writer.BeginArray()
1495 Перебор — for (const TPair<uint8, TMap<FName, FAssetPackageData>>& PlatformPair : GeneratorPerPlatformPreviousGeneratedPackages)
1498   Вызывает Writer.BeginArray()
1499   Операция — Writer << PlatformPair.Key
1500   Вызывает Writer.BeginArray()
1501   Перебор — for (const TPair<FName, FAssetPackageData>& PackagePair : PlatformPair.Value)
1503     Вызывает Writer.BeginArray()
1504     Операция — Writer << PackagePair.Key
1505     Вызывает PackagePair.Value.NetworkWrite(Writer)
1506     Вызывает Writer.EndArray()
1508   Вызывает Writer.EndArray()
1509   Вызывает Writer.EndArray()
1511 Вызывает Writer.EndArray()
1513 Операция — static_assert(sizeof(ICookPackageSplitter::EGeneratedRequiresGenerator) <= sizeof(uint8), "We are storing it in a uint8");
1514 Операция — Writer << static_cast<uint8>(DoesGeneratedRequireGenerator)
1515 Операция — Writer << PerPackageCollectorMessages
1516 Вызывает Writer.EndArray()
```

<a id="sym-1121965"></a>

## UE::Cook::FAssignPackageData::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1519 · function

```
bool UE::Cook::FAssignPackageData::TryRead(FCbFieldView Field,TConstArrayView<const ITargetPlatform * > OrderedSessionPlatforms)
```

AST · строки 1519–1613

```
1521 Объявляет — FCbFieldViewIterator It = Field.CreateViewIterator();
1522 Объявляет — bool bOk = true;
1523 Записывает в bOk значение LoadFromCompactBinary(*It++, ConstructData) & bOk
1524 Записывает в bOk значение LoadFromCompactBinary(*It++, ParentGenerator) & bOk
1525 Записывает в bOk значение LoadFromCompactBinary(*It++, Instigator) & bOk
1526 Объявляет — uint8 UrgencyInt = It->AsUInt8();
1527 Если (!(It++)->HasError() && UrgencyInt < static_cast<uint8>(EUrgency::Count))
1529   Записывает в Urgency значение static_cast<EUrgency>(UrgencyInt)
1531 Иначе
1533   Записывает в bOk значение false
1535 Объявляет — uint8 ReachabilityInt = It->AsUInt8();
1536 Если (!(It++)->HasError() && ReachabilityInt < (static_cast<uint8>(EReachability::MaxBit) << 1))
1538   Записывает в Reachability значение static_cast<EReachability>(ReachabilityInt)
1540 Иначе
1542   Записывает в bOk значение false
1544 Записывает в bOk значение LoadFromCompactBinary(*It++, bSkipSaveExistingGenerator) & bOk
1545 Записывает в bOk значение LoadFromCompactBinary(*It++, bQueuedGeneratedPackagesFencePassed) & bOk
1546 Записывает в bOk значение LoadFromCompactBinary(*It++, NeedCommitPlatforms, OrderedSessionPlatforms) & bOk
1548 Объявляет — FCbFieldView PlatformArrayFieldView = *It++;
1549 Объявляет — bool bGeneratorPreviousGeneratedPackagesOk = false;
1550 Объявляет — const uint64 PlatformLength = PlatformArrayFieldView.AsArrayView().Num();
1551 Если (PlatformLength <= MAX_int32)
1553   Вызывает GeneratorPerPlatformPreviousGeneratedPackages.Empty((int32)PlatformLength)
1554   Записывает в bGeneratorPreviousGeneratedPackagesOk значение !PlatformArrayFieldView.HasError()
1555   Перебор — for (const FCbFieldView& PlatformIt : PlatformArrayFieldView)
1557     Объявляет — bool bPlatformPairOk = false;
1558     Объявляет — FCbFieldViewIterator PlatformPairIt = PlatformIt.CreateViewIterator();
1559     Объявляет — uint8 PlatformIndex;
1560     Объявляет — TMap<FName, FAssetPackageData> PackagesMap;
1561     Если (LoadFromCompactBinary(*PlatformPairIt++, PlatformIndex))
1563       Объявляет — FCbFieldView PackagesArrayFieldView = *PlatformPairIt++;
1564       Объявляет — const uint64 PackagesLength = PackagesArrayFieldView.AsArrayView().Num();
1565       Если (PackagesLength <= MAX_int32)
1567         Вызывает PackagesMap.Empty((int32)PackagesLength)
1568         Записывает в bPlatformPairOk значение !PackagesArrayFieldView.HasError()
1569         Перебор — for (const FCbFieldView& PackagesElementField : PackagesArrayFieldView)
1571           Объявляет — FCbFieldViewIterator PairIt = PackagesElementField.CreateViewIterator();
1572           Объявляет — bool bElementOk = false;
1573           Объявляет — FName Key;
1574           Объявляет — FAssetPackageData Value;
1575           Если (LoadFromCompactBinary(*PairIt++, Key))
1577             Если (Value.TryNetworkRead(*PairIt++))
1579               Вызывает PackagesMap.Add(Key, MoveTemp(Value))
1580               Записывает в bElementOk значение true
1583           Обновляет bPlatformPairOk операцией &= с bElementOk
1587     Если (bPlatformPairOk)
1589       Вызывает GeneratorPerPlatformPreviousGeneratedPackages.Add(PlatformIndex, MoveTemp(PackagesMap))
1591     Обновляет bGeneratorPreviousGeneratedPackagesOk операцией &= с bPlatformPairOk
1594 Иначе
1596   Вызывает GeneratorPerPlatformPreviousGeneratedPackages.Empty()
1598 Обновляет bOk операцией &= с bGeneratorPreviousGeneratedPackagesOk
1600 Объявляет — uint8 DoesGeneratedRequireGeneratorInt = It->AsUInt8();
1601 Если (!(It++)->HasError() && DoesGeneratedRequireGeneratorInt < static_cast<uint8>(ICookPackageSplitter::EGeneratedRequiresGenerator::Count))
1604   Записывает в DoesGeneratedRequireGenerator значение static_cast<ICookPackageSplitter::EGeneratedRequiresGenerator>(DoesGeneratedRequireGeneratorInt)
1607 Иначе
1609   Записывает в bOk значение false
1611 Записывает в bOk значение LoadFromCompactBinary(*It++, PerPackageCollectorMessages) & bOk
1612 Возвращает bOk
```

<a id="sym-1121966"></a>

## UE::Cook::FPackageDataExistenceInfo::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1615 · function

```
void UE::Cook::FPackageDataExistenceInfo::Write(FCbWriter & Writer) const
```

AST · строки 1615–1621

```
1617 Вызывает Writer.BeginArray()
1618 Операция — Writer << ConstructData
1619 Операция — Writer << ParentGenerator
1620 Вызывает Writer.EndArray()
```

<a id="sym-1121967"></a>

## UE::Cook::FPackageDataExistenceInfo::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1623 · function

```
bool UE::Cook::FPackageDataExistenceInfo::TryRead(FCbFieldView Field)
```

AST · строки 1623–1630

```
1625 Объявляет — FCbFieldViewIterator It = Field.CreateViewIterator();
1626 Объявляет — bool bOk = true;
1627 Записывает в bOk значение LoadFromCompactBinary(*It++, ConstructData) & bOk
1628 Записывает в bOk значение LoadFromCompactBinary(*It++, ParentGenerator) & bOk
1629 Возвращает bOk
```

<a id="sym-1121968"></a>

## UE::Cook::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1632 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FInstigator & Instigator)
```

Границы Ctags · строки 1632–1639

```
1634 Вызывает Writer.BeginObject()
1635 Операция — Writer << "C" << static_cast<uint8>(Instigator.Category)
1636 Операция — Writer << "R" << Instigator.Referencer
1637 Вызывает Writer.EndObject()
1638 Возвращает Writer
```

<a id="sym-1121969"></a>

## UE::Cook::LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1641 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Field,FInstigator & Instigator)
```

AST · строки 1641–1657

```
1643 Объявляет — uint8 CategoryInt;
1644 Объявляет — bool bOk = true;
1645 Если (LoadFromCompactBinary(Field["C"], CategoryInt) && CategoryInt < static_cast<uint8>(EInstigator::Count))
1648   Записывает в Instigator.Category значение static_cast<EInstigator>(CategoryInt)
1650 Иначе
1652   Записывает в Instigator.Category значение EInstigator::InvalidCategory
1653   Записывает в bOk значение false
1655 Записывает в bOk значение LoadFromCompactBinary(Field["R"], Instigator.Referencer) & bOk
1656 Возвращает bOk
```

<a id="sym-1121970"></a>

## UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1659 · function

```
UE::Cook::FAbortPackagesMessage::FAbortPackagesMessage(TArray<FName> && InPackageNames)
```

AST · строки 1659–1662

```
1660 Инициализирует — : PackageNames(MoveTemp(InPackageNames))
1661 Пустое тело функции.
```

<a id="sym-1121971"></a>

## UE::Cook::FAbortPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1664 · function

```
void UE::Cook::FAbortPackagesMessage::Write(FCbWriter & Writer) const
```

AST · строки 1664–1667

```
1666 Операция — Writer << "PackageNames" << PackageNames
```

<a id="sym-1121972"></a>

## UE::Cook::FAbortPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1669 · function

```
bool UE::Cook::FAbortPackagesMessage::TryRead(FCbObjectView Object)
```

Возвращает результат LoadFromCompactBinary с аргументами Object["PackageNames"], PackageNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1672

```
1671 Возвращает LoadFromCompactBinary(Object["PackageNames"], PackageNames)
```

<a id="sym-1121973"></a>

## UE::Cook::FAbortWorkerMessage::FAbortWorkerMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1676 · function

```
UE::Cook::FAbortWorkerMessage::FAbortWorkerMessage(EType InType)
```

AST · строки 1676–1679

```
1677 Инициализирует — : Type(InType)
1678 Пустое тело функции.
```

<a id="sym-1121974"></a>

## UE::Cook::FAbortWorkerMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1681 · function

```
void UE::Cook::FAbortWorkerMessage::Write(FCbWriter & Writer) const
```

AST · строки 1681–1684

```
1683 Операция — Writer << "Type" << (uint8)Type
```

<a id="sym-1121975"></a>

## UE::Cook::FAbortWorkerMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1686 · function

```
bool UE::Cook::FAbortWorkerMessage::TryRead(FCbObjectView Object)
```

AST · строки 1686–1690

```
1688 Записывает в Type значение static_cast<EType>(Object["Type"].AsUInt8((uint8)EType::Abort))
1689 Возвращает true
```

<a id="sym-1121976"></a>

## UE::Cook::FInitialConfigMessage::ReadFromLocal

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1694 · function

```
void UE::Cook::FInitialConfigMessage::ReadFromLocal(const UCookOnTheFlyServer & COTFS,const TConstArrayView<const ITargetPlatform * > & InOrderedSessionPlatforms,const FCookByTheBookOptions & InCookByTheBookOptions,const FCookOnTheFlyOptions & InCookOnTheFlyOptions,const FBeginCookContextForWorker & InBeginContext)
```

AST · строки 1694–1711

```
1698 Вызывает InitialSettings.CopyFromLocal(COTFS)
1699 Вызывает BeginCookSettings.CopyFromLocal(COTFS)
1700 Записывает в BeginCookContext значение InBeginContext
1701 Вызывает OrderedSessionPlatforms.Reset(InOrderedSessionPlatforms.Num())
1702 Перебор — for (const ITargetPlatform* Platform : InOrderedSessionPlatforms)
1704   Вызывает OrderedSessionPlatforms.Add(const_cast<ITargetPlatform*>(Platform))
1706 Записывает в DirectorCookMode значение COTFS.GetCookMode()
1707 Записывает в CookInitializationFlags значение COTFS.GetCookFlags()
1708 Записывает в CookByTheBookOptions значение InCookByTheBookOptions
1709 Записывает в CookOnTheFlyOptions значение InCookOnTheFlyOptions
1710 Записывает в bZenStore значение COTFS.IsUsingZenStore()
```

<a id="sym-1121977"></a>

## UE::Cook::FInitialConfigMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1713 · function

```
void UE::Cook::FInitialConfigMessage::Write(FCbWriter & Writer) const
```

AST · строки 1713–1733

```
1715 Объявляет — int32 LocalCookMode = static_cast<int32>(DirectorCookMode);
1716 Операция — Writer << "DirectorCookMode" << LocalCookMode
1717 Объявляет — int32 LocalCookFlags = static_cast<int32>(CookInitializationFlags);
1718 Операция — Writer << "CookInitializationFlags" << LocalCookFlags
1719 Операция — Writer << "ZenStore" << bZenStore
1721 Вызывает Writer.BeginArray("TargetPlatforms")
1722 Перебор — for (const ITargetPlatform* TargetPlatform : OrderedSessionPlatforms)
1724   Операция — Writer << TargetPlatform->PlatformName()
1726 Вызывает Writer.EndArray()
1727 Операция — Writer << "InitialSettings" << InitialSettings
1728 Операция — Writer << "BeginCookSettings" << BeginCookSettings
1729 Операция — Writer << "BeginCookContext" << BeginCookContext
1730 Операция — Writer << "CookByTheBookOptions" << CookByTheBookOptions
1731 Операция — Writer << "CookOnTheFlyOptions" << CookOnTheFlyOptions
1732 Операция — Writer << "MPCollectorMessages" << MPCollectorMessages
```

<a id="sym-1121978"></a>

## UE::Cook::FInitialConfigMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1735 · function

```
bool UE::Cook::FInitialConfigMessage::TryRead(FCbObjectView Object)
```

AST · строки 1735–1784

```
1737 Объявляет — bool bOk = true;
1738 Объявляет — int32 LocalCookMode;
1739 Записывает в bOk значение LoadFromCompactBinary(Object["DirectorCookMode"], LocalCookMode) & bOk
1740 Записывает в DirectorCookMode значение static_cast<ECookMode::Type>(LocalCookMode)
1741 Объявляет — int32 LocalCookFlags;
1742 Записывает в bOk значение LoadFromCompactBinary(Object["CookInitializationFlags"], LocalCookFlags) & bOk
1743 Записывает в CookInitializationFlags значение static_cast<ECookInitializationFlags>(LocalCookFlags)
1744 Записывает в bOk значение LoadFromCompactBinary(Object["ZenStore"], bZenStore) & bOk
1746 Объявляет — ITargetPlatformManagerModule& TPM(GetTargetPlatformManagerRef());
1747 Объявляет — FCbFieldView TargetPlatformsField = Object["TargetPlatforms"];
1749 Записывает в bOk значение TargetPlatformsField.IsArray() & bOk
1750 Вызывает OrderedSessionPlatforms.Reset(TargetPlatformsField.AsArrayView().Num())
1751 Перебор — for (FCbFieldView ElementField : TargetPlatformsField)
1753   Объявляет — TStringBuilder<128> KeyName;
1754   Если (LoadFromCompactBinary(ElementField, KeyName))
1756     Объявляет — ITargetPlatform* TargetPlatform = TPM.FindTargetPlatform(KeyName.ToView());
1757     Если (TargetPlatform)
1759       Вызывает OrderedSessionPlatforms.Add(TargetPlatform)
1761     Иначе
1763       Вызывает UE_LOGF(LogCook, Error, "Could not find TargetPlatform \"%.*ls\" received from CookDirector.", KeyName.Len(), KeyName.GetData())
1765       Записывает в bOk значение false
1769   Иначе
1771     Записывает в bOk значение false
1776 Записывает в bOk значение LoadFromCompactBinary(Object["InitialSettings"], InitialSettings) & bOk
1777 Записывает в bOk значение LoadFromCompactBinary(Object["BeginCookSettings"], BeginCookSettings) & bOk
1778 Записывает в bOk значение LoadFromCompactBinary(Object["BeginCookContext"], BeginCookContext) & bOk
1779 Записывает в bOk значение LoadFromCompactBinary(Object["CookByTheBookOptions"], CookByTheBookOptions) & bOk
1780 Записывает в bOk значение LoadFromCompactBinary(Object["CookOnTheFlyOptions"], CookOnTheFlyOptions) & bOk
1781 Записывает в bOk значение LoadFromCompactBinary(Object["MPCollectorMessages"], MPCollectorMessages) & bOk
1783 Возвращает bOk
```

<a id="sym-1121979"></a>

## UE::Cook::FDiscoveredPackageReplication::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1788 · function

```
void UE::Cook::FDiscoveredPackageReplication::Write(FCbWriter & Writer,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms) const
```

AST · строки 1788–1809

```
1791 Вызывает Writer.BeginArray()
1792 Операция — Writer << PackageName
1793 Операция — Writer << NormalizedFileName
1794 Операция — Writer << ParentGenerator
1795 Операция — Writer << static_cast<uint8>(Instigator.Category)
1796 Операция — Writer << Instigator.Referencer
1797 Операция — Writer << static_cast<uint8>(DoesGeneratedRequireGenerator)
1798 Операция — static_assert(sizeof(ICookPackageSplitter::EGeneratedRequiresGenerator) <= sizeof(uint8), "We are storing it in a uint8");
1799 Операция — Writer << static_cast<uint8>(Urgency)
1800 Операция — static_assert(sizeof(EUrgency) <= sizeof(uint8), "We are storing it in a uint8");
1801 Объявляет — bool bGeneratedPackageHash = !GeneratedPackageHash.IsZero();
1802 Операция — Writer << bGeneratedPackageHash
1803 Если (bGeneratedPackageHash)
1805   Операция — Writer << GeneratedPackageHash
1807 Вызывает WriteToCompactBinary(Writer, Platforms, OrderedSessionAndSpecialPlatforms)
1808 Вызывает Writer.EndArray()
```

<a id="sym-1121980"></a>

## UE::Cook::FDiscoveredPackageReplication::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1811 · function

```
bool UE::Cook::FDiscoveredPackageReplication::TryRead(FCbFieldView Field,TConstArrayView<const ITargetPlatform * > OrderedSessionAndSpecialPlatforms)
```

AST · строки 1811–1872

```
1814 Объявляет — FCbArrayView FieldList = Field.AsArrayView();
1815 Если (Field.HasError())
1817   Записывает в *this значение FDiscoveredPackageReplication()
1818   Возвращает false
1820 Объявляет — FCbFieldViewIterator Iter = FieldList.CreateViewIterator();
1822 Объявляет — bool bOk = LoadFromCompactBinary(Iter++, PackageName);
1823 Записывает в bOk значение LoadFromCompactBinary(Iter++, NormalizedFileName) & bOk
1824 Записывает в bOk значение LoadFromCompactBinary(Iter++, ParentGenerator) & bOk
1825 Объявляет — uint8 CategoryInt;
1826 Если (LoadFromCompactBinary(Iter++, CategoryInt) && CategoryInt < static_cast<uint8>(EInstigator::Count))
1829   Записывает в Instigator.Category значение static_cast<EInstigator>(CategoryInt)
1831 Иначе
1833   Записывает в bOk значение false
1835 Записывает в bOk значение LoadFromCompactBinary(Iter++, Instigator.Referencer) & bOk
1836 Объявляет — uint8 DoesGeneratedRequireGeneratorInt = Iter->AsUInt8();
1837 Если (!(Iter++)->HasError() && DoesGeneratedRequireGeneratorInt < static_cast<uint8>(ICookPackageSplitter::EGeneratedRequiresGenerator::Count))
1840   Записывает в DoesGeneratedRequireGenerator значение static_cast<ICookPackageSplitter::EGeneratedRequiresGenerator>( DoesGeneratedRequireGeneratorInt)
1843 Иначе
1845   Записывает в bOk значение false
1847 Объявляет — uint8 UrgencyInt = Iter->AsUInt8();
1848 Если (!(Iter++)->HasError() && UrgencyInt < static_cast<uint8>(EUrgency::Count))
1850   Записывает в Urgency значение static_cast<EUrgency>(UrgencyInt)
1852 Иначе
1854   Записывает в bOk значение false
1856 Объявляет — bool bGeneratedPackageHash = false;
1857 Записывает в bOk значение LoadFromCompactBinary(Iter++, bGeneratedPackageHash) & bOk
1858 Если (bGeneratedPackageHash)
1860   Записывает в bOk значение LoadFromCompactBinary(Iter++, GeneratedPackageHash) & bOk
1862 Иначе
1864   Записывает в GeneratedPackageHash значение FIoHash::Zero
1866 Записывает в bOk значение LoadFromCompactBinary(Iter++, Platforms, OrderedSessionAndSpecialPlatforms) & bOk
1867 Если (!bOk)
1869   Записывает в *this значение FDiscoveredPackageReplication()
1871 Возвращает bOk
```

<a id="sym-1121981"></a>

## UE::Cook::FDiscoveredPackagesMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1874 · function

```
void UE::Cook::FDiscoveredPackagesMessage::Write(FCbWriter & Writer) const
```

AST · строки 1874–1882

```
1876 Вызывает Writer.BeginArray("Packages")
1877 Перебор — for (const FDiscoveredPackageReplication& Package : Packages)
1879   Вызывает WriteToCompactBinary(Writer, Package, OrderedSessionAndSpecialPlatforms)
1881 Вызывает Writer.EndArray()
```

<a id="sym-1121982"></a>

## UE::Cook::FDiscoveredPackagesMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1884 · function

```
bool UE::Cook::FDiscoveredPackagesMessage::TryRead(FCbObjectView Object)
```

AST · строки 1884–1898

```
1886 Объявляет — bool bOk = true;
1887 Вызывает Packages.Reset()
1888 Перебор — for (FCbFieldView PackageField : Object["Packages"])
1890   Объявляет — FDiscoveredPackageReplication& Package = Packages.Emplace_GetRef();
1891   Если (!LoadFromCompactBinary(PackageField, Package, OrderedSessionAndSpecialPlatforms))
1893     Вызывает Packages.Pop()
1894     Записывает в bOk значение false
1897 Возвращает bOk
```

<a id="sym-1121983"></a>

## UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1902 · function

```
UE::Cook::FGeneratorEventMessage::FGeneratorEventMessage(EGeneratorEvent InEvent,FName InPackageName)
```

AST · строки 1902–1906

```
1903 Инициализирует — : PackageName(InPackageName) , Event(InEvent)
1905 Пустое тело функции.
```

<a id="sym-1121984"></a>

## UE::Cook::FGeneratorEventMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1908 · function

```
void UE::Cook::FGeneratorEventMessage::Write(FCbWriter & Writer) const
```

AST · строки 1908–1912

```
1910 Операция — Writer << "E" << static_cast<uint8>(Event)
1911 Операция — Writer << "P" << PackageName
```

<a id="sym-1121985"></a>

## UE::Cook::FGeneratorEventMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1914 · function

```
bool UE::Cook::FGeneratorEventMessage::TryRead(FCbObjectView Object)
```

AST · строки 1914–1930

```
1916 Объявляет — bool bOk = true;
1917 Объявляет — FCbFieldView EventField = Object["E"];
1918 Объявляет — uint8 EventInt = EventField.AsUInt8();
1919 Если (!EventField.HasError() && EventInt < static_cast<uint8>(EGeneratorEvent::Num))
1921   Записывает в Event значение static_cast<EGeneratorEvent>(EventInt)
1923 Иначе
1925   Записывает в Event значение EGeneratorEvent::Invalid
1926   Записывает в bOk значение false
1928 Записывает в bOk значение LoadFromCompactBinary(Object["P"], PackageName) & bOk
1929 Возвращает bOk
```

<a id="sym-1121986"></a>

## UE::Cook::FLogMessagesMessageHandler::FLogMessagesMessageHandler

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1936 · function

```
UE::Cook::FLogMessagesMessageHandler::FLogMessagesMessageHandler(ILogHandler & InCOTFSLogHandler)
```

AST · строки 1936–1939

```
1937 Инициализирует — : COTFSLogHandler(InCOTFSLogHandler)
1938 Пустое тело функции.
```

<a id="sym-1121987"></a>

## UE::Cook::FLogMessagesMessageHandler::ClientReportLogMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1941 · function

```
void UE::Cook::FLogMessagesMessageHandler::ClientReportLogMessage(const FReplicatedLogData & LogData)
```

AST · строки 1941–1945

```
1943 Объявляет — FScopeLock QueueScopeLock(&QueueLock);
1944 Вызывает QueuedLogs.Add(LogData)
```

<a id="sym-1121988"></a>

## UE::Cook::FLogMessagesMessageHandler::ClientTick

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1947 · function

```
void UE::Cook::FLogMessagesMessageHandler::ClientTick(FMPCollectorClientTickContext & Context)
```

AST · строки 1947–1962

```
1950 Объявляет — FScopeLock QueueScopeLock(&QueueLock);
1951 Вызывает Swap(QueuedLogs, QueuedLogsBackBuffer)
1953 Если (!QueuedLogsBackBuffer.IsEmpty())
1955   Объявляет — FCbWriter Writer;
1956   Вызывает Writer.BeginObject()
1957   Операция — Writer << "Messages" << QueuedLogsBackBuffer
1958   Вызывает Writer.EndObject()
1959   Вызывает Context.AddMessage(Writer.Save().AsObject())
1960   Вызывает QueuedLogsBackBuffer.Reset()
```

<a id="sym-1121989"></a>

## UE::Cook::FLogMessagesMessageHandler::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1964 · function

```
void UE::Cook::FLogMessagesMessageHandler::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView InMessage)
```

AST · строки 1964–1981

```
1967 Объявляет — TArray<FReplicatedLogData> Messages;
1969 Если (!LoadFromCompactBinary(InMessage["Messages"], Messages))
1971   Вызывает UE_LOGF(LogCook, Error, "FLogMessagesMessageHandler received corrupted message from CookWorker")
1972   Завершает вызов без значения
1975 Объявляет — int32 CookWorkerProfileId = Context.GetProfileId();
1976 Перебор — for (FReplicatedLogData& LogData : Messages)
1978   Вызывает COTFSLogHandler.ReplayLogFromCookWorker(MoveTemp(LogData), CookWorkerProfileId)
1980 Вызывает COTFSLogHandler.ConditionalPruneReplay()
```

<a id="sym-1121990"></a>

## UE::Cook::FHeartbeatMessage::FHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1985 · function

```
UE::Cook::FHeartbeatMessage::FHeartbeatMessage(int32 InHeartbeatNumber)
```

AST · строки 1985–1988

```
1986 Инициализирует — : HeartbeatNumber(InHeartbeatNumber)
1987 Пустое тело функции.
```

<a id="sym-1121991"></a>

## UE::Cook::FHeartbeatMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1990 · function

```
void UE::Cook::FHeartbeatMessage::Write(FCbWriter & Writer) const
```

AST · строки 1990–1993

```
1992 Операция — Writer << "H" << HeartbeatNumber
```

<a id="sym-1121992"></a>

## UE::Cook::FHeartbeatMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 1995 · function

```
bool UE::Cook::FHeartbeatMessage::TryRead(FCbObjectView Object)
```

Возвращает результат LoadFromCompactBinary с аргументами Object["H"], HeartbeatNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1995–1998

```
1997 Возвращает LoadFromCompactBinary(Object["H"], HeartbeatNumber)
```

<a id="sym-1121993"></a>

## UE::Cook::FPackageWriterMPCollector::FPackageWriterMPCollector

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 2000 · function

```
UE::Cook::FPackageWriterMPCollector::FPackageWriterMPCollector(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 2000–2004

```
2001 Инициализирует — : COTFS(InCOTFS)
2002 Пустое тело функции.
```

<a id="sym-1121994"></a>

## UE::Cook::FPackageWriterMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 2006 · function

```
void UE::Cook::FPackageWriterMPCollector::ClientTickPackage(FMPCollectorClientTickPackageContext & Context)
```

AST · строки 2006–2018

```
2008 Перебор — for (const FMPCollectorClientTickPackageContext::FPlatformData& PlatformData : Context.GetPlatformDatas())
2010   Если (PlatformData.CookResults == ECookResult::Invalid)
2012     Переходит к следующей итерации — continue;
2014   Объявляет — ICookedPackageWriter& PackageWriter = COTFS.FindOrCreatePackageWriter(PlatformData.TargetPlatform);
2015   Объявляет — TFuture<FCbObject> ObjectFuture = PackageWriter.WriteMPCookMessageForPackage(Context.GetPackageName());
2016   Вызывает Context.AddAsyncPlatformMessage(PlatformData.TargetPlatform, MoveTemp(ObjectFuture))
```

<a id="sym-1121995"></a>

## UE::Cook::FPackageWriterMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 2020 · function

```
void UE::Cook::FPackageWriterMPCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 2020–2033

```
2022 Объявляет — FName PackageName = Context.GetPackageName();
2023 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
2024 Вызывает check(PackageName.IsValid() && TargetPlatform)
2026 Объявляет — ICookedPackageWriter& PackageWriter = COTFS.FindOrCreatePackageWriter(TargetPlatform);
2027 Если (!PackageWriter.TryReadMPCookMessageForPackage(PackageName, Message))
2029   Вызывает UE_LOGF(LogCook, Error, "CookWorkerServer received invalidly formatted PackageWriter message from CookWorker %d. Ignoring it.", Context.GetProfileId())
```

<a id="sym-1121996"></a>

## UE::Cook::FFileTransferMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 2037 · function

```
void UE::Cook::FFileTransferMessage::Write(FCbWriter & Writer) const
```

AST · строки 2037–2041

```
2039 Операция — Writer << "S" << TempFileName
2040 Операция — Writer << "T" << TargetFileName
```

<a id="sym-1121997"></a>

## UE::Cook::FFileTransferMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.cpp, строка 2043 · function

```
bool UE::Cook::FFileTransferMessage::TryRead(FCbObjectView Object)
```

AST · строки 2043–2049

```
2045 Объявляет — bool bOk = true;
2046 Записывает в bOk значение LoadFromCompactBinary(Object["S"], TempFileName) & bOk
2047 Записывает в bOk значение LoadFromCompactBinary(Object["T"], TargetFileName) & bOk
2048 Возвращает bOk
```

<a id="sym-1121998"></a>

## UE::Cook::FCookWorkerServer::FCookWorkerServer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 64 · prototype

```
UE::Cook::FCookWorkerServer::FCookWorkerServer(FCookDirector & InDirector,int32 InProfileId,FWorkerId InWorkerId)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121906)

<a id="sym-1121999"></a>

## UE::Cook::FCookWorkerServer::~FCookWorkerServer

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 65 · prototype

```
UE::Cook::FCookWorkerServer::~FCookWorkerServer()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121907)

<a id="sym-1122000"></a>

## UE::Cook::FCookWorkerServer::GetProfileId

Source/Editor/UnrealEd/Private/Cooker/CookWorkerServer.h, строка 67 · function

```
int32 UE::Cook::FCookWorkerServer::GetProfileId() const
```

AST · строки 67–67

```
67 Возвращает ProfileId
```

