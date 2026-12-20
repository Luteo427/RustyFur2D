# Записи 1483001–1484000

[По модулям](README.md) · [Предыдущий том](symbols-1483.md) · [Следующий том](symbols-1485.md)

<a id="sym-1483001"></a>

## UNavigationSystemV1::K2_ProjectPointToNavigation

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5450 · function

```
bool UNavigationSystemV1::K2_ProjectPointToNavigation(UObject * WorldContextObject,const FVector & Point,FVector & ProjectedLocation,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass,const FVector QueryExtent)
```

AST · строки 5450–5471

```
5452 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5453 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5455 Записывает в ProjectedLocation значение Point
5456 Объявляет — bool bResult = false;
5458 Если (NavSys)
5460   Объявляет — FNavLocation OutNavLocation;
5461   Объявляет — ANavigationData* UseNavData = NavData ? NavData : NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5462   Если (UseNavData)
5464     Записывает в bResult значение NavSys->ProjectPointToNavigation(Point, OutNavLocation, QueryExtent, NavData , UNavigationQueryFilter::GetQueryFilter(*UseNavData, WorldContextObject, FilterClass))
5466     Записывает в ProjectedLocation значение OutNavLocation.Location
5470 Возвращает bResult
```

<a id="sym-1483002"></a>

## UNavigationSystemV1::K2_GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5473 · function

```
bool UNavigationSystemV1::K2_GetRandomReachablePointInRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 5473–5491

```
5475 Объявляет — FNavLocation RandomPoint(Origin);
5476 Объявляет — bool bResult = false;
5478 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5479 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5480 Если (NavSys)
5482   Объявляет — ANavigationData* UseNavData = NavData ? NavData : NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5483   Если (UseNavData)
5485     Записывает в bResult значение NavSys->GetRandomReachablePointInRadius(Origin, Radius, RandomPoint, UseNavData, UNavigationQueryFilter::GetQueryFilter(*UseNavData, WorldContextObject, FilterClass))
5486     Записывает в RandomLocation значение RandomPoint.Location
5490 Возвращает bResult
```

<a id="sym-1483003"></a>

## UNavigationSystemV1::K2_GetRandomLocationInNavigableRadius

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5493 · function

```
bool UNavigationSystemV1::K2_GetRandomLocationInNavigableRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 5493–5515

```
5495 Объявляет — FNavLocation RandomPoint(Origin);
5496 Объявляет — bool bResult = false;
5497 Записывает в RandomLocation значение Origin
5499 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5500 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5501 Если (NavSys)
5503   Объявляет — ANavigationData* UseNavData = NavData ? NavData : NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5504   Если (UseNavData)
5506     Если (NavSys->GetRandomPointInNavigableRadius(Origin, Radius, RandomPoint, UseNavData, UNavigationQueryFilter::GetQueryFilter(*UseNavData, WorldContextObject, FilterClass)))
5508       Записывает в bResult значение true
5509       Записывает в RandomLocation значение RandomPoint.Location
5514 Возвращает bResult
```

<a id="sym-1483004"></a>

## UNavigationSystemV1::GetPathCost

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5517 · function

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathCost(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,double & OutPathCost,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 5517–5531

```
5519 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5520 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5521 Если (NavSys)
5523   Объявляет — ANavigationData* UseNavData = NavData ? NavData : NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5524   Если (UseNavData)
5526     Возвращает NavSys->GetPathCost(PathStart, PathEnd, OutPathCost, UseNavData, UNavigationQueryFilter::GetQueryFilter(*UseNavData, WorldContextObject, FilterClass))
5530 Возвращает ENavigationQueryResult::Error
```

<a id="sym-1483005"></a>

## UNavigationSystemV1::GetPathLength

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5533 · function

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLength(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,double & OutPathLength,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 5533–5547

```
5535 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5536 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5537 Если (NavSys)
5539   Объявляет — ANavigationData* UseNavData = NavData ? NavData : NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5540   Если (UseNavData)
5542     Возвращает NavSys->GetPathLength(PathStart, PathEnd, OutPathLength, UseNavData, UNavigationQueryFilter::GetQueryFilter(*UseNavData, WorldContextObject, FilterClass))
5546 Возвращает ENavigationQueryResult::Error
```

<a id="sym-1483006"></a>

## UNavigationSystemV1::IsNavigationBeingBuilt

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5549 · function

```
bool UNavigationSystemV1::IsNavigationBeingBuilt(UObject * WorldContextObject)
```

AST · строки 5549–5560

```
5551 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5552 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5554 Если (NavSys && !NavSys->IsNavigationBuildingPermanentlyLocked())
5556   Возвращает NavSys->HasDirtyAreasQueued() || NavSys->IsNavigationBuildInProgress()
5559 Возвращает false
```

<a id="sym-1483007"></a>

## UNavigationSystemV1::IsNavigationBeingBuiltOrLocked

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5562 · function

```
bool UNavigationSystemV1::IsNavigationBeingBuiltOrLocked(UObject * WorldContextObject)
```

AST · строки 5562–5573

```
5564 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
5565 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
5567 Если (NavSys)
5569   Возвращает NavSys->IsNavigationBuildingLocked() || NavSys->HasDirtyAreasQueued() || NavSys->IsNavigationBuildInProgress()
5572 Возвращает false
```

<a id="sym-1483008"></a>

## UNavigationSystemV1::K2_ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5575 · function

```
bool UNavigationSystemV1::K2_ReplaceAreaInOctreeData(const UObject * Object,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea)
```

AST · строки 5575–5589

```
5577 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
5579 Если (Repository == nullptr)
5581   Возвращает false
5584 Если (const FNavigationElementHandle Handle = Repository->GetNavigationElementHandleForUObject(Object))
5586   Возвращает ReplaceAreaInOctreeData(Handle, OldArea, NewArea)
5588 Возвращает false
```

<a id="sym-1483009"></a>

## UNavigationSystemV1::ShouldGeneratorRun

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5594 · function

```
bool UNavigationSystemV1::ShouldGeneratorRun(const FNavDataGenerator * Generator) const
```

AST · строки 5594–5609

```
5596 Если (Generator != nullptr && (IsNavigationSystemStatic() == false))
5598   Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
5600     Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
5601     Если (NavData != nullptr && NavData->GetGenerator() == Generator)
5603       Возвращает true
5608 Возвращает false
```

<a id="sym-1483010"></a>

## UNavigationSystemV1::HandleCycleNavDrawnCommand

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5611 · function

```
bool UNavigationSystemV1::HandleCycleNavDrawnCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 5611–5616

```
5613 Вызывает CycleNavigationDataDrawn()
5615 Возвращает true
```

<a id="sym-1483011"></a>

## UNavigationSystemV1::HandleCountNavMemCommand

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5618 · function

```
bool UNavigationSystemV1::HandleCountNavMemCommand()
```

AST · строки 5618–5636

```
5620 Вызывает UE_LOGF(LogNavigation, Warning, "Logging NavigationSystem memory usage:")
5622 Если (DefaultOctreeController.NavOctree.IsValid())
5624   Вызывает UE_LOGF(LogNavigation, Warning, "NavOctree memory: %llu", DefaultOctreeController.NavOctree->GetSizeBytes())
5627 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
5629   Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
5630   Если (NavData != nullptr)
5632     Вызывает NavData->LogMemUsed()
5635 Возвращает true
```

<a id="sym-1483012"></a>

## FNavigationSystemExec::Exec_Runtime

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5641 · function

```
bool FNavigationSystemExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 5641–5676

```
5643 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(InWorld);
5645 Если (NavSys && NavSys->NavDataSet.Num() > 0)
5647   Если (FParse::Command(&Cmd, TEXT("CYCLENAVDRAWN")))
5649     Вызывает NavSys->HandleCycleNavDrawnCommand( Cmd, Ar )
5651     Возвращает false
5653   Иначе
5653     Если (FParse::Command(&Cmd, TEXT("CountNavMem")))
5655       Вызывает NavSys->HandleCountNavMemCommand()
5656       Возвращает false
5659     Иначе
5659       Если (FParse::Command(&Cmd, TEXT("RebuildNavigation")))
5661         Вызывает NavSys->Build()
5663       Иначе
5663         Если (FParse::Command(&Cmd, TEXT("RedrawNav")) || FParse::Command(&Cmd, TEXT("RedrawNavigation")))
5665           Перебор — for (ANavigationData* NavData : NavSys->NavDataSet)
5667             Если (NavData)
5669               Вызывает NavData->MarkComponentsRenderStateDirty()
5675 Возвращает false
```

<a id="sym-1483013"></a>

## UNavigationSystemV1::CycleNavigationDataDrawn

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5678 · function

```
void UNavigationSystemV1::CycleNavigationDataDrawn()
```

AST · строки 5678–5695

```
5680 Операция — ++CurrentlyDrawnNavDataIndex
5681 Если (CurrentlyDrawnNavDataIndex >= NavDataSet.Num())
5683   Записывает в CurrentlyDrawnNavDataIndex значение INDEX_NONE
5686 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
5688   Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
5689   Если (NavData != nullptr)
5691     Объявляет — const bool bNewEnabledDrawing = (CurrentlyDrawnNavDataIndex == INDEX_NONE) || (NavDataIndex == CurrentlyDrawnNavDataIndex);
5692     Вызывает NavData->SetNavRenderingEnabled(bNewEnabledDrawing)
```

<a id="sym-1483014"></a>

## UNavigationSystemV1::IsNavigationDirty

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5697 · function

```
bool UNavigationSystemV1::IsNavigationDirty() const
```

AST · строки 5697–5721

```
5699 Если (!IsThereAnywhereToBuildNavigation())
5702   Возвращает false
5705 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5706   Если (DefaultDirtyAreasController.HadDirtyAreasReportedWhileAccumulationLocked())
5708     Возвращает true
5712 Цикл — for (int32 NavDataIndex=0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
5714   Если (NavDataSet[NavDataIndex] && NavDataSet[NavDataIndex]->NeedsRebuild())
5716     Возвращает true
5720 Возвращает false
```

<a id="sym-1483015"></a>

## UNavigationSystemV1::CanRebuildDirtyNavigation

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5723 · function

```
bool UNavigationSystemV1::CanRebuildDirtyNavigation() const
```

AST · строки 5723–5742

```
5725 Объявляет — const bool bIsInGame = GetWorld()->IsGameWorld();
5727 Перебор — for (const ANavigationData* NavData : NavDataSet)
5729   Если (NavData)
5731     Объявляет — const bool bIsDirty = NavData->NeedsRebuild();
5732     Объявляет — const bool bCanRebuild = !bIsInGame || NavData->SupportsRuntimeGeneration();
5734     Если (bIsDirty && !bCanRebuild)
5736       Возвращает false
5741 Возвращает true
```

<a id="sym-1483016"></a>

## UNavigationSystemV1::DirtyNavDataPackageOnNavigationGenerationFinished

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5744 · function

```
bool UNavigationSystemV1::DirtyNavDataPackageOnNavigationGenerationFinished() const
```

AST · строки 5744–5747

```
5746 Возвращает bDirtyNavDataPackageOnNavigationGenerationFinished
```

<a id="sym-1483017"></a>

## UNavigationSystemV1::DoesPathIntersectBox

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5749 · function

```
bool UNavigationSystemV1::DoesPathIntersectBox(const FNavigationPath * Path,const FBox & Box,uint32 StartingIndex,FVector * AgentExtent)
```

AST · строки 5749–5752

```
5751 Возвращает Path != nullptr && Path->DoesIntersectBox(Box, StartingIndex, nullptr, AgentExtent)
```

<a id="sym-1483018"></a>

## UNavigationSystemV1::DoesPathIntersectBox

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5754 · function

```
bool UNavigationSystemV1::DoesPathIntersectBox(const FNavigationPath * Path,const FBox & Box,const FVector & AgentLocation,uint32 StartingIndex,FVector * AgentExtent)
```

AST · строки 5754–5757

```
5756 Возвращает Path != nullptr && Path->DoesIntersectBox(Box, AgentLocation, StartingIndex, nullptr, AgentExtent)
```

<a id="sym-1483019"></a>

## UNavigationSystemV1::SetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5759 · function

```
void UNavigationSystemV1::SetMaxSimultaneousTileGenerationJobsCount(int32 MaxNumberOfJobs)
```

AST · строки 5759–5771

```
5761 Ветка препроцессора — #if WITH_RECAST
5762   Перебор — for (auto NavigationData : NavDataSet)
5764     Объявляет — ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavigationData);
5765     Если (RecastNavMesh)
5767       Вызывает RecastNavMesh->SetMaxSimultaneousTileGenerationJobsCount(MaxNumberOfJobs)
```

<a id="sym-1483020"></a>

## UNavigationSystemV1::ResetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5773 · function

```
void UNavigationSystemV1::ResetMaxSimultaneousTileGenerationJobsCount()
```

AST · строки 5773–5786

```
5775 Ветка препроцессора — #if WITH_RECAST
5776   Перебор — for (auto NavigationData : NavDataSet)
5778     Объявляет — ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavigationData);
5779     Если (RecastNavMesh)
5781       Объявляет — const ARecastNavMesh* CDO = RecastNavMesh->GetClass()->GetDefaultObject<ARecastNavMesh>();
5782       Вызывает RecastNavMesh->SetMaxSimultaneousTileGenerationJobsCount(CDO->MaxSimultaneousTileGenerationJobsCount)
```

<a id="sym-1483021"></a>

## UNavigationSystemV1::RegisterNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5792 · function

```
void UNavigationSystemV1::RegisterNavigationInvoker(AActor & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents,ENavigationInvokerPriority Priority)
```

AST · строки 5792–5799

```
5794 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Invoker.GetWorld());
5795 Если (NavSys)
5797   Вызывает NavSys->RegisterInvoker(Invoker, TileGenerationRadius, TileRemovalRadius, Agents, Priority)
```

<a id="sym-1483022"></a>

## UNavigationSystemV1::UnregisterNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5801 · function

```
void UNavigationSystemV1::UnregisterNavigationInvoker(AActor & Invoker)
```

AST · строки 5801–5808

```
5803 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Invoker.GetWorld());
5804 Если (NavSys)
5806   Вызывает NavSys->UnregisterInvoker(Invoker)
```

<a id="sym-1483023"></a>

## UNavigationSystemV1::SetGeometryGatheringMode

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5810 · function

```
void UNavigationSystemV1::SetGeometryGatheringMode(ENavDataGatheringModeConfig NewMode)
```

AST · строки 5810–5817

```
5812 Записывает в DataGatheringMode значение NewMode
5813 Если (DefaultOctreeController.NavOctree.IsValid())
5815   Вызывает DefaultOctreeController.NavOctree->SetDataGatheringMode(DataGatheringMode)
```

<a id="sym-1483024"></a>

## UE::Navigation::Private::LogNavInvokerRegistration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5821 · function

```
void UE::Navigation::Private::LogNavInvokerRegistration(const UNavigationSystemV1 & NavSystem,const FNavigationInvoker & Data)
```

AST · строки 5821–5848

```
5823 Вызывает UE_SUPPRESS(LogNavInvokers, Log, { TStringBuilder<128> InvokerNavData; for (int32 NavDataIndex = 0; NavDataIndex < NavSystem.NavDataSet.Num(); NavDataIndex++) { const ANavigationData* NavData = NavSystem.NavDataSet[NavDataIndex].Get(); if (NavData) { const int32 NavDataSupportedAgentIndex = NavSystem.GetSupportedAgentIndex(NavData); if (Data.SupportedAgents.Contains(NavDataSupportedAgentIndex)) { InvokerNavData.Append(FString::Printf(TEXT("%s "), *NavData->GetName())); } } } const FString RegisterText = FString::Printf(TEXT("Register invoker r: %.0f, r area: %.0f m2, removal r: %.0f, priority: %s, (%s %s) "), Data.GenerationRadius, UE_PI*FMath::Square(Data.GenerationRadius/100.f), Data.RemovalRadius, *UEnum::GetDisplayValueAsText(Data.Priority).ToString(), *Data.GetName(), *InvokerNavData); UE_LOGF(LogNavInvokers, Log, "%ls", *RegisterText); FVector InvokerLocation = FVector::ZeroVector; Data.GetLocation(InvokerLocation); UE_VLOG_CYLINDER(&NavSystem, LogNavInvokers, Log, InvokerLocation, InvokerLocation + FVector(0, 0, 20), Data.GenerationRadius, FColorList::LimeGreen, TEXT("%s"), *RegisterText); UE_VLOG_CYLINDER(&NavSystem, LogNavInvokers, Log, InvokerLocation, InvokerLocation + FVector(0, 0, 20), Data.RemovalRadius, FColorList::IndianRed, TEXT("")); })
```

<a id="sym-1483025"></a>

## UNavigationSystemV1::RegisterInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5851 · function

```
void UNavigationSystemV1::RegisterInvoker(AActor & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents,ENavigationInvokerPriority InPriority)
```

AST · строки 5851–5869

```
5853 Вызывает UE_CVLOG(bGenerateNavigationOnlyAroundNavigationInvokers == false, this, LogNavInvokers, Warning , TEXT("Trying to register %s as invoker, but NavigationSystem is not set up for invoker-centric generation. See GenerateNavigationOnlyAroundNavigationInvokers in NavigationSystem's properties") , *Invoker.GetName())
5857 Записывает в TileGenerationRadius значение FMath::Clamp(TileGenerationRadius, 0.f, BIG_NUMBER)
5858 Записывает в TileRemovalRadius значение FMath::Clamp(TileRemovalRadius, TileGenerationRadius, BIG_NUMBER)
5860 Объявляет — FNavigationInvoker& Data = Invokers.FindOrAdd(&Invoker);
5861 Записывает в Data.Actor значение &Invoker
5862 Записывает в Data.GenerationRadius значение TileGenerationRadius
5863 Записывает в Data.RemovalRadius значение TileRemovalRadius
5864 Записывает в Data.SupportedAgents значение Agents
5865 Вызывает Data.SupportedAgents.MarkInitialized()
5866 Записывает в Data.Priority значение InPriority
5868 Вызывает UE::Navigation::Private::LogNavInvokerRegistration(*this, Data)
```

<a id="sym-1483026"></a>

## UNavigationSystemV1::RegisterInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5871 · function

```
void UNavigationSystemV1::RegisterInvoker(const TWeakInterfacePtr<INavigationInvokerInterface> & Invoker,float TileGenerationRadius,float TileRemovalRadius,const FNavAgentSelector & Agents,ENavigationInvokerPriority InPriority)
```

AST · строки 5871–5890

```
5873 Вызывает UE_CVLOG(bGenerateNavigationOnlyAroundNavigationInvokers == false, this, LogNavInvokers, Warning , TEXT("Trying to register %s as invoker, but NavigationSystem is not set up for invoker-centric generation. See GenerateNavigationOnlyAroundNavigationInvokers in NavigationSystem's properties") , *GetNameSafe(Invoker.GetObject()))
5877 Объявляет — UObject* InvokerObject = Invoker.GetObject();
5878 Если (ensure(InvokerObject != nullptr))
5880   Объявляет — FNavigationInvoker& Data = Invokers.FindOrAdd(InvokerObject);
5881   Записывает в Data.Object значение Invoker
5882   Записывает в Data.GenerationRadius значение TileGenerationRadius
5883   Записывает в Data.RemovalRadius значение TileRemovalRadius
5884   Записывает в Data.SupportedAgents значение Agents
5885   Вызывает Data.SupportedAgents.MarkInitialized()
5886   Записывает в Data.Priority значение InPriority
5888   Вызывает UE::Navigation::Private::LogNavInvokerRegistration(*this, Data)
```

<a id="sym-1483027"></a>

## UNavigationSystemV1::UnregisterInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5892 · function

```
void UNavigationSystemV1::UnregisterInvoker(AActor & Invoker)
```

Передаёт управление UnregisterInvoker_Internal с аргументами Invoker. Сам вызов записан как отдельная инструкция.

AST · строки 5892–5895

```
5894 Вызывает UnregisterInvoker_Internal(Invoker)
```

<a id="sym-1483028"></a>

## UNavigationSystemV1::UnregisterInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5897 · function

```
void UNavigationSystemV1::UnregisterInvoker(const TWeakInterfacePtr<INavigationInvokerInterface> & Invoker)
```

AST · строки 5897–5903

```
5899 Если (const UObject* InvokerObject = Invoker.GetObject())
5901   Вызывает UnregisterInvoker_Internal(*InvokerObject)
```

<a id="sym-1483029"></a>

## UNavigationSystemV1::UnregisterInvoker_Internal

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5905 · function

```
void UNavigationSystemV1::UnregisterInvoker_Internal(const UObject & Invoker)
```

AST · строки 5905–5909

```
5907 Вызывает UE_VLOG(this, LogNavInvokers, Log, TEXT("Removing %s from invokers list"), *Invoker.GetName())
5908 Вызывает Invokers.Remove(&Invoker)
```

<a id="sym-1483030"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5911 · function

```
void UNavigationSystemV1::RegisterToRepositoryDelegates()
```

AST · строки 5911–5937

```
5913 Если (Repository == nullptr)
5915   Завершает вызов без значения
5918 Вызывает Repository->OnCustomNavLinkObjectRegistered.BindWeakLambda(this, [this](INavLinkCustomInterface& CustomLink) { RegisterCustomLink(CustomLink); })
5923 Вызывает Repository->OnCustomNavLinkObjectUnregistered.BindWeakLambda(this, [this](INavLinkCustomInterface& CustomLink) { UnregisterCustomLink(CustomLink); })
5928 Вызывает Repository->OnNavigationElementAddedDelegate.BindWeakLambda(this, [this](const TSharedRef<const FNavigationElement>& Element) { RegisterNavigationElementWithNavOctree(Element, FNavigationOctreeController::OctreeUpdate_Default); })
5933 Вызывает Repository->OnNavigationElementRemovedDelegate.BindWeakLambda(this, [this](const TSharedRef<const FNavigationElement>& Element) { UnregisterNavigationElementWithOctree(Element, FNavigationOctreeController::OctreeUpdate_Default); })
```

<a id="sym-1483031"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac2f02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5919 · function

```
UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac2f02(INavLinkCustomInterface& CustomLink)
```

Лямбда AST · строки 5919–5921

```
5918 Захват лямбды — [this]
5920 Вызывает RegisterCustomLink(CustomLink)
```

<a id="sym-1483032"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3002

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5924 · function

```
UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3002(INavLinkCustomInterface& CustomLink)
```

Лямбда AST · строки 5924–5926

```
5923 Захват лямбды — [this]
5925 Вызывает UnregisterCustomLink(CustomLink)
```

<a id="sym-1483033"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3102

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5929 · function

```
UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3102(const TSharedRef<const FNavigationElement>& Element)
```

Лямбда AST · строки 5929–5931

```
5928 Захват лямбды — [this]
5930 Вызывает RegisterNavigationElementWithNavOctree(Element, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1483034"></a>

## UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3202

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5934 · function

```
UNavigationSystemV1::RegisterToRepositoryDelegates::__anon41b1c7ac3202(const TSharedRef<const FNavigationElement>& Element)
```

Лямбда AST · строки 5934–5936

```
5933 Захват лямбды — [this]
5935 Вызывает UnregisterNavigationElementWithOctree(Element, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1483035"></a>

## UNavigationSystemV1::UnregisterFromRepositoryDelegates

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5939 · function

```
void UNavigationSystemV1::UnregisterFromRepositoryDelegates() const
```

AST · строки 5939–5950

```
5941 Если (Repository == nullptr)
5943   Завершает вызов без значения
5946 Записывает в Repository->OnCustomNavLinkObjectRegistered значение nullptr
5947 Записывает в Repository->OnCustomNavLinkObjectUnregistered значение nullptr
5948 Записывает в Repository->OnNavigationElementAddedDelegate значение nullptr
5949 Записывает в Repository->OnNavigationElementRemovedDelegate значение nullptr
```

<a id="sym-1483036"></a>

## UNavigationSystemV1::UpdateDelayedUnlockeRegistration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5953 · function

```
void UNavigationSystemV1::UpdateDelayedUnlockeRegistration(const TArray<FAssetCompileData> & AssetCompileData)
```

AST · строки 5953–5969

```
5955 Вызывает UE_LOGF(LogNavigation, Verbose, "%s Assests remaining %i.", __FUNCTION__, FAssetCompilingManager::Get().GetNumRemainingAssets())
5958 Если (FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
5961   Объявляет — constexpr float TimeDelay = 2.f;
5962   Вызывает RegisterDelayedUnlock(TimeDelay)
5964 Иначе
5967   Вызывает UnregisterDelayedUnlock()
```

<a id="sym-1483037"></a>

## UNavigationSystemV1::RegisterDelayedUnlock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5971 · function

```
void UNavigationSystemV1::RegisterDelayedUnlock(float DelayInSeconds)
```

AST · строки 5971–6005

```
5973 Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%hs", __FUNCTION__)
5976 Вызывает UnregisterDelayedUnlock()
5981 Записывает в DelayedUnlockHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("UNavigationSystemV1 async loading wait for unlock"), 0.f, [this, FireInTickCount = 16, DelayInSeconds](float DeltaTime) mutable { UE_LOGF(LogNavigation, VeryVerbose, "%s    Time remaining %f.", __FUNCTION__, DelayInSeconds); DelayInSeconds -= DeltaTime; if (--FireInTickCount <= 0 && DelayInSeconds <= 0.f && FAssetCompilingManager::Get().GetNumRemainingAssets() == 0) { UE_LOGF(LogNavigation, Verbose, "%s    Removing functions from OnAssetPostCompileEvent delegate.", __FUNCTION__); FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this); // Cleared initial async load dirty areas and remove AsyncLoadLock UE_LOGF(LogNavigation, Verbose, "%s    Done with assets. Removing ENavigationBuildLock::AsyncLoadLock.", __FUNCTION__); DefaultDirtyAreasController.Reset(); RemoveNavigationBuildLock(ENavigationBuildLock::AsyncLoadLock, ELockRemovalRebuildAction::NoRebuild); return false; // stop ticker } return true; } )
```

<a id="sym-1483038"></a>

## UNavigationSystemV1::RegisterDelayedUnlock::__anon41b1c7ac3302

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5985 · function

```
UNavigationSystemV1::RegisterDelayedUnlock::__anon41b1c7ac3302(float DeltaTime)
```

Лямбда AST · строки 5985–6003

```
5984 Захват лямбды — [this, FireInTickCount = 16, DelayInSeconds]
5986 Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s    Time remaining %f.", __FUNCTION__, DelayInSeconds)
5988 Обновляет DelayInSeconds операцией -= с DeltaTime
5989 Если (--FireInTickCount <= 0 && DelayInSeconds <= 0.f && FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
5991   Вызывает UE_LOGF(LogNavigation, Verbose, "%s    Removing functions from OnAssetPostCompileEvent delegate.", __FUNCTION__)
5992   Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this)
5995   Вызывает UE_LOGF(LogNavigation, Verbose, "%s    Done with assets. Removing ENavigationBuildLock::AsyncLoadLock.", __FUNCTION__)
5996   Вызывает DefaultDirtyAreasController.Reset()
5997   Вызывает RemoveNavigationBuildLock(ENavigationBuildLock::AsyncLoadLock, ELockRemovalRebuildAction::NoRebuild)
5999   Возвращает false
6002 Возвращает true
```

<a id="sym-1483039"></a>

## UNavigationSystemV1::UnregisterDelayedUnlock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6007 · function

```
void UNavigationSystemV1::UnregisterDelayedUnlock()
```

AST · строки 6007–6016

```
6009 Если (DelayedUnlockHandle.IsValid())
6011   Вызывает UE_LOGF(LogNavigation, Verbose, "%s", __FUNCTION__)
6013   Вызывает FTSTicker::RemoveTicker(DelayedUnlockHandle)
6014   Вызывает DelayedUnlockHandle.Reset()
```

<a id="sym-1483040"></a>

## UNavigationSystemV1::UpdateInvokers

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6019 · function

```
void UNavigationSystemV1::UpdateInvokers()
```

AST · строки 6019–6150

```
6021 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_UpdateInvokers)
6023 Объявляет — const UWorld* World = GetWorld();
6024 Объявляет — const double CurrentTime = World->GetTimeSeconds();
6025 Если (CurrentTime >= NextInvokersUpdateTime)
6027   Вызывает InvokerLocations.Reset()
6028   Вызывает InvokersSeedBounds.Reset()
6030   Если (Invokers.Num() > 0)
6032     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NavSys_Clusterize)
6034     Объявляет — const bool bCheckMaximumDistanceFromSeeds = (InvokersMaximumDistanceFromSeed != -1) && World->IsGameWorld();
6035     Объявляет — TArray<FVector, TInlineAllocator<32>> SeedLocations;
6036     Если (bCheckMaximumDistanceFromSeeds)
6038       Вызывает GetInvokerSeedLocations(*World, SeedLocations)
6041       Перебор — for (const FVector SeedLocation : SeedLocations)
6043         Вызывает InvokersSeedBounds.Emplace( FVector(SeedLocation.X-InvokersMaximumDistanceFromSeed, SeedLocation.Y-InvokersMaximumDistanceFromSeed, SeedLocation.Z-InvokersMaximumDistanceFromSeed), FVector(SeedLocation.X+InvokersMaximumDistanceFromSeed, SeedLocation.Y+InvokersMaximumDistanceFromSeed, SeedLocation.Z+InvokersMaximumDistanceFromSeed))
6049     Ветка препроцессора — #if ENABLE_VISUAL_LOG
6050       Объявляет — const double StartTime = FPlatformTime::Seconds();
6053     Вызывает InvokerLocations.Reserve(Invokers.Num())
6055     Цикл — for (auto ItemIterator = Invokers.CreateIterator(); ItemIterator; ++ItemIterator)
6057       Объявляет — FVector InvokerLocation;
6058       Если (!ItemIterator->Value.GetLocation(InvokerLocation))
6060         Вызывает ItemIterator.RemoveCurrent()
6061         Переходит к следующей итерации — continue;
6064       Объявляет — const float GenerationRadius = ItemIterator->Value.GenerationRadius;
6065       Объявляет — bool bKeep = !bCheckMaximumDistanceFromSeeds;
6067       Объявляет — double ClosestDistanceSq = DBL_MAX;
6068       Если (bCheckMaximumDistanceFromSeeds)
6070         Объявляет — const double CheckDistanceSq = FMath::Square(InvokersMaximumDistanceFromSeed + GenerationRadius);
6073         Перебор — for (const FVector SeedLocation : SeedLocations)
6075           Объявляет — const double InvokerDistanceToSeedSq = FVector::DistSquared(SeedLocation, InvokerLocation);
6076           Если (InvokerDistanceToSeedSq <= CheckDistanceSq)
6078             Записывает в bKeep значение true
6079             Выходит из ближайшего цикла или switch — break;
6081           Иначе
6083             Записывает в ClosestDistanceSq значение FMath::Min(InvokerDistanceToSeedSq, ClosestDistanceSq)
6088       Если (bKeep)
6090         Вызывает InvokerLocations.Add(FNavigationInvokerRaw(InvokerLocation, GenerationRadius, ItemIterator->Value.RemovalRadius, ItemIterator->Value.SupportedAgents, ItemIterator->Value.Priority))
6093       Иначе
6095         Вызывает UE_LOGF(LogNavInvokers, Verbose, "Invoker %ls ignored because it's too far from any seed location. Closest seed at %.0f.", *ItemIterator->Value.GetName(), FMath::Sqrt(ClosestDistanceSq))
6100     Ветка препроцессора — #if ENABLE_VISUAL_LOG
6101       Объявляет — const double CachingFinishTime = FPlatformTime::Seconds();
6102       Вызывает UE_VLOG(this, LogNavInvokers, Log, TEXT("Caching time %fms"), (CachingFinishTime - StartTime) * 1000)
6104       Перебор — for (const auto& InvokerData : InvokerLocations)
6106         Вызывает UE_VLOG_CYLINDER(this, LogNavInvokers, Log, InvokerData.Location, InvokerData.Location + FVector(0, 0, 20), InvokerData.RadiusMax, FColorList::Blue, TEXT(""))
6107         Вызывает UE_VLOG_CYLINDER(this, LogNavInvokers, Log, InvokerData.Location, InvokerData.Location + FVector(0, 0, 20), InvokerData.RadiusMin, FColorList::CadetBlue, TEXT("Priority %u"), uint32{EnumToUnderlyingType(InvokerData.Priority)})
6112   Вызывает UpdateNavDataActiveTiles()
6115   Записывает в NextInvokersUpdateTime значение CurrentTime + ActiveTilesUpdateInterval
6118 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6119   Ветка препроцессора — #if CSV_PROFILER_STATS
6120     Если (FCsvProfiler::Get()->IsCapturing())
6122       Объявляет — TArray<int32, TInlineAllocator<8>> InvokerCounts;
6123       Вызывает InvokerCounts.InsertZeroed(0, NavDataSet.Num())
6125       Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); NavDataIndex++)
6127         Объявляет — const ANavigationData* NavData = NavDataSet[NavDataIndex].Get();
6128         Если (NavData)
6130           Объявляет — const int32 NavDataSupportedAgentIndex = GetSupportedAgentIndex(NavData);
6132           Цикл — for (auto ItemIterator = InvokerLocations.CreateIterator(); ItemIterator; ++ItemIterator)
6134             Объявляет — const FNavAgentSelector& InvokerSupportedAgents = ItemIterator->SupportedAgents;
6135             Если (InvokerSupportedAgents.Contains(NavDataSupportedAgentIndex))
6137               Операция — InvokerCounts[NavDataIndex]++
6141           Объявляет — const FString StatName = FString::Printf(TEXT("InvokerCount_%s"), *NavData->GetName());
6142           Вызывает FCsvProfiler::RecordCustomStat(*StatName, CSV_CATEGORY_INDEX(NavInvokers), InvokerCounts[NavDataIndex], ECsvCustomStatOp::Set)
6145         Вызывает FCsvProfiler::RecordCustomStat(TEXT("InvokersFarAway"), CSV_CATEGORY_INDEX(NavInvokers), Invokers.Num() - InvokerLocations.Num(), ECsvCustomStatOp::Set)
```

<a id="sym-1483041"></a>

## UNavigationSystemV1::DebugLogInvokers

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6153 · function

```
void UNavigationSystemV1::DebugLogInvokers(FOutputDevice & OutputDevice) const
```

AST · строки 6153–6166

```
6155 Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("Logging %d Invokers:"), Invokers.Num())
6156 Цикл — for (auto It = Invokers.CreateConstIterator(); It; ++It)
6158   Объявляет — const FNavigationInvoker& Invoker = It.Value();
6159   Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("- %s: Radius[Generation:%s Removal:%s] Agents:%d Priority:%s"), *GetNameSafe(It.Key()), *FString::SanitizeFloat(Invoker.GenerationRadius), *FString::SanitizeFloat(Invoker.RemovalRadius), Invoker.SupportedAgents.GetAgentBits(), *UEnum::GetValueAsString(Invoker.Priority))
```

<a id="sym-1483042"></a>

## UNavigationSystemV1::UpdateNavDataActiveTiles

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6169 · function

```
void UNavigationSystemV1::UpdateNavDataActiveTiles()
```

AST · строки 6169–6180

```
6171 Ветка препроцессора — #if WITH_RECAST
6172   Объявляет — const double UpdateStartTime = FPlatformTime::Seconds();
6173   Цикл — for (TActorIterator<ARecastNavMesh> It(GetWorld()); It; ++It)
6175     Вызывает It->UpdateActiveTiles(InvokerLocations)
6177   Объявляет — const double UpdateEndTime = FPlatformTime::Seconds();
6178   Вызывает UE_VLOG(this, LogNavInvokers, Log, TEXT("Marking tiles to update %fms (%d invokers)"), (UpdateEndTime - UpdateStartTime) * 1000, InvokerLocations.Num())
```

<a id="sym-1483043"></a>

## UNavigationSystemV1::DirtyTilesInBuildBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6182 · function

```
void UNavigationSystemV1::DirtyTilesInBuildBounds()
```

AST · строки 6182–6191

```
6184 Ветка препроцессора — #if WITH_RECAST
6185   Вызывает UE_VLOG(this, LogNavigation, Log, TEXT("SetupTilesFromBuildBounds"))
6186   Цикл — for (TActorIterator<ARecastNavMesh> It(GetWorld()); It; ++It)
6188     Вызывает It->DirtyTilesInBounds(BuildBounds)
```

<a id="sym-1483044"></a>

## UNavigationSystemV1::RegisterNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6193 · function

```
void UNavigationSystemV1::RegisterNavigationInvoker(AActor * Invoker,float TileGenerationRadius,float TileRemovalRadius)
```

AST · строки 6193–6200

```
6195 Если (Invoker != nullptr)
6198   Вызывает RegisterInvoker(*Invoker, TileGenerationRadius, TileRemovalRadius, FNavAgentSelector(), ENavigationInvokerPriority::Default)
```

<a id="sym-1483045"></a>

## UNavigationSystemV1::UnregisterNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6202 · function

```
void UNavigationSystemV1::UnregisterNavigationInvoker(AActor * Invoker)
```

AST · строки 6202–6208

```
6204 Если (Invoker != nullptr)
6206   Вызывает UnregisterInvoker(*Invoker)
```

<a id="sym-1483046"></a>

## UNavigationSystemV1::K2_GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6211 · function

```
bool UNavigationSystemV1::K2_GetRandomPointInNavigableRadius(UObject * WorldContextObject,const FVector & Origin,FVector & RandomLocation,float Radius,ANavigationData * NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

Возвращает результат K2_GetRandomLocationInNavigableRadius с аргументами WorldContextObject, Origin, RandomLocation, Radius, NavData, FilterClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6211–6214

```
6213 Возвращает K2_GetRandomLocationInNavigableRadius(WorldContextObject, Origin, RandomLocation, Radius, NavData, FilterClass)
```

<a id="sym-1483047"></a>

## UNavigationSystemV1::VerifyNavigationRenderingComponents

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6216 · function

```
void UNavigationSystemV1::VerifyNavigationRenderingComponents(const bool bShow)
```

AST · строки 6216–6235

```
6219 Объявляет — ANavigationData* const NavData = GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
6221 Если (NavData && NavData->RenderingComp == nullptr)
6223   Записывает в NavData->RenderingComp значение NavData->ConstructRenderingComponent()
6224   Если (NavData->RenderingComp)
6226     Вызывает NavData->RenderingComp->SetVisibility(bShow)
6227     Вызывает NavData->RenderingComp->RegisterComponent()
6231 Если (NavData == nullptr)
6233   Вызывает UE_LOGF(LogNavigation, Warning, "No NavData found when calling UNavigationSystemV1::VerifyNavigationRenderingComponents()")
```

<a id="sym-1483048"></a>

## UNavigationSystemV1::GetOnScreenMessages

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6238 · function

```
void UNavigationSystemV1::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

AST · строки 6238–6256

```
6241 Ветка препроцессора — #if WITH_EDITOR
6242   Объявляет — const bool bIsNavigationAutoUpdateEnabled = GetIsAutoUpdateEnabled();
6243   Ветка препроцессора — #else
6244     Объявляет — const bool bIsNavigationAutoUpdateEnabled = true;
6249 Если (!UWorld::IsPartitionedWorld(GetWorld()) && IsNavigationDirty() && ((FNavigationSystem::IsEditorRunMode(OperationMode) && !bIsNavigationAutoUpdateEnabled) || !SupportsNavigationGeneration() || !CanRebuildDirtyNavigation()))
6253   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Error , LOCTEXT("NAVMESHERROR", "NAVMESH NEEDS TO BE REBUILT"))
```

<a id="sym-1483049"></a>

## UNavigationSystemV1::GetNavDataForActor

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6259 · function

```
INavigationDataInterface * UNavigationSystemV1::GetNavDataForActor(const AActor & Actor)
```

AST · строки 6259–6275

```
6261 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Actor.GetWorld());
6262 Объявляет — ANavigationData* NavData = nullptr;
6263 Объявляет — const INavAgentInterface* AsNavAgent = CastChecked<INavAgentInterface>(&Actor);
6264 Если (AsNavAgent)
6266   Объявляет — const FNavAgentProperties& AgentProps = AsNavAgent->GetNavAgentPropertiesRef();
6267   Записывает в NavData значение NavSys->GetNavDataForProps(AgentProps, AsNavAgent->GetNavAgentLocation())
6269 Если (NavData == nullptr)
6271   Записывает в NavData значение NavSys->GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
6274 Возвращает NavData
```

<a id="sym-1483050"></a>

## UNavigationSystemV1::GetNavigationBoundsForNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6277 · function

```
int UNavigationSystemV1::GetNavigationBoundsForNavData(const ANavigationData & NavData,TArray<FBox> & OutBounds,ULevel * InLevel) const
```

AST · строки 6277–6296

```
6279 Объявляет — const int InitialBoundsCount = OutBounds.Num();
6280 Вызывает OutBounds.Reserve(InitialBoundsCount + RegisteredNavBounds.Num())
6281 Объявляет — const int32 AgentIndex = GetSupportedAgentIndex(&NavData);
6283 Если (AgentIndex != INDEX_NONE)
6285   Перебор — for (const FNavigationBounds& NavigationBounds : RegisteredNavBounds)
6287     Если ((InLevel == nullptr || NavigationBounds.Level == InLevel) && NavigationBounds.SupportedAgents.Contains(AgentIndex))
6290       Вызывает OutBounds.Add(NavigationBounds.AreaBox)
6295 Возвращает OutBounds.Num() - InitialBoundsCount
```

<a id="sym-1483051"></a>

## UNavigationSystemV1::GetDefaultSupportedAgent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6298 · function

```
const FNavDataConfig & UNavigationSystemV1::GetDefaultSupportedAgent()
```

Границы Ctags · строки 6298–6306

```
6300 Объявляет — static const FNavDataConfig DefaultAgent;
6301 Объявляет — const UNavigationSystemV1* NavSysCDO = GetDefault<UNavigationSystemV1>();
6302 Вызывает check(NavSysCDO)
6303 Возвращает NavSysCDO->SupportedAgents.Num() > 0 ? NavSysCDO->GetDefaultSupportedAgentConfig() : DefaultAgent
```

<a id="sym-1483052"></a>

## UNavigationSystemV1::GetBiggestSupportedAgent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6308 · function

```
const FNavDataConfig & UNavigationSystemV1::GetBiggestSupportedAgent(const UWorld * World)
```

Границы Ctags · строки 6308–6339

```
6310 Объявляет — const UNavigationSystemV1* NavSys = nullptr;
6311 Если (World != nullptr)
6313   Записывает в NavSys значение FNavigationSystem::GetCurrent<UNavigationSystemV1>(World)
6316 Если (NavSys == nullptr)
6319   Записывает в NavSys значение GetDefault<UNavigationSystemV1>()
6321 Вызывает check(NavSys)
6323 Если (NavSys->GetSupportedAgents().IsEmpty())
6325   Объявляет — static const FNavDataConfig DefaultAgent;
6326   Возвращает DefaultAgent
6329 Объявляет — const FNavDataConfig* BiggestAgent = nullptr;
6330 Перебор — for (const FNavDataConfig& Config : NavSys->GetSupportedAgents())
6332   Если (BiggestAgent == nullptr || Config.AgentRadius > BiggestAgent->AgentRadius)
6334     Записывает в BiggestAgent значение &Config
6338 Возвращает *BiggestAgent
```

<a id="sym-1483053"></a>

## UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6342 · function

```
double UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap(const UWorld & World)
```

AST · строки 6342–6362

```
6344 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
6345 Если (NavSys == nullptr)
6348   Записывает в NavSys значение GetDefault<UNavigationSystemV1>()
6350 Вызывает check(NavSys)
6352 Объявляет — double MaxOverlap = 0;
6353 Перебор — for (const ANavigationData* NavData : NavSys->NavDataSet)
6355   Если (NavData)
6357     Записывает в MaxOverlap значение FMath::Max(MaxOverlap, NavData->GetWorldPartitionNavigationDataBuilderOverlap())
6361 Возвращает MaxOverlap
```

<a id="sym-1483054"></a>

## UNavigationSystemV1::GetDefaultSupportedAgentConfig

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6365 · function

```
const FNavDataConfig & UNavigationSystemV1::GetDefaultSupportedAgentConfig() const
```

Границы Ctags · строки 6365–6384

```
6367 Объявляет — static const FNavDataConfig DefaultAgent;
6369 Объявляет — int32 FirstValidIndex = INDEX_NONE;
6370 Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); ++AgentIndex)
6372   Если (SupportedAgentsMask.Contains(AgentIndex))
6374     Если ((DefaultAgentName == NAME_None || SupportedAgents[AgentIndex].Name == DefaultAgentName))
6376       Возвращает SupportedAgents[AgentIndex]
6378     Записывает в FirstValidIndex значение (FirstValidIndex == INDEX_NONE) ? AgentIndex : FirstValidIndex
6383 Возвращает FirstValidIndex != INDEX_NONE ? SupportedAgents[FirstValidIndex] : DefaultAgent
6383 Операция — ;
```

<a id="sym-1483055"></a>

## UNavigationSystemV1::OverrideSupportedAgents

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6386 · function

```
void UNavigationSystemV1::OverrideSupportedAgents(const TArray<FNavDataConfig> & NewSupportedAgents)
```

AST · строки 6386–6411

```
6388 Вызывает UE_CLOGF(bWorldInitDone, LogNavigation, Warning, "Trying to override NavigationSystem\'s SupportedAgents past the World\'s initialization")
6390 Вызывает SupportedAgentsMask.Empty()
6393 Объявляет — const UNavigationSystemV1* NavSysCDO = GetClass()->GetDefaultObject<UNavigationSystemV1>();
6394 Записывает в SupportedAgents значение NavSysCDO->SupportedAgents
6396 Перебор — for (const FNavDataConfig& Agent : NewSupportedAgents)
6398   Цикл — for(int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); AgentIndex++)
6400     Если (SupportedAgents[AgentIndex].IsEquivalent(Agent))
6402       Вызывает SupportedAgentsMask.Set(AgentIndex)
6403       Выходит из ближайшего цикла или switch — break;
6408 Вызывает SupportedAgentsMask.MarkInitialized()
6410 Вызывает ApplySupportedAgentsFilter()
```

<a id="sym-1483056"></a>

## UNavigationSystemV1::ApplySupportedAgentsFilter

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6413 · function

```
void UNavigationSystemV1::ApplySupportedAgentsFilter()
```

AST · строки 6413–6433

```
6416 Объявляет — const UNavigationSystemV1* NavSysCDO = GetClass()->GetDefaultObject<UNavigationSystemV1>();
6417 Записывает в SupportedAgents значение NavSysCDO->SupportedAgents
6419 Если (SupportedAgents.Num() == 0)
6421   Вызывает SupportedAgents.Add(UE::Navigation::Private::GetFallbackNavDataConfig())
6426 Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); AgentIndex++)
6428   Если (SupportedAgentsMask.Contains(AgentIndex) == false)
6430     Вызывает SupportedAgents[AgentIndex].Invalidate()
```

<a id="sym-1483057"></a>

## UNavigationSystemV1::UnregisterUnusedNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6435 · function

```
void UNavigationSystemV1::UnregisterUnusedNavData()
```

AST · строки 6435–6449

```
6437 Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); AgentIndex++)
6439   Если (SupportedAgentsMask.Contains(AgentIndex) == false)
6442     Объявляет — ANavigationData* NavData = GetNavDataForAgentName(SupportedAgents[AgentIndex].Name);
6443     Если (NavData)
6445       Вызывает UnregisterNavData(NavData)
```

<a id="sym-1483058"></a>

## UNavigationSystemV1::SetSupportedAgentsMask

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6451 · function

```
void UNavigationSystemV1::SetSupportedAgentsMask(const FNavAgentSelector & InSupportedAgentsMask)
```

AST · строки 6451–6455

```
6453 Записывает в SupportedAgentsMask значение InSupportedAgentsMask
6454 Вызывает ApplySupportedAgentsFilter()
```

<a id="sym-1483059"></a>

## UNavigationSystemV1::Configure

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6457 · function

```
void UNavigationSystemV1::Configure(const UNavigationSystemConfig & Config)
```

AST · строки 6457–6483

```
6459 Если (Config.DefaultAgentName != NAME_None)
6461   Записывает в DefaultAgentName значение Config.DefaultAgentName
6463 Вызывает SetSupportedAgentsMask(Config.SupportedAgentsMask)
6465 Если (DefaultAgentName == NAME_None)
6467   Если (SupportedAgents.Num() == 1)
6469     Записывает в DefaultAgentName значение SupportedAgents[0].Name
6471   Иначе
6473     Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); ++AgentIndex)
6475       Если (SupportedAgents[AgentIndex].IsValid())
6477         Записывает в DefaultAgentName значение SupportedAgents[AgentIndex].Name
6478         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1483060"></a>

## UNavigationSystemV1::AppendConfig

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6485 · function

```
void UNavigationSystemV1::AppendConfig(const UNavigationSystemConfig & NewConfig)
```

AST · строки 6485–6511

```
6487 Если (NewConfig.SupportedAgentsMask.IsSame(SupportedAgentsMask) == false)
6489   Объявляет — bool bAgentsAdded = false;
6490   Цикл — for (int AgentIndex = 0; AgentIndex < SupportedAgents.Num(); ++AgentIndex)
6492     Если (NewConfig.SupportedAgentsMask.Contains(AgentIndex) == true && SupportedAgentsMask.Contains(AgentIndex) == false)
6495       Вызывает SupportedAgentsMask.Set(AgentIndex)
6496       Записывает в bAgentsAdded значение true
6500   Если (bAgentsAdded)
6502     Вызывает ApplySupportedAgentsFilter()
6506   Если (DefaultAgentName == NAME_None)
6508     Записывает в DefaultAgentName значение NewConfig.DefaultAgentName
```

<a id="sym-1483061"></a>

## UNavigationSystemModuleConfig::UNavigationSystemModuleConfig

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6516 · function

```
UNavigationSystemModuleConfig::UNavigationSystemModuleConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6516–6520

```
6517 Инициализирует — : Super(ObjectInitializer) , bDirtyNavDataPackageOnNavigationGenerationFinished(false)
6519 Пустое тело функции.
```

<a id="sym-1483062"></a>

## UNavigationSystemModuleConfig::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6522 · function

```
void UNavigationSystemModuleConfig::PostInitProperties()
```

AST · строки 6522–6531

```
6524 Вызывает Super::PostInitProperties()
6526 Объявляет — const UNavigationSystemV1* NavSysCDO = GetDefault<UNavigationSystemV1>();
6527 Если (NavSysCDO)
6529   Вызывает UpdateWithNavSysCDO(*NavSysCDO)
```

<a id="sym-1483063"></a>

## UNavigationSystemModuleConfig::UpdateWithNavSysCDO

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6533 · function

```
void UNavigationSystemModuleConfig::UpdateWithNavSysCDO(const UNavigationSystemV1 & NavSysCDO)
```

AST · строки 6533–6546

```
6535 Объявляет — UClass* MyClass = NavigationSystemClass.ResolveClass();
6536 Если (MyClass != nullptr && MyClass->IsChildOf(NavSysCDO.GetClass()))
6541   Записывает в bCreateOnClient значение NavSysCDO.bAllowClientSideNavigation
6542   Записывает в bAutoSpawnMissingNavData значение NavSysCDO.bAutoCreateNavigationData
6543   Записывает в bSpawnNavDataInNavBoundsLevel значение NavSysCDO.bSpawnNavDataInNavBoundsLevel
6544   Записывает в bDirtyNavDataPackageOnNavigationGenerationFinished значение NavSysCDO.bDirtyNavDataPackageOnNavigationGenerationFinished
```

<a id="sym-1483064"></a>

## UNavigationSystemModuleConfig::CreateAndConfigureNavigationSystem

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6548 · function

```
UNavigationSystemBase * UNavigationSystemModuleConfig::CreateAndConfigureNavigationSystem(UWorld & World) const
```

AST · строки 6548–6573

```
6552 Если (bCreateOnClient == false && World.GetNetMode() == NM_Client)
6554   Возвращает nullptr
6557 Объявляет — UNavigationSystemBase* NewNavSys = Super::CreateAndConfigureNavigationSystem(World);
6558 Объявляет — UNavigationSystemV1* NavSysInstance = Cast<UNavigationSystemV1>(NewNavSys);
6559 Вызывает UE_CLOGF(NavSysInstance == nullptr && NewNavSys != nullptr, LogNavigation, Error , "Unable to spawn navigation system instance of class %ls - unable to cast to UNavigationSystemV1" , *NavigationSystemClass.GetAssetName() )
6564 Если (NavSysInstance)
6566   Записывает в NavSysInstance->bAutoCreateNavigationData значение bAutoSpawnMissingNavData
6567   Записывает в NavSysInstance->bSpawnNavDataInNavBoundsLevel значение bSpawnNavDataInNavBoundsLevel
6568   Записывает в NavSysInstance->bDirtyNavDataPackageOnNavigationGenerationFinished значение bDirtyNavDataPackageOnNavigationGenerationFinished
6569   Вызывает NavSysInstance->ConfigureAsStatic(bStrictlyStatic)
6572 Возвращает NavSysInstance
```

<a id="sym-1483065"></a>

## UNavigationSystemModuleConfig::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 6576 · function

```
void UNavigationSystemModuleConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 6576–6605

```
6578 Объявляет — static const FName NAME_NavigationSystemClass = GET_MEMBER_NAME_CHECKED(UNavigationSystemConfig, NavigationSystemClass);
6580 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
6582 Если (PropertyChangedEvent.Property)
6584   Объявляет — FName PropName = PropertyChangedEvent.Property->GetFName();
6585   Если (PropName == NAME_NavigationSystemClass)
6587     Если (NavigationSystemClass.IsValid() == false)
6589       Записывает в NavigationSystemClass значение *GEngine->NavigationSystemClass
6591     Иначе
6593       Вызывает NavigationSystemClass.TryLoad()
6594       Объявляет — TSubclassOf<UNavigationSystemBase> NavSysClass = NavigationSystemClass.ResolveClass();
6595       Объявляет — const UNavigationSystemV1* NavSysCDO = *NavSysClass ? NavSysClass->GetDefaultObject<UNavigationSystemV1>() : (UNavigationSystemV1*)nullptr;
6598       Если (NavSysCDO)
6600         Вызывает UpdateWithNavSysCDO(*NavSysCDO)
```

<a id="sym-1483066"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavSysModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1483067"></a>

## FNavigationSystemModule::StartupModule

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 19 · prototype

```
void FNavigationSystemModule::StartupModule()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483070)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-1483068"></a>

## FNavigationSystemModule::ShutdownModule

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 20 · prototype

```
void FNavigationSystemModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483071)

<a id="sym-1483069"></a>

## IMPLEMENT_MODULE

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FNavigationSystemModule,NavigationSystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1483070"></a>

## FNavigationSystemModule::StartupModule

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 39 · function

```
void FNavigationSystemModule::StartupModule()
```

AST · строки 39–46

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Записывает в OnPreWorldInitializationHandle значение FWorldDelegates::OnPreWorldInitialization.AddStatic(&INavLinkCustomInterface::OnPreWorldInitialization)
44   Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddStatic(&ANavMeshBoundsVolume::OnPostEngineInit)
```

<a id="sym-1483071"></a>

## FNavigationSystemModule::ShutdownModule

Source/Runtime/NavigationSystem/Private/NavigationSystemModule.cpp, строка 48 · function

```
void FNavigationSystemModule::ShutdownModule()
```

AST · строки 48–56

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
54   Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(OnPreWorldInitializationHandle)
```

<a id="sym-1483072"></a>

## __anon42d1b5210111::RawGeometryFall

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 15 · function

```
FVector::FReal __anon42d1b5210111::RawGeometryFall(const AActor * Querier,const FVector & FallStart,const FVector::FReal FallLimit)
```

Границы Ctags · строки 15–38

```
17 Объявляет — FVector::FReal FallDownHeight = 0.;
19 Вызывает UE_VLOG_SEGMENT(Querier, LogNavigation, Log, FallStart, FallStart + FVector(0, 0, -FallLimit) , FColor::Red, TEXT("TerrainTrace"))
22 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(RawGeometryFall), true, Querier);
23 Объявляет — FHitResult Hit;
24 Объявляет — const bool bHit = Querier->GetWorld()->LineTraceSingleByChannel(Hit, FallStart, FallStart + FVector(0., 0., -FallLimit), ECC_WorldStatic, TraceParams);
25 Если (bHit)
27   Вызывает UE_VLOG_LOCATION(Querier, LogNavigation, Log, Hit.Location, 15, FColor::Red, TEXT("%s") , *Hit.HitObjectHandle.GetName())
30   Если (Cast<UStaticMeshComponent>(Hit.Component.Get()))
32     Объявляет — const FVector Loc = Hit.ImpactPoint;
33     Записывает в FallDownHeight значение FallStart.Z - Loc.Z
37 Возвращает FallDownHeight
```

<a id="sym-1483073"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 44 · function

```
void NavigationHelper::GatherCollision(UBodySetup * RigidBody,TNavStatArray<FVector> & OutVertexBuffer,TNavStatArray<int32> & OutIndexBuffer,const FTransform & LocalToWorld,FBox & OutBounds)
```

AST · строки 44–53

```
46 Если (RigidBody == NULL)
48   Завершает вызов без значения
50 Ветка препроцессора — #if WITH_RECAST
51   Вызывает FRecastGeometryExport::ExportRigidBodyGeometry(*RigidBody, OutVertexBuffer, OutIndexBuffer, OutBounds, LocalToWorld)
```

<a id="sym-1483074"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 55 · function

```
void NavigationHelper::GatherCollision(UBodySetup * RigidBody,UNavCollision * NavCollision)
```

AST · строки 55–68

```
57 Если (RigidBody == NULL || NavCollision == NULL)
59   Завершает вызов без значения
61 Ветка препроцессора — #if WITH_RECAST
62   Вызывает FRecastGeometryExport::ExportRigidBodyGeometry(*RigidBody , NavCollision->GetMutableTriMeshCollision().VertexBuffer, NavCollision->GetMutableTriMeshCollision().IndexBuffer , NavCollision->GetMutableConvexCollision().VertexBuffer, NavCollision->GetMutableConvexCollision().IndexBuffer , NavCollision->ConvexShapeIndices , NavCollision->Bounds)
```

<a id="sym-1483075"></a>

## NavigationHelper::GatherCollision

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 70 · function

```
void NavigationHelper::GatherCollision(const FKAggregateGeom & AggGeom,UNavCollision & NavCollision)
```

AST · строки 70–80

```
72 Ветка препроцессора — #if WITH_RECAST
73   Вызывает FRecastGeometryExport::ExportAggregatedGeometry( AggGeom, NavCollision.GetMutableConvexCollision().VertexBuffer, NavCollision.GetMutableConvexCollision().IndexBuffer, NavCollision.ConvexShapeIndices, NavCollision.Bounds)
```

<a id="sym-1483076"></a>

## NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 82 · function

```
NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData(const AActor & InActor)
```

AST · строки 82–86

```
84 Записывает в Actor значение &InActor
85 Записывает в LinkToWorld значение InActor.GetActorTransform()
```

<a id="sym-1483077"></a>

## NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 88 · function

```
NavigationHelper::FNavLinkOwnerData::FNavLinkOwnerData(const USceneComponent & InComponent)
```

AST · строки 88–92

```
90 Записывает в Actor значение InComponent.GetOwner()
91 Записывает в LinkToWorld значение InComponent.GetComponentTransform()
```

<a id="sym-1483078"></a>

## NavigationHelper::DefaultNavLinkProcessorImpl

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 94 · function

```
void NavigationHelper::DefaultNavLinkProcessorImpl(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationLink> & IN NavLinks)
```

Границы Ctags · строки 94–139

```
96 Объявляет — FSimpleLinkNavModifier SimpleLink(NavLinks, OwnerData.LinkToWorld);
99 Цикл — for (int32 LinkIndex = 0; LinkIndex < SimpleLink.Links.Num(); ++LinkIndex)
101   Объявляет — FNavigationLink& Link = SimpleLink.Links[LinkIndex];
104   Если (Link.Direction == ENavLinkDirection::RightToLeft)
106     Вызывает Swap(Link.Left, Link.Right)
109   Если (Link.MaxFallDownLength > 0)
111     Объявляет — const FVector WorldRight = OwnerData.LinkToWorld.TransformPosition(Link.Right);
112     Объявляет — const FVector::FReal FallDownHeight = RawGeometryFall(OwnerData.Actor, WorldRight, Link.MaxFallDownLength);
114     Если (FallDownHeight > 0.)
117       Вызывает UE_VLOG_SEGMENT(OwnerData.Actor, LogNavigation, Log, WorldRight, WorldRight + FVector(0, 0, -FallDownHeight), FColor::Green, TEXT("FallDownHeight %d"), LinkIndex)
119       Обновляет Link.Right.Z операцией -= с FallDownHeight
123   Если (Link.LeftProjectHeight > 0)
125     Объявляет — const FVector WorldLeft = OwnerData.LinkToWorld.TransformPosition(Link.Left);
126     Объявляет — const FVector::FReal FallDownHeight = RawGeometryFall(OwnerData.Actor, WorldLeft, Link.LeftProjectHeight);
128     Если (FallDownHeight > 0.)
131       Вызывает UE_VLOG_SEGMENT(OwnerData.Actor, LogNavigation, Log, WorldLeft, WorldLeft + FVector(0, 0, -FallDownHeight), FColor::Green, TEXT("LeftProjectHeight %d"), LinkIndex)
133       Обновляет Link.Left.Z операцией -= с FallDownHeight
138 Вызывает CompositeModifier->Add(SimpleLink)
```

<a id="sym-1483079"></a>

## NavigationHelper::DefaultNavLinkSegmentProcessorImpl

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 141 · function

```
void NavigationHelper::DefaultNavLinkSegmentProcessorImpl(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

Границы Ctags · строки 141–183

```
143 Объявляет — FSimpleLinkNavModifier SimpleLink(NavLinks, OwnerData.LinkToWorld);
146 Цикл — for (int32 LinkIndex = 0; LinkIndex < SimpleLink.SegmentLinks.Num(); ++LinkIndex)
148   Объявляет — FNavigationSegmentLink& Link = SimpleLink.SegmentLinks[LinkIndex];
151   Если (Link.Direction == ENavLinkDirection::RightToLeft)
153     Вызывает Swap(Link.LeftStart, Link.RightStart)
154     Вызывает Swap(Link.LeftEnd, Link.RightEnd)
157   Если (Link.MaxFallDownLength > 0)
159     Объявляет — const FVector WorldRightStart = OwnerData.LinkToWorld.TransformPosition(Link.RightStart);
160     Объявляет — const FVector WorldRightEnd = OwnerData.LinkToWorld.TransformPosition(Link.RightEnd);
162     Объявляет — const FVector::FReal FallDownHeightStart = RawGeometryFall(OwnerData.Actor, WorldRightStart, Link.MaxFallDownLength);
163     Объявляет — const FVector::FReal FallDownHeightEnd = RawGeometryFall(OwnerData.Actor, WorldRightEnd, Link.MaxFallDownLength);
165     Если (FallDownHeightStart > 0.)
168       Вызывает UE_VLOG_SEGMENT(OwnerData.Actor, LogNavigation, Log, WorldRightStart, WorldRightStart + FVector(0, 0, -FallDownHeightStart), FColor::Green, TEXT("FallDownHeightStart %d"), LinkIndex)
170       Обновляет Link.RightStart.Z операцией -= с FallDownHeightStart
172     Если (FallDownHeightEnd > 0.)
175       Вызывает UE_VLOG_SEGMENT(OwnerData.Actor, LogNavigation, Log, WorldRightEnd, WorldRightEnd + FVector(0, 0, -FallDownHeightEnd), FColor::Green, TEXT("FallDownHeightEnd %d"), LinkIndex)
177       Обновляет Link.RightEnd.Z операцией -= с FallDownHeightEnd
182 Вызывает CompositeModifier->Add(SimpleLink)
```

<a id="sym-1483080"></a>

## NavigationHelper::ProcessNavLinkAndAppend

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 188 · function

```
void NavigationHelper::ProcessNavLinkAndAppend(FCompositeNavModifier * OUT CompositeModifier,const AActor * Actor,const TArray<FNavigationLink> & IN NavLinks)
```

Границы Ctags · строки 188–194

```
190 Если (Actor)
192   Вызывает ProcessNavLinkAndAppend(CompositeModifier, FNavLinkOwnerData(*Actor), NavLinks)
```

<a id="sym-1483081"></a>

## NavigationHelper::ProcessNavLinkAndAppend

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 196 · function

```
void NavigationHelper::ProcessNavLinkAndAppend(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationLink> & IN NavLinks)
```

Границы Ctags · строки 196–205

```
198 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_AdjustingNavLinks)
200 Если (NavLinks.Num())
202   Вызывает check(NavLinkProcessor.IsBound())
203   Вызывает NavLinkProcessor.Execute(CompositeModifier, OwnerData, NavLinks)
```

<a id="sym-1483082"></a>

## NavigationHelper::ProcessNavLinkSegmentAndAppend

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 207 · function

```
void NavigationHelper::ProcessNavLinkSegmentAndAppend(FCompositeNavModifier * OUT CompositeModifier,const AActor * Actor,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

Границы Ctags · строки 207–213

```
209 Если (Actor)
211   Вызывает ProcessNavLinkSegmentAndAppend(CompositeModifier, FNavLinkOwnerData(*Actor), NavLinks)
```

<a id="sym-1483083"></a>

## NavigationHelper::ProcessNavLinkSegmentAndAppend

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 215 · function

```
void NavigationHelper::ProcessNavLinkSegmentAndAppend(FCompositeNavModifier * OUT CompositeModifier,const FNavLinkOwnerData & OwnerData,const TArray<FNavigationSegmentLink> & IN NavLinks)
```

Границы Ctags · строки 215–224

```
217 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_AdjustingNavLinks)
219 Если (NavLinks.Num())
221   Вызывает check(NavLinkSegmentProcessor.IsBound())
222   Вызывает NavLinkSegmentProcessor.Execute(CompositeModifier, OwnerData, NavLinks)
```

<a id="sym-1483084"></a>

## NavigationHelper::SetNavLinkProcessorDelegate

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 226 · function

```
void NavigationHelper::SetNavLinkProcessorDelegate(const FNavLinkProcessorDataDelegate & NewDelegate)
```

AST · строки 226–230

```
228 Вызывает check(NewDelegate.IsBound())
229 Записывает в NavLinkProcessor значение NewDelegate
```

<a id="sym-1483085"></a>

## NavigationHelper::SetNavLinkSegmentProcessorDelegate

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 232 · function

```
void NavigationHelper::SetNavLinkSegmentProcessorDelegate(const FNavLinkSegmentProcessorDataDelegate & NewDelegate)
```

AST · строки 232–236

```
234 Вызывает check(NewDelegate.IsBound())
235 Записывает в NavLinkSegmentProcessor значение NewDelegate
```

<a id="sym-1483086"></a>

## NavigationHelper::IsBodyNavigationRelevant

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 238 · function

```
bool NavigationHelper::IsBodyNavigationRelevant(const UBodySetup & BodySetup)
```

AST · строки 238–248

```
240 Объявляет — const bool bBodyHasGeometry = (BodySetup.AggGeom.GetElementCount() > 0 || BodySetup.TriMeshGeometries.Num() > 0);
243 Возвращает bBodyHasGeometry // AND blocks any of Navigation-relevant && (BodySetup.DefaultInstance.GetResponseToChannel(ECC_Pawn) == ECR_Block || BodySetup.DefaultInstance.GetResponseToChannel(ECC_Vehicle) == ECR_Block) // AND has full colliding capabilities && BodySetup.DefaultInstance.GetCollisionEnabled() == ECollisionEnabled::QueryAndPhysics
```

<a id="sym-1483087"></a>

## UNavigationPathGenerator::UNavigationPathGenerator

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 256 · function

```
UNavigationPathGenerator::UNavigationPathGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 256–259

```
257 Инициализирует — : Super(ObjectInitializer)
258 Пустое тело функции.
```

<a id="sym-1483088"></a>

## UNavLinkHostInterface::UNavLinkHostInterface

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 263 · function

```
UNavLinkHostInterface::UNavLinkHostInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 263–266

```
264 Инициализирует — : Super(ObjectInitializer)
265 Пустое тело функции.
```

<a id="sym-1483089"></a>

## UNavLinkCustomInterface::UNavLinkCustomInterface

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 268 · function

```
UNavLinkCustomInterface::UNavLinkCustomInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 268–271

```
269 Инициализирует — : Super(ObjectInitializer)
270 Пустое тело функции.
```

<a id="sym-1483090"></a>

## INavLinkCustomInterface::GetLinkOwner

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 273 · function

```
UObject * INavLinkCustomInterface::GetLinkOwner() const
```

AST · строки 273–276

```
275 Возвращает Cast<UObject>((INavLinkCustomInterface*)this)
```

<a id="sym-1483091"></a>

## INavLinkCustomInterface::GetUniqueId

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 278 · function

```
uint32 INavLinkCustomInterface::GetUniqueId()
```

AST с фрагментами · строки 278–284

```
280 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogNavLink, VeryVerbose, "%s id: %u.", __FUNCTION__, NextUniqueId);
282 Возвращает NextUniqueId++
283 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1483092"></a>

## INavLinkCustomInterface::UpdateUniqueId

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 286 · function

```
void INavLinkCustomInterface::UpdateUniqueId(FNavLinkId AlreadyUsedId)
```

AST с фрагментами · строки 286–299

```
289 Если (AlreadyUsedId.IsLegacyId())
291   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_CLOGF(AlreadyUsedId.GetId() + 1 > NextUniqueId, LogNavLink, VeryVerbose, "%s, updating NextUniqueId to: %llu.", __FUNCTION__, AlreadyUsedId.GetId() + 1)
293   Объявляет — const uint64 NextId = FMath::Max((uint64)NextUniqueId, AlreadyUsedId.GetId() + 1);
294   Вызывает ensureMsgf(NextId <= TNumericLimits<uint32>::Max(), TEXT("Overflowing uint32 using legacy nav link id system!"))
296   Записывает в NextUniqueId значение (uint32)NextId
297   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1483093"></a>

## INavLinkCustomInterface::GetModifier

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 301 · function

```
FNavigationLink INavLinkCustomInterface::GetModifier(const INavLinkCustomInterface * CustomNavLink)
```

AST · строки 301–313

```
303 Объявляет — FNavigationLink LinkMod;
304 Вызывает LinkMod.SetAreaClass(CustomNavLink->GetLinkAreaClass())
305 Записывает в LinkMod.NavLinkId значение CustomNavLink->GetId()
307 Объявляет — ENavLinkDirection::Type LinkDirection = ENavLinkDirection::BothWays;
308 Вызывает CustomNavLink->GetLinkData(LinkMod.Left, LinkMod.Right, LinkDirection)
309 Вызывает CustomNavLink->GetSupportedAgents(LinkMod.SupportedAgents)
310 Записывает в LinkMod.Direction значение LinkDirection
312 Возвращает LinkMod
```

<a id="sym-1483094"></a>

## INavLinkCustomInterface::OnPreWorldInitialization

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 315 · function

```
void INavLinkCustomInterface::OnPreWorldInitialization(UWorld * World,const FWorldInitializationValues IVS)
```

AST с фрагментами · строки 315–320

```
317 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ResetUniqueId();
319 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1483095"></a>

## INavLinkCustomInterface::ResetUniqueId

Source/Runtime/NavigationSystem/Private/NavigationSystemTypes.cpp, строка 322 · function

```
void INavLinkCustomInterface::ResetUniqueId()
```

AST с фрагментами · строки 322–328

```
324 Вызывает UE_LOGF(LogNavLink, VeryVerbose, "Reset navlink id.")
325 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NextUniqueId = 1;
327 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1483096"></a>

## FNavTestTickHelper::Tick

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 19 · function

```
void FNavTestTickHelper::Tick(float DeltaTime)
```

AST · строки 19–27

```
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (Owner.IsValid())
24     Вызывает Owner->TickMe()
```

<a id="sym-1483097"></a>

## FNavTestTickHelper::GetStatId

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 29 · function

```
TStatId FNavTestTickHelper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNavTestTickHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNavTestTickHelper, STATGROUP_Tickables)
```

<a id="sym-1483098"></a>

## ANavigationTestingActor::ANavigationTestingActor

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 34 · function

```
ANavigationTestingActor::ANavigationTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–81

```
34 Инициализирует — : Super(ObjectInitializer)
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Записывает в EdRenderComp значение CreateDefaultSubobject<UNavTestRenderingComponent>(TEXT("EdRenderComp"))
39   Ветка препроцессора — #if WITH_RECAST
40     Записывает в TickHelper значение NULL
44 Записывает в bIsEditorOnlyActor значение true
45 Записывает в NavAgentProps.AgentRadius значение 34.f
46 Записывает в NavAgentProps.AgentHeight значение 144.f
47 Записывает в CostLimitFactor значение FLT_MAX
48 Записывает в MinimumCostLimit значение 0.f
49 Записывает в ShowStepIndex значение -1
50 Записывает в bShowNodePool значение true
51 Записывает в bShowBestPath значение true
52 Записывает в bShowDiffWithPreviousStep значение false
53 Записывает в bShouldBeVisibleInGame значение false
54 Записывает в TextCanvasOffset значение FVector2D::ZeroVector
55 Записывает в bGatherDetailedInfo значение true
56 Записывает в bDrawDistanceToWall значение false
57 Записывает в ClosestWallLocation значение FNavigationSystem::InvalidLocation
58 Записывает в RaycastHitLocation значение FNavigationSystem::InvalidLocation
59 Записывает в bNavDataIsReadyInRadius значение false
60 Записывает в bNavDataIsReadyToQueryTargetActor значение false
61 Записывает в bRaycastToQueryTargetActorResult значение false
62 Записывает в bRaycastToQueryTargetEndsInCorridor значение false
63 Записывает в OffsetFromCornersDistance значение 0.f
65 Записывает в QueryingExtent значение FVector(DEFAULT_NAV_QUERY_EXTENT_HORIZONTAL, DEFAULT_NAV_QUERY_EXTENT_HORIZONTAL, DEFAULT_NAV_QUERY_EXTENT_VERTICAL)
66 Записывает в bRequireNavigableEndLocation значение true
68 Записывает в CapsuleComponent значение CreateDefaultSubobject<UCapsuleComponent>(TEXT("CollisionCylinder"))
69 Вызывает CapsuleComponent->InitCapsuleSize(NavAgentProps.AgentRadius, NavAgentProps.AgentHeight / 2)
70 Вызывает CapsuleComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
71 Записывает в CapsuleComponent->CanCharacterStepUpOn значение ECB_No
72 Вызывает CapsuleComponent->SetShouldUpdatePhysicsVolume(true)
73 Вызывает CapsuleComponent->SetCanEverAffectNavigation(false)
75 Записывает в RootComponent значение CapsuleComponent
77 Записывает в InvokerComponent значение CreateDefaultSubobject<UNavigationInvokerComponent>(TEXT("InvokerComponent"))
78 Записывает в InvokerComponent->bAutoActivate значение bActAsNavigationInvoker
80 Записывает в PathObserver значение FNavigationPath::FPathObserverDelegate::FDelegate::CreateUObject(this, &ANavigationTestingActor::OnPathEvent)
```

<a id="sym-1483099"></a>

## ANavigationTestingActor::~ANavigationTestingActor

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 83 · function

```
ANavigationTestingActor::~ANavigationTestingActor()
```

AST · строки 83–88

```
85 Ветка препроцессора — #if WITH_RECAST && WITH_EDITORONLY_DATA
86   Операция — delete TickHelper
```

<a id="sym-1483100"></a>

## ANavigationTestingActor::BeginDestroy

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 90 · function

```
void ANavigationTestingActor::BeginDestroy()
```

AST · строки 90–106

```
92 Вызывает LastPath.Reset()
93 Если (OtherActor && OtherActor->OtherActor == this)
95   Записывает в OtherActor->OtherActor значение NULL
96   Вызывает OtherActor->LastPath.Reset()
98 Если (QueryTargetActor)
100   Если (USceneComponent* RootComp = QueryTargetActor->GetRootComponent())
102     Вызывает RootComp->TransformUpdated.RemoveAll(this)
105 Вызывает Super::BeginDestroy()
```

<a id="sym-1483101"></a>

## ANavigationTestingActor::PreEditChange

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 109 · function

```
void ANavigationTestingActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 109–137

```
111 Объявляет — static const FName NAME_OtherActor = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, OtherActor);
112 Объявляет — static const FName NAME_QueryTargetActor = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, QueryTargetActor);
114 Если (PropertyThatWillChange)
116   Объявляет — const FName ChangedPropName = PropertyThatWillChange->GetFName();
117   Если (ChangedPropName == NAME_OtherActor && OtherActor && OtherActor->OtherActor == this)
119     Записывает в OtherActor->OtherActor значение NULL
120     Вызывает OtherActor->LastPath.Reset()
121     Вызывает LastPath.Reset()
122     Ветка препроцессора — #if WITH_EDITORONLY_DATA
123       Вызывает OtherActor->EdRenderComp->MarkRenderStateDirty()
124       Вызывает EdRenderComp->MarkRenderStateDirty()
127   Иначе
127     Если (ChangedPropName == NAME_QueryTargetActor && QueryTargetActor)
129       Если (USceneComponent* RootComp = QueryTargetActor->GetRootComponent())
131         Вызывает RootComp->TransformUpdated.RemoveAll(this)
136 Вызывает Super::PreEditChange(PropertyThatWillChange)
```

<a id="sym-1483102"></a>

## ANavigationTestingActor::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 139 · function

```
void ANavigationTestingActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 139–262

```
141 Объявляет — static const FName NAME_ShouldBeVisibleInGame = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, bShouldBeVisibleInGame);
142 Объявляет — static const FName NAME_OtherActor = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, OtherActor);
143 Объявляет — static const FName NAME_QueryTargetActor = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, QueryTargetActor);
144 Объявляет — static const FName NAME_IsSearchStart = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, bSearchStart);
145 Объявляет — static const FName NAME_InvokerComponent = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, InvokerComponent);
146 Объявляет — static const FName NAME_FilterClass = GET_MEMBER_NAME_CHECKED(ANavigationTestingActor, FilterClass);
148 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
150 Если (PropertyChangedEvent.Property)
152   Объявляет — const FName ChangedPropName = PropertyChangedEvent.Property->GetFName();
153   Объявляет — const FName ChangedCategory = FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property);
155   Если (ChangedPropName == GET_MEMBER_NAME_CHECKED(FNavAgentProperties,AgentRadius) || ChangedPropName == GET_MEMBER_NAME_CHECKED(FNavAgentProperties,AgentHeight) || ChangedPropName == GET_MEMBER_NAME_CHECKED(FNavAgentProperties,PreferredNavData))
159     Записывает в MyNavData значение NULL
160     Вызывает UpdateNavData()
162     Вызывает CapsuleComponent->SetCapsuleSize(NavAgentProps.AgentRadius, NavAgentProps.AgentHeight/2)
164   Иначе
164     Если (ChangedPropName == GET_MEMBER_NAME_CHECKED(ANavigationTestingActor,QueryingExtent))
166       Вызывает UpdateNavData()
168       Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
169       Если (NavSys)
171         Объявляет — FNavLocation NavLoc;
172         Записывает в bProjectedLocationValid значение NavSys->ProjectPointToNavigation(GetActorLocation(), NavLoc, QueryingExtent, MyNavData)
173         Записывает в ProjectedLocation значение NavLoc.Location
176     Иначе
176       Если (ChangedPropName == NAME_ShouldBeVisibleInGame)
178         Вызывает SetHidden(!bShouldBeVisibleInGame)
180       Иначе
180         Если (ChangedCategory == TEXT("Debug"))
182           Ветка препроцессора — #if WITH_EDITORONLY_DATA
183             Вызывает EdRenderComp->MarkRenderStateDirty()
186         Иначе
186           Если (ChangedCategory == TEXT("Query"))
188             Если (ChangedPropName == NAME_QueryTargetActor && QueryTargetActor)
190               Если (USceneComponent* RootComp = QueryTargetActor->GetRootComponent())
192                 Вызывает RootComp->TransformUpdated.AddUObject(this, &ANavigationTestingActor::OnQueryTargetActorTransformUpdated)
196             Вызывает UpdateLocalQueries()
197             Вызывает UpdateTargetActorQueries()
199             Если (ChangedPropName == NAME_FilterClass)
201               Вызывает UpdatePathfinding()
204           Иначе
204             Если (ChangedCategory == TEXT("Pathfinding"))
206               Если (ChangedPropName == NAME_OtherActor)
208                 Если (OtherActor != NULL)
210                   Объявляет — ANavigationTestingActor* OtherActorsOldOtherActor = OtherActor->OtherActor;
212                   Записывает в OtherActor->OtherActor значение this
213                   Записывает в bSearchStart значение !OtherActor->bSearchStart
215                   Ветка препроцессора — #if WITH_EDITORONLY_DATA
216                     Если (bSearchStart)
218                       Вызывает OtherActor->EdRenderComp->MarkRenderStateDirty()
220                     Иначе
222                       Вызывает EdRenderComp->MarkRenderStateDirty()
226                   Если (OtherActorsOldOtherActor)
228                     Записывает в OtherActorsOldOtherActor->OtherActor значение NULL
229                     Вызывает OtherActorsOldOtherActor->LastPath.Reset()
230                     Ветка препроцессора — #if WITH_EDITORONLY_DATA
231                       Вызывает OtherActorsOldOtherActor->EdRenderComp->MarkRenderStateDirty()
236               Иначе
236                 Если (ChangedPropName == NAME_IsSearchStart)
238                   Если (OtherActor != NULL)
240                     Записывает в OtherActor->bSearchStart значение !bSearchStart
241                     Вызывает OtherActor->LastPath.Reset()
242                     Если (OtherActor->EdRenderComp)
244                       Вызывает OtherActor->EdRenderComp->MarkRenderStateDirty()
248                   Вызывает LastPath.Reset()
249                   Если (EdRenderComp)
251                     Вызывает EdRenderComp->MarkRenderStateDirty()
255               Вызывает UpdatePathfinding()
257             Иначе
257               Если (NAME_InvokerComponent == ChangedPropName)
259                 Вызывает InvokerComponent->SetActive(bActAsNavigationInvoker)
```

<a id="sym-1483103"></a>

## ANavigationTestingActor::PostEditMove

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 264 · function

```
void ANavigationTestingActor::PostEditMove(bool bFinished)
```

AST · строки 264–284

```
266 Вызывает Super::PostEditMove(bFinished)
269 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
270 Если (NavSys)
272   Объявляет — FNavLocation NavLoc;
273   Записывает в bProjectedLocationValid значение NavSys->ProjectPointToNavigation(GetActorLocation(), NavLoc, QueryingExtent, MyNavData)
274   Записывает в ProjectedLocation значение NavLoc.Location
276   Если (bSearchStart || (OtherActor != NULL && OtherActor->bSearchStart))
278     Вызывает UpdatePathfinding()
281   Вызывает UpdateLocalQueries()
282   Вызывает UpdateTargetActorQueries()
```

<a id="sym-1483104"></a>

## ANavigationTestingActor::PostLoad

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 286 · function

```
void ANavigationTestingActor::PostLoad()
```

AST · строки 286–309

```
288 Вызывает Super::PostLoad()
290 Записывает в InvokerComponent->bAutoActivate значение bActAsNavigationInvoker
292 Если (QueryTargetActor)
294   Если (USceneComponent* RootComp = QueryTargetActor->GetRootComponent())
296     Вызывает RootComp->TransformUpdated.AddUObject(this, &ANavigationTestingActor::OnQueryTargetActorTransformUpdated)
300 Ветка препроцессора — #if WITH_RECAST && WITH_EDITORONLY_DATA
301   Если (GIsEditor)
303     Записывает в TickHelper значение new FNavTestTickHelper()
304     Записывает в TickHelper->Owner значение this
308 Вызывает SetHidden(!bShouldBeVisibleInGame)
```

<a id="sym-1483105"></a>

## ANavigationTestingActor::TickMe

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 311 · function

```
void ANavigationTestingActor::TickMe()
```

AST · строки 311–323

```
313 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
314 Если (NavSys && !NavSys->IsNavigationBuildInProgress())
316   Ветка препроцессора — #if WITH_RECAST && WITH_EDITORONLY_DATA
317     Операция — delete TickHelper
318     Записывает в TickHelper значение NULL
321   Вызывает UpdatePathfinding()
```

<a id="sym-1483106"></a>

## ANavigationTestingActor::GetNavAgentLocation

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 327 · function

```
FVector ANavigationTestingActor::GetNavAgentLocation() const
```

Возвращает результат GetActorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает GetActorLocation()
```

<a id="sym-1483107"></a>

## ANavigationTestingActor::UpdateNavData

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 332 · function

```
void ANavigationTestingActor::UpdateNavData()
```

AST · строки 332–342

```
334 Если (!MyNavData && GetWorld() && GetWorld()->GetNavigationSystem())
336   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
337   Если (NavSys)
339     Записывает в MyNavData значение NavSys->GetNavDataForProps(NavAgentProps, GetActorLocation())
```

<a id="sym-1483108"></a>

## ANavigationTestingActor::UpdatePathfinding

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 344 · function

```
void ANavigationTestingActor::UpdatePathfinding()
```

AST · строки 344–410

```
346 Записывает в PathfindingTime значение 0.0f
347 Записывает в PathCost значение 0.
348 Записывает в bPathSearchOutOfNodes значение false
349 Записывает в bPathIsPartial значение false
350 Записывает в bPathExist значение false
351 Вызывает LastPath.Reset()
352 Записывает в PathfindingSteps значение 0
353 Ветка препроцессора — #if WITH_RECAST && WITH_EDITORONLY_DATA
354   Вызывает DebugSteps.Reset()
356 Вызывает UpdateNavData()
358 Если (bSearchStart == false && (OtherActor == NULL || OtherActor->bSearchStart == false))
360   Ветка препроцессора — #if WITH_EDITORONLY_DATA
361     Если (EdRenderComp)
363       Вызывает EdRenderComp->MarkRenderStateDirty()
366   Завершает вызов без значения
369 Если (OtherActor == NULL)
371   Объявляет — ANavigationTestingActor* AlternativeOtherActor = NULL;
373   Цикл — for (TActorIterator<ANavigationTestingActor> It(GetWorld()); It; ++It)
375     Объявляет — ANavigationTestingActor* TestActor = *It;
376     Если (TestActor && TestActor != this)
378       Если ( TestActor->OtherActor == this )
380         Записывает в OtherActor значение TestActor
381         Выходит из ближайшего цикла или switch — break;
384       Иначе
384         Если (bSearchStart && TestActor->OtherActor == NULL)
386           Записывает в AlternativeOtherActor значение TestActor
392   Если (OtherActor == NULL && AlternativeOtherActor != NULL)
394     Записывает в OtherActor значение AlternativeOtherActor
395     Записывает в AlternativeOtherActor->OtherActor значение this
399 Если (OtherActor)
401   Если (bSearchStart)
403     Вызывает SearchPathTo(OtherActor)
405   Иначе
405     Если (OtherActor)
407       Вызывает OtherActor->SearchPathTo(this)
```

<a id="sym-1483109"></a>

## ANavigationTestingActor::UpdateLocalQueries

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 412 · function

```
void ANavigationTestingActor::UpdateLocalQueries()
```

AST · строки 412–422

```
414 Если (bDrawDistanceToWall)
416   Записывает в ClosestWallLocation значение FindClosestWallLocation()
418 Если (bDrawIfNavDataIsReadyInRadius)
420   Записывает в bNavDataIsReadyInRadius значение CheckIfNavDataIsReadyInRadius()
```

<a id="sym-1483110"></a>

## ANavigationTestingActor::UpdateTargetActorQueries

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 424 · function

```
void ANavigationTestingActor::UpdateTargetActorQueries()
```

AST · строки 424–434

```
426 Если (bDrawIfNavDataIsReadyToQueryTargetActor)
428   Записывает в bNavDataIsReadyToQueryTargetActor значение CheckIfNavDataIsReadyToActor(QueryTargetActor)
430 Если (bDrawRaycastToQueryTargetActor)
432   Записывает в bRaycastToQueryTargetActorResult значение CheckRaycastToActor(QueryTargetActor, RaycastHitLocation, bRaycastToQueryTargetEndsInCorridor)
```

<a id="sym-1483111"></a>

## ANavigationTestingActor::FindClosestWallLocation

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 436 · function

```
FVector ANavigationTestingActor::FindClosestWallLocation() const
```

AST · строки 436–456

```
438 Ветка препроцессора — #if WITH_EDITORONLY_DATA
439   Если (EdRenderComp)
441     Вызывает EdRenderComp->MarkRenderStateDirty()
445 Ветка препроцессора — #if WITH_RECAST
446   Объявляет — ARecastNavMesh* AsRecastNavMesh = Cast<ARecastNavMesh>(MyNavData);
447   Если (AsRecastNavMesh)
449     Объявляет — FVector TmpOutLocation = FNavigationSystem::InvalidLocation;
450     Вызывает AsRecastNavMesh->FindDistanceToWall(GetActorLocation(), UNavigationQueryFilter::GetQueryFilter(*MyNavData, this, FilterClass), FLT_MAX, &TmpOutLocation)
451     Возвращает TmpOutLocation
455 Возвращает FNavigationSystem::InvalidLocation
```

<a id="sym-1483112"></a>

## ANavigationTestingActor::CheckIfNavDataIsReadyInRadius

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 458 · function

```
bool ANavigationTestingActor::CheckIfNavDataIsReadyInRadius()
```

AST · строки 458–477

```
460 Ветка препроцессора — #if WITH_EDITORONLY_DATA
461   Если (EdRenderComp)
463     Вызывает EdRenderComp->MarkRenderStateDirty()
467 Ветка препроцессора — #if WITH_RECAST
468   Вызывает UpdateNavData()
469   Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(MyNavData);
470   Если (RecastNavMesh)
472     Возвращает RecastNavMesh->HasCompleteDataInRadius(GetActorLocation(), RadiusUsedToValidateNavData)
476 Возвращает false
```

<a id="sym-1483113"></a>

## ANavigationTestingActor::CheckIfNavDataIsReadyToActor

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 479 · function

```
bool ANavigationTestingActor::CheckIfNavDataIsReadyToActor(const AActor * TargetActor)
```

AST · строки 479–498

```
481 Ветка препроцессора — #if WITH_EDITORONLY_DATA
482   Если (EdRenderComp)
484     Вызывает EdRenderComp->MarkRenderStateDirty()
488 Ветка препроцессора — #if WITH_RECAST
489   Вызывает UpdateNavData()
490   Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(MyNavData);
491   Если (RecastNavMesh && TargetActor)
493     Возвращает RecastNavMesh->HasCompleteDataAroundSegment(GetActorLocation(), TargetActor->GetActorLocation(), RadiusUsedToValidateNavData)
497 Возвращает false
```

<a id="sym-1483114"></a>

## ANavigationTestingActor::CheckRaycastToActor

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 500 · function

```
bool ANavigationTestingActor::CheckRaycastToActor(const AActor * TargetActor,FVector & OutHitLocation,bool & bOutIsRaycastEndInCorridor)
```

AST · строки 500–521

```
502 Записывает в OutHitLocation значение FNavigationSystem::InvalidLocation
503 Ветка препроцессора — #if WITH_EDITORONLY_DATA
504   Если (EdRenderComp)
506     Вызывает EdRenderComp->MarkRenderStateDirty()
510 Вызывает UpdateNavData()
511 Если (MyNavData && TargetActor)
513   Объявляет — FSharedConstNavQueryFilter Filter = UNavigationQueryFilter::GetQueryFilter(*MyNavData, this, FilterClass);
514   Объявляет — FNavigationRaycastAdditionalResults AdditionalResults;
515   Объявляет — const bool bDidHit = MyNavData->Raycast(GetActorLocation(), TargetActor->GetActorLocation(), OutHitLocation, &AdditionalResults, Filter, this);
516   Записывает в bOutIsRaycastEndInCorridor значение AdditionalResults.bIsRayEndInCorridor
517   Возвращает bDidHit
520 Возвращает false
```

<a id="sym-1483115"></a>

## ANavigationTestingActor::OnQueryTargetActorTransformUpdated

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 523 · function

```
void ANavigationTestingActor::OnQueryTargetActorTransformUpdated(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

Передаёт управление UpdateTargetActorQueries без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает UpdateTargetActorQueries()
```

<a id="sym-1483116"></a>

## ANavigationTestingActor::SearchPathTo

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 528 · function

```
void ANavigationTestingActor::SearchPathTo(ANavigationTestingActor * Goal)
```

AST · строки 528–607

```
530 Ветка препроцессора — #if WITH_EDITORONLY_DATA
531   Если (EdRenderComp)
533     Вызывает EdRenderComp->MarkRenderStateDirty()
537 Если (Goal == NULL)
539   Завершает вызов без значения
542 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
543 Если (NavSys == nullptr)
545   Завершает вызов без значения
547 Объявляет — ANavigationData* NavData = Cast<ANavigationData>(NavSys->GetNavDataForActor(*this));
548 Если (NavData == nullptr)
550   Завершает вызов без значения
553 Объявляет — const double StartTime = FPlatformTime::Seconds();
555 Объявляет — FPathFindingQuery Query = BuildPathFindingQuery(Goal);
557 Объявляет — FSharedConstNavQueryFilter NavQueryFilter = Query.QueryFilter ? Query.QueryFilter : NavData->GetDefaultQueryFilter();
558 Если (NavQueryFilter->GetImplementation() == nullptr)
560   Завершает вызов без значения
563 Если (bBacktracking)
565   Объявляет — FSharedNavQueryFilter NavigationFilterCopy = NavQueryFilter->GetCopy();
566   Вызывает NavigationFilterCopy->SetBacktrackingEnabled(true)
567   Записывает в Query.QueryFilter значение NavigationFilterCopy
568   Записывает в NavQueryFilter значение NavigationFilterCopy
572 Объявляет — const float HeuristicScale = NavQueryFilter->GetHeuristicScale();
573 Записывает в Query.CostLimit значение FPathFindingQuery::ComputeCostLimitFromHeuristic(Query.StartLocation, Query.EndLocation, HeuristicScale, CostLimitFactor, MinimumCostLimit)
575 Объявляет — EPathFindingMode::Type Mode = bUseHierarchicalPathfinding ? EPathFindingMode::Hierarchical : EPathFindingMode::Regular;
576 Объявляет — FPathFindingResult Result = NavSys->FindPathSync(NavAgentProps, Query, Mode);
578 Объявляет — const double EndTime = FPlatformTime::Seconds();
579 Объявляет — const double Duration = (EndTime - StartTime);
580 Записывает в PathfindingTime значение static_cast<float>(Duration * 1000000.)
581 Записывает в bPathIsPartial значение Result.IsPartial()
582 Записывает в bPathExist значение Result.IsSuccessful()
583 Записывает в bPathSearchOutOfNodes значение bPathExist ? Result.Path->DidSearchReachedLimit() : false
584 Записывает в LastPath значение Result.Path
585 Записывает в PathCost значение bPathExist ? Result.Path->GetCost() : 0.
587 Если (bPathExist)
589   Вызывает LastPath->AddObserver(PathObserver)
591   Если (OffsetFromCornersDistance > 0.0f)
593     Вызывает ((FNavMeshPath*)LastPath.Get())->OffsetFromCorners(OffsetFromCornersDistance)
597 Ветка препроцессора — #if WITH_RECAST && WITH_EDITORONLY_DATA
598   Если (bGatherDetailedInfo && !bUseHierarchicalPathfinding)
600     Объявляет — ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(MyNavData);
601     Если (RecastNavMesh && RecastNavMesh->HasValidNavmesh())
603       Записывает в PathfindingSteps значение RecastNavMesh->DebugPathfinding(Query, DebugSteps)
```

<a id="sym-1483117"></a>

## ANavigationTestingActor::OnPathEvent

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 609 · function

```
void ANavigationTestingActor::OnPathEvent(FNavigationPath * InvalidatedPath,ENavPathEvent::Type Event)
```

AST · строки 609–631

```
611 Если (InvalidatedPath == NULL || InvalidatedPath != LastPath.Get())
613   Завершает вызов без значения
616 Выбор ветви — switch (Event)
618   Ветка ENavPathEvent::Invalidated
620     Вызывает UpdatePathfinding()
621     Выходит из ближайшего цикла или switch — break;
623   Ветка ENavPathEvent::RePathFailed
624     Выходит из ближайшего цикла или switch — break;
625   Ветка ENavPathEvent::UpdatedDueToGoalMoved
626   Ветка ENavPathEvent::UpdatedDueToNavigationChanged
629     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1483118"></a>

## ANavigationTestingActor::BuildPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationTestingActor.cpp, строка 633 · function

```
FPathFindingQuery ANavigationTestingActor::BuildPathFindingQuery(const ANavigationTestingActor * Goal) const
```

AST · строки 633–644

```
635 Вызывает check(Goal)
636 Если (MyNavData)
638   Объявляет — constexpr float DefaultCostLimit = FLT_MAX;
639   Объявляет — const FNavPathSharedPtr NoSharedPath = nullptr;
640   Возвращает FPathFindingQuery(this, *MyNavData, GetNavAgentLocation(), Goal->GetNavAgentLocation(), UNavigationQueryFilter::GetQueryFilter(*MyNavData, this, FilterClass), NoSharedPath, DefaultCostLimit, bRequireNavigableEndLocation)
643 Возвращает FPathFindingQuery()
```

<a id="sym-1483119"></a>

## __anon788576890111::SubdivideSpline

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 15 · function

```
void __anon788576890111::SubdivideSpline(TArray<FVector> & OutSubdivisions,const USplineComponent & Spline,const float SubdivisionThreshold)
```

AST · строки 15–46

```
18 Объявляет — const int32 NumSplinePoints = FMath::Max(Spline.GetNumberOfSplinePoints(), 2);
21 Объявляет — constexpr double HermiteToBezierFactor = 3.0;
24 Объявляет — int32 PrevIndex = Spline.IsClosedLoop() ? (NumSplinePoints - 1) : INDEX_NONE;
25 Цикл — for (int32 SplinePointIndex = 0; SplinePointIndex < NumSplinePoints; SplinePointIndex++)
27   Если (PrevIndex >= 0)
29     Объявляет — const FSplinePoint PrevSplinePoint = Spline.GetSplinePointAt(PrevIndex, ESplineCoordinateSpace::Local);
30     Объявляет — const FSplinePoint CurrSplinePoint = Spline.GetSplinePointAt(SplinePointIndex, ESplineCoordinateSpace::Local);
33     Вызывает OutSubdivisions.Add(PrevSplinePoint.Position)
36     Вызывает UE::CubicBezier::Tessellate(OutSubdivisions, PrevSplinePoint.Position, PrevSplinePoint.Position + PrevSplinePoint.LeaveTangent / HermiteToBezierFactor, CurrSplinePoint.Position - CurrSplinePoint.ArriveTangent / HermiteToBezierFactor, CurrSplinePoint.Position, SubdivisionThreshold)
44   Записывает в PrevIndex значение SplinePointIndex
```

<a id="sym-1483120"></a>

## USplineNavModifierComponent::CalculateBounds

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 49 · function

```
void USplineNavModifierComponent::CalculateBounds() const
```

AST · строки 49–59

```
51 Записывает в Bounds значение FBox(ForceInit)
53 Если (const USplineComponent* Spline = Cast<USplineComponent>(AttachedSpline.GetComponent(GetOwner())))
56   Объявляет — const double Buffer = FMath::Max(StrokeWidth / 2.0, StrokeHeight / 2.0);
57   Записывает в Bounds значение Spline->CalcBounds(SplineTransform).GetBox().ExpandBy(Buffer)
```

<a id="sym-1483121"></a>

## USplineNavModifierComponent::GetNavigationData

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 61 · function

```
void USplineNavModifierComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 61–114

```
63 Объявляет — const USplineComponent* Spline = Cast<USplineComponent>(AttachedSpline.GetComponent(GetOwner()));
64 Если (!Spline)
66   Завершает вызов без значения
70 Объявляет — constexpr int32 NumCrossSectionVertices = 4;
71 Объявляет — const double StrokeHalfWidth = StrokeWidth / 2.0;
72 Объявляет — const double StrokeHalfHeight = StrokeHeight / 2.0;
73 Объявляет — TStaticArray<FVector, NumCrossSectionVertices> CrossSectionRect;
74 Записывает в CrossSectionRect[0] значение FVector(0.0, -StrokeHalfWidth, -StrokeHalfHeight)
75 Записывает в CrossSectionRect[1] значение FVector(0.0, StrokeHalfWidth, -StrokeHalfHeight)
76 Записывает в CrossSectionRect[2] значение FVector(0.0, StrokeHalfWidth, StrokeHalfHeight)
77 Записывает в CrossSectionRect[3] значение FVector(0.0, -StrokeHalfWidth, StrokeHalfHeight)
80 Объявляет — TStaticArray<FVector, NumCrossSectionVertices * 2> Tube;
83 Объявляет — TArray<FVector> Subdivisions;
84 Вызывает SubdivideSpline(Subdivisions, *Spline, GetSubdivisionThreshold())
85 Объявляет — const int32 NumSubdivisions = Subdivisions.Num();
88 Объявляет — const FTransform ComponentTransform = Spline->GetComponentTransform();
89 Объявляет — int32 PrevIndex = 0;
90 Цикл — for (int32 SubdivisionIndex = 1; SubdivisionIndex < NumSubdivisions; SubdivisionIndex++)
93   Объявляет — const double TubeAngle = (Subdivisions[SubdivisionIndex] - Subdivisions[PrevIndex]).HeadingAngle();
94   Объявляет — const FQuat TubeRotation(FVector::UnitZ(), TubeAngle);
97   Цикл — for (int i = 0; i < NumCrossSectionVertices; i++)
100     Записывает в Tube[i] значение (TubeRotation * CrossSectionRect[i]) + Subdivisions[PrevIndex]
101     Записывает в Tube[i + NumCrossSectionVertices] значение (TubeRotation * CrossSectionRect[i]) + Subdivisions[SubdivisionIndex]
105   Объявляет — FAreaNavModifier NavModifier(Tube, ENavigationCoordSystem::Type::Unreal, ComponentTransform, AreaClass);
106   Если (AreaClassToReplace)
108     Вызывает NavModifier.SetAreaClassToReplace(AreaClassToReplace)
110   Вызывает Data.Modifiers.Add(NavModifier)
112   Записывает в PrevIndex значение SubdivisionIndex
```

<a id="sym-1483122"></a>

## USplineNavModifierComponent::USplineNavModifierComponent

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 116 · function

```
USplineNavModifierComponent::USplineNavModifierComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 116–130

```
116 Инициализирует — : Super(ObjectInitializer)
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
120   Записывает в bTickInEditor значение true
121   Записывает в PrimaryComponentTick.bCanEverTick значение true
124   Если (const USplineComponent* Spline = Cast<USplineComponent>(AttachedSpline.GetComponent(GetOwner())))
126     Записывает в SplineVersion значение Spline->GetVersion()
127     Записывает в SplineTransform значение Spline->GetComponentTransform()
```

<a id="sym-1483123"></a>

## USplineNavModifierComponent::UpdateNavigationWithComponentData

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 132 · function

```
void USplineNavModifierComponent::UpdateNavigationWithComponentData()
```

AST · строки 132–138

```
134 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Вызывает CalculateBounds()
136   Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1483124"></a>

## USplineNavModifierComponent::IsComponentTickEnabled

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 141 · function

```
bool USplineNavModifierComponent::IsComponentTickEnabled() const
```

AST · строки 141–145

```
143 Объявляет — const UWorld* World = GetWorld();
144 Возвращает World && !World->IsGameWorld()
```

<a id="sym-1483125"></a>

## USplineNavModifierComponent::TickComponent

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 147 · function

```
void USplineNavModifierComponent::TickComponent(const float DeltaTime,const ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 147–193

```
149 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
151 Если (const USplineComponent* Spline = Cast<USplineComponent>(AttachedSpline.GetComponent(GetOwner())))
154   Если (SplineVersion != INVALID_SPLINE_VERSION)
156     Объявляет — bool bRequiresNavigationUpdate = false;
158     Объявляет — const uint32 NextVersion = Spline->GetVersion();
159     Если (SplineVersion != NextVersion)
161       Записывает в SplineVersion значение NextVersion
162       Записывает в bRequiresNavigationUpdate значение true
165     Объявляет — const FTransform& NextTransform = Spline->GetComponentTransform();
166     Если (!SplineTransform.Equals(NextTransform))
168       Записывает в SplineTransform значение NextTransform
169       Записывает в bRequiresNavigationUpdate значение true
173     Если (bRequiresNavigationUpdate && bUpdateNavDataOnSplineChange)
175       Вызывает UpdateNavigationWithComponentData()
178   Иначе
181     Записывает в SplineVersion значение Spline->GetVersion()
182     Записывает в SplineTransform значение Spline->GetComponentTransform()
184     Вызывает UpdateNavigationWithComponentData()
187 Иначе
187   Если (SplineVersion != INVALID_SPLINE_VERSION)
190     Записывает в SplineVersion значение INVALID_SPLINE_VERSION
191     Вызывает UpdateNavigationWithComponentData()
```

<a id="sym-1483126"></a>

## USplineNavModifierComponent::GetSubdivisionThreshold

Source/Runtime/NavigationSystem/Private/SplineNavModifierComponent.cpp, строка 197 · function

```
float USplineNavModifierComponent::GetSubdivisionThreshold() const
```

AST · строки 197–211

```
199 Выбор ветви — switch (SubdivisionLOD)
201   Ветка ESubdivisionLOD::Ultra
202     Возвращает 10.0f
203   Ветка ESubdivisionLOD::High
204     Возвращает 100.0f
205   Ветка ESubdivisionLOD::Medium
206     Возвращает 250.0f
207   Ветка ESubdivisionLOD::Low
208   Ветка default
209     Возвращает 500.0f
```

<a id="sym-1483127"></a>

## FAbstractNavigationPath::FAbstractNavigationPath

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 24 · prototype

```
FAbstractNavigationPath::FAbstractNavigationPath()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481484)

<a id="sym-1483128"></a>

## FAbstractQueryFilter::Reset

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 32 · function

```
void FAbstractQueryFilter::Reset()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1483129"></a>

## FAbstractQueryFilter::SetAreaCost

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 33 · function

```
void FAbstractQueryFilter::SetAreaCost(uint8 AreaType,float Cost)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1483130"></a>

## FAbstractQueryFilter::SetFixedAreaEnteringCost

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 34 · function

```
void FAbstractQueryFilter::SetFixedAreaEnteringCost(uint8 AreaType,float Cost)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1483131"></a>

## FAbstractQueryFilter::SetExcludedArea

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 35 · function

```
void FAbstractQueryFilter::SetExcludedArea(uint8 AreaType)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1483132"></a>

## FAbstractQueryFilter::SetAllAreaCosts

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 36 · function

```
void FAbstractQueryFilter::SetAllAreaCosts(const float * CostArray,const int32 Count)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1483133"></a>

## FAbstractQueryFilter::GetAllAreaCosts

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 37 · function

```
void FAbstractQueryFilter::GetAllAreaCosts(float * CostArray,float * FixedCostArray,const int32 Count) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1483134"></a>

## FAbstractQueryFilter::SetBacktrackingEnabled

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 38 · function

```
void FAbstractQueryFilter::SetBacktrackingEnabled(const bool bBacktracking)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1483135"></a>

## FAbstractQueryFilter::IsBacktrackingEnabled

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 39 · function

```
bool FAbstractQueryFilter::IsBacktrackingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1483136"></a>

## FAbstractQueryFilter::GetHeuristicScale

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 40 · function

```
float FAbstractQueryFilter::GetHeuristicScale() const
```

AST · строки 40–40

```
40 Возвращает 1.f
```

<a id="sym-1483137"></a>

## FAbstractQueryFilter::IsEqual

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 41 · function

```
bool FAbstractQueryFilter::IsEqual(const INavigationQueryFilterInterface * Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1483138"></a>

## FAbstractQueryFilter::SetIncludeFlags

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 42 · function

```
void FAbstractQueryFilter::SetIncludeFlags(uint16 Flags)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1483139"></a>

## FAbstractQueryFilter::GetIncludeFlags

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 43 · function

```
uint16 FAbstractQueryFilter::GetIncludeFlags() const
```

AST · строки 43–43

```
43 Возвращает 0
```

<a id="sym-1483140"></a>

## FAbstractQueryFilter::SetExcludeFlags

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 44 · function

```
void FAbstractQueryFilter::SetExcludeFlags(uint16 Flags)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1483141"></a>

## FAbstractQueryFilter::GetExcludeFlags

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 45 · function

```
uint16 FAbstractQueryFilter::GetExcludeFlags() const
```

AST · строки 45–45

```
45 Возвращает 0
```

<a id="sym-1483142"></a>

## FAbstractQueryFilter::GetAdjustedEndLocation

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 46 · function

```
FVector FAbstractQueryFilter::GetAdjustedEndLocation(const FVector & EndLocation) const
```

AST · строки 46–46

```
46 Возвращает EndLocation
```

<a id="sym-1483143"></a>

## FAbstractQueryFilter::CreateCopy

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 47 · prototype

```
INavigationQueryFilterInterface * FAbstractQueryFilter::CreateCopy() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481485)

<a id="sym-1483144"></a>

## AAbstractNavData::AAbstractNavData

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 56 · prototype

```
AAbstractNavData::AAbstractNavData(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1482.md#sym-1481486)

<a id="sym-1483145"></a>

## AAbstractNavData::PostLoad

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 58 · prototype

```
void AAbstractNavData::PostLoad()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481487)

<a id="sym-1483146"></a>

## AAbstractNavData::SupportsExternalPackaging

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 62 · function

```
bool AAbstractNavData::SupportsExternalPackaging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1483147"></a>

## AAbstractNavData::BatchRaycast

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 67 · function

```
void AAbstractNavData::BatchRaycast(TArray<FNavigationRaycastWork> & Workload,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL) const
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1483148"></a>

## AAbstractNavData::FindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 68 · function

```
bool AAbstractNavData::FindMoveAlongSurface(const FNavLocation & StartLocation,const FVector & TargetPosition,FNavLocation & OutLocation,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1483149"></a>

## AAbstractNavData::BatchFindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 69 · function

```
void AAbstractNavData::BatchFindMoveAlongSurface(TArray<FNavigationFindMoveAlongSurfaceWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Границы Ctags · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1483150"></a>

## AAbstractNavData::FindOverlappingEdges

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 70 · function

```
bool AAbstractNavData::FindOverlappingEdges(const FNavLocation & StartLocation,TConstArrayView<FVector> ConvexPolygon,TArray<FVector> & OutEdges,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-1483151"></a>

## AAbstractNavData::GetPathSegmentBoundaryEdges

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 71 · function

```
bool AAbstractNavData::GetPathSegmentBoundaryEdges(const FNavigationPath & Path,const FNavPathPoint & StartPoint,const FNavPathPoint & EndPoint,const TConstArrayView<FVector> SearchArea,TArray<FVector> & OutEdges,const float MaxAreaEnterCost,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1483152"></a>

## AAbstractNavData::GetBounds

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 72 · function

```
FBox AAbstractNavData::GetBounds() const
```

Возвращает результат FBox с аргументами ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FBox(ForceInit)
```

<a id="sym-1483153"></a>

## AAbstractNavData::GetRandomPoint

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 73 · function

```
FNavLocation AAbstractNavData::GetRandomPoint(FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Возвращает результат FNavLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает FNavLocation()
```

<a id="sym-1483154"></a>

## AAbstractNavData::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 74 · function

```
bool AAbstractNavData::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1483155"></a>

## AAbstractNavData::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 75 · function

```
bool AAbstractNavData::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1483156"></a>

## AAbstractNavData::ProjectPoint

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 76 · function

```
bool AAbstractNavData::ProjectPoint(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1483157"></a>

## AAbstractNavData::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 77 · function

```
void AAbstractNavData::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

Границы Ctags · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1483158"></a>

## AAbstractNavData::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 78 · function

```
void AAbstractNavData::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1483159"></a>

## AAbstractNavData::CalcPathCost

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 79 · function

```
ENavigationQueryResult::Type AAbstractNavData::CalcPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

AST · строки 79–79

```
79 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483160"></a>

## AAbstractNavData::CalcPathLength

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 80 · function

```
ENavigationQueryResult::Type AAbstractNavData::CalcPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

AST · строки 80–80

```
80 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483161"></a>

## AAbstractNavData::CalcPathLengthAndCost

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 81 · function

```
ENavigationQueryResult::Type AAbstractNavData::CalcPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

AST · строки 81–81

```
81 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483162"></a>

## AAbstractNavData::DoesNodeContainLocation

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 82 · function

```
bool AAbstractNavData::DoesNodeContainLocation(NavNodeRef NodeRef,const FVector & WorldSpaceLocation) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1483163"></a>

## AAbstractNavData::OnNavAreaAdded

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 83 · function

```
void AAbstractNavData::OnNavAreaAdded(const UClass * NavAreaClass,int32 AgentIndex)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1483164"></a>

## AAbstractNavData::OnNavAreaRemoved

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 84 · function

```
void AAbstractNavData::OnNavAreaRemoved(const UClass * NavAreaClass)
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1483165"></a>

## AAbstractNavData::IsNodeRefValid

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 85 · function

```
bool AAbstractNavData::IsNodeRefValid(NavNodeRef NodeRef) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1483166"></a>

## AAbstractNavData::FindPathAbstract

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 88 · prototype

```
FPathFindingResult AAbstractNavData::FindPathAbstract(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481488)

<a id="sym-1483167"></a>

## AAbstractNavData::TestPathAbstract

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 89 · prototype

```
bool AAbstractNavData::TestPathAbstract(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481489)

<a id="sym-1483168"></a>

## AAbstractNavData::RaycastAbstract

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 90 · prototype

```
bool AAbstractNavData::RaycastAbstract(const ANavigationData * NavDataInstance,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481490)

<a id="sym-1483169"></a>

## AAbstractNavData::RaycastAbstract

Source/Runtime/NavigationSystem/Public/AbstractNavData.h, строка 91 · prototype

```
bool AAbstractNavData::RaycastAbstract(const ANavigationData * NavDataInstance,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481491)

<a id="sym-1483170"></a>

## UBaseGeneratedNavLinksProxy::GetLinkData

Source/Runtime/NavigationSystem/Public/BaseGeneratedNavLinksProxy.h, строка 22 · prototype

```
void UBaseGeneratedNavLinksProxy::GetLinkData(FVector & LeftPt,FVector & RightPt,ENavLinkDirection::Type & Direction) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481493)

Комментарий исходника

```
BEGIN INavLinkCustomInterface
```

<a id="sym-1483171"></a>

## UBaseGeneratedNavLinksProxy::GetId

Source/Runtime/NavigationSystem/Public/BaseGeneratedNavLinksProxy.h, строка 23 · prototype

```
FNavLinkId UBaseGeneratedNavLinksProxy::GetId() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481494)

<a id="sym-1483172"></a>

## UBaseGeneratedNavLinksProxy::UpdateLinkId

Source/Runtime/NavigationSystem/Public/BaseGeneratedNavLinksProxy.h, строка 24 · prototype

```
void UBaseGeneratedNavLinksProxy::UpdateLinkId(FNavLinkId ProxyId)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481495)

<a id="sym-1483173"></a>

## UBaseGeneratedNavLinksProxy::GetLinkOwner

Source/Runtime/NavigationSystem/Public/BaseGeneratedNavLinksProxy.h, строка 25 · prototype

```
UObject * UBaseGeneratedNavLinksProxy::GetLinkOwner() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481496)

<a id="sym-1483174"></a>

## UBaseGeneratedNavLinksProxy::SetOwner

Source/Runtime/NavigationSystem/Public/BaseGeneratedNavLinksProxy.h, строка 28 · function

```
void UBaseGeneratedNavLinksProxy::SetOwner(UObject * NewOwner)
```

Выполняет присваивание Owner из NewOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Owner значение NewOwner
```

<a id="sym-1483175"></a>

## UCrowdManagerBase::Tick

Source/Runtime/NavigationSystem/Public/CrowdManagerBase.h, строка 17 · prototype

```
void UCrowdManagerBase::Tick(float DeltaTime)
```

Явное объявление · строки 17–17

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1483176"></a>

## UCrowdManagerBase::OnNavDataRegistered

Source/Runtime/NavigationSystem/Public/CrowdManagerBase.h, строка 20 · prototype

```
void UCrowdManagerBase::OnNavDataRegistered(ANavigationData & NavDataInstance)
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1483177"></a>

## UCrowdManagerBase::OnNavDataUnregistered

Source/Runtime/NavigationSystem/Public/CrowdManagerBase.h, строка 23 · prototype

```
void UCrowdManagerBase::OnNavDataUnregistered(ANavigationData & NavDataInstance)
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1483178"></a>

## UCrowdManagerBase::CleanUp

Source/Runtime/NavigationSystem/Public/CrowdManagerBase.h, строка 25 · prototype

```
void UCrowdManagerBase::CleanUp(float DeltaTime)
```

Явное объявление · строки 25–25

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1483179"></a>

## UNavArea::UNavArea

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 82 · prototype

```
UNavArea::UNavArea(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1482.md#sym-1481497)

<a id="sym-1483180"></a>

## UNavArea::FinishDestroy

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 84 · prototype

```
void UNavArea::FinishDestroy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481498)

<a id="sym-1483181"></a>

## UNavArea::PostLoad

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 85 · prototype

```
void UNavArea::PostLoad()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481499)

<a id="sym-1483182"></a>

## UNavArea::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 86 · prototype

```
void UNavArea::PostInitProperties()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481500)

<a id="sym-1483183"></a>

## UNavArea::Serialize

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 87 · prototype

```
void UNavArea::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481502)

<a id="sym-1483184"></a>

## UNavArea::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 89 · prototype

```
void UNavArea::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481506)

<a id="sym-1483185"></a>

## UNavArea::PostCDOCompiled

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 90 · prototype

```
void UNavArea::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481505)

<a id="sym-1483186"></a>

## UNavArea::GetAreaFlags

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 93 · function

```
uint16 UNavArea::GetAreaFlags() const
```

AST · строки 93–93

```
93 Возвращает AreaFlags
```

<a id="sym-1483187"></a>

## UNavArea::HasFlags

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 94 · function

```
bool UNavArea::HasFlags(uint16 InFlags) const
```

AST · строки 94–94

```
94 Возвращает (InFlags & AreaFlags) != 0
```

<a id="sym-1483188"></a>

## UNavArea::IsSupportingAgent

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 96 · function

```
bool UNavArea::IsSupportingAgent(int32 AgentIndex) const
```

Возвращает результат SupportedAgents.Contains с аргументами AgentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает SupportedAgents.Contains(AgentIndex)
```

<a id="sym-1483189"></a>

## UNavArea::InitializeArea

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 99 · function

```
void UNavArea::InitializeArea()
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1483190"></a>

## UNavArea::GetFixedAreaEnteringCost

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 102 · function

```
float UNavArea::GetFixedAreaEnteringCost()
```

AST · строки 102–102

```
102 Возвращает FixedAreaEnteringCost
```

<a id="sym-1483191"></a>

## UNavArea::GetColor

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 105 · prototype

```
FColor UNavArea::GetColor(UClass * AreaDefinitionClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481503)

Комментарий исходника

```
Retrieved color declared for AreaDefinitionClass
```

<a id="sym-1483192"></a>

## UNavArea::CopyFrom

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 108 · prototype

```
void UNavArea::CopyFrom(TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481504)

Комментарий исходника

```
copy properties from other area
```

<a id="sym-1483193"></a>

## UNavArea::RegisterArea

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea.h, строка 115 · prototype

```
void UNavArea::RegisterArea()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481501)

<a id="sym-1483194"></a>

## UNavAreaMeta::UNavAreaMeta

Source/Runtime/NavigationSystem/Public/NavAreas/NavAreaMeta.h, строка 24 · prototype

```
UNavAreaMeta::UNavAreaMeta(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481507)

<a id="sym-1483195"></a>

## UNavAreaMeta_SwitchByAgent::PickAreaClassForAgent

Source/Runtime/NavigationSystem/Public/NavAreas/NavAreaMeta_SwitchByAgent.h, строка 66 · prototype

```
TSubclassOf<UNavAreaBase> UNavAreaMeta_SwitchByAgent::PickAreaClassForAgent(const AActor & Actor,const FNavAgentProperties & NavAgent) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481510)

<a id="sym-1483196"></a>

## UNavAreaMeta_SwitchByAgent::UpdateAgentConfig

Source/Runtime/NavigationSystem/Public/NavAreas/NavAreaMeta_SwitchByAgent.h, строка 70 · prototype

```
void UNavAreaMeta_SwitchByAgent::UpdateAgentConfig()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481511)

Комментарий исходника

```
setup AgentXArea properties
```

<a id="sym-1483197"></a>

## UNavArea_LowHeight::IsLowArea

Source/Runtime/NavigationSystem/Public/NavAreas/NavArea_LowHeight.h, строка 21 · function

```
bool UNavArea_LowHeight::IsLowArea() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1483198"></a>

## FNavCollisionCylinder::GENERATED_USTRUCT_BODY

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 21 · prototype

```
FNavCollisionCylinder::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1483199"></a>

## FNavCollisionBox::GENERATED_USTRUCT_BODY

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 36 · prototype

```
FNavCollisionBox::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1483200"></a>

## UNavCollision::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 99 · prototype

```
void UNavCollision::PostInitProperties()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481531)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1483201"></a>

## UNavCollision::Serialize

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 100 · prototype

```
void UNavCollision::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481547)

<a id="sym-1483202"></a>

## UNavCollision::PostLoad

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 101 · prototype

```
void UNavCollision::PostLoad()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481548)

<a id="sym-1483203"></a>

## UNavCollision::GetResourceSizeEx

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 102 · prototype

```
void UNavCollision::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481550)

<a id="sym-1483204"></a>

## UNavCollision::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 104 · prototype

```
void UNavCollision::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481545)

<a id="sym-1483205"></a>

## UNavCollision::NeedsLoadForTargetPlatform

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 106 · prototype

```
bool UNavCollision::NeedsLoadForTargetPlatform(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481551)

<a id="sym-1483206"></a>

## UNavCollision::NeedsLoadForClient

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 107 · function

```
bool UNavCollision::NeedsLoadForClient() const
```

AST · строки 107–107

```
107 Возвращает bCreateOnClient
```

<a id="sym-1483207"></a>

## UNavCollision::GetGuid

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 110 · prototype

```
FGuid UNavCollision::GetGuid() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481532)

<a id="sym-1483208"></a>

## UNavCollision::Setup

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 114 · prototype

```
void UNavCollision::Setup(class UBodySetup * BodySetup)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481533)

Комментарий исходника

```
Tries to read data from DDC, and if that fails gathers navigation
collision data, stores it and uploads to DDC
```

<a id="sym-1483209"></a>

## UNavCollision::GetBounds

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 116 · prototype

```
FBox UNavCollision::GetBounds() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481534)

<a id="sym-1483210"></a>

## UNavCollision::CopyUserSettings

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 119 · prototype

```
void UNavCollision::CopyUserSettings(const UNavCollision & OtherData)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481552)

Комментарий исходника

```
copy user settings from other nav collision data
```

<a id="sym-1483211"></a>

## UNavCollision::DrawSimpleGeom

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 122 · prototype

```
void UNavCollision::DrawSimpleGeom(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FColor Color)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481543)

Комментарий исходника

```
show cylinder and box collisions
```

<a id="sym-1483212"></a>

## UNavCollision::GetNavigationModifier

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 125 · prototype

```
void UNavCollision::GetNavigationModifier(FCompositeNavModifier & Modifier,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481537)

Комментарий исходника

```
Get data for dynamic obstacle and collisions with surface navarea.
```

<a id="sym-1483213"></a>

## UNavCollision::HasSurfaceAreaClass

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 128 · prototype

```
bool UNavCollision::HasSurfaceAreaClass() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481539)

Комментарий исходника

```
Returns true if this collision has a surface area class set for collision triangles.
```

<a id="sym-1483214"></a>

## UNavCollision::ExportGeometry

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 131 · prototype

```
bool UNavCollision::ExportGeometry(const FTransform & LocalToWorld,FNavigableGeometryExport & GeoExport) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481540)

Комментарий исходника

```
Export collision data
```

<a id="sym-1483215"></a>

## UNavCollision::GatherCollision

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 134 · prototype

```
void UNavCollision::GatherCollision()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481535)

Комментарий исходника

```
Read collisions data
```

<a id="sym-1483216"></a>

## UNavCollision::InvalidateCollision

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 137 · prototype

```
void UNavCollision::InvalidateCollision()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481544)

<a id="sym-1483217"></a>

## UNavCollision::ClearCollision

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 141 · prototype

```
void UNavCollision::ClearCollision()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481536)

<a id="sym-1483218"></a>

## UNavCollision::InvalidatePhysicsData

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 144 · prototype

```
void UNavCollision::InvalidatePhysicsData()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481546)

<a id="sym-1483219"></a>

## UNavCollision::GetCookedData

Source/Runtime/NavigationSystem/Public/NavCollision.h, строка 146 · prototype

```
FByteBulkData * UNavCollision::GetCookedData(FName Format)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481549)

<a id="sym-1483220"></a>

## FNavigationFilterArea::GENERATED_USTRUCT_BODY

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 17 · prototype

```
FNavigationFilterArea::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1483221"></a>

## FNavigationFilterArea::FNavigationFilterArea

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 41 · function

```
FNavigationFilterArea::FNavigationFilterArea()
```

AST · строки 41–45

```
43 Вызывает FMemory::Memzero(*this)
44 Записывает в TravelCostOverride значение 1.f
```

<a id="sym-1483222"></a>

## UNavigationQueryFilter::GetQueryFilter

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 120 · prototype

```
FSharedConstNavQueryFilter UNavigationQueryFilter::GetQueryFilter(const ANavigationData & NavData,const UObject * Querier) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481554)

Комментарий исходника

```
get filter for given navigation data and initialize on first access
```

<a id="sym-1483223"></a>

## UNavigationQueryFilter::GetQueryFilter

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 123 · prototype

```
FSharedConstNavQueryFilter UNavigationQueryFilter::GetQueryFilter(const ANavigationData & NavData,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481556)

Комментарий исходника

```
helper functions for accessing filter
```

<a id="sym-1483224"></a>

## UNavigationQueryFilter::GetQueryFilter

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 124 · prototype

```
FSharedConstNavQueryFilter UNavigationQueryFilter::GetQueryFilter(const ANavigationData & NavData,const UObject * Querier,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481557)

<a id="sym-1483225"></a>

## UNavigationQueryFilter::GetQueryFilter

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 127 · function

```
FSharedConstNavQueryFilter UNavigationQueryFilter::GetQueryFilter(const ANavigationData & NavData,TSubclassOf<UNavigationQueryFilter> FilterClass=T::StaticClass ())
```

Возвращает результат GetQueryFilter с аргументами NavData, FilterClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает GetQueryFilter(NavData, FilterClass)
```

<a id="sym-1483226"></a>

## UNavigationQueryFilter::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 133 · prototype

```
void UNavigationQueryFilter::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481562)

<a id="sym-1483227"></a>

## UNavigationQueryFilter::AddTravelCostOverride

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 145 · prototype

```
void UNavigationQueryFilter::AddTravelCostOverride(TSubclassOf<UNavArea> AreaClass,float TravelCost)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481558)

Комментарий исходника

```
helper functions for adding area overrides
```

<a id="sym-1483228"></a>

## UNavigationQueryFilter::AddEnteringCostOverride

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 146 · prototype

```
void UNavigationQueryFilter::AddEnteringCostOverride(TSubclassOf<UNavArea> AreaClass,float EnteringCost)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481559)

<a id="sym-1483229"></a>

## UNavigationQueryFilter::AddExcludedArea

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 147 · prototype

```
void UNavigationQueryFilter::AddExcludedArea(TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481560)

<a id="sym-1483230"></a>

## UNavigationQueryFilter::FindAreaOverride

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 150 · prototype

```
int32 UNavigationQueryFilter::FindAreaOverride(TSubclassOf<UNavArea> AreaClass) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481561)

Комментарий исходника

```
find index of area data
```

<a id="sym-1483231"></a>

## UNavigationQueryFilter::InitializeFilter

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 153 · prototype

```
void UNavigationQueryFilter::InitializeFilter(const ANavigationData & NavData,const UObject * Querier,FNavigationQueryFilter & Filter) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481555)

Комментарий исходника

```
setup filter for given navigation data, use to create custom filters
```

<a id="sym-1483232"></a>

## UNavigationQueryFilter::GetSimpleFilterForAgent

Source/Runtime/NavigationSystem/Public/NavFilters/NavigationQueryFilter.h, строка 155 · function

```
TSubclassOf<UNavigationQueryFilter> UNavigationQueryFilter::GetSimpleFilterForAgent(const UObject & Querier) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-1483233"></a>

## URecastFilter_UseDefaultArea::InitializeFilter

Source/Runtime/NavigationSystem/Public/NavFilters/RecastFilter_UseDefaultArea.h, строка 21 · prototype

```
void URecastFilter_UseDefaultArea::InitializeFilter(const ANavigationData & NavData,const UObject * Querier,FNavigationQueryFilter & Filter) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481564)

<a id="sym-1483234"></a>

## FNavGraphEdge::FNavGraphEdge

Source/Runtime/NavigationSystem/Public/NavGraph/NavigationGraph.h, строка 26 · function

```
FNavGraphEdge::FNavGraphEdge()
```

AST · строки 26–32

```
27 Инициализирует — : Start(NULL) , End(NULL) , Flags(0) , bEnabled(false)
31 Пустое тело функции.
```

<a id="sym-1483235"></a>

## FNavGraphNode::GENERATED_USTRUCT_BODY

Source/Runtime/NavigationSystem/Public/NavGraph/NavigationGraph.h, строка 39 · prototype

```
FNavGraphNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1483236"></a>

## FNavGraphNode::FNavGraphNode

Source/Runtime/NavigationSystem/Public/NavGraph/NavigationGraph.h, строка 53 · prototype

```
FNavGraphNode::FNavGraphNode()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481577)

<a id="sym-1483237"></a>

## UNavigationGraphNodeComponent::BeginDestroy

Source/Runtime/NavigationSystem/Public/NavGraph/NavigationGraphNodeComponent.h, строка 25 · prototype

```
void UNavigationGraphNodeComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481579)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1483238"></a>

## UNavLinkComponent::GetNavigationData

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 23 · prototype

```
void UNavLinkComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481584)

<a id="sym-1483239"></a>

## UNavLinkComponent::IsNavigationRelevant

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 24 · prototype

```
bool UNavLinkComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481585)

<a id="sym-1483240"></a>

## UNavLinkComponent::GetNavigationLinksClasses

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 26 · function

```
bool UNavLinkComponent::GetNavigationLinksClasses(TArray<TSubclassOf<class UNavLinkDefinition>> & OutClasses) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1483241"></a>

## UNavLinkComponent::GetNavigationLinksArray

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 27 · prototype

```
bool UNavLinkComponent::GetNavigationLinksArray(TArray<FNavigationLink> & OutLink,TArray<FNavigationSegmentLink> & OutSegments) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481586)

<a id="sym-1483242"></a>

## UNavLinkComponent::CalcBounds

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 29 · prototype

```
FBoxSphereBounds UNavLinkComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481583)

<a id="sym-1483243"></a>

## UNavLinkComponent::CreateSceneProxy

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 30 · prototype

```
FPrimitiveSceneProxy * UNavLinkComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481587)

<a id="sym-1483244"></a>

## UNavLinkComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 31 · function

```
bool UNavLinkComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1483245"></a>

## UNavLinkComponent::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 34 · prototype

```
void UNavLinkComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481588)

<a id="sym-1483246"></a>

## UNavLinkComponent::PostEditUndo

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 35 · prototype

```
void UNavLinkComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481589)

<a id="sym-1483247"></a>

## UNavLinkComponent::PostEditImport

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 36 · prototype

```
void UNavLinkComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481590)

<a id="sym-1483248"></a>

## UNavLinkComponent::OnRegister

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 39 · prototype

```
void UNavLinkComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481591)

<a id="sym-1483249"></a>

## UNavLinkComponent::InitializeLinksAreaClasses

Source/Runtime/NavigationSystem/Public/NavLinkComponent.h, строка 42 · prototype

```
void UNavLinkComponent::InitializeLinksAreaClasses()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481592)

<a id="sym-1483250"></a>

## UNavLinkCustomComponent::DECLARE_DELEGATE_ThreeParams

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 32 · prototype

```
UNavLinkCustomComponent::DECLARE_DELEGATE_ThreeParams(FOnMoveReachedLink,UNavLinkCustomComponent *,UObject *,const FVector &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMoveReachedLink,UNavLinkCustomComponent *,UObject *,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1483251"></a>

## UNavLinkCustomComponent::DECLARE_DELEGATE_TwoParams

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 33 · prototype

```
UNavLinkCustomComponent::DECLARE_DELEGATE_TwoParams(FBroadcastFilter,UNavLinkCustomComponent *,TArray<UObject * > &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FBroadcastFilter,UNavLinkCustomComponent *,TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1483252"></a>

## UNavLinkCustomComponent::GetLinkData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 36 · prototype

```
void UNavLinkCustomComponent::GetLinkData(FVector & LeftPt,FVector & RightPt,ENavLinkDirection::Type & Direction) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481603)

Комментарий исходника

```
BEGIN INavLinkCustomInterface
```

<a id="sym-1483253"></a>

## UNavLinkCustomComponent::GetSupportedAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 37 · prototype

```
void UNavLinkCustomComponent::GetSupportedAgents(FNavAgentSelector & OutSupportedAgents) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481604)

<a id="sym-1483254"></a>

## UNavLinkCustomComponent::GetLinkAreaClass

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 38 · prototype

```
TSubclassOf<UNavArea> UNavLinkCustomComponent::GetLinkAreaClass() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481605)

<a id="sym-1483255"></a>

## UNavLinkCustomComponent::GetAuxiliaryId

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 39 · prototype

```
FNavLinkAuxiliaryId UNavLinkCustomComponent::GetAuxiliaryId() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481606)

<a id="sym-1483256"></a>

## UNavLinkCustomComponent::GetId

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 40 · prototype

```
FNavLinkId UNavLinkCustomComponent::GetId() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481607)

<a id="sym-1483257"></a>

## UNavLinkCustomComponent::UpdateLinkId

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 41 · prototype

```
void UNavLinkCustomComponent::UpdateLinkId(FNavLinkId NewUniqueId)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481608)

<a id="sym-1483258"></a>

## UNavLinkCustomComponent::IsLinkPathfindingAllowed

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 42 · prototype

```
bool UNavLinkCustomComponent::IsLinkPathfindingAllowed(const UObject * Querier) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481609)

<a id="sym-1483259"></a>

## UNavLinkCustomComponent::OnLinkMoveStarted

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 43 · prototype

```
bool UNavLinkCustomComponent::OnLinkMoveStarted(UObject * PathComp,const FVector & DestPoint)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481610)

<a id="sym-1483260"></a>

## UNavLinkCustomComponent::OnLinkMoveFinished

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 44 · prototype

```
void UNavLinkCustomComponent::OnLinkMoveFinished(UObject * PathComp)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481611)

<a id="sym-1483261"></a>

## UNavLinkCustomComponent::GetNavigationData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 48 · prototype

```
void UNavLinkCustomComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481612)

Комментарий исходника

```
~ Begin UNavRelevantComponent Interface
```

<a id="sym-1483262"></a>

## UNavLinkCustomComponent::CalcAndCacheBounds

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 49 · prototype

```
void UNavLinkCustomComponent::CalcAndCacheBounds() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481613)

<a id="sym-1483263"></a>

## UNavLinkCustomComponent::OnRegister

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 53 · prototype

```
void UNavLinkCustomComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481614)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1483264"></a>

## UNavLinkCustomComponent::OnUnregister

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 54 · prototype

```
void UNavLinkCustomComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481615)

<a id="sym-1483265"></a>

## UNavLinkCustomComponent::GetComponentInstanceData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 55 · prototype

```
TStructOnScope<FActorComponentInstanceData> UNavLinkCustomComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481600)

<a id="sym-1483266"></a>

## UNavLinkCustomComponent::ApplyComponentInstanceData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 58 · prototype

```
void UNavLinkCustomComponent::ApplyComponentInstanceData(struct FNavLinkCustomInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481601)

<a id="sym-1483267"></a>

## UNavLinkCustomComponent::Serialize

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 61 · prototype

```
void UNavLinkCustomComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481596)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1483268"></a>

## UNavLinkCustomComponent::PostLoad

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 62 · prototype

```
void UNavLinkCustomComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481597)

<a id="sym-1483269"></a>

## UNavLinkCustomComponent::PostEditImport

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 64 · prototype

```
void UNavLinkCustomComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481602)

<a id="sym-1483270"></a>

## UNavLinkCustomComponent::SetLinkData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 69 · prototype

```
void UNavLinkCustomComponent::SetLinkData(const FVector & RelativeStart,const FVector & RelativeEnd,ENavLinkDirection::Type Direction)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481616)

Комментарий исходника

```
set basic link data: end points and direction
```

<a id="sym-1483271"></a>

## UNavLinkCustomComponent::GetLinkModifier

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 70 · prototype

```
FNavigationLink UNavLinkCustomComponent::GetLinkModifier() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481617)

<a id="sym-1483272"></a>

## UNavLinkCustomComponent::SetEnabledArea

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 73 · prototype

```
void UNavLinkCustomComponent::SetEnabledArea(TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481618)

Комментарий исходника

```
set area class to use when link is enabled
```

<a id="sym-1483273"></a>

## UNavLinkCustomComponent::GetEnabledArea

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 74 · function

```
TSubclassOf<UNavArea> UNavLinkCustomComponent::GetEnabledArea() const
```

AST · строки 74–74

```
74 Возвращает EnabledAreaClass
```

<a id="sym-1483274"></a>

## UNavLinkCustomComponent::SetDisabledArea

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 77 · prototype

```
void UNavLinkCustomComponent::SetDisabledArea(TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481619)

Комментарий исходника

```
set area class to use when link is disabled
```

<a id="sym-1483275"></a>

## UNavLinkCustomComponent::GetDisabledArea

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 78 · function

```
TSubclassOf<UNavArea> UNavLinkCustomComponent::GetDisabledArea() const
```

AST · строки 78–78

```
78 Возвращает DisabledAreaClass
```

<a id="sym-1483276"></a>

## UNavLinkCustomComponent::SetSupportedAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 80 · function

```
void UNavLinkCustomComponent::SetSupportedAgents(const FNavAgentSelector & InSupportedAgents)
```

Выполняет присваивание SupportedAgents из InSupportedAgents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в SupportedAgents значение InSupportedAgents
```

<a id="sym-1483277"></a>

## UNavLinkCustomComponent::GetSupportedAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 81 · function

```
FNavAgentSelector UNavLinkCustomComponent::GetSupportedAgents() const
```

AST · строки 81–81

```
81 Возвращает SupportedAgents
```

<a id="sym-1483278"></a>

## UNavLinkCustomComponent::AddNavigationObstacle

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 85 · prototype

```
void UNavLinkCustomComponent::AddNavigationObstacle(TSubclassOf<UNavArea> AreaClass,const FVector & BoxExtent,const FVector & BoxOffset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481620)

Комментарий исходника

```
add box obstacle during generation of navigation data
this can be used to create empty area under doors
```

<a id="sym-1483279"></a>

## UNavLinkCustomComponent::ClearNavigationObstacle

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 88 · prototype

```
void UNavLinkCustomComponent::ClearNavigationObstacle()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481621)

Комментарий исходника

```
removes simple obstacle
```

<a id="sym-1483280"></a>

## UNavLinkCustomComponent::SetBroadcastData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 91 · prototype

```
void UNavLinkCustomComponent::SetBroadcastData(float Radius,ECollisionChannel TraceChannel=ECC_Pawn,float Interval=0.0f)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481625)

Комментарий исходника

```
set properties of trigger around link entry point(s), that will notify nearby agents about link state change
```

<a id="sym-1483281"></a>

## UNavLinkCustomComponent::SendBroadcastWhenEnabled

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 93 · prototype

```
void UNavLinkCustomComponent::SendBroadcastWhenEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481626)

<a id="sym-1483282"></a>

## UNavLinkCustomComponent::SendBroadcastWhenDisabled

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 94 · prototype

```
void UNavLinkCustomComponent::SendBroadcastWhenDisabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481627)

<a id="sym-1483283"></a>

## UNavLinkCustomComponent::SetBroadcastFilter

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 97 · prototype

```
void UNavLinkCustomComponent::SetBroadcastFilter(FBroadcastFilter const & InDelegate)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481628)

Комментарий исходника

```
set delegate to filter
```

<a id="sym-1483284"></a>

## UNavLinkCustomComponent::SetEnabled

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 100 · prototype

```
void UNavLinkCustomComponent::SetEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481622)

Комментарий исходника

```
change state of smart link (used area class)
```

<a id="sym-1483285"></a>

## UNavLinkCustomComponent::IsEnabled

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 101 · function

```
bool UNavLinkCustomComponent::IsEnabled() const
```

AST · строки 101–101

```
101 Возвращает bLinkEnabled
```

<a id="sym-1483286"></a>

## UNavLinkCustomComponent::SetMoveReachedLink

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 104 · prototype

```
void UNavLinkCustomComponent::SetMoveReachedLink(FOnMoveReachedLink const & InDelegate)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481623)

Комментарий исходника

```
set delegate to notify about reaching this link during path following
```

<a id="sym-1483287"></a>

## UNavLinkCustomComponent::HasMovingAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 107 · prototype

```
bool UNavLinkCustomComponent::HasMovingAgents() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481624)

Комментарий исходника

```
check is any agent is currently moving though this link
```

<a id="sym-1483288"></a>

## UNavLinkCustomComponent::GetStartPoint

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 110 · prototype

```
FVector UNavLinkCustomComponent::GetStartPoint() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481631)

Комментарий исходника

```
get link start point in world space
```

<a id="sym-1483289"></a>

## UNavLinkCustomComponent::GetEndPoint

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 113 · prototype

```
FVector UNavLinkCustomComponent::GetEndPoint() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481632)

Комментарий исходника

```
get link end point in world space
```

<a id="sym-1483290"></a>

## UNavLinkCustomComponent::GetObstacleAreaClass

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 115 · function

```
TSubclassOf<UNavArea> UNavLinkCustomComponent::GetObstacleAreaClass() const
```

AST · строки 115–115

```
115 Возвращает ObstacleAreaClass
```

<a id="sym-1483291"></a>

## UNavLinkCustomComponent::SetMoveReachedLink

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 121 · function

```
void UNavLinkCustomComponent::SetMoveReachedLink(UserClass * TargetOb,typename FOnMoveReachedLink::TMethodPtr<UserClass> InFunc)
```

AST · строки 121–124

```
123 Вызывает SetMoveReachedLink(FOnMoveReachedLink::CreateUObject(TargetOb, InFunc))
```

<a id="sym-1483292"></a>

## UNavLinkCustomComponent::SetMoveReachedLink

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 126 · function

```
void UNavLinkCustomComponent::SetMoveReachedLink(UserClass * TargetOb,typename FOnMoveReachedLink::TConstMethodPtr<UserClass> InFunc)
```

AST · строки 126–129

```
128 Вызывает SetMoveReachedLink(FOnMoveReachedLink::CreateUObject(TargetOb, InFunc))
```

<a id="sym-1483293"></a>

## UNavLinkCustomComponent::SetBroadcastFilter

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 132 · function

```
void UNavLinkCustomComponent::SetBroadcastFilter(UserClass * TargetOb,typename FBroadcastFilter::TMethodPtr<UserClass> InFunc)
```

AST · строки 132–135

```
134 Вызывает SetBroadcastFilter(FBroadcastFilter::CreateUObject(TargetOb, InFunc))
```

<a id="sym-1483294"></a>

## UNavLinkCustomComponent::SetBroadcastFilter

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 137 · function

```
void UNavLinkCustomComponent::SetBroadcastFilter(UserClass * TargetOb,typename FBroadcastFilter::TConstMethodPtr<UserClass> InFunc)
```

AST · строки 137–140

```
139 Вызывает SetBroadcastFilter(FBroadcastFilter::CreateUObject(TargetOb, InFunc))
```

<a id="sym-1483295"></a>

## UNavLinkCustomComponent::OnNavAreaRegistered

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 144 · prototype

```
void UNavLinkCustomComponent::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481598)

<a id="sym-1483296"></a>

## UNavLinkCustomComponent::OnNavAreaUnregistered

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 145 · prototype

```
void UNavLinkCustomComponent::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481599)

<a id="sym-1483297"></a>

## UNavLinkCustomComponent::BroadcastStateChange

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 244 · prototype

```
void UNavLinkCustomComponent::BroadcastStateChange()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481630)

Комментарий исходника

```
notify nearby agents about link changing state
```

<a id="sym-1483298"></a>

## UNavLinkCustomComponent::CollectNearbyAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 247 · prototype

```
void UNavLinkCustomComponent::CollectNearbyAgents(TArray<UObject * > & NotifyList)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481629)

Комментарий исходника

```
gather agents to notify about state change
```

<a id="sym-1483299"></a>

## FNavLinkCustomInstanceData::FNavLinkCustomInstanceData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 262 · prototype

```
FNavLinkCustomInstanceData::FNavLinkCustomInstanceData()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483300"></a>

## FNavLinkCustomInstanceData::FNavLinkCustomInstanceData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 263 · function

```
FNavLinkCustomInstanceData::FNavLinkCustomInstanceData(const UNavLinkCustomComponent * SourceComponent)
```

AST · строки 263–265

```
264 Инициализирует — : FActorComponentInstanceData(SourceComponent)
265 Пустое тело функции.
```

<a id="sym-1483301"></a>

## FNavLinkCustomInstanceData::~FNavLinkCustomInstanceData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 267 · prototype

```
FNavLinkCustomInstanceData::~FNavLinkCustomInstanceData()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483302"></a>

## FNavLinkCustomInstanceData::ContainsData

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 269 · function

```
bool FNavLinkCustomInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–272

```
271 Возвращает true
```

<a id="sym-1483303"></a>

## FNavLinkCustomInstanceData::ApplyToComponent

Source/Runtime/NavigationSystem/Public/NavLinkCustomComponent.h, строка 274 · function

```
void FNavLinkCustomInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 274–282

```
276 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
278 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
280   Вызывает CastChecked<UNavLinkCustomComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1483304"></a>

## INavLinkCustomInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 35 · function

```
INavLinkCustomInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 35–38

```
38 Пустое тело функции.
```

<a id="sym-1483305"></a>

## INavLinkCustomInterface::GetSupportedAgents

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 41 · function

```
void INavLinkCustomInterface::GetSupportedAgents(FNavAgentSelector & OutSupportedAgents) const
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1483306"></a>

## INavLinkCustomInterface::GetLinkAreaClass

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 44 · function

```
TSubclassOf<UNavArea> INavLinkCustomInterface::GetLinkAreaClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1483307"></a>

## INavLinkCustomInterface::GetAuxiliaryId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 46 · function

```
FNavLinkAuxiliaryId INavLinkCustomInterface::GetAuxiliaryId() const
```

AST · строки 46–46

```
46 Возвращает FNavLinkAuxiliaryId::Invalid
```

<a id="sym-1483308"></a>

## INavLinkCustomInterface::GetLinkId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 49 · function

```
uint32 INavLinkCustomInterface::GetLinkId() const
```

AST · строки 49–49

```
49 Возвращает static_cast<uint32>(FNavLinkId::Invalid.GetId())
```

<a id="sym-1483309"></a>

## INavLinkCustomInterface::GetId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 54 · function

```
FNavLinkId INavLinkCustomInterface::GetId() const
```

AST · строки 54–54

```
54 Возвращает FNavLinkId::Invalid
```

<a id="sym-1483310"></a>

## INavLinkCustomInterface::UpdateLinkId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 57 · function

```
void INavLinkCustomInterface::UpdateLinkId(uint32 NewUniqueId)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1483311"></a>

## INavLinkCustomInterface::UpdateLinkId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 60 · function

```
void INavLinkCustomInterface::UpdateLinkId(FNavLinkId NewUniqueId)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1483312"></a>

## INavLinkCustomInterface::GetLinkOwner

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 63 · prototype

```
UObject * INavLinkCustomInterface::GetLinkOwner() const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483090)

Комментарий исходника

```
Get object owner of navigation link, used for creating containers with multiple links
```

<a id="sym-1483313"></a>

## INavLinkCustomInterface::IsLinkPathfindingAllowed

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 68 · function

```
bool INavLinkCustomInterface::IsLinkPathfindingAllowed(const UObject * Querier) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1483314"></a>

## INavLinkCustomInterface::OnLinkMoveStarted

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 73 · function

```
bool INavLinkCustomInterface::OnLinkMoveStarted(class UObject * PathComp,const FVector & DestPoint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-1483315"></a>

## INavLinkCustomInterface::OnLinkMoveFinished

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 76 · function

```
void INavLinkCustomInterface::OnLinkMoveFinished(class UObject * PathComp)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1483316"></a>

## INavLinkCustomInterface::IsLinkUsingCustomReachCondition

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 79 · function

```
bool INavLinkCustomInterface::IsLinkUsingCustomReachCondition(const UObject * PathComp) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1483317"></a>

## INavLinkCustomInterface::HasReachedLinkStart

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 84 · function

```
bool INavLinkCustomInterface::HasReachedLinkStart(const UObject * PathComp,const FVector & CurrentLocation,const FNavPathPoint & LinkStart,const FNavPathPoint & LinkEnd) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1483318"></a>

## INavLinkCustomInterface::GetUniqueId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 87 · prototype

```
uint32 INavLinkCustomInterface::GetUniqueId()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483091)

<a id="sym-1483319"></a>

## INavLinkCustomInterface::UpdateUniqueId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 91 · prototype

```
void INavLinkCustomInterface::UpdateUniqueId(FNavLinkId AlreadyUsedId)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483092)

Комментарий исходника

```
Helper function: bump unique ID numbers above given one
```

<a id="sym-1483320"></a>

## INavLinkCustomInterface::UpdateUniqueId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 94 · function

```
void INavLinkCustomInterface::UpdateUniqueId(uint32 AlreadyUsedId)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1483321"></a>

## INavLinkCustomInterface::GetModifier

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 97 · prototype

```
FNavigationLink INavLinkCustomInterface::GetModifier(const INavLinkCustomInterface * CustomNavLink)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483093)

Комментарий исходника

```
Helper function: create modifier for navigation data export
```

<a id="sym-1483322"></a>

## INavLinkCustomInterface::ResetUniqueId

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 100 · prototype

```
void INavLinkCustomInterface::ResetUniqueId()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483095)

<a id="sym-1483323"></a>

## INavLinkCustomInterface::OnPreWorldInitialization

Source/Runtime/NavigationSystem/Public/NavLinkCustomInterface.h, строка 102 · prototype

```
void INavLinkCustomInterface::OnPreWorldInitialization(UWorld * World,const FWorldInitializationValues IVS)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483094)

<a id="sym-1483324"></a>

## INavLinkHostInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/NavigationSystem/Public/NavLinkHostInterface.h, строка 19 · prototype

```
INavLinkHostInterface::GENERATED_IINTERFACE_BODY()
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1483325"></a>

## INavLinkHostInterface::GetNavigationLinksArray

Source/Runtime/NavigationSystem/Public/NavLinkHostInterface.h, строка 31 · function

```
bool INavLinkHostInterface::GetNavigationLinksArray(TArray<FNavigationLink> & OutLink,TArray<FNavigationSegmentLink> & OutSegments) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1483326"></a>

## UNavLinkRenderingComponent::CreateSceneProxy

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 19 · prototype

```
FPrimitiveSceneProxy * UNavLinkRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481635)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1483327"></a>

## UNavLinkRenderingComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 22 · function

```
bool UNavLinkRenderingComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1483328"></a>

## UNavLinkRenderingComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 23 · function

```
bool UNavLinkRenderingComponent::GetIgnoreBoundsForEditorFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1483329"></a>

## UNavLinkRenderingComponent::ComponentIsTouchingSelectionBox

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 25 · prototype

```
bool UNavLinkRenderingComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481636)

<a id="sym-1483330"></a>

## UNavLinkRenderingComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 26 · prototype

```
bool UNavLinkRenderingComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481637)

<a id="sym-1483331"></a>

## UNavLinkRenderingComponent::CalcBounds

Source/Runtime/NavigationSystem/Public/NavLinkRenderingComponent.h, строка 31 · prototype

```
FBoxSphereBounds UNavLinkRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481634)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1483332"></a>

## FNavLinkRenderingProxy::GetTypeHash

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 22 · prototype

```
SIZE_T FNavLinkRenderingProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481639)

<a id="sym-1483333"></a>

## FNavLinkRenderingProxy::FNavLinkDrawing::FNavLinkDrawing

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 26 · function

```
FNavLinkRenderingProxy::FNavLinkDrawing::FNavLinkDrawing()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1483334"></a>

## FNavLinkRenderingProxy::FNavLinkDrawing::FNavLinkDrawing

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 27 · function

```
FNavLinkRenderingProxy::FNavLinkDrawing::FNavLinkDrawing(const FTransform & InLocalToWorld,const FNavigationLink & Link)
```

AST · строки 27–35

```
28 Инициализирует — : Left(InLocalToWorld.TransformPosition(Link.Left)) , Right(InLocalToWorld.TransformPosition(Link.Right)) , Direction(Link.Direction) , Color(UNavArea::GetColor(Link.GetAreaClass())) , SnapRadius(Link.SnapRadius) , SnapHeight(Link.bUseSnapHeight ? Link.SnapHeight : -1.0f) , SupportedAgentsBits(Link.SupportedAgents.PackedBits)
35 Пустое тело функции.
```

<a id="sym-1483335"></a>

## FNavLinkRenderingProxy::FNavLinkSegmentDrawing::FNavLinkSegmentDrawing

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 47 · function

```
FNavLinkRenderingProxy::FNavLinkSegmentDrawing::FNavLinkSegmentDrawing()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1483336"></a>

## FNavLinkRenderingProxy::FNavLinkSegmentDrawing::FNavLinkSegmentDrawing

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 48 · function

```
FNavLinkRenderingProxy::FNavLinkSegmentDrawing::FNavLinkSegmentDrawing(const FTransform & InLocalToWorld,const FNavigationSegmentLink & Link)
```

AST · строки 48–58

```
49 Инициализирует — : LeftStart(InLocalToWorld.TransformPosition(Link.LeftStart)) , LeftEnd(InLocalToWorld.TransformPosition(Link.LeftEnd)) , RightStart(InLocalToWorld.TransformPosition(Link.RightStart)) , RightEnd(InLocalToWorld.TransformPosition(Link.RightEnd)) , Direction(Link.Direction) , Color(UNavArea::GetColor(Link.GetAreaClass())) , SnapRadius(Link.SnapRadius) , SnapHeight(Link.bUseSnapHeight ? Link.SnapHeight : -1.0f) , SupportedAgentsBits(Link.SupportedAgents.PackedBits)
58 Пустое тело функции.
```

<a id="sym-1483337"></a>

## FNavLinkRenderingProxy::FNavLinkRenderingProxy

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 75 · prototype

```
FNavLinkRenderingProxy::FNavLinkRenderingProxy(const UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481638)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1483338"></a>

## FNavLinkRenderingProxy::GetDynamicMeshElements

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 76 · prototype

```
void FNavLinkRenderingProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481642)

<a id="sym-1483339"></a>

## FNavLinkRenderingProxy::GetViewRelevance

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 77 · prototype

```
FPrimitiveViewRelevance FNavLinkRenderingProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481645)

<a id="sym-1483340"></a>

## FNavLinkRenderingProxy::GetMemoryFootprint

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 78 · prototype

```
uint32 FNavLinkRenderingProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481646)

<a id="sym-1483341"></a>

## FNavLinkRenderingProxy::GetAllocatedSize

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 79 · prototype

```
uint32 FNavLinkRenderingProxy::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481647)

<a id="sym-1483342"></a>

## FNavLinkRenderingProxy::StorePointLinks

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 80 · prototype

```
void FNavLinkRenderingProxy::StorePointLinks(const FTransform & LocalToWorld,const TArray<FNavigationLink> & LinksArray)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481640)

<a id="sym-1483343"></a>

## FNavLinkRenderingProxy::StoreSegmentLinks

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 81 · prototype

```
void FNavLinkRenderingProxy::StoreSegmentLinks(const FTransform & LocalToWorld,const TArray<FNavigationSegmentLink> & LinksArray)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481641)

<a id="sym-1483344"></a>

## FNavLinkRenderingProxy::GetLinkMeshes

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 83 · prototype

```
void FNavLinkRenderingProxy::GetLinkMeshes(const TArray<FNavLinkDrawing> & OffMeshPointLinks,const TArray<FNavLinkSegmentDrawing> & OffMeshSegmentLinks,TArray<float> & StepHeights,FMaterialRenderProxy * const MeshColorInstance,int32 ViewIndex,FMeshElementCollector & Collector,uint32 AgentMask)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481643)

<a id="sym-1483345"></a>

## FNavLinkRenderingProxy::DrawLinks

Source/Runtime/NavigationSystem/Public/NavLinkRenderingProxy.h, строка 86 · prototype

```
void FNavLinkRenderingProxy::DrawLinks(FPrimitiveDrawInterface * PDI,TArray<FNavLinkDrawing> & OffMeshPointLinks,TArray<FNavLinkSegmentDrawing> & OffMeshSegmentLinks,TArray<float> & StepHeights,FMaterialRenderProxy * const MeshColorInstance,uint32 AgentMask)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481644)

Комментарий исходника

```
made static to allow consistent navlinks drawing even if something is drawing links without FNavLinkRenderingProxy
```

<a id="sym-1483346"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(ENavLinkBuilderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1483347"></a>

## FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 30 · prototype

```
FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481651)

<a id="sym-1483348"></a>

## FNavLinkGenerationJumpConfig::~FNavLinkGenerationJumpConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 34 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNavLinkGenerationJumpConfig::~FNavLinkGenerationJumpConfig()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483349"></a>

## FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 35 · prototype

```
FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig(const FNavLinkGenerationJumpConfig &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483350"></a>

## FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 36 · prototype

```
FNavLinkGenerationJumpConfig::FNavLinkGenerationJumpConfig(FNavLinkGenerationJumpConfig &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483351"></a>

## FNavLinkGenerationJumpConfig::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 37 · prototype

```
FNavLinkGenerationJumpConfig & FNavLinkGenerationJumpConfig::operator =(const FNavLinkGenerationJumpConfig &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1483352"></a>

## FNavLinkGenerationJumpConfig::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 38 · prototype

```
FNavLinkGenerationJumpConfig & FNavLinkGenerationJumpConfig::operator =(FNavLinkGenerationJumpConfig &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1483353"></a>

## FNavLinkGenerationJumpConfig::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 137 · prototype

```
bool FNavLinkGenerationJumpConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481652)

Комментарий исходника

```
Implemented for deprecated property cleanup purposes.
```

<a id="sym-1483354"></a>

## FNavLinkGenerationJumpConfig::CopyToDetourConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 141 · prototype

```
void FNavLinkGenerationJumpConfig::CopyToDetourConfig(dtNavLinkBuilderJumpConfig & OutDetourConfig) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481653)

Комментарий исходника

```
Copy configuration to dtNavLinkBuilderJumpConfig.
```

<a id="sym-1483355"></a>

## FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 163 · prototype

```
FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481648)

<a id="sym-1483356"></a>

## FNavLinkGenerationJumpDownConfig::~FNavLinkGenerationJumpDownConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 166 · prototype

```
FNavLinkGenerationJumpDownConfig::~FNavLinkGenerationJumpDownConfig()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483357"></a>

## FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 167 · prototype

```
FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig(const FNavLinkGenerationJumpDownConfig &)
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483358"></a>

## FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 168 · prototype

```
FNavLinkGenerationJumpDownConfig::FNavLinkGenerationJumpDownConfig(FNavLinkGenerationJumpDownConfig &&)
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483359"></a>

## FNavLinkGenerationJumpDownConfig::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 169 · prototype

```
FNavLinkGenerationJumpDownConfig & FNavLinkGenerationJumpDownConfig::operator =(const FNavLinkGenerationJumpDownConfig &)
```

Явное объявление · строки 169–169

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1483360"></a>

## FNavLinkGenerationJumpDownConfig::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 170 · prototype

```
FNavLinkGenerationJumpDownConfig & FNavLinkGenerationJumpDownConfig::operator =(FNavLinkGenerationJumpDownConfig &&)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1483361"></a>

## FNavLinkGenerationJumpDownConfig::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 261 · prototype

```
bool FNavLinkGenerationJumpDownConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481649)

Комментарий исходника

```
Implemented for deprecated property cleanup purposes.
```

<a id="sym-1483362"></a>

## FNavLinkGenerationJumpDownConfig::CopyToDetourConfig

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationConfig.h, строка 265 · prototype

```
void FNavLinkGenerationJumpDownConfig::CopyToDetourConfig(dtNavLinkBuilderJumpDownConfig & OutDetourConfig) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481650)

Комментарий исходника

```
Copy configuration to dtNavLinkBuilderJumpDownConfig.
```

<a id="sym-1483363"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/NavigationSystem/Public/NavMesh/LinkGenerationDebugFlags.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ELinkGenerationDebugFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1483364"></a>

## ANavMeshBoundsVolume::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshBoundsVolume.h, строка 29 · prototype

```
void ANavMeshBoundsVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481659)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1483365"></a>

## ANavMeshBoundsVolume::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshBoundsVolume.h, строка 30 · prototype

```
void ANavMeshBoundsVolume::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481660)

<a id="sym-1483366"></a>

## ANavMeshBoundsVolume::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshBoundsVolume.h, строка 34 · prototype

```
void ANavMeshBoundsVolume::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481656)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1483367"></a>

## ANavMeshBoundsVolume::PostEditUndo

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshBoundsVolume.h, строка 35 · prototype

```
void ANavMeshBoundsVolume::PostEditUndo()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481657)

<a id="sym-1483368"></a>

## ANavMeshBoundsVolume::OnPostEngineInit

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshBoundsVolume.h, строка 38 · prototype

```
void ANavMeshBoundsVolume::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481658)

<a id="sym-1483369"></a>

## FNavMeshNodeFlags::FNavMeshNodeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 22 · function

```
FNavMeshNodeFlags::FNavMeshNodeFlags()
```

AST · строки 22–22

```
22 Инициализирует — : PathFlags(0), Area(0), AreaFlags(0)
22 Пустое тело функции.
```

<a id="sym-1483370"></a>

## FNavMeshNodeFlags::FNavMeshNodeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 23 · function

```
FNavMeshNodeFlags::FNavMeshNodeFlags(const uint32 Flags)
```

AST · строки 23–23

```
23 Инициализирует — : PathFlags((uint8)Flags), Area((uint8)(Flags >> 8)), AreaFlags((uint16)(Flags >> 16))
23 Пустое тело функции.
```

<a id="sym-1483371"></a>

## FNavMeshNodeFlags::Pack

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 24 · function

```
uint32 FNavMeshNodeFlags::Pack() const
```

AST · строки 24–24

```
24 Возвращает PathFlags | ((uint32)Area << 8) | ((uint32)AreaFlags << 16)
```

<a id="sym-1483372"></a>

## FNavMeshNodeFlags::IsNavLink

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 25 · function

```
bool FNavMeshNodeFlags::IsNavLink() const
```

AST · строки 25–25

```
25 Возвращает (PathFlags & RECAST_STRAIGHTPATH_OFFMESH_CONNECTION) != 0
```

<a id="sym-1483373"></a>

## FNavMeshNodeFlags::AddAreaFlags

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 27 · function

```
FNavMeshNodeFlags & FNavMeshNodeFlags::AddAreaFlags(const uint16 InAreaFlags)
```

Границы Ctags · строки 27–31

```
29 Записывает в AreaFlags значение (AreaFlags | InAreaFlags)
30 Возвращает *this
```

<a id="sym-1483374"></a>

## FNavMeshPath::FNavMeshPath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 39 · prototype

```
FNavMeshPath::FNavMeshPath()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481661)

<a id="sym-1483375"></a>

## FNavMeshPath::~FNavMeshPath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 40 · prototype

```
FNavMeshPath::~FNavMeshPath()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481662)

<a id="sym-1483376"></a>

## FNavMeshPath::FNavMeshPath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 42 · prototype

```
FNavMeshPath::FNavMeshPath(const FNavMeshPath &)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481663)

<a id="sym-1483377"></a>

## FNavMeshPath::FNavMeshPath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 43 · prototype

```
FNavMeshPath::FNavMeshPath(FNavMeshPath && Other)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481664)

<a id="sym-1483378"></a>

## FNavMeshPath::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 44 · prototype

```
FNavMeshPath & FNavMeshPath::operator =(const FNavMeshPath & Other)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481665)

<a id="sym-1483379"></a>

## FNavMeshPath::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 45 · prototype

```
FNavMeshPath & FNavMeshPath::operator =(FNavMeshPath && Other)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481666)

<a id="sym-1483380"></a>

## FNavMeshPath::SetWantsStringPulling

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 47 · function

```
void FNavMeshPath::SetWantsStringPulling(const bool bNewWantsStringPulling)
```

Выполняет присваивание bWantsStringPulling из bNewWantsStringPulling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в bWantsStringPulling значение bNewWantsStringPulling
```

<a id="sym-1483381"></a>

## FNavMeshPath::WantsStringPulling

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 48 · function

```
bool FNavMeshPath::WantsStringPulling() const
```

AST · строки 48–48

```
48 Возвращает bWantsStringPulling
```

<a id="sym-1483382"></a>

## FNavMeshPath::IsStringPulled

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 49 · function

```
bool FNavMeshPath::IsStringPulled() const
```

AST · строки 49–49

```
49 Возвращает bStringPulled
```

<a id="sym-1483383"></a>

## FNavMeshPath::PerformStringPulling

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 52 · prototype

```
void FNavMeshPath::PerformStringPulling(const FVector & StartLoc,const FVector & EndLoc)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481672)

Комментарий исходника

```
find string pulled path from PathCorridor
```

<a id="sym-1483384"></a>

## FNavMeshPath::SetWantsPathCorridor

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 54 · function

```
void FNavMeshPath::SetWantsPathCorridor(const bool bNewWantsPathCorridor)
```

Выполняет присваивание bWantsPathCorridor из bNewWantsPathCorridor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в bWantsPathCorridor значение bNewWantsPathCorridor
```

<a id="sym-1483385"></a>

## FNavMeshPath::WantsPathCorridor

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 55 · function

```
bool FNavMeshPath::WantsPathCorridor() const
```

AST · строки 55–55

```
55 Возвращает bWantsPathCorridor
```

<a id="sym-1483386"></a>

## FNavMeshPath::GetPathCorridorEdges

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 57 · function

```
const TArray<FNavigationPortalEdge> & FNavMeshPath::GetPathCorridorEdges() const
```

Границы Ctags · строки 57–57

```
57 Возвращает bCorridorEdgesGenerated ? PathCorridorEdges : GeneratePathCorridorEdges()
```

<a id="sym-1483387"></a>

## FNavMeshPath::SetPathCorridorEdges

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 58 · function

```
void FNavMeshPath::SetPathCorridorEdges(const TArray<FNavigationPortalEdge> & InPathCorridorEdges)
```

AST · строки 58–58

```
58 Записывает в PathCorridorEdges значение InPathCorridorEdges
58 Записывает в bCorridorEdgesGenerated значение true
```

<a id="sym-1483388"></a>

## FNavMeshPath::OnPathCorridorUpdated

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 60 · function

```
void FNavMeshPath::OnPathCorridorUpdated()
```

Выполняет присваивание bCorridorEdgesGenerated из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в bCorridorEdgesGenerated значение false
```

<a id="sym-1483389"></a>

## FNavMeshPath::DebugDraw

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 62 · prototype

```
void FNavMeshPath::DebugDraw(const ANavigationData * NavData,const FColor PathColor,UCanvas * Canvas,const bool bPersistent,const float LifeTime,const uint32 NextPathPointIndex=0) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481680)

<a id="sym-1483390"></a>

## FNavMeshPath::ContainsWithSameEnd

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 64 · prototype

```
bool FNavMeshPath::ContainsWithSameEnd(const FNavMeshPath * Other) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481681)

<a id="sym-1483391"></a>

## FNavMeshPath::OffsetFromCorners

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 66 · prototype

```
void FNavMeshPath::OffsetFromCorners(FVector::FReal Distance)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481678)

<a id="sym-1483392"></a>

## FNavMeshPath::ApplyFlags

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 68 · prototype

```
void FNavMeshPath::ApplyFlags(int32 NavDataFlags)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481676)

<a id="sym-1483393"></a>

## FNavMeshPath::ResetForRepath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 70 · prototype

```
void FNavMeshPath::ResetForRepath()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481667)

<a id="sym-1483394"></a>

## FNavMeshPath::GetNodeFlags

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 73 · prototype

```
bool FNavMeshPath::GetNodeFlags(int32 NodeIdx,FNavMeshNodeFlags & Flags) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481686)

Комментарий исходника

```
get flags of path point or corridor poly (depends on bStringPulled flag)
```

<a id="sym-1483395"></a>

## FNavMeshPath::GetCostFromNode

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 76 · function

```
FVector::FReal FNavMeshPath::GetCostFromNode(NavNodeRef PathNode) const
```

AST · строки 76–76

```
76 Возвращает GetCostFromIndex(PathCorridor.Find(PathNode) + 1)
```

<a id="sym-1483396"></a>

## FNavMeshPath::GetCostFromIndex

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 79 · function

```
FVector::FReal FNavMeshPath::GetCostFromIndex(int32 PathPointIndex) const
```

AST · строки 79–89

```
81 Объявляет — FVector::FReal TotalCost = 0.f;
82 Объявляет — const FVector::FReal* Cost = PathCorridorCost.GetData();
83 Цикл — for (int32 PolyIndex = PathPointIndex; PolyIndex < PathCorridorCost.Num(); ++PolyIndex, ++Cost)
85   Обновляет TotalCost операцией += с *Cost
88 Возвращает TotalCost
```

<a id="sym-1483397"></a>

## FNavMeshPath::GetTotalPathLength

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 91 · function

```
FVector::FReal FNavMeshPath::GetTotalPathLength() const
```

AST · строки 91–94

```
93 Возвращает bStringPulled ? GetStringPulledLength(0) : GetPathCorridorLength(0)
```

<a id="sym-1483398"></a>

## FNavMeshPath::GetNodeRefIndex

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 96 · function

```
int32 FNavMeshPath::GetNodeRefIndex(const NavNodeRef NodeRef) const
```

Возвращает результат PathCorridor.Find с аргументами NodeRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает PathCorridor.Find(NodeRef)
```

<a id="sym-1483399"></a>

## FNavMeshPath::ContainsNode

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 99 · function

```
bool FNavMeshPath::ContainsNode(NavNodeRef NodeRef) const
```

Возвращает результат PathCorridor.Contains с аргументами NodeRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает PathCorridor.Contains(NodeRef)
```

<a id="sym-1483400"></a>

## FNavMeshPath::ContainsCustomLink

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 101 · function

```
bool FNavMeshPath::ContainsCustomLink(FNavLinkId UniqueLinkId) const
```

Возвращает результат CustomNavLinkIds.Contains с аргументами UniqueLinkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает CustomNavLinkIds.Contains(UniqueLinkId)
```

<a id="sym-1483401"></a>

## FNavMeshPath::ContainsAnyCustomLink

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 102 · function

```
bool FNavMeshPath::ContainsAnyCustomLink() const
```

AST · строки 102–102

```
102 Возвращает CustomNavLinkIds.Num() > 0
```

<a id="sym-1483402"></a>

## FNavMeshPath::IsPathSegmentANavLink

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 104 · prototype

```
bool FNavMeshPath::IsPathSegmentANavLink(const int32 PathSegmentStartIndex) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481679)

<a id="sym-1483403"></a>

## FNavMeshPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 106 · prototype

```
bool FNavMeshPath::DoesIntersectBox(const FBox & Box,uint32 StartingIndex=0,int32 * IntersectingSegmentIndex=NULL,FVector * AgentExtent=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481684)

<a id="sym-1483404"></a>

## FNavMeshPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 107 · prototype

```
bool FNavMeshPath::DoesIntersectBox(const FBox & Box,const FVector & AgentLocation,uint32 StartingIndex=0,int32 * IntersectingSegmentIndex=NULL,FVector * AgentExtent=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481685)

<a id="sym-1483405"></a>

## FNavMeshPath::GetSegmentDirection

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 109 · prototype

```
FVector FNavMeshPath::GetSegmentDirection(uint32 SegmentEndIndex) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481687)

Комментарий исходника

```
retrieves normalized direction vector to given path segment. If path is not string pulled navigation corridor is being used
```

<a id="sym-1483406"></a>

## FNavMeshPath::Invert

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 111 · prototype

```
void FNavMeshPath::Invert()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481688)

<a id="sym-1483407"></a>

## FNavMeshPath::DoesPathIntersectBoxImplementation

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 114 · prototype

```
bool FNavMeshPath::DoesPathIntersectBoxImplementation(const FBox & Box,const FVector & StartLocation,uint32 StartingIndex,int32 * IntersectingSegmentIndex,FVector * AgentExtent) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481683)

<a id="sym-1483408"></a>

## FNavMeshPath::InternalResetNavMeshPath

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 115 · prototype

```
void FNavMeshPath::InternalResetNavMeshPath()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481668)

<a id="sym-1483409"></a>

## FNavMeshPath::DescribeSelfToVisLog

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 120 · prototype

```
void FNavMeshPath::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481689)

<a id="sym-1483410"></a>

## FNavMeshPath::GetDescription

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 121 · prototype

```
FString FNavMeshPath::GetDescription() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481690)

<a id="sym-1483411"></a>

## FNavMeshPath::GetStringPulledLength

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 128 · prototype

```
FVector::FReal FNavMeshPath::GetStringPulledLength(const int32 StartingPoint) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481669)

Комментарий исходника

```
calculates total length of string pulled path. Does not generate string pulled
path if it's not already generated (see bWantsStringPulling and bStrigPulled)
Internal use only
```

<a id="sym-1483412"></a>

## FNavMeshPath::GetPathCorridorLength

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 133 · prototype

```
FVector::FReal FNavMeshPath::GetPathCorridorLength(const int32 StartingEdge) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481670)

Комментарий исходника

```
calculates estimated length of path expressed as sequence of navmesh edges.
It basically sums up distances between every subsequent nav edge pair edge middles.
Internal use only
```

<a id="sym-1483413"></a>

## FNavMeshPath::GeneratePathCorridorEdges

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshPath.h, строка 138 · prototype

```
const TArray<FNavigationPortalEdge> & FNavMeshPath::GeneratePathCorridorEdges() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481671)

Комментарий исходника

```
it's only const to be callable in const environment. It's not supposed to be called directly externally anyway,
just as part of retrieving corridor on demand or generating it in internal processes. It fills a mutable
array.
```

<a id="sym-1483414"></a>

## FNavMeshSceneProxyData::FDebugPoint::FDebugPoint

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 66 · function

```
FNavMeshSceneProxyData::FDebugPoint::FDebugPoint(const FVector & InPosition,const FColor & InColor,const float InSize)
```

AST · строки 66–66

```
66 Инициализирует — : Position(InPosition), Color(InColor), Size(InSize)
66 Пустое тело функции.
```

<a id="sym-1483415"></a>

## FNavMeshSceneProxyData::FDebugText::FDebugText

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 87 · function

```
FNavMeshSceneProxyData::FDebugText::FDebugText()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1483416"></a>

## FNavMeshSceneProxyData::FDebugText::FDebugText

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 88 · function

```
FNavMeshSceneProxyData::FDebugText::FDebugText(const FVector & InLocation,const FString & InText)
```

AST · строки 88–88

```
88 Инициализирует — : Location(InLocation), Text(InText)
88 Пустое тело функции.
```

<a id="sym-1483417"></a>

## FNavMeshSceneProxyData::FDebugText::FDebugText

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 89 · function

```
FNavMeshSceneProxyData::FDebugText::FDebugText(const FString & InText)
```

AST · строки 89–89

```
89 Инициализирует — : Location(FNavigationSystem::InvalidLocation), Text(InText)
89 Пустое тело функции.
```

<a id="sym-1483418"></a>

## FNavMeshSceneProxyData::FNavMeshSceneProxyData

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 101 · function

```
FNavMeshSceneProxyData::FNavMeshSceneProxyData()
```

AST · строки 101–102

```
101 Инициализирует — : NavMeshDrawOffset(0, 0, 10.f), bDataGathered(false), bNeedsNewData(true), NavDetailFlags(0)
102 Пустое тело функции.
```

<a id="sym-1483419"></a>

## FNavMeshSceneProxyData::Reset

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 104 · prototype

```
void FNavMeshSceneProxyData::Reset()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481711)

<a id="sym-1483420"></a>

## FNavMeshSceneProxyData::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 105 · prototype

```
void FNavMeshSceneProxyData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481712)

<a id="sym-1483421"></a>

## FNavMeshSceneProxyData::GetAllocatedSize

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 106 · prototype

```
uint32 FNavMeshSceneProxyData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481713)

<a id="sym-1483422"></a>

## FNavMeshSceneProxyData::GatherData

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 110 · prototype

```
void FNavMeshSceneProxyData::GatherData(const ARecastNavMesh * NavMesh,int32 InNavDetailFlags,const TArray<int32> & TileSet)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481714)

<a id="sym-1483423"></a>

## FNavMeshSceneProxyData::GatherData

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 111 · prototype

```
void FNavMeshSceneProxyData::GatherData(const ARecastNavMesh * NavMesh,int32 InNavDetailFlags,const TArray<struct FNavTileRef> & TileSet)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481715)

<a id="sym-1483424"></a>

## FNavMeshSceneProxyData::AddMeshForInternalData

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 114 · prototype

```
void FNavMeshSceneProxyData::AddMeshForInternalData(const struct FRecastInternalDebugData & InInternalData)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481725)

<a id="sym-1483425"></a>

## FNavMeshSceneProxy::GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 125 · prototype

```
SIZE_T FNavMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481726)

<a id="sym-1483426"></a>

## FNavMeshSceneProxy::FNavMeshSceneProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 127 · prototype

```
FNavMeshSceneProxy::FNavMeshSceneProxy(const UPrimitiveComponent * InComponent,FNavMeshSceneProxyData * InProxyData,bool ForceToRender=false)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481727)

<a id="sym-1483427"></a>

## FNavMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 130 · prototype

```
void FNavMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481729)

<a id="sym-1483428"></a>

## FNavMeshSceneProxy::GetViewRelevance

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 133 · prototype

```
FPrimitiveViewRelevance FNavMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481731)

<a id="sym-1483429"></a>

## FNavMeshSceneProxy::GetMemoryFootprint

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 135 · function

```
uint32 FNavMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 135–135

```
135 Возвращает sizeof(*this) + GetAllocatedSizeInternal()
```

<a id="sym-1483430"></a>

## FNavMeshSceneProxy::GetAllocatedSizeInternal

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 136 · prototype

```
uint32 FNavMeshSceneProxy::GetAllocatedSizeInternal(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1483431"></a>

## FNavMeshDebugDrawDelegateHelper::FNavMeshDebugDrawDelegateHelper

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 162 · function

```
FNavMeshDebugDrawDelegateHelper::FNavMeshDebugDrawDelegateHelper()
```

AST · строки 162–166

```
163 Инициализирует — : bForceRendering(false) , bNeedsNewData(false)
165 Пустое тело функции.
```

<a id="sym-1483432"></a>

## FNavMeshDebugDrawDelegateHelper::SetupFromProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 168 · function

```
void FNavMeshDebugDrawDelegateHelper::SetupFromProxy(const FNavMeshSceneProxy * InSceneProxy)
```

AST · строки 168–174

```
170 Вызывает DebugLabels.Reset()
171 Вызывает DebugLabels.Append(InSceneProxy->ProxyData.DebugLabels)
172 Записывает в bForceRendering значение InSceneProxy->bForceRendering
173 Записывает в bNeedsNewData значение InSceneProxy->ProxyData.bNeedsNewData
```

<a id="sym-1483433"></a>

## FNavMeshDebugDrawDelegateHelper::Reset

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 176 · function

```
void FNavMeshDebugDrawDelegateHelper::Reset()
```

AST · строки 176–180

```
178 Вызывает DebugLabels.Reset()
179 Записывает в bNeedsNewData значение true
```

<a id="sym-1483434"></a>

## FNavMeshDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 183 · prototype

```
void FNavMeshDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481730)

<a id="sym-1483435"></a>

## UNavMeshRenderingComponent::ForceUpdate

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 198 · function

```
void UNavMeshRenderingComponent::ForceUpdate()
```

Выполняет присваивание bForceUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в bForceUpdate значение true
```

<a id="sym-1483436"></a>

## UNavMeshRenderingComponent::IsForcingUpdate

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 199 · function

```
bool UNavMeshRenderingComponent::IsForcingUpdate() const
```

AST · строки 199–199

```
199 Возвращает bForceUpdate
```

<a id="sym-1483437"></a>

## UNavMeshRenderingComponent::IsNavigationShowFlagSet

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 201 · prototype

```
bool UNavMeshRenderingComponent::IsNavigationShowFlagSet(const UWorld * World)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481735)

<a id="sym-1483438"></a>

## UNavMeshRenderingComponent::OnRegister

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 204 · prototype

```
void UNavMeshRenderingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481737)

<a id="sym-1483439"></a>

## UNavMeshRenderingComponent::OnUnregister

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 205 · prototype

```
void UNavMeshRenderingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481738)

<a id="sym-1483440"></a>

## UNavMeshRenderingComponent::CreateDebugSceneProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 208 · prototype

```
FDebugRenderSceneProxy * UNavMeshRenderingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481740)

<a id="sym-1483441"></a>

## UNavMeshRenderingComponent::GetDebugDrawDelegateHelper

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 210 · function

```
FDebugDrawDelegateHelper & UNavMeshRenderingComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 210–210

```
210 Возвращает NavMeshDebugDrawDelegateManager
```

<a id="sym-1483442"></a>

## UNavMeshRenderingComponent::CalcBounds

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 214 · prototype

```
FBoxSphereBounds UNavMeshRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481741)

<a id="sym-1483443"></a>

## UNavMeshRenderingComponent::GatherData

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 218 · prototype

```
void UNavMeshRenderingComponent::GatherData(const ARecastNavMesh & NavMesh,FNavMeshSceneProxyData & OutProxyData) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481739)

Комментарий исходника

```
Gathers drawable information from NavMesh and puts it in OutProxyData. 
Override to add additional information to OutProxyData.
```

<a id="sym-1483444"></a>

## UNavMeshRenderingComponent::TimerFunction

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 220 · prototype

```
void UNavMeshRenderingComponent::TimerFunction()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481736)

<a id="sym-1483445"></a>

## FNavMeshRenderingHelpers::AddVertex

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 235 · prototype

```
void FNavMeshRenderingHelpers::AddVertex(FNavMeshSceneProxyData::FDebugMeshData & MeshData,const FVector & Pos,const FColor Color=FColor::White)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481705)

<a id="sym-1483446"></a>

## FNavMeshRenderingHelpers::AddTriangleIndices

Source/Runtime/NavigationSystem/Public/NavMesh/NavMeshRenderingComponent.h, строка 237 · prototype

```
void FNavMeshRenderingHelpers::AddTriangleIndices(FNavMeshSceneProxyData::FDebugMeshData & MeshData,int32 V0,int32 V1,int32 V2)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481706)

<a id="sym-1483447"></a>

## FNavTestSceneProxy::GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 25 · prototype

```
SIZE_T FNavTestSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481742)

<a id="sym-1483448"></a>

## FNavTestSceneProxy::FNodeDebugData::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 38 · function

```
bool FNavTestSceneProxy::FNodeDebugData::operator ==(const FNodeDebugData & Other) const
```

Результат определяет оператор == для левого операнда PolyRef и правого операнда Other.PolyRef.

AST · строки 38–41

```
40 Возвращает PolyRef == Other.PolyRef
```

<a id="sym-1483449"></a>

## FNavTestSceneProxy::GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 42 · function

```
uint32 FNavTestSceneProxy::GetTypeHash(const FNodeDebugData & Other)
```

AST · строки 42–45

```
44 Возвращает ::GetTypeHash(Other.PolyRef)
```

<a id="sym-1483450"></a>

## FNavTestSceneProxy::FNavTestSceneProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 48 · prototype

```
FNavTestSceneProxy::FNavTestSceneProxy(const UNavTestRenderingComponent * InComponent)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481743)

<a id="sym-1483451"></a>

## FNavTestSceneProxy::GetDynamicMeshElements

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 50 · prototype

```
void FNavTestSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481744)

<a id="sym-1483452"></a>

## FNavTestSceneProxy::GatherPathPoints

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 52 · prototype

```
void FNavTestSceneProxy::GatherPathPoints()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481745)

<a id="sym-1483453"></a>

## FNavTestSceneProxy::GatherPathStep

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 54 · prototype

```
void FNavTestSceneProxy::GatherPathStep()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481746)

<a id="sym-1483454"></a>

## FNavTestSceneProxy::LocationInView

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 56 · function

```
bool FNavTestSceneProxy::LocationInView(const FVector & Location,const FSceneView * View)
```

Возвращает результат View->ViewFrustum.IntersectBox с аргументами Location, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает View->ViewFrustum.IntersectBox(Location, FVector::ZeroVector)
```

<a id="sym-1483455"></a>

## FNavTestSceneProxy::GetViewRelevance

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 61 · prototype

```
FPrimitiveViewRelevance FNavTestSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481747)

<a id="sym-1483456"></a>

## FNavTestSceneProxy::GetMemoryFootprint

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 63 · function

```
uint32 FNavTestSceneProxy::GetMemoryFootprint() const
```

AST · строки 63–63

```
63 Возвращает sizeof(*this) + GetAllocatedSizeInternal()
```

<a id="sym-1483457"></a>

## FNavTestSceneProxy::GetAllocatedSizeInternal

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 66 · prototype

```
uint32 FNavTestSceneProxy::GetAllocatedSizeInternal() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481748)

<a id="sym-1483458"></a>

## FNavTestDebugDrawDelegateHelper::FNavTestDebugDrawDelegateHelper

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 93 · function

```
FNavTestDebugDrawDelegateHelper::FNavTestDebugDrawDelegateHelper()
```

AST · строки 93–95

```
93 Инициализирует — : bShowBestPath(false), bShowDiff(false)
94 Пустое тело функции.
```

<a id="sym-1483459"></a>

## FNavTestDebugDrawDelegateHelper::SetupFromProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 97 · prototype

```
void FNavTestDebugDrawDelegateHelper::SetupFromProxy(const FNavTestSceneProxy * InSceneProxy)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481749)

<a id="sym-1483460"></a>

## FNavTestDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 100 · prototype

```
void FNavTestDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481750)

<a id="sym-1483461"></a>

## UNavTestRenderingComponent::CalcBounds

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 121 · prototype

```
FBoxSphereBounds UNavTestRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481752)

<a id="sym-1483462"></a>

## UNavTestRenderingComponent::CreateDebugSceneProxy

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 124 · prototype

```
FDebugRenderSceneProxy * UNavTestRenderingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481751)

<a id="sym-1483463"></a>

## UNavTestRenderingComponent::GetDebugDrawDelegateHelper

Source/Runtime/NavigationSystem/Public/NavMesh/NavTestRenderingComponent.h, строка 125 · function

```
FDebugDrawDelegateHelper & UNavTestRenderingComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 125–125

```
125 Возвращает NavTestDebugDrawDelegateHelper
```

<a id="sym-1483464"></a>

## FPImplRecastNavMesh::FPImplRecastNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 40 · prototype

```
FPImplRecastNavMesh::FPImplRecastNavMesh(ARecastNavMesh * Owner)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481784)

Комментарий исходника

```
Constructor
```

<a id="sym-1483465"></a>

## FPImplRecastNavMesh::~FPImplRecastNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 43 · prototype

```
FPImplRecastNavMesh::~FPImplRecastNavMesh()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481785)

Комментарий исходника

```
Dtor
```

<a id="sym-1483466"></a>

## FPImplRecastNavMesh::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 50 · prototype

```
void FPImplRecastNavMesh::Serialize(FArchive & Ar,int32 NavMeshVersion)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481787)

Комментарий исходника

```
Serialization.
@param Ar - The archive with which to serialize.
@returns true if serialization was successful.
```

<a id="sym-1483467"></a>

## FPImplRecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 58 · prototype

```
bool FPImplRecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,int32 TileIndex) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481846)

Комментарий исходника

```
Gather debug geometry.
@params OutGeometry Output geometry.
@params TileIndex Used to collect geometry for a specific tile, INDEX_NONE will gather all tiles.
@return True if done collecting.
```

<a id="sym-1483468"></a>

## FPImplRecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 65 · prototype

```
bool FPImplRecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,FNavTileRef TileRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481847)

Комментарий исходника

```
Gather debug geometry.
@params OutGeometry Output geometry.
@params TileRef Used to collect geometry for a specific tile, an invalid FNavTileRef will gather all tiles.
@return True if done collecting.
```

<a id="sym-1483469"></a>

## FPImplRecastNavMesh::GetNavMeshBounds

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 68 · prototype

```
FBox FPImplRecastNavMesh::GetNavMeshBounds() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481851)

Комментарий исходника

```
Returns bounding box for the whole navmesh.
```

<a id="sym-1483470"></a>

## FPImplRecastNavMesh::GetNavMeshTileXY

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 71 · prototype

```
bool FPImplRecastNavMesh::GetNavMeshTileXY(const FVector & Point,int32 & OutX,int32 & OutY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481852)

Комментарий исходника

```
Retrieves XY coordinates of tile specified by position
```

<a id="sym-1483471"></a>

## FPImplRecastNavMesh::GetNavMeshTilesIn

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 74 · prototype

```
void FPImplRecastNavMesh::GetNavMeshTilesIn(const TArray<FBox> & InclusionBounds,TArray<FNavTileRef> & OutRefs) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481853)

Комментарий исходника

```
Retrieves list of tiles that intersect specified bounds
```

<a id="sym-1483472"></a>

## FPImplRecastNavMesh::GetNavMeshTilesCount

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 77 · function

```
int32 FPImplRecastNavMesh::GetNavMeshTilesCount() const
```

AST · строки 77–77

```
77 Возвращает DetourNavMesh ? DetourNavMesh->getMaxTiles() : 0
```

<a id="sym-1483473"></a>

## FPImplRecastNavMesh::FindPath

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 82 · prototype

```
ENavigationQueryResult::Type FPImplRecastNavMesh::FindPath(const FVector & StartLoc,const FVector & EndLoc,const FVector::FReal CostLimit,const bool bRequireNavigableEndLocation,FNavMeshPath & Path,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481792)

Комментарий исходника

```
Generates path from the given query. Synchronous.
```

<a id="sym-1483474"></a>

## FPImplRecastNavMesh::TestPath

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 85 · prototype

```
ENavigationQueryResult::Type FPImplRecastNavMesh::TestPath(const FVector & StartLoc,const FVector & EndLoc,const bool bRequireNavigableEndLocation,const FNavigationQueryFilter & Filter,const UObject * Owner,int32 * NumVisitedNodes=0) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481795)

Комментарий исходника

```
Check if path exists
```

<a id="sym-1483475"></a>

## FPImplRecastNavMesh::FindPathCustomAStar

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 88 · prototype

```
ENavigationQueryResult::Type FPImplRecastNavMesh::FindPathCustomAStar(TRecastAStartGraph & RecastGraphWrapper,TRecastAStar & AStarAlgo,const FVector & StartLoc,const FVector & EndLoc,const FVector::FReal CostLimit,FNavMeshPath & Path,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483545)

<a id="sym-1483476"></a>

## FPImplRecastNavMesh::Raycast

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 91 · prototype

```
void FPImplRecastNavMesh::Raycast(const FVector & StartLoc,const FVector & EndLoc,const FNavigationQueryFilter & InQueryFilter,const UObject * Owner,ARecastNavMesh::FRaycastResult & RaycastResult,NavNodeRef StartNode=INVALID_NAVNODEREF) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481791)

Комментарий исходника

```
Checks if the whole segment is in navmesh
```

<a id="sym-1483477"></a>

## FPImplRecastNavMesh::DebugPathfinding

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 95 · prototype

```
int32 FPImplRecastNavMesh::DebugPathfinding(const FVector & StartLoc,const FVector & EndLoc,const FVector::FReal CostLimit,const bool bRequireNavigableEndLocation,const FNavigationQueryFilter & Filter,const UObject * Owner,TArray<FRecastDebugPathfindingData> & Steps)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481804)

Комментарий исходника

```
Generates path from given query and collect data for every step of A* algorithm
```

<a id="sym-1483478"></a>

## FPImplRecastNavMesh::GetRandomPoint

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 98 · prototype

```
FNavLocation FPImplRecastNavMesh::GetRandomPoint(const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481806)

Комментарий исходника

```
Returns a random location on the navmesh.
```

<a id="sym-1483479"></a>

## FPImplRecastNavMesh::TestClusterPath

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 102 · prototype

```
ENavigationQueryResult::Type FPImplRecastNavMesh::TestClusterPath(const FVector & StartLoc,const FVector & EndLoc,int32 * NumVisitedNodes=0) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481796)

Комментарий исходника

```
Check if path exists using cluster graph
```

<a id="sym-1483480"></a>

## FPImplRecastNavMesh::GetRandomPointInCluster

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 105 · prototype

```
bool FPImplRecastNavMesh::GetRandomPointInCluster(NavNodeRef ClusterRef,FNavLocation & OutLocation) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481807)

Комментарий исходника

```
Returns a random location on the navmesh within cluster
```

<a id="sym-1483481"></a>

## FPImplRecastNavMesh::FindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 112 · prototype

```
bool FPImplRecastNavMesh::FindMoveAlongSurface(const FNavLocation & StartLocation,const FVector & TargetPosition,FNavLocation & OutLocation,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481808)

Комментарий исходника

```
Tries to move current nav location towards target constrained to navigable area. Faster than ProjectPointToNavmesh.
@param OutLocation if successful this variable will be filed with result
@return true if successful, false otherwise
```

<a id="sym-1483482"></a>

## FPImplRecastNavMesh::ProjectPointToNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 114 · prototype

```
bool FPImplRecastNavMesh::ProjectPointToNavMesh(const FVector & Point,FNavLocation & Result,const FVector & Extent,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481809)

<a id="sym-1483483"></a>

## FPImplRecastNavMesh::ProjectPointMulti

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 117 · prototype

```
bool FPImplRecastNavMesh::ProjectPointMulti(const FVector & Point,TArray<FNavLocation> & OutLocations,const FVector & Extent,FVector::FReal MinZ,FVector::FReal MaxZ,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481810)

Комментарий исходника

```
Project single point and grab all vertical intersections
```

<a id="sym-1483484"></a>

## FPImplRecastNavMesh::FindNearestPoly

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 121 · prototype

```
NavNodeRef FPImplRecastNavMesh::FindNearestPoly(FVector const & Loc,FVector const & Extent,const FNavigationQueryFilter & Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481811)

Комментарий исходника

```
Returns nearest navmesh polygon to Loc, or INVALID_NAVNODEREF if Loc is not on the navmesh.
```

<a id="sym-1483485"></a>

## FPImplRecastNavMesh::FindPolysAroundCircle

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 124 · prototype

```
bool FPImplRecastNavMesh::FindPolysAroundCircle(const FVector & CenterPos,const NavNodeRef CenterNodeRef,const FVector::FReal Radius,const FNavigationQueryFilter & Filter,const UObject * Owner,TArray<NavNodeRef> * OutPolys=nullptr,TArray<NavNodeRef> * OutPolysParent=nullptr,TArray<float> * OutPolysCost=nullptr,int32 * OutPolysCount=nullptr) const
```

Комментарий исходника

```
Finds the polygons along the navigation graph that touch the specified circle. Return true if found any.
```

<a id="sym-1483486"></a>

## FPImplRecastNavMesh::GetPolysWithinPathingDistance

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 130 · prototype

```
bool FPImplRecastNavMesh::GetPolysWithinPathingDistance(FVector const & StartLoc,const FVector::FReal PathingDistance,const FNavigationQueryFilter & Filter,const UObject * Owner,TArray<NavNodeRef> & FoundPolys,FRecastDebugPathfindingData * DebugData) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481813)

Комментарий исходника

```
Retrieves all polys within given pathing distance from StartLocation.
@NOTE query is not using string-pulled path distance (for performance reasons),
	it measured distance between middles of portal edges, do you might want to 
	add an extra margin to PathingDistance
```

<a id="sym-1483487"></a>

## FPImplRecastNavMesh::GetEdgesForPathCorridor

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 135 · prototype

```
void FPImplRecastNavMesh::GetEdgesForPathCorridor(const TArray<NavNodeRef> * PathCorridor,TArray<FNavigationPortalEdge> * PathCorridorEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481837)

Комментарий исходника

```
@todo document
```

<a id="sym-1483488"></a>

## FPImplRecastNavMesh::FindStraightPath

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 138 · prototype

```
bool FPImplRecastNavMesh::FindStraightPath(const FVector & StartLoc,const FVector & EndLoc,const TArray<NavNodeRef> & PathCorridor,TArray<FNavPathPoint> & PathPoints,TArray<FNavLinkId> * CustomLinks=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481800)

Комментарий исходника

```
finds stringpulled path from given corridor
```

<a id="sym-1483489"></a>

## FPImplRecastNavMesh::FilterPolys

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 141 · prototype

```
bool FPImplRecastNavMesh::FilterPolys(TArray<NavNodeRef> & PolyRefs,const FRecastQueryFilter * Filter,const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481838)

Комментарий исходника

```
Filters nav polys in PolyRefs with Filter
```

<a id="sym-1483490"></a>

## FPImplRecastNavMesh::GetPolysInTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 145 · prototype

```
bool FPImplRecastNavMesh::GetPolysInTile(int32 TileIndex,TArray<FNavPoly> & Polys) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481839)

Комментарий исходника

```
Get all polys from tile
```

<a id="sym-1483491"></a>

## FPImplRecastNavMesh::UpdateNavigationLinkArea

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 148 · prototype

```
void FPImplRecastNavMesh::UpdateNavigationLinkArea(FNavLinkId UserId,uint8 AreaType,uint16 PolyFlags) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481814)

Комментарий исходника

```
Updates area on polygons creating point-to-point connection with given UserId
```

<a id="sym-1483492"></a>

## FPImplRecastNavMesh::UpdateSegmentLinkArea

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 152 · prototype

```
void FPImplRecastNavMesh::UpdateSegmentLinkArea(int32 UserId,uint8 AreaType,uint16 PolyFlags) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481815)

Комментарий исходника

```
Updates area on polygons creating segment-to-segment connection with given UserId
```

<a id="sym-1483493"></a>

## FPImplRecastNavMesh::ProcessSegmentLinksForTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 155 · prototype

```
void FPImplRecastNavMesh::ProcessSegmentLinksForTile(FNavTileRef TileRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481816)

Комментарий исходника

```
Creates segment link connections for the give tile
```

<a id="sym-1483494"></a>

## FPImplRecastNavMesh::ProcessSegmentLinksForTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 158 · prototype

```
void FPImplRecastNavMesh::ProcessSegmentLinksForTile(FNavTileRef TileRef,uint32 MaxSkippedNeigborTiles,dtTileRef * OutSkippedNeigborTiles,uint32 & OutNumSkippedNeigborTiles) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481817)

Комментарий исходника

```
Creates segment link connections for the give tile and stores the list of indices skipped to avoid generating duplicate links
```

<a id="sym-1483495"></a>

## FPImplRecastNavMesh::GetPolyCenter

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 162 · prototype

```
bool FPImplRecastNavMesh::GetPolyCenter(NavNodeRef PolyID,FVector & OutCenter) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481818)

Комментарий исходника

```
Retrieves center of the specified polygon. Returns false on error.
```

<a id="sym-1483496"></a>

## FPImplRecastNavMesh::GetPolyVerts

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 164 · prototype

```
bool FPImplRecastNavMesh::GetPolyVerts(NavNodeRef PolyID,TArray<FVector> & OutVerts) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481819)

Комментарий исходника

```
Retrieves the vertices for the specified polygon. Returns false on error.
```

<a id="sym-1483497"></a>

## FPImplRecastNavMesh::GetRandomPointInPoly

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 166 · prototype

```
bool FPImplRecastNavMesh::GetRandomPointInPoly(NavNodeRef PolyID,FVector & OutPoint) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481820)

Комментарий исходника

```
Retrieves a random point inside the specified polygon. Returns false on error.
```

<a id="sym-1483498"></a>

## FPImplRecastNavMesh::GetPolySurfaceArea

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 168 · prototype

```
FVector::FReal FPImplRecastNavMesh::GetPolySurfaceArea(NavNodeRef PolyID) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481821)

Комментарий исходника

```
Retrieves the surface area of the specified polygon. Returns 0 on error.
```

<a id="sym-1483499"></a>

## FPImplRecastNavMesh::GetPolyData

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 170 · prototype

```
bool FPImplRecastNavMesh::GetPolyData(NavNodeRef PolyID,uint16 & Flags,uint8 & AreaType) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481824)

Комментарий исходника

```
Retrieves the flags for the specified polygon. Returns false on error.
```

<a id="sym-1483500"></a>

## FPImplRecastNavMesh::GetPolyAreaID

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 172 · prototype

```
uint32 FPImplRecastNavMesh::GetPolyAreaID(NavNodeRef PolyID) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481822)

Комментарий исходника

```
Retrieves area ID for the specified polygon.
```

<a id="sym-1483501"></a>

## FPImplRecastNavMesh::SetPolyAreaID

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 174 · prototype

```
void FPImplRecastNavMesh::SetPolyAreaID(NavNodeRef PolyID,uint8 AreaID)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481823)

Комментарий исходника

```
Sets area ID for the specified polygon.
```

<a id="sym-1483502"></a>

## FPImplRecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 176 · prototype

```
bool FPImplRecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Neighbors) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481825)

Комментарий исходника

```
Finds all polys connected with specified one
```

<a id="sym-1483503"></a>

## FPImplRecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 178 · prototype

```
bool FPImplRecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<NavNodeRef> & Neighbors) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481826)

Комментарий исходника

```
Finds all polys connected with specified one, results expressed as array of NavNodeRefs
```

<a id="sym-1483504"></a>

## FPImplRecastNavMesh::GetPolyEdges

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 180 · prototype

```
bool FPImplRecastNavMesh::GetPolyEdges(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Edges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481827)

Комментарий исходника

```
Finds all polys connected with specified one
```

<a id="sym-1483505"></a>

## FPImplRecastNavMesh::GetPolyWallSegments

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 182 · prototype

```
bool FPImplRecastNavMesh::GetPolyWallSegments(NavNodeRef PolyID,const FNavigationQueryFilter & InQueryFilter,const UObject * QueryOwner,TArray<FNavigationPortalEdge> & OutNeighbors) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481828)

Комментарий исходника

```
Finds all wall segments for the specified polygon (walls or area borders)
```

<a id="sym-1483506"></a>

## FPImplRecastNavMesh::GetClosestPointOnPoly

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 184 · prototype

```
bool FPImplRecastNavMesh::GetClosestPointOnPoly(NavNodeRef PolyID,const FVector & TestPt,FVector & PointOnPoly) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481831)

Комментарий исходника

```
Finds closest point constrained to given poly
```

<a id="sym-1483507"></a>

## FPImplRecastNavMesh::GetPolyTileIndex

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 186 · prototype

```
bool FPImplRecastNavMesh::GetPolyTileIndex(NavNodeRef PolyID,uint32 & PolyIndex,uint32 & TileIndex) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481829)

Комментарий исходника

```
Decode poly ID into tile index and poly index
```

<a id="sym-1483508"></a>

## FPImplRecastNavMesh::GetPolyTileRef

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 188 · prototype

```
bool FPImplRecastNavMesh::GetPolyTileRef(NavNodeRef PolyId,uint32 & OutPolyIndex,FNavTileRef & OutTileRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481830)

Комментарий исходника

```
Decode poly ID into FNavTileRef and poly index
```

<a id="sym-1483509"></a>

## FPImplRecastNavMesh::GetLinkUserId

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 191 · function

```
uint32 FPImplRecastNavMesh::GetLinkUserId(NavNodeRef LinkPolyID) const
```

AST · строки 191–194

```
193 Возвращает static_cast<int32>(FNavLinkId::Invalid.GetId())
```

<a id="sym-1483510"></a>

## FPImplRecastNavMesh::GetNavLinkUserId

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 195 · prototype

```
FNavLinkId FPImplRecastNavMesh::GetNavLinkUserId(NavNodeRef LinkPolyID) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481832)

<a id="sym-1483511"></a>

## FPImplRecastNavMesh::GetLinkEndPoints

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 197 · prototype

```
bool FPImplRecastNavMesh::GetLinkEndPoints(NavNodeRef LinkPolyID,FVector & PointA,FVector & PointB) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481833)

Комментарий исходника

```
Retrieves start and end point of offmesh link
```

<a id="sym-1483512"></a>

## FPImplRecastNavMesh::IsCustomLink

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 199 · prototype

```
bool FPImplRecastNavMesh::IsCustomLink(NavNodeRef PolyRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481834)

Комментарий исходника

```
Check if poly is a custom link
```

<a id="sym-1483513"></a>

## FPImplRecastNavMesh::GetClusterBounds

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 203 · prototype

```
bool FPImplRecastNavMesh::GetClusterBounds(NavNodeRef ClusterRef,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481835)

Комментарий исходника

```
Retrieves bounds of cluster. Returns false on error.
```

<a id="sym-1483514"></a>

## FPImplRecastNavMesh::GetClusterRefFromPolyRef

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 204 · prototype

```
NavNodeRef FPImplRecastNavMesh::GetClusterRefFromPolyRef(const NavNodeRef PolyRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481805)

<a id="sym-1483515"></a>

## FPImplRecastNavMesh::GetTileIndexFromPolyRef

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 207 · function

```
uint32 FPImplRecastNavMesh::GetTileIndexFromPolyRef(const NavNodeRef PolyRef) const
```

AST · строки 207–207

```
207 Возвращает DetourNavMesh != NULL ? DetourNavMesh->decodePolyIdTile(PolyRef) : uint32(INDEX_NONE)
```

<a id="sym-1483516"></a>

## FPImplRecastNavMesh::GetFilterForbiddenFlags

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 209 · prototype

```
uint16 FPImplRecastNavMesh::GetFilterForbiddenFlags(const FRecastQueryFilter * Filter)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481857)

<a id="sym-1483517"></a>

## FPImplRecastNavMesh::SetFilterForbiddenFlags

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 210 · prototype

```
void FPImplRecastNavMesh::SetFilterForbiddenFlags(FRecastQueryFilter * Filter,uint16 ForbiddenFlags)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481858)

<a id="sym-1483518"></a>

## FPImplRecastNavMesh::OnAreaCostChanged

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 212 · prototype

```
void FPImplRecastNavMesh::OnAreaCostChanged()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481859)

<a id="sym-1483519"></a>

## FPImplRecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 215 · function

```
dtNavMesh const * FPImplRecastNavMesh::GetRecastMesh() const
```

AST · строки 215–215

```
215 Возвращает DetourNavMesh
```

<a id="sym-1483520"></a>

## FPImplRecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 216 · function

```
dtNavMesh * FPImplRecastNavMesh::GetRecastMesh()
```

AST · строки 216–216

```
216 Возвращает DetourNavMesh
```

<a id="sym-1483521"></a>

## FPImplRecastNavMesh::ReleaseDetourNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 217 · prototype

```
void FPImplRecastNavMesh::ReleaseDetourNavMesh()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481786)

<a id="sym-1483522"></a>

## FPImplRecastNavMesh::RemoveTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 219 · prototype

```
void FPImplRecastNavMesh::RemoveTileCacheLayers(int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481863)

<a id="sym-1483523"></a>

## FPImplRecastNavMesh::RemoveTileCacheLayer

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 220 · prototype

```
void FPImplRecastNavMesh::RemoveTileCacheLayer(int32 TileX,int32 TileY,int32 LayerIdx)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481864)

<a id="sym-1483524"></a>

## FPImplRecastNavMesh::AddTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 221 · prototype

```
void FPImplRecastNavMesh::AddTileCacheLayers(int32 TileX,int32 TileY,const TArray<FNavMeshTileData> & Layers)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481865)

<a id="sym-1483525"></a>

## FPImplRecastNavMesh::AddTileCacheLayer

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 222 · prototype

```
void FPImplRecastNavMesh::AddTileCacheLayer(int32 TileX,int32 TileY,int32 LayerIdx,const FNavMeshTileData & LayerData)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481866)

<a id="sym-1483526"></a>

## FPImplRecastNavMesh::MarkEmptyTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 223 · prototype

```
void FPImplRecastNavMesh::MarkEmptyTileCacheLayers(int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481867)

<a id="sym-1483527"></a>

## FPImplRecastNavMesh::GetTileCacheLayer

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 224 · prototype

```
FNavMeshTileData FPImplRecastNavMesh::GetTileCacheLayer(int32 TileX,int32 TileY,int32 LayerIdx) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481868)

<a id="sym-1483528"></a>

## FPImplRecastNavMesh::GetTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 225 · prototype

```
TArray<FNavMeshTileData> FPImplRecastNavMesh::GetTileCacheLayers(int32 TileX,int32 TileY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481869)

<a id="sym-1483529"></a>

## FPImplRecastNavMesh::HasTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 226 · prototype

```
bool FPImplRecastNavMesh::HasTileCacheLayers(int32 TileX,int32 TileY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481870)

<a id="sym-1483530"></a>

## FPImplRecastNavMesh::SetRecastMesh

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 232 · prototype

```
void FPImplRecastNavMesh::SetRecastMesh(dtNavMesh * NavMesh)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481790)

Комментарий исходника

```
Assigns recast generated navmesh to this instance.
@param bOwnData if true from now on this FPImplRecastNavMesh instance will be responsible for this piece 
	of memory
```

<a id="sym-1483531"></a>

## FPImplRecastNavMesh::GetTotalDataSize

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 234 · prototype

```
SIZE_T FPImplRecastNavMesh::GetTotalDataSize() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481854)

<a id="sym-1483532"></a>

## FPImplRecastNavMesh::GetCompressedTileCacheSize

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 238 · prototype

```
int32 FPImplRecastNavMesh::GetCompressedTileCacheSize()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481855)

<a id="sym-1483533"></a>

## FPImplRecastNavMesh::ApplyWorldOffset

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 242 · prototype

```
void FPImplRecastNavMesh::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481856)

Комментарий исходника

```
Called on world origin changes
```

<a id="sym-1483534"></a>

## FPImplRecastNavMesh::CalcSegmentCostOnPoly

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 247 · prototype

```
FVector::FReal FPImplRecastNavMesh::CalcSegmentCostOnPoly(NavNodeRef PolyID,const dtQueryFilter * Filter,const FVector & StartLoc,const FVector & EndLoc) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481798)

Комментарий исходника

```
calculated cost of given segment if traversed on specified poly. Function measures distance between specified points
and returns cost of traversing this distance on given poly.
@note no check if segment is on poly is performed.
```

<a id="sym-1483535"></a>

## FPImplRecastNavMesh::SerializeRecastMeshTile

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 265 · prototype

```
void FPImplRecastNavMesh::SerializeRecastMeshTile(FArchive & Ar,int32 NavMeshVersion,unsigned char * & TileData,int32 & TileDataSize)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481788)

Комментарий исходника

```
Helper function to serialize a single Recast tile.
```

<a id="sym-1483536"></a>

## FPImplRecastNavMesh::SerializeCompressedTileCacheData

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 268 · prototype

```
void FPImplRecastNavMesh::SerializeCompressedTileCacheData(FArchive & Ar,int32 NavMeshVersion,unsigned char * & CompressedData,int32 & CompressedDataSize)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481789)

Комментарий исходника

```
Helper function to serialize a Recast tile compressed data.
```

<a id="sym-1483537"></a>

## FPImplRecastNavMesh::InitPathfinding

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 281 · prototype

```
bool FPImplRecastNavMesh::InitPathfinding(const FVector & UnrealStart,const FVector & UnrealEnd,const dtNavMeshQuery & Query,const dtQueryFilter * Filter,FVector & RecastStart,dtPolyRef & StartPoly,FVector & RecastEnd,dtPolyRef & EndPoly,FNavMeshPath * OutPath=nullptr) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481797)

Комментарий исходника

```
Initialize data for pathfinding
@param UnrealStart Start location for the desired path
@param UnrealEnd End location for the desired path
@param Query Query to use to project start and end position to the navmesh
@param Filter Filters which polygons are acceptable to project start and end locations
@param RecastStart Outputs the start location snapped to the navmesh
@param StartPoly Outputs the navmesh poly at the start location
@param RecastEnd Outputs the end location snapped to the navmesh. Equal to UnrealEnd when there's no navmesh at the end location.
@param EndPoly Outputs the navmesh poly at the end location. Invalid when there's no navmesh at the end location
@param OutPath [optional] When provided, Path will be used to store relevant error codes that this method can produce
```

<a id="sym-1483538"></a>

## FPImplRecastNavMesh::PostProcessPath

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 288 · prototype

```
void FPImplRecastNavMesh::PostProcessPath(dtStatus PathfindResult,FNavMeshPath & Path,const dtNavMeshQuery & Query,const dtQueryFilter * Filter,NavNodeRef StartNode,NavNodeRef EndNode,FVector UnrealStart,FVector UnrealEnd,FVector RecastStart,FVector RecastEnd,dtQueryResult & PathResult) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481799)

Комментарий исходника

```
Marks path flags, perform string pulling if needed
```

<a id="sym-1483539"></a>

## FPImplRecastNavMesh::GetDebugPolyEdges

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 296 · prototype

```
void FPImplRecastNavMesh::GetDebugPolyEdges(const dtMeshTile & Tile,bool bInternalEdges,bool bNavMeshEdges,TArray<FVector> & InternalEdgeVerts,TArray<FVector> & NavMeshEdgeVerts) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481841)

<a id="sym-1483540"></a>

## FPImplRecastNavMesh::GetTilePolyEdges

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 308 · prototype

```
void FPImplRecastNavMesh::GetTilePolyEdges(const dtMeshTile & Tile,bool bGatherInteriorPolyEdges,bool bGatherExteriorNavMeshEdges,TArray<FVector> & OutInteriorPolyEdgeVerts,TArray<FVector> & OutExteriorNavMeshEdgeVerts) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481844)

Комментарий исходника

```
Traverses given tile's edges and detects the ones that are either internal poly (i.e. not triangle, but whole navmesh polygon)
or external navmesh edge. Returns a pair of verts for each edge found.
@param Tile The tile whose edges to traverse.
@param bGatherInteriorPolyEdges If true, populates OutPolyEdgeVerts with the tile's internal poly edges.
@param bGatherExternalNavMeshEdges If true, populates OutNavMeshEdgeVerts with the tile's external navmesh edges.
@param OutInteriorPolyEdgeVerts Output poly edge vertex array. Contains a pair of verts for each edge.
@param OutExteriorNavMeshEdgeVerts Output navmesh edge vertex array. Contains a pair of verts for each edge.
@note This is really slow.
```

<a id="sym-1483541"></a>

## FPImplRecastNavMesh::GetEdgesForPathCorridorImpl

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 311 · prototype

```
void FPImplRecastNavMesh::GetEdgesForPathCorridorImpl(const TArray<NavNodeRef> * PathCorridor,TArray<FNavigationPortalEdge> * PathCorridorEdges,const dtNavMeshQuery & NavQuery) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481836)

Комментарий исходника

```
workhorse function finding portal edges between corridor polys
```

<a id="sym-1483542"></a>

## FPImplRecastNavMesh::GetTilePolyEdgesForFilter

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 319 · prototype

```
void FPImplRecastNavMesh::GetTilePolyEdgesForFilter(const dtMeshTile & Tile,const FNavigationQueryFilter & InQueryFilter,TArray<FNavigationWallEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481842)

Комментарий исходника

```
Traverse a tile and returns a list of all the edges around the passed in filter.
@param Tile The tile whose edges to traverse.
@param InQueryFilter the filter used to determine if an edge should be considered a border
@param OutEdges Output edges array
```

<a id="sym-1483543"></a>

## FPImplRecastNavMesh::GetTilesDebugGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 325 · prototype

```
int32 FPImplRecastNavMesh::GetTilesDebugGeometry(const FRecastNavMeshGenerator * Generator,const dtMeshTile & Tile,int32 VertBase,FRecastDebugGeometry & OutGeometry,int32 TileIdx=INDEX_NONE,uint16 ForbiddenFlags=0) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481850)

Комментарий исходника

```
@param ForbiddenFlags polys with flags matching the filter will get added to
```

<a id="sym-1483544"></a>

## FPImplRecastNavMesh::PostProcessPathInternal

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 327 · prototype

```
ENavigationQueryResult::Type FPImplRecastNavMesh::PostProcessPathInternal(dtStatus FindPathStatus,FNavMeshPath & Path,const dtNavMeshQuery & NavQuery,const dtQueryFilter * QueryFilter,NavNodeRef StartPolyID,NavNodeRef EndPolyID,const FVector & RecastStartPos,const FVector & RecastEndPos,dtQueryResult & PathResult) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481793)

<a id="sym-1483545"></a>

## FPImplRecastNavMesh::FindPathCustomAStar

Source/Runtime/NavigationSystem/Public/NavMesh/PImplRecastNavMesh.h, строка 335 · function

```
ENavigationQueryResult::Type FPImplRecastNavMesh::FindPathCustomAStar(TRecastAStartGraph & RecastGraphWrapper,TRecastAStar & AStarAlgo,const FVector & StartLoc,const FVector & EndLoc,const FVector::FReal CostLimit,FNavMeshPath & Path,const FNavigationQueryFilter & InQueryFilter,const UObject * Owner) const
```

AST · строки 335–375

```
337 Объявляет — const FRecastQueryFilter* FilterImplementation = (const FRecastQueryFilter*)(InQueryFilter.GetImplementation());
338 Если (FilterImplementation == nullptr)
340   Вызывает UE_VLOG(NavMeshOwner, LogNavigation, Error, TEXT("FPImplRecastNavMesh::FindPath failed due to passed filter having NULL implementation!"))
341   Возвращает ENavigationQueryResult::Error
344 Объявляет — const dtQueryFilter* QueryFilter = FilterImplementation->GetAsDetourQueryFilter();
345 Если (QueryFilter == nullptr)
347   Вызывает UE_VLOG(NavMeshOwner, LogNavigation, Warning, TEXT("FPImplRecastNavMesh::FindPath failing due to QueryFilter == NULL"))
348   Возвращает ENavigationQueryResult::Error
352 Вызывает RecastGraphWrapper.Initialize(NavMeshOwner)
353 Объявляет — TRecastGraphAStarFilter AStarFilter(RecastGraphWrapper, *FilterImplementation, InQueryFilter.GetMaxSearchNodes(), CostLimit, Owner);
355 Объявляет — FVector RecastStartPos, RecastEndPos;
356 Объявляет — NavNodeRef StartPolyID, EndPolyID;
357 Объявляет — const bool bCanSearch = InitPathfinding(StartLoc, EndLoc, RecastGraphWrapper.GetRecastQuery(), QueryFilter, RecastStartPos, StartPolyID, RecastEndPos, EndPolyID, &Path);
358 Если (!bCanSearch)
360   Возвращает ENavigationQueryResult::Error
363 Объявляет — typename TRecastAStar::FSearchNode StartNode(StartPolyID, RecastStartPos);
364 Объявляет — typename TRecastAStar::FSearchNode EndNode(EndPolyID, RecastEndPos);
365 Вызывает StartNode.Initialize(RecastGraphWrapper)
366 Вызывает EndNode.Initialize(RecastGraphWrapper)
367 Объявляет — TRecastAStarResult PathResult;
368 Объявляет — auto AStarResult = AStarAlgo.FindPath(StartNode, EndNode, AStarFilter, PathResult);
370 Объявляет — dtStatus FindPathStatus = RecastGraphWrapper.ConvertToRecastStatus(AStarAlgo, AStarFilter, AStarResult);
371 Возвращает PostProcessPathInternal(FindPathStatus, Path, RecastGraphWrapper.GetRecastQuery(), FilterImplementation, StartNode.NodeRef, EndNode.NodeRef, FVector(StartNode.Position[0], StartNode.Position[1], StartNode.Position[2]), FVector(EndNode.Position[0], EndNode.Position[1], EndNode.Position[2]), PathResult)
```

<a id="sym-1483546"></a>

## FRecastGeometryExport::FRecastGeometryExport

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 17 · prototype

```
FRecastGeometryExport::FRecastGeometryExport(FNavigationRelevantData & InData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482154)

<a id="sym-1483547"></a>

## FRecastGeometryExport::ExportChaosTriMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 25 · prototype

```
void FRecastGeometryExport::ExportChaosTriMesh(const Chaos::FTriangleMeshImplicitObject * const TriMesh,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482155)

Комментарий исходника

```
Export the collision of a Chaos triangle mesh into the Vertex and Index buffer.
```

<a id="sym-1483548"></a>

## FRecastGeometryExport::ExportChaosConvexMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 27 · prototype

```
void FRecastGeometryExport::ExportChaosConvexMesh(const FKConvexElem * const Convex,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482156)

Комментарий исходника

```
Export the collision of a Chaos convex mesh into the Vertex and Index buffer.
```

<a id="sym-1483549"></a>

## FRecastGeometryExport::ExportChaosHeightField

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 29 · prototype

```
void FRecastGeometryExport::ExportChaosHeightField(const Chaos::FHeightField * const Heightfield,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482157)

Комментарий исходника

```
Export the collision of a Chaos height field into the Vertex and Index buffer.
```

<a id="sym-1483550"></a>

## FRecastGeometryExport::ExportChaosHeightFieldSlice

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 32 · prototype

```
void FRecastGeometryExport::ExportChaosHeightFieldSlice(const FNavHeightfieldSamples & PrefetchedHeightfieldSamples,const int32 NumRows,const int32 NumCols,const FTransform & LocalToWorld,const FBox & SliceBox)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482158)

Комментарий исходника

```
Export a slice of the collision of a Chaos height field into the Vertex and Index buffer.
@param SliceBox Box that defines the slice we want to extract from the height field
```

<a id="sym-1483551"></a>

## FRecastGeometryExport::ExportCustomMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 34 · prototype

```
void FRecastGeometryExport::ExportCustomMesh(const FVector * InVertices,int32 NumVerts,const int32 * InIndices,int32 NumIndices,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482159)

Комментарий исходника

```
Export a custom mesh into the Vertex and Index buffer.
```

<a id="sym-1483552"></a>

## FRecastGeometryExport::ExportRigidBodySetup

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 36 · prototype

```
void FRecastGeometryExport::ExportRigidBodySetup(UBodySetup & BodySetup,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482160)

Комментарий исходника

```
Export a rigid body into the Vertex and Index buffer.
```

<a id="sym-1483553"></a>

## FRecastGeometryExport::AddNavModifiers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 38 · prototype

```
void FRecastGeometryExport::AddNavModifiers(const FCompositeNavModifier & Modifiers)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482161)

Комментарий исходника

```
Add Nav Modifiers to the owned NavigationRelevantData.
```

<a id="sym-1483554"></a>

## FRecastGeometryExport::SetNavDataPerInstanceTransformDelegate

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 40 · prototype

```
void FRecastGeometryExport::SetNavDataPerInstanceTransformDelegate(const FNavDataPerInstanceTransformDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482162)

Комментарий исходника

```
Optional delegate for geometry per instance transforms.
```

<a id="sym-1483555"></a>

## FRecastGeometryExport::ConvertVertexBufferToRecast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 43 · prototype

```
void FRecastGeometryExport::ConvertVertexBufferToRecast()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482163)

Комментарий исходника

```
Convert the vertices in VertexBuffer from Unreal to Recast coordinates.
```

<a id="sym-1483556"></a>

## FRecastGeometryExport::StoreCollisionCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 45 · prototype

```
void FRecastGeometryExport::StoreCollisionCache()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482164)

Комментарий исходника

```
Store Vertex and Index buffer data in associated FNavigationRelevantData.
```

<a id="sym-1483557"></a>

## FRecastGeometryExport::ExportElementGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 48 · prototype

```
void FRecastGeometryExport::ExportElementGeometry(const FNavigationElement & InElement,FNavigationRelevantData & OutData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482345)

Комментарий исходника

```
Collects the collision information from a navigation element and stores it into the FNavigationRelevantData's CollisionData.
```

<a id="sym-1483558"></a>

## FRecastGeometryExport::ExportVertexSoupGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 52 · prototype

```
void FRecastGeometryExport::ExportVertexSoupGeometry(const TArray<FVector> & InVerts,FNavigationRelevantData & OutData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482346)

Комментарий исходника

```
Convert a list of vertices into the navigation format and store it into the FNavigationRelevantData's CollisionData.
@param InVerts Array of triangles vertices position. Each triangle will be created from 3 consecutive vertices in the array. Its size must be a multiple a 3.
```

<a id="sym-1483559"></a>

## FRecastGeometryExport::ExportRigidBodyGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 55 · prototype

```
void FRecastGeometryExport::ExportRigidBodyGeometry(UBodySetup & InOutBodySetup,TNavStatArray<FVector> & OutVertexBuffer,TNavStatArray<int32> & OutIndexBuffer,FBox & OutBounds,const FTransform & LocalToWorld=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482347)

Комментарий исходника

```
Collect the collision information of a BodySetup as a triangle mesh.
```

<a id="sym-1483560"></a>

## FRecastGeometryExport::ExportRigidBodyGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 62 · prototype

```
void FRecastGeometryExport::ExportRigidBodyGeometry(UBodySetup & InOutBodySetup,TNavStatArray<FVector> & OutTriMeshVertexBuffer,TNavStatArray<int32> & OutTriMeshIndexBuffer,TNavStatArray<FVector> & OutConvexVertexBuffer,TNavStatArray<int32> & OutConvexIndexBuffer,TNavStatArray<int32> & OutShapeBuffer,FBox & OutBounds,const FTransform & LocalToWorld=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482348)

Комментарий исходника

```
Collect the collision information of a BodySetup as a triangle mesh and a series of convex shapes.
```

<a id="sym-1483561"></a>

## FRecastGeometryExport::ExportAggregatedGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 73 · prototype

```
void FRecastGeometryExport::ExportAggregatedGeometry(const FKAggregateGeom & AggGeom,TNavStatArray<FVector> & OutConvexVertexBuffer,TNavStatArray<int32> & OutConvexIndexBuffer,TNavStatArray<int32> & OutShapeBuffer,FBox & OutBounds,const FTransform & LocalToWorld=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482349)

Комментарий исходника

```
Collect the collision information of an AggregateGeometry as a series of convex shapes.
```

<a id="sym-1483562"></a>

## FRecastGeometryExport::TransformVertexSoupToRecast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 82 · prototype

```
void FRecastGeometryExport::TransformVertexSoupToRecast(const TArray<FVector> & VertexSoup,TNavStatArray<FVector> & Verts,TNavStatArray<int32> & Faces)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482165)

Комментарий исходника

```
Transform a list of vertex triplets from Unreal to Recast coordinate and generate an Index buffer.
```

<a id="sym-1483563"></a>

## FRecastGeometryExport::GetDataOwnerName

Source/Runtime/NavigationSystem/Public/NavMesh/RecastGeometryExport.h, строка 85 · prototype

```
FString FRecastGeometryExport::GetDataOwnerName() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482166)

<a id="sym-1483564"></a>

## Unreal2RecastPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 19 · prototype

```
FVector Unreal2RecastPoint(const FVector::FReal * UnrealPoint)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481872)

<a id="sym-1483565"></a>

## Unreal2RecastPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 20 · prototype

```
FVector Unreal2RecastPoint(const FVector & UnrealPoint)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481871)

<a id="sym-1483566"></a>

## Unreal2RecastBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 21 · prototype

```
FBox Unreal2RecastBox(const FBox & UnrealBox)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481874)

<a id="sym-1483567"></a>

## Unreal2RecastMatrix

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 22 · prototype

```
FMatrix Unreal2RecastMatrix()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481875)

<a id="sym-1483568"></a>

## Recast2UnrealPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 24 · prototype

```
FVector Recast2UnrealPoint(const FVector::FReal * RecastPoint)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481876)

<a id="sym-1483569"></a>

## Recast2UnrealPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 25 · prototype

```
FVector Recast2UnrealPoint(const FVector & RecastPoint)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481878)

<a id="sym-1483570"></a>

## Recast2UnrealBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 27 · prototype

```
FBox Recast2UnrealBox(const FVector::FReal * RecastMin,const FVector::FReal * RecastMax)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481879)

<a id="sym-1483571"></a>

## Recast2UnrealBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 28 · prototype

```
FBox Recast2UnrealBox(const FBox & RecastBox)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481881)

<a id="sym-1483572"></a>

## Recast2UnrealMatrix

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 29 · prototype

```
FMatrix Recast2UnrealMatrix()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481882)

<a id="sym-1483573"></a>

## Recast2UnrealColor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastHelpers.h, строка 30 · prototype

```
FColor Recast2UnrealColor(const unsigned int RecastColor)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481883)

<a id="sym-1483574"></a>

## FRecastInternalDebugData::vertex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.cpp, строка 13 · function

```
void FRecastInternalDebugData::vertex(const FVector::FReal x,const FVector::FReal y,const FVector::FReal z,unsigned int color,const FVector::FReal u,const FVector::FReal v)
```

AST · строки 13–35

```
15 Объявляет — const FVector::FReal RecastPos[3] = { x,y,z };
16 Объявляет — const FVector Pos = Recast2UnrealPoint(RecastPos);
17 Объявляет — const FColor Color = Recast2UnrealColor(color);
18 Выбор ветви — switch(CurrentPrim)
20   Ветка DU_DRAW_POINTS
21     Вызывает PointVertices.Push(Pos)
22     Вызывает PointColors.Push(Color)
23     Выходит из ближайшего цикла или switch — break;
24   Ветка DU_DRAW_LINES
25     Вызывает LineVertices.Push(Pos)
26     Вызывает LineColors.Push(Color)
27     Выходит из ближайшего цикла или switch — break;
28   Ветка DU_DRAW_TRIS
30   Ветка DU_DRAW_QUADS
31     Вызывает TriangleVertices.Push(Pos)
32     Вызывает TriangleColors.Push(Color)
33     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1483575"></a>

## FRecastInternalDebugData::text

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.cpp, строка 37 · function

```
void FRecastInternalDebugData::text(const FVector::FReal x,const FVector::FReal y,const FVector::FReal z,const char * text)
```

AST · строки 37–43

```
39 Объявляет — const FVector::FReal RecastPos[3] = { x,y,z };
40 Объявляет — const FVector Pos = Recast2UnrealPoint(RecastPos);
41 Вызывает LabelVertices.Push(Pos)
42 Вызывает Labels.Push(FString(text))
```

<a id="sym-1483576"></a>

## FRecastInternalDebugData::end

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.cpp, строка 45 · function

```
void FRecastInternalDebugData::end()
```

AST · строки 45–70

```
47 Если (CurrentPrim == DU_DRAW_QUADS)
50   Цикл — for (int32 i = FirstVertexIndex; i < TriangleVertices.Num(); i += 4)
52     Вызывает ensure(i + 3 < TriangleVertices.Num())
53     Вызывает TriangleIndices.Push(i + 0)
54     Вызывает TriangleIndices.Push(i + 1)
55     Вызывает TriangleIndices.Push(i + 3)
57     Вызывает TriangleIndices.Push(i + 3)
58     Вызывает TriangleIndices.Push(i + 1)
59     Вызывает TriangleIndices.Push(i + 2)
62 Иначе
62   Если (CurrentPrim == DU_DRAW_TRIS)
65     Цикл — for (int32 i = FirstVertexIndex; i < TriangleVertices.Num(); i++)
67       Вызывает TriangleIndices.Push(i)
```

<a id="sym-1483577"></a>

## FRecastInternalDebugData::FRecastInternalDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 41 · function

```
FRecastInternalDebugData::FRecastInternalDebugData()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1483578"></a>

## FRecastInternalDebugData::~FRecastInternalDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 42 · prototype

```
FRecastInternalDebugData::~FRecastInternalDebugData()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483579"></a>

## FRecastInternalDebugData::depthMask

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 44 · function

```
void FRecastInternalDebugData::depthMask(bool state)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1483580"></a>

## FRecastInternalDebugData::texture

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 45 · function

```
void FRecastInternalDebugData::texture(bool state)
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1483581"></a>

## FRecastInternalDebugData::begin

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 47 · function

```
void FRecastInternalDebugData::begin(duDebugDrawPrimitives prim,float size=1.0f)
```

AST · строки 47–51

```
49 Записывает в CurrentPrim значение prim
50 Записывает в FirstVertexIndex значение TriangleVertices.Num()
```

<a id="sym-1483582"></a>

## FRecastInternalDebugData::vertex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 53 · function

```
void FRecastInternalDebugData::vertex(const FVector::FReal * pos,unsigned int color)
```

Передаёт управление vertex с аргументами pos[0], pos[1], pos[2], color, 0.0f, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает vertex(pos[0], pos[1], pos[2], color, 0.0f, 0.0f)
```

<a id="sym-1483583"></a>

## FRecastInternalDebugData::vertex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 58 · function

```
void FRecastInternalDebugData::vertex(const FVector::FReal x,const FVector::FReal y,const FVector::FReal z,unsigned int color)
```

Передаёт управление vertex с аргументами x, y, z, color, 0.0f, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает vertex(x, y, z, color, 0.0f, 0.0f)
```

<a id="sym-1483584"></a>

## FRecastInternalDebugData::vertex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 63 · function

```
void FRecastInternalDebugData::vertex(const FVector::FReal * pos,unsigned int color,const FVector::FReal * uv)
```

Передаёт управление vertex с аргументами pos[0], pos[1], pos[2], color, uv[0], uv[1]. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает vertex(pos[0], pos[1], pos[2], color, uv[0], uv[1])
```

<a id="sym-1483585"></a>

## FRecastInternalDebugData::vertex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 68 · prototype

```
void FRecastInternalDebugData::vertex(const FVector::FReal x,const FVector::FReal y,const FVector::FReal z,unsigned int color,const FVector::FReal u,const FVector::FReal v)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483574)

<a id="sym-1483586"></a>

## FRecastInternalDebugData::text

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 70 · prototype

```
void FRecastInternalDebugData::text(const FVector::FReal x,const FVector::FReal y,const FVector::FReal z,const char * text)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483575)

<a id="sym-1483587"></a>

## FRecastInternalDebugData::end

Source/Runtime/NavigationSystem/Public/NavMesh/RecastInternalDebugData.h, строка 72 · prototype

```
void FRecastInternalDebugData::end()
```

[Разбор связанной реализации](symbols-1484.md#sym-1483576)

<a id="sym-1483588"></a>

## FDetourTileLayout::FDetourTileLayout

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 101 · prototype

```
FDetourTileLayout::FDetourTileLayout(const dtMeshTile & tile)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481887)

<a id="sym-1483589"></a>

## FDetourTileLayout::FDetourTileLayout

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 102 · prototype

```
FDetourTileLayout::FDetourTileLayout(const FDetourTileSizeInfo & SizeInfo)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481888)

<a id="sym-1483590"></a>

## FDetourTileLayout::InitFromSizeInfo

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 105 · prototype

```
void FDetourTileLayout::InitFromSizeInfo(const FDetourTileSizeInfo & SizeInfo)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481889)

<a id="sym-1483591"></a>

## FRecastDebugPathfindingNode::FRecastDebugPathfindingNode

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 152 · function

```
FRecastDebugPathfindingNode::FRecastDebugPathfindingNode()
```

AST · строки 152–152

```
152 Инициализирует — : PolyRef(0), ParentRef(0), NumVerts(0), bOpenSet(0), bOffMeshLink(0), bModified(0)
152 Пустое тело функции.
```

<a id="sym-1483592"></a>

## FRecastDebugPathfindingNode::FRecastDebugPathfindingNode

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 153 · function

```
FRecastDebugPathfindingNode::FRecastDebugPathfindingNode(NavNodeRef InPolyRef)
```

AST · строки 153–153

```
153 Инициализирует — : PolyRef(InPolyRef), ParentRef(0), NumVerts(0), bOpenSet(0), bOffMeshLink(0), bModified(0)
153 Пустое тело функции.
```

<a id="sym-1483593"></a>

## FRecastDebugPathfindingNode::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 155 · function

```
bool FRecastDebugPathfindingNode::operator ==(const NavNodeRef & OtherPolyRef) const
```

Результат определяет оператор == для левого операнда PolyRef и правого операнда OtherPolyRef.

AST · строки 155–155

```
155 Возвращает PolyRef == OtherPolyRef
```

<a id="sym-1483594"></a>

## FRecastDebugPathfindingNode::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 156 · function

```
bool FRecastDebugPathfindingNode::operator ==(const FRecastDebugPathfindingNode & Other) const
```

Результат определяет оператор == для левого операнда PolyRef и правого операнда Other.PolyRef.

AST · строки 156–156

```
156 Возвращает PolyRef == Other.PolyRef
```

<a id="sym-1483595"></a>

## GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 157 · function

```
uint32 GetTypeHash(const FRecastDebugPathfindingNode & Other)
```

Возвращает результат GetTypeHash с аргументами Other.PolyRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает GetTypeHash(Other.PolyRef)
```

<a id="sym-1483596"></a>

## FRecastDebugPathfindingNode::GetHeuristicCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 159 · function

```
FVector::FReal FRecastDebugPathfindingNode::GetHeuristicCost() const
```

AST · строки 159–159

```
159 Возвращает TotalCost - Cost
```

<a id="sym-1483597"></a>

## FRecastDebugPathfindingData::FRecastDebugPathfindingData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 179 · function

```
FRecastDebugPathfindingData::FRecastDebugPathfindingData()
```

AST · строки 179–179

```
179 Инициализирует — : Flags(ERecastDebugPathfindingFlags::Basic)
179 Пустое тело функции.
```

<a id="sym-1483598"></a>

## FRecastDebugPathfindingData::FRecastDebugPathfindingData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 180 · function

```
FRecastDebugPathfindingData::FRecastDebugPathfindingData(ERecastDebugPathfindingFlags::Type InFlags)
```

AST · строки 180–180

```
180 Инициализирует — : Flags(InFlags)
180 Пустое тело функции.
```

<a id="sym-1483599"></a>

## FRecastDebugGeometry::FRecastDebugGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 267 · function

```
FRecastDebugGeometry::FRecastDebugGeometry()
```

AST · строки 267–268

```
267 Инициализирует — : bGatherPolyEdges(false), bGatherNavMeshEdges(false), bMarkForbiddenPolys(false), bGatherTileBuildTimesHeatMap(false)
268 Пустое тело функции.
```

<a id="sym-1483600"></a>

## FRecastDebugGeometry::GetAllocatedSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 270 · prototype

```
uint32 FRecastDebugGeometry::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481903)

<a id="sym-1483601"></a>

## FNavTileRef::FNavTileRef

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 275 · function

```
FNavTileRef::FNavTileRef()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1483602"></a>

## FNavTileRef::FNavTileRef

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 276 · function

```
FNavTileRef::FNavTileRef(const uint64 InTileRef)
```

AST · строки 276–276

```
276 Инициализирует — : TileRef(InTileRef)
276 Пустое тело функции.
```

<a id="sym-1483603"></a>

## FNavTileRef::operator uint64

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 278 · function

```
FNavTileRef::operator uint64() const
```

Границы Ctags · строки 278–278

```
278 Возвращает TileRef
```

<a id="sym-1483604"></a>

## FNavTileRef::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 280 · function

```
bool FNavTileRef::operator ==(const FNavTileRef InRef) const
```

AST · строки 280–280

```
280 Возвращает TileRef == (uint64)InRef
```

<a id="sym-1483605"></a>

## FNavTileRef::operator !=

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 281 · function

```
bool FNavTileRef::operator !=(const FNavTileRef InRef) const
```

AST · строки 281–281

```
281 Возвращает TileRef != (uint64)InRef
```

<a id="sym-1483606"></a>

## FNavTileRef::IsValid

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 283 · function

```
bool FNavTileRef::IsValid() const
```

AST · строки 283–283

```
283 Возвращает TileRef != (uint64)FNavTileRef()
```

<a id="sym-1483607"></a>

## GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 285 · function

```
uint32 GetTypeHash(const FNavTileRef & NavTileRef)
```

Возвращает результат GetTypeHash с аргументами NavTileRef.TileRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает GetTypeHash(NavTileRef.TileRef)
```

<a id="sym-1483608"></a>

## FNavTileRef::DeprecatedGetTileIdsFromNavTileRefs

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 299 · prototype

```
void FNavTileRef::DeprecatedGetTileIdsFromNavTileRefs(const FPImplRecastNavMesh * RecastNavMeshImpl,const TArray<FNavTileRef> & InTileRefs,TArray<uint32> & OutTileIds)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481904)

Комментарий исходника

```
Those 2 functions are used for backward compatibility of the following deprecated functions in FRecastNavMeshGenerator and ARecastNavMesh:
  RemoveTileLayers
    AddGeneratedTilesTimeSliced
    AddGeneratedTiles
    RemoveLayers
    ProcessTileTasksAsync
    ProcessTileTasks
    AttachTiles
    DetachTiles
    OnNavMeshTilesUpdated
    InvalidateAffectedPaths
  They will be removed with the deprecated methods
```

<a id="sym-1483609"></a>

## FNavTileRef::DeprecatedMakeTileRefsFromTileIds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 300 · prototype

```
void FNavTileRef::DeprecatedMakeTileRefsFromTileIds(const FPImplRecastNavMesh * RecastNavMeshImpl,const TArray<uint32> & InTileIds,TArray<FNavTileRef> & OutTileRefs)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481905)

<a id="sym-1483610"></a>

## FNavigationWallEdge::FNavigationWallEdge

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 326 · prototype

```
FNavigationWallEdge::FNavigationWallEdge()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1483611"></a>

## FNavigationWallEdge::FNavigationWallEdge

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 327 · function

```
FNavigationWallEdge::FNavigationWallEdge(const FVector & InStart,const FVector & InEnd)
```

AST · строки 327–331

```
328 Инициализирует — : Start(InStart) , End(InEnd)
330 Пустое тело функции.
```

<a id="sym-1483612"></a>

## FRecastNavMeshTileGenerationDebug::FRecastNavMeshTileGenerationDebug

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 349 · prototype

```
FRecastNavMeshTileGenerationDebug::FRecastNavMeshTileGenerationDebug()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481907)

<a id="sym-1483613"></a>

## FRecastNavMeshTileGenerationDebug::IsWithinTileCoordinates

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 445 · prototype

```
bool FRecastNavMeshTileGenerationDebug::IsWithinTileCoordinates(const int32 TileX,const int32 TileY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481891)

Комментарий исходника

```
Indicates if the tile coordinate in parameter is within the tile coordinate selected to debug.
 Either equal to TileCoordinate or inside the rectangle formed by TileCoordinate and MaxTileCoordinate.
```

<a id="sym-1483614"></a>

## FNavMeshTileData::FNavData::TestPtr

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 467 · prototype

```
void FNavMeshTileData::FNavData::TestPtr() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481892)

Комментарий исходника

```
Temporary test to help reproduce a crash.
```

<a id="sym-1483615"></a>

## FNavMeshTileData::FNavData::FNavData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 469 · function

```
FNavMeshTileData::FNavData::FNavData(uint8 * InNavData,const int32 InDataSize)
```

AST · строки 469–480

```
469 Инициализирует — : RawNavData(InNavData)
471 Если (RawNavData != nullptr)
473   Записывает в AllocatedSize значение FMemory::GetAllocSize((void*)RawNavData)
474   Вызывает check(AllocatedSize == 0 || AllocatedSize >= InDataSize)
476 Иначе
478   Записывает в AllocatedSize значение 0
```

<a id="sym-1483616"></a>

## FNavMeshTileData::FNavData::~FNavData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 481 · prototype

```
FNavMeshTileData::FNavData::~FNavData()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481890)

<a id="sym-1483617"></a>

## FNavMeshTileData::FNavData::GetRawNavData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 483 · function

```
const uint8 * FNavMeshTileData::FNavData::GetRawNavData() const
```

AST · строки 483–483

```
483 Возвращает RawNavData
```

<a id="sym-1483618"></a>

## FNavMeshTileData::FNavData::GetMutableRawNavData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 484 · function

```
uint8 * FNavMeshTileData::FNavData::GetMutableRawNavData()
```

AST · строки 484–484

```
484 Возвращает RawNavData
```

<a id="sym-1483619"></a>

## FNavMeshTileData::FNavData::Reset

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 486 · function

```
void FNavMeshTileData::FNavData::Reset()
```

AST · строки 486–490

```
488 Записывает в RawNavData значение nullptr
489 Записывает в AllocatedSize значение 0
```

<a id="sym-1483620"></a>

## FNavMeshTileData::FNavMeshTileData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 505 · function

```
FNavMeshTileData::FNavMeshTileData()
```

AST · строки 505–505

```
505 Инициализирует — : LayerIndex(0), DataSize(0)
505 Пустое тело функции.
```

<a id="sym-1483621"></a>

## FNavMeshTileData::~FNavMeshTileData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 506 · prototype

```
FNavMeshTileData::~FNavMeshTileData()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481894)

<a id="sym-1483622"></a>

## FNavMeshTileData::FNavMeshTileData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 508 · prototype

```
FNavMeshTileData::FNavMeshTileData(uint8 * RawData,int32 RawDataSize,int32 LayerIdx=0,FBox LayerBounds=FBox (ForceInit))
```

[Разбор связанной реализации](symbols-1482.md#sym-1481893)

<a id="sym-1483623"></a>

## FNavMeshTileData::GetData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 510 · function

```
uint8 * FNavMeshTileData::GetData()
```

AST · строки 510–514

```
512 Вызывает check(NavData.IsValid())
513 Возвращает NavData->GetMutableRawNavData()
```

<a id="sym-1483624"></a>

## FNavMeshTileData::GetData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 516 · function

```
const uint8 * FNavMeshTileData::GetData() const
```

AST · строки 516–520

```
518 Вызывает check(NavData.IsValid())
519 Возвращает NavData->GetRawNavData()
```

<a id="sym-1483625"></a>

## FNavMeshTileData::GetDataSafe

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 522 · function

```
uint8 * FNavMeshTileData::GetDataSafe()
```

AST · строки 522–525

```
524 Возвращает NavData.IsValid() ? NavData->GetMutableRawNavData() : NULL
```

<a id="sym-1483626"></a>

## FNavMeshTileData::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 527 · function

```
bool FNavMeshTileData::operator ==(const uint8 * RawData) const
```

AST · строки 527–530

```
529 Возвращает GetData() == RawData
```

<a id="sym-1483627"></a>

## FNavMeshTileData::IsValid

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 532 · function

```
bool FNavMeshTileData::IsValid() const
```

AST · строки 532–532

```
532 Возвращает NavData.IsValid() && GetData() != nullptr && DataSize > 0
```

<a id="sym-1483628"></a>

## FNavMeshTileData::Release

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 534 · prototype

```
uint8 * FNavMeshTileData::Release()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481895)

<a id="sym-1483629"></a>

## FNavMeshTileData::MakeUnique

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 537 · prototype

```
void FNavMeshTileData::MakeUnique()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481896)

Комментарий исходника

```
Duplicate shared state so we will have own copy of the data
```

<a id="sym-1483630"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 540 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnNavMeshUpdate)
```

Явное объявление · строки 540–540

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavMeshUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1483631"></a>

## FNavMeshConfig::FRecastNamedFiltersCreator::FRecastNamedFiltersCreator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 546 · prototype

```
FNavMeshConfig::FRecastNamedFiltersCreator::FRecastNamedFiltersCreator(bool bVirtualFilters)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481906)

<a id="sym-1483632"></a>

## FNavMeshResolutionParam::IsValid

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 555 · function

```
bool FNavMeshResolutionParam::IsValid() const
```

AST · строки 555–555

```
555 Возвращает CellSize > 0.f && CellHeight > 0.f && AgentMaxStepHeight > 0.f
```

<a id="sym-1483633"></a>

## ARecastNavMesh::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 577 · prototype

```
void ARecastNavMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481944)

<a id="sym-1483634"></a>

## ARecastNavMesh::CanEditChange

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 580 · prototype

```
bool ARecastNavMesh::CanEditChange(const FProperty * InProperty) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1482.md#sym-1481902) · [вариант 2](symbols-1482.md#sym-1481946)

<a id="sym-1483635"></a>

## ARecastNavMesh::FRaycastResult::FRaycastResult

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 964 · function

```
ARecastNavMesh::FRaycastResult::FRaycastResult()
```

AST · строки 964–972

```
965 Инициализирует — : CorridorPolysCount(0) , HitTime(TNumericLimits<FVector::FReal>::Max()) , HitNormal(0.f) , bIsRaycastEndInCorridor(false)
970 Вызывает FMemory::Memzero(CorridorPolys)
971 Вызывает FMemory::Memzero(CorridorCost)
```

<a id="sym-1483636"></a>

## ARecastNavMesh::FRaycastResult::GetMaxCorridorSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 974 · function

```
int32 ARecastNavMesh::FRaycastResult::GetMaxCorridorSize() const
```

AST · строки 974–974

```
974 Возвращает MAX_PATH_CORRIDOR_POLYS
```

<a id="sym-1483637"></a>

## ARecastNavMesh::FRaycastResult::HasHit

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 975 · function

```
bool ARecastNavMesh::FRaycastResult::HasHit() const
```

AST · строки 975–975

```
975 Возвращает HitTime != TNumericLimits<FVector::FReal>::Max()
```

<a id="sym-1483638"></a>

## ARecastNavMesh::FRaycastResult::GetLastNodeRef

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 976 · function

```
NavNodeRef ARecastNavMesh::FRaycastResult::GetLastNodeRef() const
```

AST · строки 976–976

```
976 Возвращает CorridorPolysCount > 0 ? CorridorPolys[CorridorPolysCount - 1] : INVALID_NAVNODEREF
```

<a id="sym-1483639"></a>

## ARecastNavMesh::SetDrawDistance

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 993 · function

```
void ARecastNavMesh::SetDrawDistance(FVector::FReal NewDistance)
```

AST · строки 993–993

```
993 Записывает в DrawDistanceSq значение NewDistance * NewDistance
```

<a id="sym-1483640"></a>

## ARecastNavMesh::GetDrawDistanceSq

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 994 · function

```
FVector::FReal ARecastNavMesh::GetDrawDistanceSq()
```

AST · строки 994–994

```
994 Возвращает DrawDistanceSq
```

<a id="sym-1483641"></a>

## ARecastNavMesh::SetMinimumSizeForChaosNavMeshInfluence

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 996 · function

```
void ARecastNavMesh::SetMinimumSizeForChaosNavMeshInfluence(float NewSize)
```

AST · строки 996–996

```
996 Записывает в MinimumSizeForChaosNavMeshInfluenceSq значение NewSize * NewSize
```

<a id="sym-1483642"></a>

## ARecastNavMesh::GetMinimumSizeForChaosNavMeshInfluenceSq

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 997 · function

```
float ARecastNavMesh::GetMinimumSizeForChaosNavMeshInfluenceSq()
```

AST · строки 997–997

```
997 Возвращает MinimumSizeForChaosNavMeshInfluenceSq
```

<a id="sym-1483643"></a>

## ARecastNavMesh::HasValidNavmesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1002 · prototype

```
bool ARecastNavMesh::HasValidNavmesh() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482088)

<a id="sym-1483644"></a>

## ARecastNavMesh::~ARecastNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1005 · prototype

```
ARecastNavMesh::~ARecastNavMesh()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1482.md#sym-1481901) · [вариант 2](symbols-1482.md#sym-1481909)

Комментарий исходника

```
Dtor
```

<a id="sym-1483645"></a>

## ARecastNavMesh::PostInitProperties

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1014 · prototype

```
void ARecastNavMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481927)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1483646"></a>

## ARecastNavMesh::PostLoad

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1015 · prototype

```
void ARecastNavMesh::PostLoad()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481915)

<a id="sym-1483647"></a>

## ARecastNavMesh::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1016 · prototype

```
void ARecastNavMesh::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481925)

<a id="sym-1483648"></a>

## ARecastNavMesh::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1017 · prototype

```
void ARecastNavMesh::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481926)

<a id="sym-1483649"></a>

## ARecastNavMesh::BeginDestroy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1018 · prototype

```
void ARecastNavMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481916)

<a id="sym-1483650"></a>

## ARecastNavMesh::CanUpdateNavMeshInEditor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1023 · prototype

```
bool ARecastNavMesh::CanUpdateNavMeshInEditor() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482070)

<a id="sym-1483651"></a>

## ARecastNavMesh::PostEditChangeChainProperty

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1026 · prototype

```
void ARecastNavMesh::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482071)

<a id="sym-1483652"></a>

## ARecastNavMesh::PostEditChangeProperty

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1027 · prototype

```
void ARecastNavMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482072)

<a id="sym-1483653"></a>

## ARecastNavMesh::PostEditUndo

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1028 · prototype

```
void ARecastNavMesh::PostEditUndo()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482073)

<a id="sym-1483654"></a>

## ARecastNavMesh::PostTransacted

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1029 · prototype

```
void ARecastNavMesh::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482074)

<a id="sym-1483655"></a>

## ARecastNavMesh::ShouldExport

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1035 · function

```
bool ARecastNavMesh::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1035–1035

```
1035 Возвращает false
```

<a id="sym-1483656"></a>

## ARecastNavMesh::LoadBeforeGeneratorRebuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1038 · prototype

```
void ARecastNavMesh::LoadBeforeGeneratorRebuild()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481913)

<a id="sym-1483657"></a>

## ARecastNavMesh::CleanUp

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1040 · prototype

```
void ARecastNavMesh::CleanUp()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481914)

<a id="sym-1483658"></a>

## ARecastNavMesh::GetRandomPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1043 · prototype

```
FNavLocation ARecastNavMesh::GetRandomPoint(FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481978)

Комментарий исходника

```
~ Begin ANavigationData Interface
```

<a id="sym-1483659"></a>

## ARecastNavMesh::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1046 · prototype

```
bool ARecastNavMesh::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481979)

Комментарий исходника

```
finds a random location in Radius, reachable from Origin.
 @param Radius needs to be non-negative. The function fails for Radius < 0. Radius being 0 is still rasults in a valid request.
```

<a id="sym-1483660"></a>

## ARecastNavMesh::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1047 · prototype

```
bool ARecastNavMesh::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481980)

<a id="sym-1483661"></a>

## ARecastNavMesh::FindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1049 · prototype

```
bool ARecastNavMesh::FindMoveAlongSurface(const FNavLocation & StartLocation,const FVector & TargetPosition,FNavLocation & OutLocation,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481983)

<a id="sym-1483662"></a>

## ARecastNavMesh::BatchFindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1050 · prototype

```
void ARecastNavMesh::BatchFindMoveAlongSurface(TArray<FNavigationFindMoveAlongSurfaceWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1484.md#sym-1483851)

<a id="sym-1483663"></a>

## ARecastNavMesh::FindOverlappingEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1051 · prototype

```
bool ARecastNavMesh::FindOverlappingEdges(const FNavLocation & StartLocation,TConstArrayView<FVector> ConvexPolygon,TArray<FVector> & OutEdges,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481985)

<a id="sym-1483664"></a>

## ARecastNavMesh::GetPathSegmentBoundaryEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1052 · prototype

```
bool ARecastNavMesh::GetPathSegmentBoundaryEdges(const FNavigationPath & Path,const FNavPathPoint & StartPoint,const FNavPathPoint & EndPoint,const TConstArrayView<FVector> SearchArea,TArray<FVector> & OutEdges,const float MaxAreaEnterCost,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481986)

<a id="sym-1483665"></a>

## ARecastNavMesh::ProjectPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1053 · prototype

```
bool ARecastNavMesh::ProjectPoint(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481987)

<a id="sym-1483666"></a>

## ARecastNavMesh::IsNodeRefValid

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1054 · prototype

```
bool ARecastNavMesh::IsNodeRefValid(NavNodeRef NodeRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481988)

<a id="sym-1483667"></a>

## ARecastNavMesh::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1057 · prototype

```
void ARecastNavMesh::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,const FVector & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481989)

Комментарий исходника

```
Project batch of points using shared search extent and filter
```

<a id="sym-1483668"></a>

## ARecastNavMesh::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1062 · prototype

```
void ARecastNavMesh::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481990)

Комментарий исходника

```
Project batch of points using shared search filter. This version is not requiring user to pass in Extent, 
and is instead relying on FNavigationProjectionWork.ProjectionLimit.
@note function will assert if item's FNavigationProjectionWork.ProjectionLimit is invalid
```

<a id="sym-1483669"></a>

## ARecastNavMesh::CalcPathCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1064 · prototype

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481996)

<a id="sym-1483670"></a>

## ARecastNavMesh::CalcPathLength

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1065 · prototype

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481997)

<a id="sym-1483671"></a>

## ARecastNavMesh::CalcPathLengthAndCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1066 · prototype

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481998)

<a id="sym-1483672"></a>

## ARecastNavMesh::DoesNodeContainLocation

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1067 · prototype

```
bool ARecastNavMesh::DoesNodeContainLocation(NavNodeRef NodeRef,const FVector & WorldSpaceLocation) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481999)

<a id="sym-1483673"></a>

## ARecastNavMesh::ConstructRenderingComponent

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1069 · prototype

```
UPrimitiveComponent * ARecastNavMesh::ConstructRenderingComponent()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481911)

<a id="sym-1483674"></a>

## ARecastNavMesh::GetBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1071 · function

```
FBox ARecastNavMesh::GetBounds() const
```

Возвращает результат GetNavMeshBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает GetNavMeshBounds()
```

<a id="sym-1483675"></a>

## ARecastNavMesh::ApplyWorldOffset

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1073 · prototype

```
void ARecastNavMesh::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482048)

Комментарий исходника

```
Called on world origin changes *
```

<a id="sym-1483676"></a>

## ARecastNavMesh::FillNavigationDataChunkActor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1075 · prototype

```
void ARecastNavMesh::FillNavigationDataChunkActor(const FBox & InQueryBounds,class ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482049)

<a id="sym-1483677"></a>

## ARecastNavMesh::OnStreamingNavDataAdded

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1077 · prototype

```
void ARecastNavMesh::OnStreamingNavDataAdded(class ANavigationDataChunkActor & InActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482050)

<a id="sym-1483678"></a>

## ARecastNavMesh::OnStreamingNavDataRemoved

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1078 · prototype

```
void ARecastNavMesh::OnStreamingNavDataRemoved(class ANavigationDataChunkActor & InActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482052)

<a id="sym-1483679"></a>

## ARecastNavMesh::OnStreamingLevelAdded

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1080 · prototype

```
void ARecastNavMesh::OnStreamingLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482053)

<a id="sym-1483680"></a>

## ARecastNavMesh::OnStreamingLevelRemoved

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1081 · prototype

```
void ARecastNavMesh::OnStreamingLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482055)

<a id="sym-1483681"></a>

## ARecastNavMesh::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1084 · prototype

```
double ARecastNavMesh::GetWorldPartitionNavigationDataBuilderOverlap() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482056)

<a id="sym-1483682"></a>

## ARecastNavMesh::AttachNavMeshDataChunk

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1088 · prototype

```
void ARecastNavMesh::AttachNavMeshDataChunk(URecastNavMeshDataChunk & NavDataChunk)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482054)

<a id="sym-1483683"></a>

## ARecastNavMesh::DetachNavMeshDataChunk

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1089 · prototype

```
void ARecastNavMesh::DetachNavMeshDataChunk(URecastNavMeshDataChunk & NavDataChunk)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482057)

<a id="sym-1483684"></a>

## ARecastNavMesh::GetActiveTileSet

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1091 · prototype

```
const TSet<FIntPoint> & ARecastNavMesh::GetActiveTileSet() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481937)

<a id="sym-1483685"></a>

## ARecastNavMesh::GetActiveTileSet

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1092 · prototype

```
TSet<FIntPoint> & ARecastNavMesh::GetActiveTileSet()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481938)

<a id="sym-1483686"></a>

## ARecastNavMesh::LogRecastTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1094 · prototype

```
void ARecastNavMesh::LogRecastTile(const TCHAR * Caller,const FName & Prefix,const FName & OperationName,const dtNavMesh & DetourMesh,const int32 TileX,const int32 TileY,const int32 LayerIndex,const uint64 TileRef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1483687"></a>

## ARecastNavMesh::SerializeRecastNavMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1098 · prototype

```
void ARecastNavMesh::SerializeRecastNavMesh(FArchive & Ar,FPImplRecastNavMesh * & NavMesh,int32 NavMeshVersion)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481943)

Комментарий исходника

```
Serialization helper.
```

<a id="sym-1483688"></a>

## ARecastNavMesh::RestrictBuildingToActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1100 · prototype

```
void ARecastNavMesh::RestrictBuildingToActiveTiles(bool InRestrictBuildingToActiveTiles)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481940)

<a id="sym-1483689"></a>

## ARecastNavMesh::OnRegistered

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1102 · prototype

```
void ARecastNavMesh::OnRegistered()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481941)

<a id="sym-1483690"></a>

## ARecastNavMesh::OnUnregistered

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1103 · prototype

```
void ARecastNavMesh::OnUnregistered()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481942)

<a id="sym-1483691"></a>

## ARecastNavMesh::GetCellSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1107 · function

```
float ARecastNavMesh::GetCellSize(const ENavigationDataResolution Resolution) const
```

AST · строки 1107–1107

```
1107 Возвращает NavMeshResolutionParams[(uint8)Resolution].CellSize
```

<a id="sym-1483692"></a>

## ARecastNavMesh::SetCellSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1110 · function

```
void ARecastNavMesh::SetCellSize(const ENavigationDataResolution Resolution,const float Size)
```

AST · строки 1110–1110

```
1110 Записывает в NavMeshResolutionParams[(uint8)Resolution].CellSize значение Size
```

<a id="sym-1483693"></a>

## ARecastNavMesh::GetCellHeight

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1113 · function

```
float ARecastNavMesh::GetCellHeight(const ENavigationDataResolution Resolution) const
```

AST · строки 1113–1113

```
1113 Возвращает NavMeshResolutionParams[(uint8)Resolution].CellHeight
```

<a id="sym-1483694"></a>

## ARecastNavMesh::SetCellHeight

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1116 · function

```
void ARecastNavMesh::SetCellHeight(const ENavigationDataResolution Resolution,const float Height)
```

AST · строки 1116–1116

```
1116 Записывает в NavMeshResolutionParams[(uint8)Resolution].CellHeight значение Height
```

<a id="sym-1483695"></a>

## ARecastNavMesh::GetAgentMaxStepHeight

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1119 · function

```
float ARecastNavMesh::GetAgentMaxStepHeight(const ENavigationDataResolution Resolution) const
```

AST · строки 1119–1119

```
1119 Возвращает NavMeshResolutionParams[(uint8)Resolution].AgentMaxStepHeight
```

<a id="sym-1483696"></a>

## ARecastNavMesh::SetAgentMaxStepHeight

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1122 · function

```
void ARecastNavMesh::SetAgentMaxStepHeight(const ENavigationDataResolution Resolution,const float MaxStepHeight)
```

AST · строки 1122–1122

```
1122 Записывает в NavMeshResolutionParams[(uint8)Resolution].AgentMaxStepHeight значение MaxStepHeight
```

<a id="sym-1483697"></a>

## ARecastNavMesh::GetTileSizeUU

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1125 · prototype

```
float ARecastNavMesh::GetTileSizeUU() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481976)

Комментарий исходника

```
Returns the tile size in world units.
```

<a id="sym-1483698"></a>

## ARecastNavMesh::IsResizable

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1128 · prototype

```
bool ARecastNavMesh::IsResizable() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481975)

Комментарий исходника

```
Whether NavMesh should adjust its tile pool size when NavBounds are changed
```

<a id="sym-1483699"></a>

## ARecastNavMesh::GetNavMeshBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1131 · prototype

```
FBox ARecastNavMesh::GetNavMeshBounds() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481951)

Комментарий исходника

```
Returns bounding box for the whole navmesh.
```

<a id="sym-1483700"></a>

## ARecastNavMesh::GetNavMeshTileBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1135 · prototype

```
FBox ARecastNavMesh::GetNavMeshTileBounds(int32 TileIndex) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481952)

Комментарий исходника

```
Returns bounding box for a given navmesh tile.
```

<a id="sym-1483701"></a>

## ARecastNavMesh::GetNavMeshTileBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1138 · prototype

```
FBox ARecastNavMesh::GetNavMeshTileBounds(FNavTileRef TileRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481953)

Комментарий исходника

```
Returns bounding box for a given navmesh tile.
```

<a id="sym-1483702"></a>

## ARecastNavMesh::GetNavMeshTileXY

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1142 · prototype

```
bool ARecastNavMesh::GetNavMeshTileXY(int32 TileIndex,int32 & OutX,int32 & OutY,int32 & Layer) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481954)

Комментарий исходника

```
Retrieves XY coordinates of tile specified by index
```

<a id="sym-1483703"></a>

## ARecastNavMesh::GetNavMeshTileXY

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1145 · prototype

```
bool ARecastNavMesh::GetNavMeshTileXY(FNavTileRef TileRef,int32 & OutX,int32 & OutY,int32 & Layer) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481955)

Комментарий исходника

```
Retrieves XY coordinates of tile
```

<a id="sym-1483704"></a>

## ARecastNavMesh::GetNavMeshTileXY

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1148 · prototype

```
bool ARecastNavMesh::GetNavMeshTileXY(const FVector & Point,int32 & OutX,int32 & OutY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481956)

Комментарий исходника

```
Retrieves XY coordinates of tile specified by position
```

<a id="sym-1483705"></a>

## ARecastNavMesh::GetNavmeshTileResolution

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1152 · prototype

```
bool ARecastNavMesh::GetNavmeshTileResolution(int32 TileIndex,ENavigationDataResolution & OutResolution) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481957)

Комментарий исходника

```
Retrieves the tile resolution
```

<a id="sym-1483706"></a>

## ARecastNavMesh::GetNavmeshTileResolution

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1155 · prototype

```
bool ARecastNavMesh::GetNavmeshTileResolution(FNavTileRef TileRef,ENavigationDataResolution & OutResolution) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481958)

Комментарий исходника

```
Retrieves the tile resolution
```

<a id="sym-1483707"></a>

## ARecastNavMesh::CheckTileIndicesInValidRange

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1158 · prototype

```
bool ARecastNavMesh::CheckTileIndicesInValidRange(const FVector & Point,bool & bOutInRange) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481959)

Комментарий исходника

```
Checks the supplied Points tile indicies can fit in the range of an int32
```

<a id="sym-1483708"></a>

## ARecastNavMesh::GetNavMeshTilesAt

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1162 · prototype

```
void ARecastNavMesh::GetNavMeshTilesAt(int32 TileX,int32 TileY,TArray<int32> & Indices) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481960)

Комментарий исходника

```
Retrieves all tile indices at matching XY coordinates
```

<a id="sym-1483709"></a>

## ARecastNavMesh::GetNavMeshTilesAt

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1165 · prototype

```
void ARecastNavMesh::GetNavMeshTilesAt(int32 TileX,int32 TileY,TArray<FNavTileRef> & OutRefs) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481961)

Комментарий исходника

```
Retrieves all tiles at matching XY coordinates
```

<a id="sym-1483710"></a>

## ARecastNavMesh::GetNavMeshTilesCount

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1168 · prototype

```
int32 ARecastNavMesh::GetNavMeshTilesCount() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481966)

Комментарий исходника

```
Retrieves number of tiles in this navmesh
```

<a id="sym-1483711"></a>

## ARecastNavMesh::GetNumActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1170 · prototype

```
int32 ARecastNavMesh::GetNumActiveTiles() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481967)

Комментарий исходника

```
Returns the number of tiles that have active data (header and dataSize > 0). Unlike GetNavMeshTilesCount, this counts actual populated tiles rather than pool capacity.
```

<a id="sym-1483712"></a>

## ARecastNavMesh::GetAllNavMeshTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1173 · prototype

```
void ARecastNavMesh::GetAllNavMeshTiles(TArray<FNavTileRef> & OutRefs) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481962)

Комментарий исходника

```
Retrieves all tiles in this navmesh
```

<a id="sym-1483713"></a>

## ARecastNavMesh::RemoveTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1176 · prototype

```
void ARecastNavMesh::RemoveTileCacheLayers(int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481968)

Комментарий исходника

```
Removes compressed tile data at given tile coord
```

<a id="sym-1483714"></a>

## ARecastNavMesh::AddTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1179 · prototype

```
void ARecastNavMesh::AddTileCacheLayers(int32 TileX,int32 TileY,const TArray<FNavMeshTileData> & InLayers)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481969)

Комментарий исходника

```
Stores compressed tile data for given tile coord
```

<a id="sym-1483715"></a>

## ARecastNavMesh::RemoveTileDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1182 · prototype

```
void ARecastNavMesh::RemoveTileDebugData(int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481970)

<a id="sym-1483716"></a>

## ARecastNavMesh::AddTileDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1183 · prototype

```
void ARecastNavMesh::AddTileDebugData(int32 TileX,int32 TileY,const struct FRecastInternalDebugData & InTileDebugData)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481971)

<a id="sym-1483717"></a>

## ARecastNavMesh::MarkEmptyTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1187 · prototype

```
void ARecastNavMesh::MarkEmptyTileCacheLayers(int32 TileX,int32 TileY)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481972)

Комментарий исходника

```
Marks tile coord as rebuild and empty
```

<a id="sym-1483718"></a>

## ARecastNavMesh::GetTileCacheLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1190 · prototype

```
TArray<FNavMeshTileData> ARecastNavMesh::GetTileCacheLayers(int32 TileX,int32 TileY) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481973)

Комментарий исходника

```
Returns compressed tile data at given tile coord
```

<a id="sym-1483719"></a>

## ARecastNavMesh::GetCompressedTileCacheSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1194 · prototype

```
int32 ARecastNavMesh::GetCompressedTileCacheSize()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481974)

<a id="sym-1483720"></a>

## ARecastNavMesh::GetEdgesForPathCorridor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1197 · prototype

```
void ARecastNavMesh::GetEdgesForPathCorridor(const TArray<NavNodeRef> * PathCorridor,TArray<struct FNavigationPortalEdge> * PathCorridorEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481977)

<a id="sym-1483721"></a>

## ARecastNavMesh::UpdateDrawing

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1199 · prototype

```
void ARecastNavMesh::UpdateDrawing()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482029)

<a id="sym-1483722"></a>

## ARecastNavMesh::RequestDrawingUpdate

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1202 · prototype

```
void ARecastNavMesh::RequestDrawingUpdate(bool bForce=false)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482028)

Комментарий исходника

```
Creates a task to be executed on GameThread calling UpdateDrawing
```

<a id="sym-1483723"></a>

## ARecastNavMesh::OnNavMeshTilesUpdated

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1205 · prototype

```
void ARecastNavMesh::OnNavMeshTilesUpdated(const TArray<FNavTileRef> & ChangedTiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482031)

Комментарий исходника

```
called after regenerating tiles
```

<a id="sym-1483724"></a>

## ARecastNavMesh::CreateSegmentLinkConnections

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1209 · prototype

```
void ARecastNavMesh::CreateSegmentLinkConnections(TSet<FNavTileRef> & TilesPendingSegmentLinks)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482032)

Комментарий исходника

```
Creates segment link connections for the given tiles. Called after navigation tiles are finished generating.
```

<a id="sym-1483725"></a>

## ARecastNavMesh::OnNavMeshGenerationFinished

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1213 · prototype

```
void ARecastNavMesh::OnNavMeshGenerationFinished()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482040)

Комментарий исходника

```
Event from generator that navmesh build has finished
```

<a id="sym-1483726"></a>

## ARecastNavMesh::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1215 · prototype

```
void ARecastNavMesh::EnsureBuildCompletion()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482039)

<a id="sym-1483727"></a>

## ARecastNavMesh::SetConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1217 · prototype

```
void ARecastNavMesh::SetConfig(const FNavDataConfig & Src)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481947)

<a id="sym-1483728"></a>

## ARecastNavMesh::FillConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1219 · prototype

```
void ARecastNavMesh::FillConfig(FNavDataConfig & Dest)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481948)

<a id="sym-1483729"></a>

## ARecastNavMesh::GetRightFilterRef

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1221 · function

```
const FNavigationQueryFilter & ARecastNavMesh::GetRightFilterRef(FSharedConstNavQueryFilter Filter) const
```

Границы Ctags · строки 1221–1224

```
1223 Возвращает *(Filter.IsValid() ? Filter.Get() : GetDefaultQueryFilter().Get())
```

<a id="sym-1483730"></a>

## ARecastNavMesh::IsVoxelCacheEnabled

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1228 · prototype

```
bool ARecastNavMesh::IsVoxelCacheEnabled()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482085)

<a id="sym-1483731"></a>

## ARecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1240 · prototype

```
bool ARecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,int32 TileIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482026)

Комментарий исходника

```
Gather debug geometry.
@params OutGeometry Output geometry.
@params TileIndex Used to collect geometry for a specific tile, INDEX_NONE will gather all tiles
@return True if done collecting.
```

<a id="sym-1483732"></a>

## ARecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1247 · prototype

```
bool ARecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,FNavTileRef TileRef) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482027)

Комментарий исходника

```
Gather debug geometry.
@params OutGeometry Output geometry.
@params TileRef Used to collect geometry for a specific tile, an invalid FNavTileRef will gather all tiles
@return True if done collecting.
```

<a id="sym-1483733"></a>

## ARecastNavMesh::DrawDebugPathCorridor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1250 · prototype

```
void ARecastNavMesh::DrawDebugPathCorridor(NavNodeRef const * PathPolys,int32 NumPathPolys,bool bPersistent=true) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482030)

Комментарий исходника

```
@todo docuement
```

<a id="sym-1483734"></a>

## ARecastNavMesh::LogMemUsed

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1253 · prototype

```
uint32 ARecastNavMesh::LogMemUsed() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482041)

<a id="sym-1483735"></a>

## ARecastNavMesh::DumpDetailedMemoryStats

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1256 · prototype

```
void ARecastNavMesh::DumpDetailedMemoryStats() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482042)

Комментарий исходника

```
Dumps detailed per-section and per-tile memory statistics to the log.
```

<a id="sym-1483736"></a>

## ARecastNavMesh::UpdateNavMeshDrawing

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1259 · prototype

```
void ARecastNavMesh::UpdateNavMeshDrawing()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481912)

<a id="sym-1483737"></a>

## ARecastNavMesh::OnNavAreaChanged

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1264 · prototype

```
void ARecastNavMesh::OnNavAreaChanged()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481932)

Комментарий исходника

```
----------------------------------------------------------------------//
Utilities
----------------------------------------------------------------------//
```

<a id="sym-1483738"></a>

## ARecastNavMesh::OnNavAreaAdded

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1265 · prototype

```
void ARecastNavMesh::OnNavAreaAdded(const UClass * NavAreaClass,int32 AgentIndex)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481930)

<a id="sym-1483739"></a>

## ARecastNavMesh::OnNavAreaRemoved

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1266 · prototype

```
void ARecastNavMesh::OnNavAreaRemoved(const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481931)

<a id="sym-1483740"></a>

## ARecastNavMesh::GetNewAreaID

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1267 · prototype

```
int32 ARecastNavMesh::GetNewAreaID(const UClass * AreaClass) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481933)

<a id="sym-1483741"></a>

## ARecastNavMesh::GetMaxSupportedAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1268 · function

```
int32 ARecastNavMesh::GetMaxSupportedAreas() const
```

AST · строки 1268–1268

```
1268 Возвращает RECAST_MAX_AREAS
```

<a id="sym-1483742"></a>

## ARecastNavMesh::GetDefaultForbiddenFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1271 · prototype

```
uint16 ARecastNavMesh::GetDefaultForbiddenFlags() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482044)

Комментарий исходника

```
Get forbidden area flags from default query filter
```

<a id="sym-1483743"></a>

## ARecastNavMesh::SetDefaultForbiddenFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1273 · prototype

```
void ARecastNavMesh::SetDefaultForbiddenFlags(uint16 ForbiddenAreaFlags)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482045)

Комментарий исходника

```
Change forbidden area flags in default query filter
```

<a id="sym-1483744"></a>

## ARecastNavMesh::SortAreasForGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1276 · prototype

```
void ARecastNavMesh::SortAreasForGenerator(TArray<FRecastAreaNavModifierElement> & Areas) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481935)

Комментарий исходника

```
Area sort function
```

<a id="sym-1483745"></a>

## ARecastNavMesh::RecreateDefaultFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1278 · prototype

```
void ARecastNavMesh::RecreateDefaultFilter()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481928)

<a id="sym-1483746"></a>

## ARecastNavMesh::GetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1280 · function

```
int32 ARecastNavMesh::GetMaxSimultaneousTileGenerationJobsCount() const
```

AST · строки 1280–1280

```
1280 Возвращает MaxSimultaneousTileGenerationJobsCount
```

<a id="sym-1483747"></a>

## ARecastNavMesh::SetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1281 · prototype

```
void ARecastNavMesh::SetMaxSimultaneousTileGenerationJobsCount(int32 NewJobsCountLimit)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482046)

<a id="sym-1483748"></a>

## ARecastNavMesh::GetModifiedQueryExtent

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1284 · function

```
FVector ARecastNavMesh::GetModifiedQueryExtent(const FVector & QueryExtent) const
```

AST · строки 1284–1288

```
1287 Возвращает FVector(QueryExtent.X, QueryExtent.Y, QueryExtent.Z >= HALF_WORLD_MAX ? HALF_WORLD_MAX : (QueryExtent.Z + FMath::Max(0., VerticalDeviationFromGroundCompensation)))
```

<a id="sym-1483749"></a>

## ARecastNavMesh::UpdateCustomLink

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1294 · prototype

```
void ARecastNavMesh::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482003)

<a id="sym-1483750"></a>

## ARecastNavMesh::UpdateNavigationLinkArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1297 · function

```
void ARecastNavMesh::UpdateNavigationLinkArea(int32 UserId,TSubclassOf<UNavArea> AreaClass) const
```

AST · строки 1297–1297

```
1297 Пустое тело функции.
```

<a id="sym-1483751"></a>

## ARecastNavMesh::UpdateNavigationLinkArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1300 · prototype

```
void ARecastNavMesh::UpdateNavigationLinkArea(FNavLinkId UserId,TSubclassOf<UNavArea> AreaClass) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482004)

Комментарий исходника

```
update area class and poly flags for all offmesh links with given UserId
```

<a id="sym-1483752"></a>

## ARecastNavMesh::UpdateSegmentLinkArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1304 · prototype

```
void ARecastNavMesh::UpdateSegmentLinkArea(int32 UserId,TSubclassOf<UNavArea> AreaClass) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482005)

Комментарий исходника

```
update area class and poly flags for all offmesh segment links with given UserId
```

<a id="sym-1483753"></a>

## ARecastNavMesh::BeginBatchQuery

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1312 · prototype

```
void ARecastNavMesh::BeginBatchQuery() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481949)

Комментарий исходника

```
Starts batch processing and locks access to navmesh from other threads
```

<a id="sym-1483754"></a>

## ARecastNavMesh::FinishBatchQuery

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1315 · prototype

```
void ARecastNavMesh::FinishBatchQuery() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481950)

Комментарий исходника

```
Finishes batch processing and release locks
```

<a id="sym-1483755"></a>

## ARecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1322 · prototype

```
dtNavMesh * ARecastNavMesh::GetRecastMesh()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482101)

Комментарий исходника

```
dtNavMesh getter
```

<a id="sym-1483756"></a>

## ARecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1325 · prototype

```
const dtNavMesh * ARecastNavMesh::GetRecastMesh() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482102)

Комментарий исходника

```
dtNavMesh getter
```

<a id="sym-1483757"></a>

## ARecastNavMesh::GetLinkUserId

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1328 · function

```
int32 ARecastNavMesh::GetLinkUserId(NavNodeRef LinkPolyID) const
```

AST · строки 1328–1331

```
1330 Возвращает static_cast<int32>(FNavLinkId::Invalid.GetId())
```

<a id="sym-1483758"></a>

## ARecastNavMesh::GetNavLinkUserId

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1334 · prototype

```
FNavLinkId ARecastNavMesh::GetNavLinkUserId(NavNodeRef LinkPolyID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482100)

Комментарий исходника

```
Retrieves LinkUserID associated with indicated PolyID
```

<a id="sym-1483759"></a>

## ARecastNavMesh::GetAreaIDColor

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1336 · prototype

```
FColor ARecastNavMesh::GetAreaIDColor(uint8 AreaID) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481934)

<a id="sym-1483760"></a>

## ARecastNavMesh::FindPolysAroundCircle

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1339 · prototype

```
bool ARecastNavMesh::FindPolysAroundCircle(const FVector & CenterPos,const NavNodeRef CenterNodeRef,const FVector::FReal Radius,const FSharedConstNavQueryFilter & Filter,const UObject * QueryOwner,TArray<NavNodeRef> * OutPolys=nullptr,TArray<NavNodeRef> * OutPolysParent=nullptr,TArray<float> * OutPolysCost=nullptr,int32 * OutPolysCount=nullptr) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1482000)

Комментарий исходника

```
Finds the polygons along the navigation graph that touch the specified circle.
```

<a id="sym-1483761"></a>

## ARecastNavMesh::FindNearestPoly

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1342 · prototype

```
NavNodeRef ARecastNavMesh::FindNearestPoly(FVector const & Loc,FVector const & Extent,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482001)

Комментарий исходника

```
Returns nearest navmesh polygon to Loc, or INVALID_NAVNODEREF if Loc is not on the navmesh.
```

<a id="sym-1483762"></a>

## ARecastNavMesh::FindDistanceToWall

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1346 · prototype

```
FVector::FReal ARecastNavMesh::FindDistanceToWall(const FVector & StartLoc,FSharedConstNavQueryFilter Filter=nullptr,FVector::FReal MaxDistance=TNumericLimits<FVector::FReal>::Max (),FVector * OutClosestPointOnWall=nullptr) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482002)

Комментарий исходника

```
Finds the distance to the closest wall, limited to MaxDistance
[out] OutClosestPointOnWall, if supplied, will be set to closest point on closest wall. Will not be set if no wall in the area (return value 0.f)
```

<a id="sym-1483763"></a>

## ARecastNavMesh::GetPolyCenter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1349 · prototype

```
bool ARecastNavMesh::GetPolyCenter(NavNodeRef PolyID,FVector & OutCenter) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482006)

Комментарий исходника

```
Retrieves center of the specified polygon. Returns false on error.
```

<a id="sym-1483764"></a>

## ARecastNavMesh::GetPolyVerts

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1352 · prototype

```
bool ARecastNavMesh::GetPolyVerts(NavNodeRef PolyID,TArray<FVector> & OutVerts) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482007)

Комментарий исходника

```
Retrieves the vertices for the specified polygon. Returns false on error.
```

<a id="sym-1483765"></a>

## ARecastNavMesh::GetRandomPointInPoly

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1355 · prototype

```
bool ARecastNavMesh::GetRandomPointInPoly(NavNodeRef PolyID,FVector & OutPoint) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482008)

Комментарий исходника

```
Retrieves a random point inside the specified polygon. Returns false on error.
```

<a id="sym-1483766"></a>

## ARecastNavMesh::GetPolySurfaceArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1358 · prototype

```
FVector::FReal ARecastNavMesh::GetPolySurfaceArea(NavNodeRef PolyID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482009)

Комментарий исходника

```
Retrieves the surface area of the specified polygon. Returns 0 on error.
```

<a id="sym-1483767"></a>

## ARecastNavMesh::GetPolyAreaID

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1361 · prototype

```
uint32 ARecastNavMesh::GetPolyAreaID(NavNodeRef PolyID) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482010)

Комментарий исходника

```
Retrieves area ID for the specified polygon.
```

<a id="sym-1483768"></a>

## ARecastNavMesh::SetPolyArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1364 · prototype

```
bool ARecastNavMesh::SetPolyArea(NavNodeRef PolyID,TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482011)

Комментарий исходника

```
Sets area ID for the specified polygon.
```

<a id="sym-1483769"></a>

## ARecastNavMesh::SetPolyArrayArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1367 · prototype

```
void ARecastNavMesh::SetPolyArrayArea(const TArray<FNavPoly> & Polys,TSubclassOf<UNavArea> AreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482012)

Комментарий исходника

```
Sets area ID for the specified polygons
```

<a id="sym-1483770"></a>

## ARecastNavMesh::ReplaceAreaInTileBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1371 · prototype

```
int32 ARecastNavMesh::ReplaceAreaInTileBounds(const FBox & Bounds,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool ReplaceLinks=true,TArray<NavNodeRef> * OutTouchedNodes=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482013)

Комментарий исходника

```
In given Bounds find all areas of class OldArea and replace them with NewArea
@return number of polys touched
```

<a id="sym-1483771"></a>

## ARecastNavMesh::GetPolyFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1374 · prototype

```
bool ARecastNavMesh::GetPolyFlags(NavNodeRef PolyID,uint16 & PolyFlags,uint16 & AreaFlags) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482014)

Комментарий исходника

```
Retrieves poly and area flags for specified polygon
```

<a id="sym-1483772"></a>

## ARecastNavMesh::GetPolyFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1375 · prototype

```
bool ARecastNavMesh::GetPolyFlags(NavNodeRef PolyID,FNavMeshNodeFlags & Flags) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482015)

<a id="sym-1483773"></a>

## ARecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1378 · prototype

```
bool ARecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Neighbors) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482016)

Комментарий исходника

```
Finds all polys connected with specified one
```

<a id="sym-1483774"></a>

## ARecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1381 · prototype

```
bool ARecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<NavNodeRef> & Neighbors) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482017)

Комментарий исходника

```
Finds all polys connected with specified one, results expressed as array of NavNodeRefs
```

<a id="sym-1483775"></a>

## ARecastNavMesh::GetPolyEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1384 · prototype

```
bool ARecastNavMesh::GetPolyEdges(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Neighbors) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482018)

Комментарий исходника

```
Finds edges of specified poly
```

<a id="sym-1483776"></a>

## ARecastNavMesh::GetPolyWallSegments

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1387 · prototype

```
bool ARecastNavMesh::GetPolyWallSegments(NavNodeRef PolyID,FSharedConstNavQueryFilter Filter,const UObject * QueryOwner,TArray<FNavigationPortalEdge> & OutNeighbors) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482019)

Комментарий исходника

```
Finds all wall segments for the specified polygon (walls or area borders)
```

<a id="sym-1483777"></a>

## ARecastNavMesh::GetClosestPointOnPoly

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1390 · prototype

```
bool ARecastNavMesh::GetClosestPointOnPoly(NavNodeRef PolyID,const FVector & TestPt,FVector & PointOnPoly) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482020)

Комментарий исходника

```
Finds closest point constrained to given poly
```

<a id="sym-1483778"></a>

## ARecastNavMesh::GetPolyTileIndex

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1393 · prototype

```
bool ARecastNavMesh::GetPolyTileIndex(NavNodeRef PolyID,uint32 & PolyIndex,uint32 & TileIndex) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482021)

Комментарий исходника

```
Decode poly ID into tile index and poly index
```

<a id="sym-1483779"></a>

## ARecastNavMesh::GetLinkEndPoints

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1396 · prototype

```
bool ARecastNavMesh::GetLinkEndPoints(NavNodeRef LinkPolyID,FVector & PointA,FVector & PointB) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482022)

Комментарий исходника

```
Retrieves start and end point of offmesh link
```

<a id="sym-1483780"></a>

## ARecastNavMesh::GetClusterBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1399 · prototype

```
bool ARecastNavMesh::GetClusterBounds(NavNodeRef ClusterRef,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482024)

Комментарий исходника

```
Retrieves bounds of cluster. Returns false on error.
```

<a id="sym-1483781"></a>

## ARecastNavMesh::GetRandomPointInCluster

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1402 · prototype

```
bool ARecastNavMesh::GetRandomPointInCluster(NavNodeRef ClusterRef,FNavLocation & OutLocation) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481981)

Комментарий исходника

```
Get random point in given cluster
```

<a id="sym-1483782"></a>

## ARecastNavMesh::GetClusterRef

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1405 · prototype

```
NavNodeRef ARecastNavMesh::GetClusterRef(NavNodeRef PolyRef) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481982)

Комментарий исходника

```
Get cluster ref containing given poly ref
```

<a id="sym-1483783"></a>

## ARecastNavMesh::GetPolysWithinPathingDistance

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1411 · prototype

```
bool ARecastNavMesh::GetPolysWithinPathingDistance(FVector const & StartLoc,const FVector::FReal PathingDistance,TArray<NavNodeRef> & FoundPolys,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr,FRecastDebugPathfindingData * DebugData=nullptr) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482025)

Комментарий исходника

```
Retrieves all polys within given pathing distance from StartLocation.
@NOTE query is not using string-pulled path distance (for performance reasons),
	it measured distance between middles of portal edges, do you might want to 
	add an extra margin to PathingDistance
```

<a id="sym-1483784"></a>

## ARecastNavMesh::FilterPolys

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1415 · prototype

```
bool ARecastNavMesh::FilterPolys(TArray<NavNodeRef> & PolyRefs,const FRecastQueryFilter * Filter,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482047)

Комментарий исходника

```
Filters nav polys in PolyRefs with Filter
```

<a id="sym-1483785"></a>

## ARecastNavMesh::GetPolysInTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1419 · prototype

```
bool ARecastNavMesh::GetPolysInTile(int32 TileIndex,TArray<FNavPoly> & Polys) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481963)

Комментарий исходника

```
Get all polys from tile
```

<a id="sym-1483786"></a>

## ARecastNavMesh::GetPolysInTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1422 · prototype

```
bool ARecastNavMesh::GetPolysInTile(FNavTileRef TileRef,TArray<FNavPoly> & Polys) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481964)

Комментарий исходника

```
Get all polys from tile
```

<a id="sym-1483787"></a>

## ARecastNavMesh::GetPolysInBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1425 · prototype

```
bool ARecastNavMesh::GetPolysInBox(const FBox & Box,TArray<FNavPoly> & Polys,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Owner=nullptr) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481991)

Комментарий исходника

```
Get up to 256 polys that overlap the specified box
```

<a id="sym-1483788"></a>

## ARecastNavMesh::FindEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1428 · prototype

```
bool ARecastNavMesh::FindEdges(const NavNodeRef CenterNodeRef,const FVector Center,const FVector::FReal Radius,const FSharedConstNavQueryFilter Filter,TArray<FNavigationWallEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481992)

Комментарий исходника

```
Find up to 64 navmesh eges in up to 64 polys around the center
```

<a id="sym-1483789"></a>

## ARecastNavMesh::GetTilePolyEdgesForFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1431 · prototype

```
void ARecastNavMesh::GetTilePolyEdgesForFilter(FNavTileRef TileRef,FSharedConstNavQueryFilter Filter,TArray<FNavigationWallEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481993)

Комментарий исходника

```
Get all  navmesh edges from tile that form the border of the passed in Filter
```

<a id="sym-1483790"></a>

## ARecastNavMesh::GetEdgesInTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1434 · prototype

```
bool ARecastNavMesh::GetEdgesInTile(FNavTileRef TileRef,TArray<FNavigationWallEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481994)

Комментарий исходника

```
Get all exterior nav mesh edges from tile
```

<a id="sym-1483791"></a>

## ARecastNavMesh::GetNavLinksInTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1437 · prototype

```
bool ARecastNavMesh::GetNavLinksInTile(const int32 TileIndex,TArray<FNavPoly> & Polys,const bool bIncludeLinksFromNeighborTiles) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481965)

Комментарий исходника

```
Get all polys from tile
```

<a id="sym-1483792"></a>

## ARecastNavMesh::ProjectPointMulti

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1440 · prototype

```
bool ARecastNavMesh::ProjectPointMulti(const FVector & Point,TArray<FNavLocation> & OutLocations,const FVector & Extent,FVector::FReal MinZ,FVector::FReal MaxZ,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481995)

Комментарий исходника

```
Projects point on navmesh, returning all hits along vertical line defined by min-max Z params
```

<a id="sym-1483793"></a>

## ARecastNavMesh::FindPath

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1444 · prototype

```
FPathFindingResult ARecastNavMesh::FindPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482059)

Комментарий исходника

```
@todo document
```

<a id="sym-1483794"></a>

## ARecastNavMesh::TestPath

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1445 · prototype

```
bool ARecastNavMesh::TestPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482060)

<a id="sym-1483795"></a>

## ARecastNavMesh::TestHierarchicalPath

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1446 · prototype

```
bool ARecastNavMesh::TestHierarchicalPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482061)

<a id="sym-1483796"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1447 · prototype

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier,FRaycastResult & Result)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482062)

<a id="sym-1483797"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1448 · prototype

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483865)

<a id="sym-1483798"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1449 · prototype

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL)
```

[Разбор связанной реализации](symbols-1484.md#sym-1483866)

<a id="sym-1483799"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1450 · prototype

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,NavNodeRef RayStartNode,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482063)

<a id="sym-1483800"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1451 · prototype

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,NavNodeRef RayStartNode,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482064)

<a id="sym-1483801"></a>

## ARecastNavMesh::BatchRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1453 · prototype

```
void ARecastNavMesh::BatchRaycast(TArray<FNavigationRaycastWork> & Workload,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482065)

<a id="sym-1483802"></a>

## ARecastNavMesh::AdjustLocationWithFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1457 · prototype

```
bool ARecastNavMesh::AdjustLocationWithFilter(const FVector & StartLoc,FVector & OutAdjustedLocation,const FNavigationQueryFilter & Filter,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482058)

Комментарий исходника

```
finds a Filter-passing navmesh location closest to specified StartLoc
@return true if adjusting was required, false otherwise
```

<a id="sym-1483803"></a>

## ARecastNavMesh::HasCompleteDataInRadius

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1462 · prototype

```
bool ARecastNavMesh::HasCompleteDataInRadius(const FVector & TestLocation,FVector::FReal TestRadius) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482090)

Комментарий исходника

```
Check if navmesh is defined (either built/streamed or recognized as empty tile by generator) in given radius.
@returns true if ALL tiles inside are ready
```

<a id="sym-1483804"></a>

## ARecastNavMesh::HasCompleteDataAroundSegment

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1467 · prototype

```
bool ARecastNavMesh::HasCompleteDataAroundSegment(const FVector & StartLocation,const FVector & EndLocation,FVector::FReal TestRadius) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482091)

Комментарий исходника

```
Check if navmesh is defined (either built/streamed or recognized as empty tile by generator) within given radius around the given segment.
@returns true if ALL tiles inside are ready
```

<a id="sym-1483805"></a>

## ARecastNavMesh::IsSegmentOnNavmesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1470 · prototype

```
bool ARecastNavMesh::IsSegmentOnNavmesh(const FVector & SegmentStart,const FVector & SegmentEnd,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482066)

Комментарий исходника

```
@return true is specified segment is fully on navmesh (respecting the optional filter)
```

<a id="sym-1483806"></a>

## ARecastNavMesh::IsCustomLink

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1473 · prototype

```
bool ARecastNavMesh::IsCustomLink(NavNodeRef PolyRef) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482023)

Комментарий исходника

```
Check if poly is a custom link
```

<a id="sym-1483807"></a>

## ARecastNavMesh::FindStraightPath

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1476 · prototype

```
bool ARecastNavMesh::FindStraightPath(const FVector & StartLoc,const FVector & EndLoc,const TArray<NavNodeRef> & PathCorridor,TArray<FNavPathPoint> & PathPoints,TArray<FNavLinkId> * CustomLinks=NULL) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482067)

Комментарий исходника

```
finds stringpulled path from given corridor
```

<a id="sym-1483808"></a>

## ARecastNavMesh::DebugPathfinding

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1479 · prototype

```
int32 ARecastNavMesh::DebugPathfinding(const FPathFindingQuery & Query,TArray<FRecastDebugPathfindingData> & Steps)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482068)

Комментарий исходника

```
Runs A* pathfinding on navmesh and collect data for every step
```

<a id="sym-1483809"></a>

## ARecastNavMesh::GetNamedFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1481 · prototype

```
const FRecastQueryFilter * ARecastNavMesh::GetNamedFilter(ERecastNamedFilter::Type FilterType)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482086)

<a id="sym-1483810"></a>

## ARecastNavMesh::GetNavLinkFlag

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1482 · function

```
FNavPolyFlags ARecastNavMesh::GetNavLinkFlag()
```

AST · строки 1482–1482

```
1482 Возвращает NavLinkFlag
```

<a id="sym-1483811"></a>

## ARecastNavMesh::NeedsRebuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1484 · prototype

```
bool ARecastNavMesh::NeedsRebuild() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482077)

<a id="sym-1483812"></a>

## ARecastNavMesh::SupportsRuntimeGeneration

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1485 · prototype

```
bool ARecastNavMesh::SupportsRuntimeGeneration() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482078)

<a id="sym-1483813"></a>

## ARecastNavMesh::SupportsStreaming

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1486 · prototype

```
bool ARecastNavMesh::SupportsStreaming() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482079)

<a id="sym-1483814"></a>

## ARecastNavMesh::IsWorldPartitionedDynamicNavmesh

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1488 · prototype

```
bool ARecastNavMesh::IsWorldPartitionedDynamicNavmesh() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482080)

<a id="sym-1483815"></a>

## ARecastNavMesh::IsUsingActiveTilesGeneration

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1492 · prototype

```
bool ARecastNavMesh::IsUsingActiveTilesGeneration(const UNavigationSystemV1 & NavSys) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482082)

Комментарий исходника

```
When using active tiles generation, navigation is only allowed to be runtime generated on a subset of tiles.
 The subset is be defined by navinvokers or loaded world partitioned cells.
```

<a id="sym-1483816"></a>

## ARecastNavMesh::PostLoadPreRebuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1495 · prototype

```
void ARecastNavMesh::PostLoadPreRebuild()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482083)

Комментарий исходника

```
Runs after LoadBeforeGeneratorRebuild but before the rebuild.
```

<a id="sym-1483817"></a>

## ARecastNavMesh::ConditionalConstructGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1497 · prototype

```
void ARecastNavMesh::ConditionalConstructGenerator()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482084)

<a id="sym-1483818"></a>

## ARecastNavMesh::ShouldGatherDataOnGameThread

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1499 · function

```
bool ARecastNavMesh::ShouldGatherDataOnGameThread() const
```

Результат определяет оператор == для левого операнда bDoFullyAsyncNavDataGathering и правого операнда false.

AST · строки 1499–1499

```
1499 Возвращает bDoFullyAsyncNavDataGathering == false
```

<a id="sym-1483819"></a>

## ARecastNavMesh::GetTileNumberHardLimit

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1500 · function

```
int32 ARecastNavMesh::GetTileNumberHardLimit() const
```

AST · строки 1500–1500

```
1500 Возвращает TileNumberHardLimit
```

<a id="sym-1483820"></a>

## ARecastNavMesh::UpdateActiveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1502 · prototype

```
void ARecastNavMesh::UpdateActiveTiles(const TArray<FNavigationInvokerRaw> & InvokerLocations)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482092)

<a id="sym-1483821"></a>

## ARecastNavMesh::RemoveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1503 · prototype

```
void ARecastNavMesh::RemoveTiles(const TArray<FIntPoint> & Tiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482093)

<a id="sym-1483822"></a>

## ARecastNavMesh::RebuildTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1505 · prototype

```
void ARecastNavMesh::RebuildTile(const TArray<FNavMeshDirtyTileElement> & Tiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482094)

<a id="sym-1483823"></a>

## ARecastNavMesh::DirtyTilesInBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1507 · prototype

```
void ARecastNavMesh::DirtyTilesInBounds(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482095)

<a id="sym-1483824"></a>

## ARecastNavMesh::GetDebugDataMap

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1510 · prototype

```
const TMap<FIntPoint,struct FRecastInternalDebugData> * ARecastNavMesh::GetDebugDataMap() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482096)

<a id="sym-1483825"></a>

## ARecastNavMesh::GetNavLinkJumpDownConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1516 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FNavLinkGenerationJumpDownConfig & ARecastNavMesh::GetNavLinkJumpDownConfig() const
```

Границы Ctags · строки 1516–1516

```
1516 Возвращает NavLinkJumpDownConfig
```

<a id="sym-1483826"></a>

## ARecastNavMesh::GetNavLinkJumpConfigs

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1520 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TArray<FNavLinkGenerationJumpConfig> & ARecastNavMesh::GetNavLinkJumpConfigs() const
```

Границы Ctags · строки 1520–1520

```
1520 Возвращает NavLinkJumpConfigs
```

<a id="sym-1483827"></a>

## ARecastNavMesh::UpdatePolyRefBitsPreview

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1524 · prototype

```
void ARecastNavMesh::UpdatePolyRefBitsPreview()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481929)

<a id="sym-1483828"></a>

## ARecastNavMesh::InvalidateAffectedPaths

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1527 · prototype

```
void ARecastNavMesh::InvalidateAffectedPaths(const TArray<FNavTileRef> & ChangedTiles)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482034)

Комментарий исходника

```
Invalidates active paths that go through changed tiles
```

<a id="sym-1483829"></a>

## ARecastNavMesh::CreateGeneratorInstance

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1531 · prototype

```
FRecastNavMeshGenerator * ARecastNavMesh::CreateGeneratorInstance()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482081)

Комментарий исходника

```
created a new FRecastNavMeshGenerator instance. Overrider to supply your
own extentions. Note: needs to derive from FRecastNavMeshGenerator
```

<a id="sym-1483830"></a>

## ARecastNavMesh::CheckToDiscardSubLevelNavData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1533 · prototype

```
void ARecastNavMesh::CheckToDiscardSubLevelNavData(const UNavigationSystemBase & NavSys)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481917)

<a id="sym-1483831"></a>

## ARecastNavMesh::IsGeneratingLinks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1535 · prototype

```
bool ARecastNavMesh::IsGeneratingLinks() const
```

[Разбор связанной реализации](symbols-1482.md#sym-1481918)

<a id="sym-1483832"></a>

## ARecastNavMesh::RegisterGeneratedLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1536 · prototype

```
void ARecastNavMesh::RegisterGeneratedLinksProxy(FNavLinkGenerationJumpConfig & InOutNavLinkJumpConfig)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481919)

<a id="sym-1483833"></a>

## ARecastNavMesh::UnregisterGeneratedLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1537 · prototype

```
void ARecastNavMesh::UnregisterGeneratedLinksProxy(FNavLinkGenerationJumpConfig & InOutNavLinkJumpConfig)
```

[Разбор связанной реализации](symbols-1482.md#sym-1481920)

<a id="sym-1483834"></a>

## ARecastNavMesh::RegisterGeneratedLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1540 · prototype

```
void ARecastNavMesh::RegisterGeneratedLinksProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481921)

<a id="sym-1483835"></a>

## ARecastNavMesh::UnregisterGeneratedLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1543 · prototype

```
void ARecastNavMesh::UnregisterGeneratedLinksProxy()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481922)

<a id="sym-1483836"></a>

## ARecastNavMesh::CreateAndRegisterJumpDownLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1547 · prototype

```
void ARecastNavMesh::CreateAndRegisterJumpDownLinksProxy(const FNavLinkId LinkProxyId=FNavLinkId::GenerateUniqueId ())
```

[Разбор связанной реализации](symbols-1482.md#sym-1481923)

Комментарий исходника

```
Create and register links proxy. It's expected to be called on load or when the navmesh is rebuilt.
```

<a id="sym-1483837"></a>

## ARecastNavMesh::CreateAndRegisterJumpLinksProxy

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1550 · prototype

```
void ARecastNavMesh::CreateAndRegisterJumpLinksProxy(FNavLinkGenerationJumpConfig & InOutNavLinkJumpConfig,const FNavLinkId LinkProxyId=FNavLinkId::GenerateUniqueId ())
```

[Разбор связанной реализации](symbols-1482.md#sym-1481924)

Комментарий исходника

```
Create and register links proxy. It's expected to be called on load or when the navmesh is rebuilt.
```

<a id="sym-1483838"></a>

## ARecastNavMesh::DestroyRecastPImpl

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1558 · prototype

```
void ARecastNavMesh::DestroyRecastPImpl()
```

[Разбор связанной реализации](symbols-1482.md#sym-1481910)

Комментарий исходника

```
destroys FPImplRecastNavMesh instance if it has been created
```

<a id="sym-1483839"></a>

## ARecastNavMesh::UpdateNavVersion

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1560 · prototype

```
void ARecastNavMesh::UpdateNavVersion()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482069)

Комментарий исходника

```
@todo docuement
```

<a id="sym-1483840"></a>

## ARecastNavMesh::UpdateNavObject

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1561 · prototype

```
void ARecastNavMesh::UpdateNavObject()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482087)

<a id="sym-1483841"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1564 · prototype

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482035)

Комментарий исходника

```
@return Navmesh data chunk that belongs to this actor
```

<a id="sym-1483842"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1567 · prototype

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(const ANavigationDataChunkActor & InActor) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482036)

Комментарий исходника

```
@return Navmesh data chunk that belongs to this actor
```

<a id="sym-1483843"></a>

## ARecastNavMesh::HasCompleteDataInTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1570 · prototype

```
bool ARecastNavMesh::HasCompleteDataInTile(const int32 TileX,const int32 TileY) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482089)

Комментарий исходника

```
Check if navmesh is defined (either built/streamed or recognized as empty tile by generator) in given tile
```

<a id="sym-1483844"></a>

## ARecastNavMesh::GetRecastNavMeshImpl

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1574 · function

```
FPImplRecastNavMesh * ARecastNavMesh::GetRecastNavMeshImpl()
```

AST · строки 1574–1574

```
1574 Возвращает RecastNavMeshImpl
```

<a id="sym-1483845"></a>

## ARecastNavMesh::GetRecastNavMeshImpl

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1575 · function

```
const FPImplRecastNavMesh * ARecastNavMesh::GetRecastNavMeshImpl() const
```

AST · строки 1575–1575

```
1575 Возвращает RecastNavMeshImpl
```

<a id="sym-1483846"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1594 · prototype

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(const TArray<UNavigationDataChunk * > & InChunks) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482037)

Комментарий исходника

```
@return Navmesh data chunk that belongs to this actor
```

<a id="sym-1483847"></a>

## ARecastNavMesh::IsNodeRefValid

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1616 · function

```
bool ARecastNavMesh::IsNodeRefValid(NavNodeRef NodeRef) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1616–1616

```
1616 Возвращает true
```

<a id="sym-1483848"></a>

## ARecastNavMesh::GetBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1617 · function

```
FBox ARecastNavMesh::GetBounds() const
```

Возвращает результат FBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1617–1617

```
1617 Возвращает FBox()
```

<a id="sym-1483849"></a>

## ARecastNavMesh::BatchRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1618 · function

```
void ARecastNavMesh::BatchRaycast(TArray<FNavigationRaycastWork> & Workload,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier=nullptr) const
```

AST · строки 1618–1618

```
1618 Пустое тело функции.
```

<a id="sym-1483850"></a>

## ARecastNavMesh::FindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1619 · function

```
bool ARecastNavMesh::FindMoveAlongSurface(const FNavLocation & StartLocation,const FVector & TargetPosition,FNavLocation & OutLocation,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1619–1619

```
1619 Возвращает false
```

<a id="sym-1483851"></a>

## ARecastNavMesh::BatchFindMoveAlongSurface

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1620 · function

```
void ARecastNavMesh::BatchFindMoveAlongSurface(TArray<FNavigationFindMoveAlongSurfaceWork> & Workload,FSharedConstNavQueryFilter Filter=NULL,const UObject * Querier=NULL) const
```

AST · строки 1620–1620

```
1620 Пустое тело функции.
```

<a id="sym-1483852"></a>

## ARecastNavMesh::FindOverlappingEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1621 · function

```
bool ARecastNavMesh::FindOverlappingEdges(const FNavLocation & StartLocation,TConstArrayView<FVector> ConvexPolygon,TArray<FVector> & OutEdges,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1621–1621

```
1621 Возвращает false
```

<a id="sym-1483853"></a>

## ARecastNavMesh::GetPathSegmentBoundaryEdges

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1622 · function

```
bool ARecastNavMesh::GetPathSegmentBoundaryEdges(const FNavigationPath & Path,const FNavPathPoint & StartPoint,const FNavPathPoint & EndPoint,const TConstArrayView<FVector> SearchArea,TArray<FVector> & OutEdges,const float MaxAreaEnterCost,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1622–1622

```
1622 Возвращает false
```

<a id="sym-1483854"></a>

## ARecastNavMesh::GetRandomPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1623 · function

```
FNavLocation ARecastNavMesh::GetRandomPoint(FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Возвращает результат FNavLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1623–1623

```
1623 Возвращает FNavLocation()
```

<a id="sym-1483855"></a>

## ARecastNavMesh::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1624 · function

```
bool ARecastNavMesh::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1624–1624

```
1624 Возвращает false
```

<a id="sym-1483856"></a>

## ARecastNavMesh::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1625 · function

```
bool ARecastNavMesh::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & OutResult,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1625–1625

```
1625 Возвращает false
```

<a id="sym-1483857"></a>

## ARecastNavMesh::ProjectPoint

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1626 · function

```
bool ARecastNavMesh::ProjectPoint(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1626–1626

```
1626 Возвращает false
```

<a id="sym-1483858"></a>

## ARecastNavMesh::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1627 · function

```
void ARecastNavMesh::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,const FVector & Extent,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

AST · строки 1627–1627

```
1627 Пустое тело функции.
```

<a id="sym-1483859"></a>

## ARecastNavMesh::BatchProjectPoints

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1628 · function

```
void ARecastNavMesh::BatchProjectPoints(TArray<FNavigationProjectionWork> & Workload,FSharedConstNavQueryFilter Filter=nullptr,const UObject * Querier=nullptr) const
```

AST · строки 1628–1628

```
1628 Пустое тело функции.
```

<a id="sym-1483860"></a>

## ARecastNavMesh::CalcPathCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1629 · function

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=nullptr,const UObject * Querier=nullptr) const
```

AST · строки 1629–1629

```
1629 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483861"></a>

## ARecastNavMesh::CalcPathLength

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1630 · function

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FSharedConstNavQueryFilter QueryFilter=nullptr,const UObject * Querier=nullptr) const
```

AST · строки 1630–1630

```
1630 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483862"></a>

## ARecastNavMesh::CalcPathLengthAndCost

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1631 · function

```
ENavigationQueryResult::Type ARecastNavMesh::CalcPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FVector::FReal & OutPathCost,FSharedConstNavQueryFilter QueryFilter=nullptr,const UObject * Querier=nullptr) const
```

AST · строки 1631–1631

```
1631 Возвращает ENavigationQueryResult::Invalid
```

<a id="sym-1483863"></a>

## ARecastNavMesh::DoesNodeContainLocation

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1632 · function

```
bool ARecastNavMesh::DoesNodeContainLocation(NavNodeRef NodeRef,const FVector & WorldSpaceLocation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1632–1632

```
1632 Возвращает false
```

<a id="sym-1483864"></a>

## ARecastNavMesh::K2_ReplaceAreaInTileBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1642 · prototype

```
bool ARecastNavMesh::K2_ReplaceAreaInTileBounds(FBox Bounds,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool ReplaceLinks=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482103)

Комментарий исходника

```
@return true if any polygon/link has been touched
```

<a id="sym-1483865"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1647 · function

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier)
```

Возвращает результат NavMeshRaycast с аргументами Self, RayStart, RayEnd, HitLocation, nullptr, QueryFilter, Querier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1647–1650

```
1649 Возвращает NavMeshRaycast(Self, RayStart, RayEnd, HitLocation, nullptr, QueryFilter, Querier)
```

<a id="sym-1483866"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1653 · function

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier)
```

AST · строки 1653–1662

```
1655 Объявляет — FRaycastResult Result;
1656 Объявляет — const bool bDidHit = NavMeshRaycast(Self, RayStart, RayEnd, HitLocation, QueryFilter, Querier, Result);
1657 Если (AdditionalResults)
1659   Записывает в AdditionalResults->bIsRayEndInCorridor значение Result.bIsRaycastEndInCorridor
1661 Возвращает bDidHit
```

<a id="sym-1483867"></a>

## FRecastNavMeshCachedData::Construct

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1675 · prototype

```
FRecastNavMeshCachedData FRecastNavMeshCachedData::Construct(const ARecastNavMesh * RecastNavMeshActor)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482097)

<a id="sym-1483868"></a>

## FRecastNavMeshCachedData::OnAreaAdded

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1676 · prototype

```
void FRecastNavMeshCachedData::OnAreaAdded(const UClass * AreaClass,int32 AreaID)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482098)

<a id="sym-1483869"></a>

## FRecastNavMeshCachedData::OnAreaRemoved

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMesh.h, строка 1677 · prototype

```
void FRecastNavMeshCachedData::OnAreaRemoved(const UClass * AreaClass)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482099)

<a id="sym-1483870"></a>

## FRecastTileData::FRawData::FRawData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 16 · prototype

```
FRecastTileData::FRawData::FRawData(uint8 * InData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482104)

<a id="sym-1483871"></a>

## FRecastTileData::FRawData::~FRawData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 17 · prototype

```
FRecastTileData::FRawData::~FRawData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482105)

<a id="sym-1483872"></a>

## FRecastTileData::FRecastTileData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 22 · prototype

```
FRecastTileData::FRecastTileData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482106)

<a id="sym-1483873"></a>

## FRecastTileData::FRecastTileData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 23 · prototype

```
FRecastTileData::FRecastTileData(int32 TileDataSize,uint8 * TileRawData,int32 TileCacheDataSize,uint8 * TileCacheRawData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482107)

<a id="sym-1483874"></a>

## URecastNavMeshDataChunk::Serialize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 64 · prototype

```
void URecastNavMeshDataChunk::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482111)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1483875"></a>

## URecastNavMeshDataChunk::AttachTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 69 · prototype

```
TArray<FNavTileRef> URecastNavMeshDataChunk::AttachTiles(ARecastNavMesh & NavMesh)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482114)

Комментарий исходника

```
Attaches tiles to specified navmesh, transferring tile ownership to navmesh
```

<a id="sym-1483876"></a>

## URecastNavMeshDataChunk::AttachTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 72 · prototype

```
TArray<FNavTileRef> URecastNavMeshDataChunk::AttachTiles(ARecastNavMesh & NavMesh,const bool bKeepCopyOfData,const bool bKeepCopyOfCacheData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482115)

Комментарий исходника

```
Attaches tiles to specified navmesh
```

<a id="sym-1483877"></a>

## URecastNavMeshDataChunk::DetachTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 75 · prototype

```
TArray<FNavTileRef> URecastNavMeshDataChunk::DetachTiles(ARecastNavMesh & NavMesh)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482116)

Комментарий исходника

```
Detaches tiles from specified navmesh, taking tile ownership
```

<a id="sym-1483878"></a>

## URecastNavMeshDataChunk::DetachTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 78 · prototype

```
TArray<FNavTileRef> URecastNavMeshDataChunk::DetachTiles(ARecastNavMesh & NavMesh,const bool bTakeDataOwnership,const bool bTakeCacheDataOwnership)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482117)

Комментарий исходника

```
Detaches tiles from specified navmesh
```

<a id="sym-1483879"></a>

## URecastNavMeshDataChunk::MoveTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 88 · prototype

```
void URecastNavMeshDataChunk::MoveTiles(FPImplRecastNavMesh & NavMeshImpl,const FIntPoint & Offset,const FVector::FReal RotationDeg,const FVector2D & RotationCenter)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482118)

Комментарий исходника

```
Experimental: Moves tiles data on the xy plane by the offset (in tile coordinates) and rotation (in degree).
@param NavMeshImpl		Recast navmesh implementation.
@param Offset			Offset in tile coordinates.
@param RotationDeg		Rotation in degrees.
@param RotationCenter	World position
```

<a id="sym-1483880"></a>

## URecastNavMeshDataChunk::GetNumTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 91 · prototype

```
int32 URecastNavMeshDataChunk::GetNumTiles() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482119)

Комментарий исходника

```
Number of tiles in this chunk
```

<a id="sym-1483881"></a>

## URecastNavMeshDataChunk::GetTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 94 · function

```
const TArray<FRecastTileData> & URecastNavMeshDataChunk::GetTiles() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Tiles
```

<a id="sym-1483882"></a>

## URecastNavMeshDataChunk::GetTilesBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 98 · prototype

```
void URecastNavMeshDataChunk::GetTilesBounds(const FPImplRecastNavMesh & NavMeshImpl,const TArray<FNavTileRef> & TileRefs,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482123)

Комментарий исходника

```
Returns the AABB for the given tiles.
```

<a id="sym-1483883"></a>

## URecastNavMeshDataChunk::GetMutableTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 102 · function

```
TArray<FRecastTileData> & URecastNavMeshDataChunk::GetMutableTiles()
```

Границы Ctags · строки 102–102

```
102 Возвращает Tiles
```

<a id="sym-1483884"></a>

## URecastNavMeshDataChunk::ReleaseTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 105 · prototype

```
void URecastNavMeshDataChunk::ReleaseTiles()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482120)

Комментарий исходника

```
Releases all tiles that this chunk holds
```

<a id="sym-1483885"></a>

## URecastNavMeshDataChunk::GetTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 109 · prototype

```
void URecastNavMeshDataChunk::GetTiles(const FPImplRecastNavMesh * NavMeshImpl,const TArray<int32> & TileIndices,const EGatherTilesCopyMode CopyMode,const bool bMarkAsAttached=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482121)

Комментарий исходника

```
Collect tiles with data and/or cache data from the provided TileIndices.
```

<a id="sym-1483886"></a>

## URecastNavMeshDataChunk::GetTiles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 113 · prototype

```
void URecastNavMeshDataChunk::GetTiles(const FPImplRecastNavMesh * NavMeshImpl,const TArray<FNavTileRef> & TileRefs,const EGatherTilesCopyMode CopyMode,const bool bMarkAsAttached=true)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482122)

Комментарий исходника

```
Collect tiles with data and/or cache data from the provided tile references.
```

<a id="sym-1483887"></a>

## URecastNavMeshDataChunk::SerializeRecastData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshDataChunk.h, строка 118 · prototype

```
void URecastNavMeshDataChunk::SerializeRecastData(FArchive & Ar,int32 NavMeshVersion)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482113)

<a id="sym-1483888"></a>

## FRecastBuildConfig::FRecastBuildConfig

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 102 · function

```
FRecastBuildConfig::FRecastBuildConfig()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Reset()
```

<a id="sym-1483889"></a>

## FRecastBuildConfig::Reset

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 107 · function

```
void FRecastBuildConfig::Reset()
```

AST · строки 107–127

```
109 Вызывает FMemory::Memzero(*this)
110 Записывает в bPerformVoxelFiltering значение true
111 Записывает в bGenerateDetailedMesh значение true
112 Записывает в bGenerateBVTree значение true
113 Записывает в bMarkLowHeightAreas значение false
114 Записывает в bUseExtraTopCellWhenMarkingAreas значение true
115 Записывает в bFilterLowSpanSequences значение false
116 Записывает в bFilterLowSpanFromTileCache значение false
117 Записывает в bGenerateLinks значение false
118 Записывает в bMinimizeLinkPoolSize значение true
119 Записывает в MaxPolysPerTile значение -1
120 Вызывает JumpConfigs.Empty()
121 Записывает в AgentIndex значение 0
122 Записывает в TileResolution значение ENavigationDataResolution::Default
123 Записывает в AverageLayersPerTile значение 3
124 Записывает в LedgeSlopeFilterMode значение ENavigationLedgeSlopeFilterMode::Recast
125 Записывает в bIsTileSetupConfigCompleted значение false
126 Записывает в LinkSpillDistance значение 0.f
```

<a id="sym-1483890"></a>

## FRecastBuildConfig::GetTileSizeUU

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 129 · function

```
rcReal FRecastBuildConfig::GetTileSizeUU() const
```

AST · строки 129–129

```
129 Возвращает tileSize * cs
```

<a id="sym-1483891"></a>

## FRecastBuildConfig::IsUsingCoarseCellSize

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 132 · prototype

```
bool FRecastBuildConfig::IsUsingCoarseCellSize() const
```

Комментарий исходника

```
Detects if we are using big cell size values in relation to the walkableClimb and walkableSlopeAngle.
```

<a id="sym-1483892"></a>

## FRecastVoxelCache::FRecastVoxelCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 151 · function

```
FRecastVoxelCache::FRecastVoxelCache()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1483893"></a>

## FRecastVoxelCache::FRecastVoxelCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 152 · prototype

```
FRecastVoxelCache::FRecastVoxelCache(const uint8 * Memory)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482130)

<a id="sym-1483894"></a>

## FRecastGeometryCache::FRecastGeometryCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 176 · function

```
FRecastGeometryCache::FRecastGeometryCache()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1483895"></a>

## FRecastGeometryCache::FRecastGeometryCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 177 · prototype

```
FRecastGeometryCache::FRecastGeometryCache(const uint8 * Memory)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482131)

<a id="sym-1483896"></a>

## FRecastRawGeometryElement::GetRasterizationFlags

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 198 · prototype

```
rcRasterizationFlags FRecastRawGeometryElement::GetRasterizationFlags(const FCompositeNavModifier & InModifier)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482132)

<a id="sym-1483897"></a>

## FRecastRawGeometryElement::GetCollisionAreaClass

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 201 · prototype

```
TSubclassOf<UNavAreaBase> FRecastRawGeometryElement::GetCollisionAreaClass(const FCompositeNavModifier & InModifier)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482133)

Комментарий исходника

```
Extracts AreaClass from nav modifier (UNavCollision creates single area modifier).
```

<a id="sym-1483898"></a>

## FRcTileBox::FRcTileBox

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 221 · function

```
FRcTileBox::FRcTileBox(const FBox & UnrealBounds,const FVector & RcNavMeshOrigin,const FVector::FReal TileSizeInWorldUnits)
```

AST · строки 221–258

```
223 Вызывает check(TileSizeInWorldUnits > 0)
224 Вызывает checkf(!RcNavMeshOrigin.ContainsNaN(), TEXT("%hs: RcNavMeshOrigin ContainsNaN"), __FUNCTION__)
225 Вызывает checkf(!UnrealBounds.ContainsNaN(), TEXT("%hs: UnrealBounds ContainsNaN"), __FUNCTION__)
227 Если (!ensureMsgf(UnrealBounds.IsValid, TEXT("%hs: UnrealBounds !IsValid"), __FUNCTION__))
233   Записывает в XMin значение 0
234   Записывает в XMax значение -1
235   Записывает в YMin значение 0
236   Записывает в YMax значение -1
237   Завершает вызов без значения
240 Объявляет — auto CalcMaxCoordExclusive = [](const FVector::FReal MaxAsFloat, const int32 MinCoord) -> int32 { FVector::FReal UnusedIntPart; // If MaxCoord falls exactly on the boundary of a tile if (FMath::Modf(MaxAsFloat, &UnusedIntPart) == 0) { // Return the lower tile return FMath::Max(ClampToInt32(FMath::FloorToInt(MaxAsFloat) - 1), MinCoord); } // Otherwise use default behaviour return ClampToInt32(FMath::FloorToInt(MaxAsFloat)); };
253 Объявляет — const FBox RcAreaBounds = Unreal2RecastBox(UnrealBounds);
254 Записывает в XMin значение ClampToInt32(FMath::FloorToInt((RcAreaBounds.Min.X - RcNavMeshOrigin.X) / TileSizeInWorldUnits))
255 Записывает в XMax значение CalcMaxCoordExclusive((RcAreaBounds.Max.X - RcNavMeshOrigin.X) / TileSizeInWorldUnits, XMin)
256 Записывает в YMin значение ClampToInt32(FMath::FloorToInt((RcAreaBounds.Min.Z - RcNavMeshOrigin.Z) / TileSizeInWorldUnits))
257 Записывает в YMax значение CalcMaxCoordExclusive((RcAreaBounds.Max.Z - RcNavMeshOrigin.Z) / TileSizeInWorldUnits, YMin)
```

<a id="sym-1483899"></a>

## FRcTileBox::FRcTileBox::__anonbf57af1c0102

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 241 · function

```
int32 FRcTileBox::FRcTileBox::__anonbf57af1c0102(const FVector::FReal MaxAsFloat, const int32 MinCoord)
```

Лямбда AST · строки 241–251

```
240 Захват лямбды — []
242 Объявляет — FVector::FReal UnusedIntPart;
244 Если (FMath::Modf(MaxAsFloat, &UnusedIntPart) == 0)
247   Возвращает FMath::Max(ClampToInt32(FMath::FloorToInt(MaxAsFloat) - 1), MinCoord)
250 Возвращает ClampToInt32(FMath::FloorToInt(MaxAsFloat))
```

<a id="sym-1483900"></a>

## FRcTileBox::Contains

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 260 · function

```
bool FRcTileBox::Contains(const FIntPoint & Point) const
```

AST · строки 260–264

```
262 Возвращает Point.X >= XMin && Point.X <= XMax && Point.Y >= YMin && Point.Y <= YMax
```

<a id="sym-1483901"></a>

## FRcTileBox::ClampToInt32

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 266 · function

```
int32 FRcTileBox::ClampToInt32(const int64 Value)
```

AST с фрагментами · строки 266–274

```
268 Ветка препроцессора — #if !NO_LOGGING
269   Вызывает UE_CLOG(!IntFitsIn<int32>(Value), LogNavigation, Warning, TEXT("FRcTileBox clamped a NavMesh transform value to fit in int32. Old value: %" UINT64_FMT), Value)
273 Возвращает static_cast<int32>(FMath::Clamp(Value, MIN_int32, MAX_int32))
```

<a id="sym-1483902"></a>

## FRecastTileGenerator::FRecastTileGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 374 · prototype

```
FRecastTileGenerator::FRecastTileGenerator(FRecastNavMeshGenerator & ParentGenerator,const FIntPoint & Location,const double PendingTileCreationTime)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482195)

<a id="sym-1483903"></a>

## FRecastTileGenerator::~FRecastTileGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 375 · prototype

```
FRecastTileGenerator::~FRecastTileGenerator()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482196)

<a id="sym-1483904"></a>

## FRecastTileGenerator::DoWorkTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 380 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::DoWorkTimeSliced()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482200)

Комментарий исходника

```
Does the work involved with regenerating this tile using time slicing.
 The return value determines the result of the time slicing
```

<a id="sym-1483905"></a>

## FRecastTileGenerator::DoWork

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 382 · prototype

```
bool FRecastTileGenerator::DoWork()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482201)

Комментарий исходника

```
Does the work involved with regenerating this tile
```

<a id="sym-1483906"></a>

## FRecastTileGenerator::GetTileX

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 384 · function

```
int32 FRecastTileGenerator::GetTileX() const
```

AST · строки 384–384

```
384 Возвращает TileX
```

<a id="sym-1483907"></a>

## FRecastTileGenerator::GetTileY

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 385 · function

```
int32 FRecastTileGenerator::GetTileY() const
```

AST · строки 385–385

```
385 Возвращает TileY
```

<a id="sym-1483908"></a>

## FRecastTileGenerator::GetTileBB

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 386 · function

```
const FBox & FRecastTileGenerator::GetTileBB() const
```

Границы Ctags · строки 386–386

```
386 Возвращает TileBB
```

<a id="sym-1483909"></a>

## FRecastTileGenerator::IsLayerChanged

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 388 · function

```
bool FRecastTileGenerator::IsLayerChanged(int32 LayerIdx) const
```

Возвращает результат индексирования DirtyLayers значением LayerIdx. Проверка допустимости индекса внутри оператора [] зависит от типа DirtyLayers.

AST · строки 388–388

```
388 Возвращает DirtyLayers[LayerIdx]
```

<a id="sym-1483910"></a>

## FRecastTileGenerator::GetDirtyLayersMask

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 389 · function

```
const TBitArray<> & FRecastTileGenerator::GetDirtyLayersMask() const
```

Границы Ctags · строки 389–389

```
389 Возвращает DirtyLayers
```

<a id="sym-1483911"></a>

## FRecastTileGenerator::IsFullyRegenerated

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 391 · function

```
bool FRecastTileGenerator::IsFullyRegenerated() const
```

AST · строки 391–391

```
391 Возвращает bRegenerateCompressedLayers
```

<a id="sym-1483912"></a>

## FRecastTileGenerator::HasDataToBuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 393 · prototype

```
bool FRecastTileGenerator::HasDataToBuild() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482198)

Комментарий исходника

```
Whether tile task has anything to build
```

<a id="sym-1483913"></a>

## FRecastTileGenerator::GetCompressedLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 395 · function

```
const TArray<FNavMeshTileData> & FRecastTileGenerator::GetCompressedLayers() const
```

Границы Ctags · строки 395–395

```
395 Возвращает CompressedLayers
```

<a id="sym-1483914"></a>

## FRecastTileGenerator::CalculateTileBounds

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 397 · prototype

```
FBox FRecastTileGenerator::CalculateTileBounds(int32 X,int32 Y,const FVector & RcNavMeshOrigin,const FBox & TotalNavBounds,FVector::FReal TileSizeInWorldUnits)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482199)

<a id="sym-1483915"></a>

## FRecastTileGenerator::GetNavigationData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 401 · function

```
TArray<FNavMeshTileData> & FRecastTileGenerator::GetNavigationData()
```

Границы Ctags · строки 401–401

```
401 Возвращает NavigationData
```

<a id="sym-1483916"></a>

## FRecastTileGenerator::GetUsedMemCount

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 404 · prototype

```
uint32 FRecastTileGenerator::GetUsedMemCount() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482268)

<a id="sym-1483917"></a>

## FRecastTileGenerator::AddReferencedObjects

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 410 · prototype

```
void FRecastTileGenerator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482269)

Комментарий исходника

```
FGCObject begin
```

<a id="sym-1483918"></a>

## FRecastTileGenerator::GetReferencerName

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 411 · prototype

```
FString FRecastTileGenerator::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482270)

<a id="sym-1483919"></a>

## FRecastTileGenerator::GetDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 415 · function

```
const FRecastInternalDebugData & FRecastTileGenerator::GetDebugData() const
```

Границы Ctags · строки 415–415

```
415 Возвращает DebugData
```

<a id="sym-1483920"></a>

## FRecastTileGenerator::GetMutableDebugData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 416 · function

```
FRecastInternalDebugData & FRecastTileGenerator::GetMutableDebugData()
```

Границы Ctags · строки 416–416

```
416 Возвращает DebugData
```

<a id="sym-1483921"></a>

## FRecastTileGenerator::GenerateTileTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 429 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateTileTimeSliced()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482223)

Комментарий исходника

```
Does the actual TimeSliced tile generation. 
@note always trigger tile generation only via DoWorkTimeSliced(). This is a worker function
 The return value determines the result of the time slicing
@return Suceeded if new tile navigation data has been generated and is ready to be added to navmesh instance,
@return Failed if failed or no need to generate (still valid).
 @return CallAgainNextTimeSlice, time slice is finished this frame but we need to call this function again next frame
```

<a id="sym-1483922"></a>

## FRecastTileGenerator::GenerateTile

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 436 · prototype

```
bool FRecastTileGenerator::GenerateTile()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482224)

Комментарий исходника

```
Does the actual tile generation.
@note always trigger tile generation only via DoWorkTime(). This is a worker function
 The return value determines the result of the time slicing
@return true if new tile navigation data has been generated and is ready to be added to navmesh instance,
@return false if failed or no need to generate (still valid).
```

<a id="sym-1483923"></a>

## FRecastTileGenerator::Setup

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 438 · prototype

```
void FRecastTileGenerator::Setup(const FRecastNavMeshGenerator & ParentGenerator,const TArray<FBox> & DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482197)

<a id="sym-1483924"></a>

## FRecastTileGenerator::SetupTileConfigFromHighestResolution

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 441 · prototype

```
void FRecastTileGenerator::SetupTileConfigFromHighestResolution(const FRecastNavMeshGenerator & ParentGenerator)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482204)

Комментарий исходника

```
Find highest navmesh resolution from Modifiers and use it to update the tile configuration.
```

<a id="sym-1483925"></a>

## FRecastTileGenerator::GatherGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 444 · prototype

```
void FRecastTileGenerator::GatherGeometry(const FRecastNavMeshGenerator & ParentGenerator,bool bGeometryChanged)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482209)

Комментарий исходника

```
Gather geometry
```

<a id="sym-1483926"></a>

## FRecastTileGenerator::PrepareGeometrySources

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 446 · prototype

```
void FRecastTileGenerator::PrepareGeometrySources(const FRecastNavMeshGenerator & ParentGenerator,bool bGeometryChanged)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482207)

Комментарий исходника

```
Gather geometry sources to be processed later by the GatherGeometryFromSources
```

<a id="sym-1483927"></a>

## FRecastTileGenerator::GatherGeometryFromSources

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 448 · prototype

```
void FRecastTileGenerator::GatherGeometryFromSources()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482205)

Комментарий исходника

```
Gather geometry from the prefetched sources
```

<a id="sym-1483928"></a>

## FRecastTileGenerator::GatherGeometryFromSourcesTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 450 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::GatherGeometryFromSourcesTimeSliced()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482206)

Комментарий исходника

```
Gather geometry from the prefetched sources time sliced version
```

<a id="sym-1483929"></a>

## FRecastTileGenerator::GatherNavigationDataGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 452 · prototype

```
void FRecastTileGenerator::GatherNavigationDataGeometry(const TSharedRef<FNavigationRelevantData,ESPMode::ThreadSafe> & ElementData,UNavigationSystemV1 & NavSys,const FNavDataConfig & OwnerNavDataConfig,bool bGeometryChanged)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482211)

Комментарий исходника

```
Gather geometry from a specified Navigation Data
```

<a id="sym-1483930"></a>

## FRecastTileGenerator::CreateHeightField

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 455 · prototype

```
bool FRecastTileGenerator::CreateHeightField(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482229)

Комментарий исходника

```
Start functions used by GenerateCompressedLayersTimeSliced / GenerateCompressedLayers
```

<a id="sym-1483931"></a>

## FRecastTileGenerator::RasterizeTrianglesTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 456 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeTrianglesTimeSliced(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482235)

<a id="sym-1483932"></a>

## FRecastTileGenerator::RasterizeTriangles

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 457 · prototype

```
void FRecastTileGenerator::RasterizeTriangles(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482236)

<a id="sym-1483933"></a>

## FRecastTileGenerator::RasterizeGeometryRecastTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 458 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeGeometryRecastTimeSliced(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482230)

<a id="sym-1483934"></a>

## FRecastTileGenerator::RasterizeGeometryRecast

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 459 · prototype

```
void FRecastTileGenerator::RasterizeGeometryRecast(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482231)

<a id="sym-1483935"></a>

## FRecastTileGenerator::RasterizeGeometryTransformCoordsAndFlipIndices

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 460 · prototype

```
void FRecastTileGenerator::RasterizeGeometryTransformCoordsAndFlipIndices(const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482232)

<a id="sym-1483936"></a>

## FRecastTileGenerator::RasterizeGeometryTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 461 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeGeometryTimeSliced(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482233)

<a id="sym-1483937"></a>

## FRecastTileGenerator::RasterizeGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 462 · prototype

```
void FRecastTileGenerator::RasterizeGeometry(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass=nullptr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482234)

<a id="sym-1483938"></a>

## FRecastTileGenerator::GenerateRecastFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 463 · prototype

```
void FRecastTileGenerator::GenerateRecastFilter(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482237)

<a id="sym-1483939"></a>

## FRecastTileGenerator::GenerateRecastFilterTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 464 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateRecastFilterTimeSliced(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482238)

<a id="sym-1483940"></a>

## FRecastTileGenerator::BuildCompactHeightField

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 465 · prototype

```
bool FRecastTileGenerator::BuildCompactHeightField(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482239)

<a id="sym-1483941"></a>

## FRecastTileGenerator::RecastErodeWalkable

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 466 · prototype

```
bool FRecastTileGenerator::RecastErodeWalkable(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482240)

<a id="sym-1483942"></a>

## FRecastTileGenerator::RecastBuildLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 467 · prototype

```
bool FRecastTileGenerator::RecastBuildLayers(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482241)

<a id="sym-1483943"></a>

## FRecastTileGenerator::RecastBuildTileCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 468 · prototype

```
bool FRecastTileGenerator::RecastBuildTileCache(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482242)

<a id="sym-1483944"></a>

## FRecastTileGenerator::GenerateCompressedLayersTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 472 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateCompressedLayersTimeSliced(FNavMeshBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482243)

Комментарий исходника

```
Builds CompressedLayers array (geometry + modifiers) time sliced
```

<a id="sym-1483945"></a>

## FRecastTileGenerator::GenerateCompressedLayers

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 475 · prototype

```
bool FRecastTileGenerator::GenerateCompressedLayers(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482246)

Комментарий исходника

```
Builds CompressedLayers array (geometry + modifiers)
```

<a id="sym-1483946"></a>

## FRecastTileGenerator::GenerateNavigationDataLayer

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 478 · prototype

```
bool FRecastTileGenerator::GenerateNavigationDataLayer(FNavMeshBuildContext & BuildContext,FTileCacheCompressor & TileCompressor,FTileCacheAllocator & GenNavAllocator,FTileGenerationContext & GenerationContext,const dtLinkBuilderData & InLinkBuilderData,int32 LayerIdx)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482257)

Комментарий исходника

```
Builds a navigation data layer
```

<a id="sym-1483947"></a>

## FRecastTileGenerator::GenerateNavigationDataTimeSliced

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 481 · prototype

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateNavigationDataTimeSliced(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482258)

Комментарий исходника

```
Builds NavigationData array (layers + obstacles) time sliced
```

<a id="sym-1483948"></a>

## FRecastTileGenerator::GenerateNavigationData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 484 · prototype

```
bool FRecastTileGenerator::GenerateNavigationData(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482259)

Комментарий исходника

```
Builds NavigationData array (layers + obstacles)
```

<a id="sym-1483949"></a>

## FRecastTileGenerator::BuildTileCacheLinks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 487 · prototype

```
dtStatus FRecastTileGenerator::BuildTileCacheLinks(FNavMeshBuildContext & BuildContext,struct dtTileCacheAlloc * alloc,const dtTileCacheLayer & layer,const struct dtTileCacheContourSet & lcset,const float DefaultSnapHeight,TInlineGeneratedNavLinkArray & OutGeneratedLinks) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482255)

Комментарий исходника

```
Builds navigation links
```

<a id="sym-1483950"></a>

## FRecastTileGenerator::ApplyVoxelFilter

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 490 · prototype

```
void FRecastTileGenerator::ApplyVoxelFilter(struct rcHeightfield * SolidHF,FVector::FReal WalkableRadius)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482212)

<a id="sym-1483951"></a>

## FRecastTileGenerator::InitRasterizationMaskArray

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 493 · prototype

```
void FRecastTileGenerator::InitRasterizationMaskArray(const rcHeightfield * InSolidHF,TInlineMaskArray & OutRasterizationMasks)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482213)

Комментарий исходника

```
Compute rasterization mask
```

<a id="sym-1483952"></a>

## FRecastTileGenerator::ComputeRasterizationMasks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 494 · prototype

```
void FRecastTileGenerator::ComputeRasterizationMasks(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482260)

<a id="sym-1483953"></a>

## FRecastTileGenerator::MarkRasterizationMask

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 495 · prototype

```
void FRecastTileGenerator::MarkRasterizationMask(rcContext *,rcHeightfield * InSolidHF,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,const int32 Mask,TInlineMaskArray & OutMaskArray)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482266)

<a id="sym-1483954"></a>

## FRecastTileGenerator::MarkDynamicAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 499 · prototype

```
void FRecastTileGenerator::MarkDynamicAreas(FNavMeshBuildContext & BuildContext,dtTileCacheLayer & Layer)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482261)

Комментарий исходника

```
apply areas from DynamicAreas to layer
```

<a id="sym-1483955"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 500 · prototype

```
void FRecastTileGenerator::MarkDynamicArea(FNavMeshBuildContext & BuildContext,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482262)

<a id="sym-1483956"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 501 · prototype

```
void FRecastTileGenerator::MarkDynamicArea(FNavMeshBuildContext & BuildContext,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer,const int32 AreaId,const int32 * ReplaceAreaIdPtr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482267)

<a id="sym-1483957"></a>

## FRecastTileGenerator::AppendModifier

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 503 · prototype

```
void FRecastTileGenerator::AppendModifier(const FCompositeNavModifier & Modifier,const FNavDataPerInstanceTransformDelegate & InTransformsDelegate)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482220)

<a id="sym-1483958"></a>

## FRecastTileGenerator::ValidateAndAppendGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 505 · prototype

```
void FRecastTileGenerator::ValidateAndAppendGeometry(const FNavigationRelevantData & ElementData,const FCompositeNavModifier & InModifier)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482221)

Комментарий исходника

```
Appends specified geometry to tile's geometry
```

<a id="sym-1483959"></a>

## FRecastTileGenerator::AppendGeometry

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 507 · prototype

```
void FRecastTileGenerator::AppendGeometry(const FNavigationRelevantData & ElementData,const FCompositeNavModifier & InModifier,const FNavDataPerInstanceTransformDelegate & InTransformsDelegate)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482222)

<a id="sym-1483960"></a>

## FRecastTileGenerator::PrepareVoxelCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 510 · prototype

```
void FRecastTileGenerator::PrepareVoxelCache(const TNavStatArray<uint8> & RawCollisionCache,const FBox & RecastBounds,const FCompositeNavModifier & InModifier,TNavStatArray<rcSpanCache> & SpanData)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482217)

Комментарий исходника

```
prepare voxel cache from collision data
```

<a id="sym-1483961"></a>

## FRecastTileGenerator::HasVoxelCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 511 · prototype

```
bool FRecastTileGenerator::HasVoxelCache(const TNavStatArray<uint8> & RawVoxelCache,rcSpanCache * & CachedVoxels,int32 & NumCachedVoxels) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482218)

<a id="sym-1483962"></a>

## FRecastTileGenerator::AddVoxelCache

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 512 · prototype

```
void FRecastTileGenerator::AddVoxelCache(TNavStatArray<uint8> & RawVoxelCache,const rcSpanCache * CachedVoxels,const int32 NumCachedVoxels) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482219)

<a id="sym-1483963"></a>

## FRecastTileGenerator::DumpAsyncData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 514 · prototype

```
void FRecastTileGenerator::DumpAsyncData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482202)

<a id="sym-1483964"></a>

## FRecastTileGenerator::DumpSyncData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 515 · prototype

```
void FRecastTileGenerator::DumpSyncData()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482203)

<a id="sym-1483965"></a>

## FRecastTileGenerator::IsTileDebugActive

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 518 · prototype

```
bool FRecastTileGenerator::IsTileDebugActive() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482366)

<a id="sym-1483966"></a>

## FRecastTileGenerator::IsTileDebugAllowingGeneration

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 519 · prototype

```
bool FRecastTileGenerator::IsTileDebugAllowingGeneration() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482367)

<a id="sym-1483967"></a>

## FRecastTileGenerator::MarkDynamicAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 524 · prototype

```
void FRecastTileGenerator::MarkDynamicAreas(dtTileCacheLayer & Layer)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482214)

Комментарий исходника

```
Deprecated functions
```

<a id="sym-1483968"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 526 · prototype

```
void FRecastTileGenerator::MarkDynamicArea(const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482215)

<a id="sym-1483969"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 528 · prototype

```
void FRecastTileGenerator::MarkDynamicArea(const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer,const int32 AreaId,const int32 * ReplaceAreaIdPtr)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482216)

<a id="sym-1483970"></a>

## FRecastTileGeneratorWrapper::FRecastTileGeneratorWrapper

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 623 · function

```
FRecastTileGeneratorWrapper::FRecastTileGeneratorWrapper(TSharedRef<FRecastTileGenerator> InTileGenerator)
```

AST · строки 623–626

```
624 Инициализирует — : TileGenerator(InTileGenerator)
625 Пустое тело функции.
```

<a id="sym-1483971"></a>

## FRecastTileGeneratorWrapper::DoWork

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 628 · function

```
void FRecastTileGeneratorWrapper::DoWork()
```

Передаёт управление TileGenerator->DoWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает TileGenerator->DoWork()
```

<a id="sym-1483972"></a>

## FRecastTileGeneratorWrapper::GetStatId

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 633 · function

```
TStatId FRecastTileGeneratorWrapper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRecastTileGenerator, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRecastTileGenerator, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1483973"></a>

## FPendingTileElement::FPendingTileElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 669 · function

```
FPendingTileElement::FPendingTileElement()
```

AST · строки 669–675

```
670 Инициализирует — : Coord(FIntPoint::NoneValue) , SeedDistance(TNumericLimits<FVector::FReal>::Max()) , CreationTime(-1.) , bRebuildGeometry(false)
674 Пустое тело функции.
```

<a id="sym-1483974"></a>

## FPendingTileElement::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 677 · function

```
bool FPendingTileElement::operator ==(const FIntPoint & Location) const
```

Результат определяет оператор == для левого операнда Coord и правого операнда Location.

AST · строки 677–680

```
679 Возвращает Coord == Location
```

<a id="sym-1483975"></a>

## FPendingTileElement::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 682 · function

```
bool FPendingTileElement::operator ==(const FPendingTileElement & Other) const
```

Результат определяет оператор == для левого операнда Coord и правого операнда Other.Coord.

AST · строки 682–685

```
684 Возвращает Coord == Other.Coord
```

<a id="sym-1483976"></a>

## FPendingTileElement::operator <

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 687 · function

```
bool FPendingTileElement::operator <(const FPendingTileElement & Other) const
```

Результат определяет оператор < для левого операнда Other.SeedDistance и правого операнда SeedDistance.

AST · строки 687–690

```
689 Возвращает Other.SeedDistance < SeedDistance
```

<a id="sym-1483977"></a>

## FPendingTileElement::GetDurationSinceCreation

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 692 · function

```
double FPendingTileElement::GetDurationSinceCreation(const double CurrenTimeSeconds) const
```

AST · строки 692–695

```
694 Возвращает (CreationTime > 0.) ? CurrenTimeSeconds - CreationTime : 0.
```

<a id="sym-1483978"></a>

## GetTypeHash

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 697 · function

```
uint32 GetTypeHash(const FPendingTileElement & Element)
```

Возвращает результат GetTypeHash с аргументами Element.Coord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает GetTypeHash(Element.Coord)
```

<a id="sym-1483979"></a>

## TRunningTileElement::TRunningTileElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 706 · function

```
TRunningTileElement::TRunningTileElement()
```

AST · строки 706–711

```
707 Инициализирует — : Coord(FIntPoint::NoneValue) , bShouldDiscard(false) , AsyncTask(nullptr)
710 Пустое тело функции.
```

<a id="sym-1483980"></a>

## TRunningTileElement::TRunningTileElement

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 713 · function

```
TRunningTileElement::TRunningTileElement(FIntPoint InCoord)
```

AST · строки 713–718

```
714 Инициализирует — : Coord(InCoord) , bShouldDiscard(false) , AsyncTask(nullptr)
717 Пустое тело функции.
```

<a id="sym-1483981"></a>

## TRunningTileElement::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 720 · function

```
bool TRunningTileElement::operator ==(const TRunningTileElement & Other) const
```

Результат определяет оператор == для левого операнда Coord и правого операнда Other.Coord.

AST · строки 720–723

```
722 Возвращает Coord == Other.Coord
```

<a id="sym-1483982"></a>

## FTileTimestamp::operator ==

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 740 · function

```
bool FTileTimestamp::operator ==(const FTileTimestamp & Other) const
```

Результат определяет оператор == для левого операнда NavTileRef и правого операнда Other.NavTileRef.

AST · строки 740–743

```
742 Возвращает NavTileRef == Other.NavTileRef
```

<a id="sym-1483983"></a>

## FRecastNavMeshGenerator::FRecastNavMeshGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 768 · prototype

```
FRecastNavMeshGenerator::FRecastNavMeshGenerator(ARecastNavMesh & InDestNavMesh)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482275)

<a id="sym-1483984"></a>

## FRecastNavMeshGenerator::~FRecastNavMeshGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 769 · prototype

```
FRecastNavMeshGenerator::~FRecastNavMeshGenerator()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482276)

<a id="sym-1483985"></a>

## FRecastNavMeshGenerator::FRecastNavMeshGenerator

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 773 · function

```
FRecastNavMeshGenerator::FRecastNavMeshGenerator(FRecastNavMeshGenerator const & NoCopy)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 773–773

```
773 Вызывает check(0)
```

<a id="sym-1483986"></a>

## FRecastNavMeshGenerator::operator =

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 774 · function

```
FRecastNavMeshGenerator & FRecastNavMeshGenerator::operator =(FRecastNavMeshGenerator const & NoCopy)
```

Границы Ctags · строки 774–774

```
774 Вызывает check(0)
774 Возвращает *this
```

<a id="sym-1483987"></a>

## FRecastNavMeshGenerator::RebuildAll

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 777 · prototype

```
bool FRecastNavMeshGenerator::RebuildAll()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482287)

<a id="sym-1483988"></a>

## FRecastNavMeshGenerator::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 778 · prototype

```
void FRecastNavMeshGenerator::EnsureBuildCompletion()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482288)

<a id="sym-1483989"></a>

## FRecastNavMeshGenerator::CancelBuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 779 · prototype

```
void FRecastNavMeshGenerator::CancelBuild()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482289)

<a id="sym-1483990"></a>

## FRecastNavMeshGenerator::TickAsyncBuild

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 780 · prototype

```
void FRecastNavMeshGenerator::TickAsyncBuild(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482290)

<a id="sym-1483991"></a>

## FRecastNavMeshGenerator::OnNavigationBoundsChanged

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 781 · prototype

```
void FRecastNavMeshGenerator::OnNavigationBoundsChanged()
```

[Разбор связанной реализации](symbols-1483.md#sym-1482292)

<a id="sym-1483992"></a>

## FRecastNavMeshGenerator::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 784 · prototype

```
void FRecastNavMeshGenerator::RebuildDirtyAreas(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482293)

Комментарий исходника

```
Asks generator to update navigation affected by DirtyAreas
```

<a id="sym-1483993"></a>

## FRecastNavMeshGenerator::IsBuildInProgressCheckDirty

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 787 · prototype

```
bool FRecastNavMeshGenerator::IsBuildInProgressCheckDirty() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482350)

Комментарий исходника

```
determines whether this generator is performing navigation building actions at the moment, dirty areas are also checked
```

<a id="sym-1483994"></a>

## FRecastNavMeshGenerator::GetTimeSliceData

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 791 · prototype

```
bool FRecastNavMeshGenerator::GetTimeSliceData(int32 & OutNumRemainingBuildTasks,double & OutCurrentBuildTaskDuration) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482351)

Комментарий исходника

```
returns true if we are time slicing and the data is valid to use false otherwise
```

<a id="sym-1483995"></a>

## FRecastNavMeshGenerator::GetNumRemaningBuildTasksHelper

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 794 · function

```
int32 FRecastNavMeshGenerator::GetNumRemaningBuildTasksHelper() const
```

AST · строки 794–794

```
794 Возвращает RunningDirtyTiles.Num() + PendingDirtyTiles.Num() + static_cast<int32>(SyncTimeSlicedData.TileGeneratorSync.IsValid())
```

<a id="sym-1483996"></a>

## FRecastNavMeshGenerator::GetNumRemaningBuildTasks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 795 · prototype

```
int32 FRecastNavMeshGenerator::GetNumRemaningBuildTasks() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482352)

<a id="sym-1483997"></a>

## FRecastNavMeshGenerator::GetNumRunningBuildTasks

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 796 · prototype

```
int32 FRecastNavMeshGenerator::GetNumRunningBuildTasks() const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482353)

<a id="sym-1483998"></a>

## FRecastNavMeshGenerator::IsTileChanged

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 799 · prototype

```
bool FRecastNavMeshGenerator::IsTileChanged(const FNavTileRef InTileRef) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482356)

Комментарий исходника

```
Checks if a given tile is being build or has just finished building
```

<a id="sym-1483999"></a>

## FRecastNavMeshGenerator::GetVersion

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 801 · function

```
uint32 FRecastNavMeshGenerator::GetVersion() const
```

AST · строки 801–801

```
801 Возвращает Version
```

<a id="sym-1484000"></a>

## FRecastNavMeshGenerator::GetOwner

Source/Runtime/NavigationSystem/Public/NavMesh/RecastNavMeshGenerator.h, строка 803 · function

```
const ARecastNavMesh * FRecastNavMeshGenerator::GetOwner() const
```

AST · строки 803–803

```
803 Возвращает DestNavMesh
```

