# Записи 222001–223000

[По модулям](README.md) · [Предыдущий том](symbols-0222.md) · [Следующий том](symbols-0224.md)

<a id="sym-222001"></a>

## UModularVehicleBaseComponent::AssimilateComponentInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1590 · function

```
void UModularVehicleBaseComponent::AssimilateComponentInputs(TArray<FModuleInputSetup> & OutCombinedInputs)
```

AST · строки 1590–1619

```
1593 Записывает в OutCombinedInputs значение InputConfig
1596 Если (AActor* Actor = GetOwner())
1598   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
1600     Объявляет — TArray<USceneComponent*> ChildComponents;
1601     Вызывает RootComponent->GetChildrenComponents(true, ChildComponents)
1603     Перебор — for (USceneComponent* Component : ChildComponents)
1605       Если (IVehicleSimBaseComponentInterface* GCComponent = Cast<IVehicleSimBaseComponentInterface>(Component))
1608         Перебор — for (FModuleInputSetup& Config : GCComponent->GetInputConfig())
1610           Если (OutCombinedInputs.Find(Config) == INDEX_NONE)
1612             Вызывает OutCombinedInputs.Append(GCComponent->GetInputConfig())
```

<a id="sym-222002"></a>

## UModularVehicleBaseComponent::CreateVehicleSim

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1621 · function

```
void UModularVehicleBaseComponent::CreateVehicleSim()
```

AST · строки 1621–1650

```
1623 Объявляет — UWorld* World = GetWorld();
1626 Если (World)
1628   Если (World->IsGameWorld())
1630     Вызывает UE_LOGF(LogModularBase, Log, "UModularVehicleBaseComponent::CreateVehicleSim")
1633     Записывает в VehicleSimulationPT значение MakeUnique<FModularVehicleSimulation>(bUsingNetworkPhysicsPrediction, (int8)World->GetNetMode())
1636     Записывает в PVehicleOutput значение MakeUnique<FPhysicsVehicleOutput>()
1639     Вызывает FModularVehicleBuilder::GenerateSimTree(this)
1641     Объявляет — FPhysScene* PhysScene = World->GetPhysicsScene();
1643     Если (FChaosSimModuleManager* SimManager = FChaosSimModuleManager::GetManagerFromScene(PhysScene))
1645       Вызывает SimManager->AddVehicle(this)
```

<a id="sym-222003"></a>

## UModularVehicleBaseComponent::DestroyVehicleSim

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1652 · function

```
void UModularVehicleBaseComponent::DestroyVehicleSim()
```

AST · строки 1652–1690

```
1654 Если (UWorld* World = GetWorld())
1656   Если (World->IsGameWorld())
1658     Вызывает UE_LOGF(LogModularBase, Log, "UModularVehicleBaseComponent::DestroyVehicleSim")
1660     Объявляет — FPhysScene* PhysScene = World->GetPhysicsScene();
1661     Вызывает check(PhysScene)
1663     Если (Chaos::FPhysicsSolver* LocalSolver = PhysScene->GetSolver())
1665       Если (FChaosSimModuleManager* SimManager = FChaosSimModuleManager::GetManagerFromScene(PhysScene))
1667         Вызывает SimManager->RemoveVehicle(this)
1670       Если (PVehicleOutput.IsValid())
1672         Вызывает PVehicleOutput.Reset(nullptr)
1676       Вызывает LocalSolver->EnqueueCommandImmediate([Pointer = MoveTemp(VehicleSimulationPT)]() mutable { Pointer.Reset(nullptr); })
1683     Если (bUsingNetworkPhysicsPrediction && NetworkPhysicsComponent)
1685       Вызывает NetworkPhysicsComponent->RemoveDataHistory()
```

<a id="sym-222004"></a>

## UModularVehicleBaseComponent::DestroyVehicleSim::__anon088037d90302

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1677 · function

```
UModularVehicleBaseComponent::DestroyVehicleSim::__anon088037d90302()
```

Лямбда AST · строки 1677–1679

```
1676 Захват лямбды — [Pointer = MoveTemp(VehicleSimulationPT)]
1678 Вызывает Pointer.Reset(nullptr)
```

<a id="sym-222005"></a>

## UModularVehicleBaseComponent::AddComponentToCluster

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1693 · function

```
void UModularVehicleBaseComponent::AddComponentToCluster(USceneComponent * Component)
```

AST · строки 1693–1731

```
1695 Объявляет — TArray<int32> BoneIds;
1697 Если (ClusterUnionComponent)
1699   Если (UGeometryCollectionComponent* GCComponent = Cast<UGeometryCollectionComponent>(Component))
1701     Вызывает BoneIds.Add(0)
1703     Вызывает UE_LOGF(LogModularBase, Log, "AddComponentToCluster: Geometry Collection")
1704     Вызывает ClusterUnionComponent->AddComponentToCluster(GCComponent, BoneIds)
1707   Если (UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(Component))
1709     Если (SMComponent->HasValidPhysicsState())
1711       Вызывает BoneIds.Add(0)
1713       Вызывает UE_LOGF(LogModularBase, Log, "AddComponentToCluster: Static Mesh")
1714       Вызывает ClusterUnionComponent->AddComponentToCluster(SMComponent, BoneIds)
1718   Если (USkeletalMeshComponent* SKMComponent = Cast<USkeletalMeshComponent>(Component))
1720     Цикл — for (int I = 0; I < SKMComponent->Bodies.Num(); I++)
1722       Вызывает BoneIds.Add(I)
1724     Если (BoneIds.Num() > 0)
1726       Вызывает UE_LOGF(LogModularBase, Log, "AddComponentToCluster: Skeletal Mesh")
1727       Вызывает ClusterUnionComponent->AddComponentToCluster(SKMComponent, BoneIds)
```

<a id="sym-222006"></a>

## UModularVehicleBaseComponent::AddOverlappingComponentsToCluster

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1734 · function

```
void UModularVehicleBaseComponent::AddOverlappingComponentsToCluster()
```

AST · строки 1734–1760

```
1735 Пустое тело функции.
```

<a id="sym-222007"></a>

## UModularVehicleBaseComponent::AddComponentsFromOwnedActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1762 · function

```
bool UModularVehicleBaseComponent::AddComponentsFromOwnedActor()
```

AST · строки 1762–1785

```
1764 Объявляет — bool bIsSuccess = false;
1766 Объявляет — TArray<int32> BoneIds;
1767 Вызывает BoneIds.Add(0)
1769 Если (AActor* Actor = GetOwner())
1771   Если (UClusterUnionComponent* ClusterUnion = Actor->GetComponentByClass<UClusterUnionComponent>())
1773     Объявляет — TArray<USceneComponent*> ChildComponents;
1774     Вызывает ClusterUnion->GetChildrenComponents(true, ChildComponents)
1776     Перебор — for (USceneComponent* Component : ChildComponents)
1778       Вызывает AddComponentToCluster(Component)
1779       Записывает в bIsSuccess значение true
1784 Возвращает bIsSuccess
```

<a id="sym-222008"></a>

## UModularVehicleBaseComponent::AddSimulationComponentsFromOwnedActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1787 · function

```
void UModularVehicleBaseComponent::AddSimulationComponentsFromOwnedActor()
```

AST · строки 1787–1817

```
1790 Если (AActor* Actor = GetOwner())
1792   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
1794     Объявляет — TArray<USceneComponent*> ChildComponents;
1795     Вызывает RootComponent->GetChildrenComponents(false, ChildComponents)
1797     Объявляет — int32 ComponentAddOrder = INDEX_NONE;
1798     Объявляет — int ParentIndex=-1;
1799     Объявляет — int TransformIndex=0;
1800     Объявляет — Chaos::FSimTreeUpdates LatestTreeUpdates;
1802     Перебор — for (USceneComponent* Component : ChildComponents)
1804       Если (UVehicleSimBaseComponent* SimulationComponent = Cast<UVehicleSimBaseComponent>(Component))
1806         Вызывает CreateIndependentSimComponents(RootComponent, SimulationComponent, ParentIndex, TransformIndex, LatestTreeUpdates)
1807         Операция — NextTransformIndex++
1811     Объявляет — Chaos::FSimTreeUpdates* NextTreeUpdates = nullptr;
1812     Записывает в NextTreeUpdates значение &LatestTreeUpdates
1813     Записывает в LastComponentAddIndex значение ComponentAddOrder
1814     Вызывает ActionTreeUpdates(NextTreeUpdates)
```

<a id="sym-222009"></a>

## UModularVehicleBaseComponent::SetInputProducerClass

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1819 · function

```
void UModularVehicleBaseComponent::SetInputProducerClass(TSubclassOf<UVehicleInputProducerBase> InInputProducerClass,bool bForceNewInstance)
```

AST · строки 1819–1829

```
1821 Записывает в InputProducerClass значение InInputProducerClass
1823 Если (bForceNewInstance)
1825   Записывает в InputProducer значение nullptr
1828 Вызывает SetupInputConfiguration()
```

<a id="sym-222010"></a>

## UModularVehicleBaseComponent::SetInputBool

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1832 · function

```
void UModularVehicleBaseComponent::SetInputBool(const FName Name,const bool Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1832–1838

```
1834 Если (InputProducer)
1836   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222011"></a>

## UModularVehicleBaseComponent::SetInputInteger

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1840 · function

```
void UModularVehicleBaseComponent::SetInputInteger(const FName Name,const int32 Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1840–1846

```
1842 Если (InputProducer)
1844   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222012"></a>

## UModularVehicleBaseComponent::SetInputAxis1D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1849 · function

```
void UModularVehicleBaseComponent::SetInputAxis1D(const FName Name,const double Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1849–1855

```
1851 Если (InputProducer)
1853   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222013"></a>

## UModularVehicleBaseComponent::SetInputAxis2D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1857 · function

```
void UModularVehicleBaseComponent::SetInputAxis2D(const FName Name,const FVector2D Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1857–1863

```
1859 Если (InputProducer)
1861   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222014"></a>

## UModularVehicleBaseComponent::SetInputAxis3D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1865 · function

```
void UModularVehicleBaseComponent::SetInputAxis3D(const FName Name,const FVector Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1865–1871

```
1867 Если (InputProducer)
1869   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222015"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1873 · function

```
void UModularVehicleBaseComponent::SetInput(const FName & Name,const bool Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1873–1879

```
1875 Если (InputProducer)
1877   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222016"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1881 · function

```
void UModularVehicleBaseComponent::SetInput(const FName & Name,const double Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1881–1887

```
1883 Если (InputProducer)
1885   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222017"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1889 · function

```
void UModularVehicleBaseComponent::SetInput(const FName & Name,const FVector2D & Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1889–1895

```
1891 Если (InputProducer)
1893   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222018"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1897 · function

```
void UModularVehicleBaseComponent::SetInput(const FName & Name,const FVector & Value,EModuleInputBufferActionType BufferAction)
```

AST · строки 1897–1903

```
1899 Если (InputProducer)
1901   Вызывает InputProducer->BufferInput(InputNameMap, Name, Value, BufferAction)
```

<a id="sym-222019"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1905 · function

```
void UModularVehicleBaseComponent::SetState(const FName & InName,const bool InValue)
```

AST · строки 1905–1909

```
1907 Объявляет — FInputInterface Inputs(StateNameMap, StateInputContainer, InputQuantizationType);
1908 Вызывает Inputs.SetBool(InName, InValue)
```

<a id="sym-222020"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1911 · function

```
void UModularVehicleBaseComponent::SetState(const FName & InName,const int32 InValue)
```

AST · строки 1911–1915

```
1913 Объявляет — FInputInterface Inputs(StateNameMap, StateInputContainer, InputQuantizationType);
1914 Вызывает Inputs.SetInteger(InName, InValue)
```

<a id="sym-222021"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1917 · function

```
void UModularVehicleBaseComponent::SetState(const FName & InName,const double InValue)
```

AST · строки 1917–1921

```
1919 Объявляет — FInputInterface Inputs(StateNameMap, StateInputContainer, InputQuantizationType);
1920 Вызывает Inputs.SetFloat(InName, InValue)
```

<a id="sym-222022"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1923 · function

```
void UModularVehicleBaseComponent::SetState(const FName & InName,const FVector2D & InValue)
```

AST · строки 1923–1927

```
1925 Объявляет — FInputInterface Inputs(StateNameMap, StateInputContainer, InputQuantizationType);
1926 Вызывает Inputs.SetVector2D(InName, InValue)
```

<a id="sym-222023"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1929 · function

```
void UModularVehicleBaseComponent::SetState(const FName & InName,const FVector & InValue)
```

AST · строки 1929–1933

```
1931 Объявляет — FInputInterface Inputs(StateNameMap, StateInputContainer, InputQuantizationType);
1932 Вызывает Inputs.SetVector(InName, InValue)
```

<a id="sym-222024"></a>

## UModularVehicleBaseComponent::SetGearInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1935 · function

```
void UModularVehicleBaseComponent::SetGearInput(int32 Gear)
```

Выполняет присваивание GearInput из Gear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1935–1938

```
1937 Записывает в GearInput значение Gear
```

<a id="sym-222025"></a>

## UModularVehicleBaseComponent::GetCurrentGear

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1940 · function

```
int32 UModularVehicleBaseComponent::GetCurrentGear()
```

AST · строки 1940–1943

```
1942 Возвращает CurrentGear
```

<a id="sym-222026"></a>

## UModularVehicleBaseComponent::IsReversing

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1945 · function

```
bool UModularVehicleBaseComponent::IsReversing()
```

AST · строки 1945–1948

```
1947 Возвращает (GetCurrentGear() < 0)
```

<a id="sym-222027"></a>

## UModularVehicleBaseComponent::BroadcastModuleAddedEvent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1950 · function

```
void UModularVehicleBaseComponent::BroadcastModuleAddedEvent(const FName & SimType,int Guid,int TreeIndex)
```

AST · строки 1950–1960

```
1952 Если (OnModuleAddedEvent.IsBound())
1954   Вызывает OnModuleAddedEvent.Broadcast(SimType, Guid, TreeIndex)
1956 Если (OnModuleAddedNativeEvent.IsBound())
1958   Вызывает OnModuleAddedNativeEvent.Broadcast(SimType, Guid, TreeIndex)
```

<a id="sym-222028"></a>

## UModularVehicleBaseComponent::BroadcastModuleRemovedEvent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1962 · function

```
void UModularVehicleBaseComponent::BroadcastModuleRemovedEvent(const FName & SimType,int Guid,int TreeIndex)
```

AST · строки 1962–1972

```
1964 Если (OnModuleRemovedEvent.IsBound())
1966   Вызывает OnModuleRemovedEvent.Broadcast(SimType, Guid, TreeIndex)
1968 Если (OnModuleRemovedNativeEvent.IsBound())
1970   Вызывает OnModuleRemovedNativeEvent.Broadcast(SimType, Guid, TreeIndex)
```

<a id="sym-222029"></a>

## UModularVehicleBaseComponent::AddInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1974 · function

```
void UModularVehicleBaseComponent::AddInput(FModuleInputSetup InputSetup)
```

Передаёт управление InputConfig.Add с аргументами InputSetup. Сам вызов записан как отдельная инструкция.

AST · строки 1974–1977

```
1976 Вызывает InputConfig.Add(InputSetup)
```

<a id="sym-222030"></a>

## UModularVehicleBaseComponent::GetLifetimeReplicatedProps

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1984 · function

```
void UModularVehicleBaseComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1984–1990

```
1986 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
1988 Вызывает DOREPLIFETIME(UModularVehicleBaseComponent, ReplicatedState)
1989 Вызывает DOREPLIFETIME(UModularVehicleBaseComponent, ConstructionDatas)
```

<a id="sym-222031"></a>

## UModularVehicleBaseComponent::ShowDebugInfo

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1992 · function

```
void UModularVehicleBaseComponent::ShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 1992–2015

```
1994 Объявляет — UFont* RenderFont = GEngine->GetMediumFont();
1997 Вызывает Canvas->SetDrawColor(FColor::White)
1999 Цикл — for (int I = 0; I < InputsContainer.GetNumInputs(); I++)
2001   Объявляет — float Interpolated = InputsContainer.GetValueAtIndex(I).GetMagnitude();
2003   Обновляет YPos операцией += с Canvas->DrawText(RenderFont, FString::Printf(TEXT("%s %3.2f"), *InputConfig[I].Name.ToString(), Interpolated), 4, YPos)
2006 Обновляет YPos операцией += с 10
2008 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2009   Перебор — for (Chaos::FSimOutputData* Data : PVehicleOutput->SimTreeOutputData)
2011     Обновляет YPos операцией += с Canvas->DrawText(RenderFont, FString::Printf(TEXT("%s"), *Data->ToString()), 4, YPos)
```

<a id="sym-222032"></a>

## UModularVehicleBaseComponent::LogInputSetup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 2017 · function

```
void UModularVehicleBaseComponent::LogInputSetup()
```

AST · строки 2017–2027

```
2019 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2020   Объявляет — const FModuleInputContainer::FInputNameMap& NameMap = InputNameMap;
2022   Перебор — for (auto& NamePair : NameMap)
2024     Вызывает UE_LOGF(LogModularBase, Log, "Input: %ls %d", *NamePair.Key.ToString(), NamePair.Value)
```

<a id="sym-222033"></a>

## FModularVehicleBuilder::GenerateSimTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBuilder.cpp, строка 10 · function

```
void FModularVehicleBuilder::GenerateSimTree(UModularVehicleBaseComponent * ModularVehicle)
```

AST · строки 10–31

```
12 Если (ModularVehicle)
14   Объявляет — bool RequiresAnimation = true;
15   Если (ModularVehicle->GetOwner())
17     Записывает в RequiresAnimation значение ModularVehicle->GetOwner()->GetNetMode() != NM_DedicatedServer
21   Если (TUniquePtr<Chaos::FSimModuleTree> SimModuleTree = MakeUnique<Chaos::FSimModuleTree>())
23     Вызывает SimModuleTree->SetAnimationEnabled(RequiresAnimation)
25     Вызывает SimModuleTree->SetSimTreeProcessingOrder(ModularVehicle->GetTreeProcessingOrder())
28     Вызывает ModularVehicle->VehicleSimulationPT->Initialize(SimModuleTree)
```

<a id="sym-222034"></a>

## FModularVehicleBuilder::FixupTreeLinks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBuilder.cpp, строка 34 · function

```
void FModularVehicleBuilder::FixupTreeLinks(TUniquePtr<Chaos::FSimModuleTree> & SimModuleTree)
```

AST · строки 34–97

```
36 Объявляет — using namespace Chaos;
38 Если (SimModuleTree.IsValid())
40   Объявляет — const FSimModuleTree::FSimModuleNode* TransmissionNode = SimModuleTree->LocateNodeByType<Chaos::FTransmissionSimModule>();
42   Цикл — for (int I = 0; I < SimModuleTree->NumActiveNodes(); I++)
45     Объявляет — ISimulationModuleBase* Module = SimModuleTree->AccessSimModule(I);
46     Если (Module && Module->IsSimType<FSuspensionBaseInterface>())
48       Объявляет — FSimModuleTree::FSimModuleNode& SuspensionNode = SimModuleTree->GetNode(I);
50       Если (SuspensionNode.Parent != FSimModuleTree::FSimModuleNode::INVALID_IDX)
52         Объявляет — FSimModuleTree::FSimModuleNode& SuspensionParentNode = SimModuleTree->GetNode(SuspensionNode.Parent);
54         Объявляет — ISimulationModuleBase* ParentModule = SimModuleTree->AccessSimModule(SuspensionParentNode.SimModule->GetTreeIndex());
56         Если (FWheelBaseInterface* Wheel = ParentModule->Cast<FWheelBaseInterface>())
58           Если (FSuspensionBaseInterface* Suspension = Module->Cast<FSuspensionBaseInterface>())
60             Вызывает Wheel->SetSuspensionSimTreeIndex(Suspension->GetTreeIndex())
61             Вызывает Suspension->SetWheelSimTreeIndex(Wheel->GetTreeIndex())
66       Перебор — for (int Child : SuspensionNode.Children)
68         Если (Child != FSimModuleTree::FSimModuleNode::INVALID_IDX)
70           Объявляет — FSimModuleTree::FSimModuleNode& SuspensionChildNode = SimModuleTree->GetNode(Child);
72           Объявляет — ISimulationModuleBase* ChildModule = SimModuleTree->AccessSimModule(SuspensionChildNode.SimModule->GetTreeIndex());
74           Если (FWheelBaseInterface* Wheel = ChildModule->Cast<FWheelBaseInterface>())
76             Если (FSuspensionBaseInterface* Suspension = Module->Cast<FSuspensionBaseInterface>())
78               Вызывает Wheel->SetSuspensionSimTreeIndex(Suspension->GetTreeIndex())
79               Вызывает Suspension->SetWheelSimTreeIndex(Wheel->GetTreeIndex())
87     Если (TransmissionNode)
89       Если (Module && Module->IsSimType<class FWheelSimModule>())
91         Вызывает SimModuleTree->Reparent(Module->GetTreeIndex(), TransmissionNode->SimModule->GetTreeIndex())
```

<a id="sym-222035"></a>

## AModularVehicleClusterActor::AModularVehicleClusterActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleClusterActor.cpp, строка 10 · function

```
AModularVehicleClusterActor::AModularVehicleClusterActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–24

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ClusterUnionVehicleComponent значение CreateDefaultSubobject<UClusterUnionVehicleComponent>(TEXT("ClusterUnionVehicleComponent0"))
14 Вызывает SetRootComponent(ClusterUnionVehicleComponent)
17 Записывает в VehicleSimComponent значение CreateDefaultSubobject<UModularVehicleBaseComponent>(TEXT("VehicleSimComponent0"))
18 Вызывает VehicleSimComponent->SetClusterComponent(ClusterUnionVehicleComponent)
19 Записывает в VehicleSimComponent->bAutoRegisterUpdatedComponent значение false
21 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
22 Записывает в bReplicates значение true
23 Вызывает SetReplicatingMovement(true)
```

<a id="sym-222036"></a>

## AModularVehicleClusterPawn::AModularVehicleClusterPawn

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleClusterPawn.cpp, строка 10 · function

```
AModularVehicleClusterPawn::AModularVehicleClusterPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–23

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ClusterUnionVehicleComponent значение CreateDefaultSubobject<UClusterUnionVehicleComponent>(TEXT("ClusterUnionVehicleComponent0"))
14 Вызывает SetRootComponent(ClusterUnionVehicleComponent)
17 Записывает в VehicleSimComponent значение CreateDefaultSubobject<UModularVehicleBaseComponent>(TEXT("VehicleSimComponent0"))
18 Вызывает VehicleSimComponent->SetClusterComponent(ClusterUnionVehicleComponent)
20 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
21 Записывает в bReplicates значение true
22 Вызывает SetReplicatingMovement(true)
```

<a id="sym-222037"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogModularVehicleSim)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-222038"></a>

## FModularVehicleSimulation::Initialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 41 · function

```
void FModularVehicleSimulation::Initialize(TUniquePtr<Chaos::FSimModuleTree> & InSimModuleTree)
```

AST · строки 41–46

```
43 Вызывает UE_LOGF(LogModularVehicleSim, Log, "FModularVehicleSimulation::Initialize")
45 Записывает в SimModuleTree значение MoveTemp(InSimModuleTree)
```

<a id="sym-222039"></a>

## FModularVehicleSimulation::Terminate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 48 · function

```
void FModularVehicleSimulation::Terminate()
```

AST · строки 48–54

```
50 Вызывает UE_LOGF(LogModularVehicleSim, Log, "FModularVehicleSimulation::Terminate")
52 Записывает в RootParticle значение nullptr
53 Вызывает SimModuleTree.Reset(nullptr)
```

<a id="sym-222040"></a>

## FModularVehicleSimulation::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 56 · function

```
void FModularVehicleSimulation::Simulate(UWorld * InWorld,float DeltaSeconds,const FModularVehicleAsyncInput & InputData,FModularVehicleAsyncOutput & OutputData,IPhysicsProxyBase * Proxy)
```

AST · строки 56–74

```
58 Вызывает CacheRootParticle(Proxy)
60 Вызывает ActionTreeUpdates()
62 Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(Proxy->GetSolver<Chaos::FPhysicsSolver>());
63 Объявляет — int CurrentFrame = -1;
64 Если (RigidsSolver != nullptr)
66   Объявляет — Chaos::FRewindData* RewindData = RigidsSolver->GetRewindData();
67   Если (RewindData != nullptr)
69     Записывает в CurrentFrame значение RewindData->CurrentFrame()
73 Вызывает SimulateModuleTree(InWorld, DeltaSeconds, InputData, OutputData, Proxy)
```

<a id="sym-222041"></a>

## FModularVehicleSimulation::OnContactModification

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 76 · function

```
void FModularVehicleSimulation::OnContactModification(Chaos::FCollisionContactModifier & Modifier,IPhysicsProxyBase * Proxy)
```

AST · строки 76–85

```
78 Объявляет — using namespace Chaos;
79 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
81 Если (SimModuleTree.IsValid())
83   Вызывает SimModuleTree->OnContactModification(Modifier, Proxy)
```

<a id="sym-222042"></a>

## FModularVehicleSimulation::SimulateModuleTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 87 · function

```
void FModularVehicleSimulation::SimulateModuleTree(UWorld * InWorld,float DeltaSeconds,const FModularVehicleAsyncInput & InputData,FModularVehicleAsyncOutput & OutputData,IPhysicsProxyBase * Proxy)
```

AST · строки 87–167

```
89 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
91 Если (Proxy && SimModuleTree.IsValid())
93   Объявляет — int InitialNum = SimModuleTree->GetSimulationModuleTree().Num();
94   Если (InitialNum == 0)
96     Завершает вызов без значения
107   Объявляет — UE::TReadScopeLock InputConfigLock(InputConfigurationLock);
109   Объявляет — FModuleInputContainer Container = InputData.PhysicsInputs.NetworkInputs.VehicleInputs.Container;
111   Если (ImplementsTestBuffer())
113     Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(Proxy->GetSolver<Chaos::FPhysicsSolver>());
114     Вызывает check(RigidsSolver)
115     Объявляет — const int32 CurrentPhysicsFrame = RigidsSolver->GetCurrentFrame();
117     Если (TestInputBufferStartFrame < 0)
119       Записывает в TestInputBufferStartFrame значение CurrentPhysicsFrame
122     Если (TestInputBufferStartFrame <= CurrentPhysicsFrame)
124       Объявляет — int32 InputFrame = (CurrentPhysicsFrame - TestInputBufferStartFrame);
126       Если (ImplementsLoopingTestBuffer() && !TestInputBuffer.IsValidIndex(InputFrame))
128         Записывает в TestInputBufferStartFrame значение CurrentPhysicsFrame
129         Записывает в InputFrame значение 0
132       Если (TestInputBuffer.IsValidIndex(InputFrame))
134         Записывает в Container значение TestInputBuffer[InputFrame]
139   Объявляет — FInputInterface InputInterface(InputNameMap, Container, InputQuantizationType);
141   Объявляет — FModuleInputContainer StateInputContainer = InputData.PhysicsInputs.StateInputs.StateInputContainer;
142   Объявляет — FInputInterface StateInterface(StateNameMap, StateInputContainer, InputQuantizationType);
144   Записывает в SimInputData.ControlInputs значение &InputInterface
145   Записывает в SimInputData.StateInputs значение &StateInterface
146   Записывает в SimInputData.bKeepVehicleAwake значение InputData.PhysicsInputs.NetworkInputs.VehicleInputs.KeepAwake
147   Записывает в SimInputData.CurrentTimeDilation значение InputData.PhysicsInputs.CurrentTimeDilation
150   Если (SimModuleTree->GetSimTreeProcessingOrder() != ESimTreeProcessingOrder::ManualOverride)
152     Вызывает PerformAdditionalSimWork(DeltaSeconds, InWorld, InputData, Proxy, SimInputData)
155   Вызывает SimModuleTree->Simulate(DeltaSeconds, SimInputData, Proxy, RootParticle)
157   Если (SimModuleTree->GetSimTreeProcessingOrder() == ESimTreeProcessingOrder::ManualOverride)
159     Вызывает VehicleSimulationCallback.Broadcast(this, InWorld, DeltaSeconds, InputData, SimInputData, Proxy, RootParticle, SimModuleTree.Get())
163   Вызывает InputData.PhysicsInputs.NetworkInputs.VehicleInputs.Container.ClearConsumedInputs()
164   Вызывает InputData.PhysicsInputs.StateInputs.StateInputContainer.ClearConsumedInputs()
```

<a id="sym-222043"></a>

## FModularVehicleSimulation::CacheRootParticle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 169 · function

```
void FModularVehicleSimulation::CacheRootParticle(IPhysicsProxyBase * Proxy)
```

AST · строки 169–215

```
171 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
172 Объявляет — using namespace Chaos;
173 Записывает в RootParticle значение nullptr
175 Если (Proxy == nullptr)
177   Завершает вызов без значения
180 Выбор ветви — switch (Proxy->GetType())
182   Ветка EPhysicsProxyType::ClusterUnionProxy
184     Если (FClusterUnionPhysicsProxy* CUProxy = static_cast<FClusterUnionPhysicsProxy*>(Proxy))
186       Объявляет — FPBDRigidsEvolutionGBF& Evolution = *static_cast<FPBDRigidsSolver*>(CUProxy->GetSolver<FPBDRigidsSolver>())->GetEvolution();
187       Объявляет — FClusterUnionManager& ClusterUnionManager = Evolution.GetRigidClustering().GetClusterUnionManager();
188       Объявляет — const FClusterUnionIndex& CUI = CUProxy->GetClusterUnionIndex();
189       Если (FClusterUnion* ClusterUnion = ClusterUnionManager.FindClusterUnion(CUI))
191         Если (FPBDRigidClusteredParticleHandle* ClusterHandle = ClusterUnion->InternalCluster)
193           Записывает в RootParticle значение ClusterHandle
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EPhysicsProxyType::SingleParticleProxy
202     Если (FSingleParticlePhysicsProxy* ParticleProxy = static_cast<FSingleParticlePhysicsProxy*>(Proxy))
204       Записывает в RootParticle значение ParticleProxy->GetHandle_LowLevel() ? ParticleProxy->GetHandle_LowLevel()->CastToRigidParticle() : nullptr
207     Выходит из ближайшего цикла или switch — break;
209   Ветка default
211     Вызывает UE_LOGF(LogModularVehicleSim, Error, "Unsupported Particle type")
213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-222044"></a>

## FModularVehicleSimulation::PerformAdditionalSimWork

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 217 · function

```
void FModularVehicleSimulation::PerformAdditionalSimWork(float DeltaSeconds,UWorld * InWorld,const FModularVehicleAsyncInput & InputData,IPhysicsProxyBase * Proxy,Chaos::FAllInputs & AllInputs)
```

AST · строки 217–634

```
219 Объявляет — using namespace Chaos;
220 Вызывает check(Proxy)
221 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
225 Если (SimModuleTree)
227   Объявляет — const TArray<FSimModuleTree::FSimModuleNode>& ModuleArray = SimModuleTree->GetSimulationModuleTree();
229   Перебор — for (const FSimModuleTree::FSimModuleNode& Node : ModuleArray)
231     Если (Node.IsValid() && Node.SimModule && Node.SimModule->IsEnabled())
233       Если (FWheelBaseInterface* Wheel = Node.SimModule->Cast<FWheelBaseInterface>())
235         Вызывает Wheel->ClearGroundBody()
241 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VehicleSim_PerformAdditionalSimWork)
242 Если (SimModuleTree && RootParticle)
244   Объявляет — FRigidTransform3 ClusterWorldTM = FRigidTransform3(RootParticle->GetX(), RootParticle->GetR());
245   Записывает в AllInputs.VehicleWorldTransform значение ClusterWorldTM
246   Объявляет — FVector ClusterVelocity = RootParticle->GetV();
248   Объявляет — const TArray<FSimModuleTree::FSimModuleNode>& ModuleArray = SimModuleTree->GetSimulationModuleTree();
252   Объявляет — FBox Box;
253   Вызывает Box.Init()
254   Перебор — for (const FSimModuleTree::FSimModuleNode& Node : ModuleArray)
256     Если (Node.IsValid() && Node.SimModule && Node.SimModule->IsEnabled())
258       Если (Node.SimModule->IsClustered() && Node.SimModule->IsBehaviourType(Chaos::eSimModuleTypeFlags::Raycast))
260         Объявляет — Chaos::FSpringTrace OutTrace;
261         Объявляет — Chaos::FSuspensionBaseInterface* Suspension = static_cast<Chaos::FSuspensionBaseInterface*>(Node.SimModule);
263         Объявляет — float WheelRadius = 0;
264         Если (Suspension->GetWheelSimTreeIndex() != Chaos::ISimulationModuleBase::INVALID_IDX)
266           Объявляет — Chaos::FWheelBaseInterface* Wheel = static_cast<Chaos::FWheelBaseInterface*>(ModuleArray[Suspension->GetWheelSimTreeIndex()].SimModule);
267           Если (Wheel)
269             Записывает в WheelRadius значение Wheel->GetWheelRadius()
272         Вызывает Suspension->GetWorldTraceEndpoints(DeltaSeconds, ClusterWorldTM, ClusterVelocity, WheelRadius, OutTrace)
273         Объявляет — FVector TraceStart = OutTrace.Start;
274         Объявляет — FVector TraceEnd = OutTrace.End;
275         Обновляет Box операцией += с TraceStart
276         Обновляет Box операцией += с TraceEnd
280   Объявляет — FCollisionQueryParams& TraceParams = InputData.PhysicsInputs.TraceParams;
281   Объявляет — ECollisionChannel SpringCollisionChannel = InputData.PhysicsInputs.CollisionChannel;
282   Объявляет — FCollisionResponseParams ResponseParams = InputData.PhysicsInputs.TraceCollisionResponse;
283   Записывает в TraceParams.bIgnoreTouches значение true
284   Записывает в TraceParams.bSkipNarrowPhase значение true
285   Записывает в TraceParams.bTraceComplex значение true
287   Объявляет — TArray<FOverlapResult> Overlaps;
288   Объявляет — bool bHasOverlap = false;
289   Если (InWorld && Box.IsValid && !Box.ContainsNaN() && Box.GetSize().Length() > 0)
291     Объявляет — FCollisionShape Shape = FCollisionShape::MakeBox(Box.GetExtent());
292     Записывает в bHasOverlap значение FGenericPhysicsInterface::GeomOverlapMulti( InWorld, Shape, Box.GetCenter(), FQuat::Identity, Overlaps, SpringCollisionChannel, TraceParams, ResponseParams, FCollisionObjectQueryParams::DefaultObjectQueryParam)
304   Объявляет — TArray<FConstPhysicsObjectHandle> BlockingPhysicsObjects;
305   Объявляет — TArray<FOverlapResult> BlockingOverlaps;
306   Если (bHasOverlap)
308     Перебор — for(FOverlapResult& Overlap : Overlaps)
310       Если (Overlap.PhysicsObject && Overlap.bBlockingHit)
312         Если (TThreadParticle<EThreadContext::Internal>* Part = Overlap.PhysicsObject->GetParticle<EThreadContext::Internal>())
314           Вызывает BlockingPhysicsObjects.Add(Overlap.PhysicsObject)
315           Вызывает BlockingOverlaps.Add(Overlap)
315           Операция — ;
320   Объявляет — FReadPhysicsObjectInterface_Internal Interface = FPhysicsObjectInternalInterface::GetRead();
321   Объявляет — FPhysicsObjectCollisionInterface_Internal CollisionInterface{ Interface };
323   Объявляет — auto GetMaterialFromInternalFaceIndex_InternalHelper = [](const FPhysicsShape& Shape, const Chaos::FGeometryParticleHandle& PTActor, uint32 InternalFaceIndex)-> Chaos::FChaosPhysicsMaterial* { const auto& Materials = Shape.GetMaterials(); if(Materials.Num() > 0 && PTActor.PhysicsProxy()) { Chaos::FPBDRigidsSolver* Solver = PTActor.PhysicsProxy()->GetSolver<Chaos::FPBDRigidsSolver>(); if(ensure(Solver)) { if(Materials.Num() == 1) { return Solver->GetSimMaterials().Get(Materials[0].InnerHandle); } uint8 Index = Shape.GetGeometry()->GetMaterialIndex(InternalFaceIndex); if(Materials.IsValidIndex(Index)) { return Solver->GetSimMaterials().Get(Materials[Index].InnerHandle); } } } return nullptr; };
349   Объявляет — auto GetUserDataHelper = [](const Chaos::FChaosPhysicsMaterial& Material) -> UPhysicalMaterial* { void* UserData = Material.UserData; return UserData ? FChaosUserData::Get<UPhysicalMaterial>(UserData) : nullptr; };
355   Перебор — for (const FSimModuleTree::FSimModuleNode& Node : ModuleArray)
357     Если (Node.IsValid() && Node.SimModule && Node.SimModule->IsEnabled())
359       Если (Node.SimModule->IsClustered() && Node.SimModule->IsBehaviourType(Chaos::eSimModuleTypeFlags::Raycast))
361         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VehicleSim_SuspenssionRaycast)
362         Объявляет — Chaos::FSpringTrace OutTrace;
363         Объявляет — Chaos::FSuspensionBaseInterface* Suspension = static_cast<Chaos::FSuspensionBaseInterface*>(Node.SimModule);
366         Объявляет — float WheelRadius = 0;
367         Если (Suspension->GetWheelSimTreeIndex() != Chaos::ISimulationModuleBase::INVALID_IDX)
369           Объявляет — Chaos::FWheelBaseInterface* Wheel = static_cast<Chaos::FWheelBaseInterface*>(ModuleArray[Suspension->GetWheelSimTreeIndex()].SimModule);
370           Если (Wheel)
372             Записывает в WheelRadius значение Wheel->GetWheelRadius()
376         Вызывает Suspension->GetWorldTraceEndpoints(DeltaSeconds, ClusterWorldTM, ClusterVelocity, WheelRadius, OutTrace)
378         Объявляет — FVector TraceStart = OutTrace.Start;
379         Объявляет — FVector TraceEnd = OutTrace.End;
381         Объявляет — FVector TraceVector(TraceStart - TraceEnd);
382         Объявляет — FVector TraceNormal = TraceVector.GetSafeNormal();
384         Объявляет — ChaosInterface::FPTLocationHit HitResult = ChaosInterface::FPTLocationHit();
385         Объявляет — bool bHasActualHit = false;
386         Если (InWorld && bHasOverlap && BlockingPhysicsObjects.Num() > 0)
388           Выбор ветви — switch (InputData.PhysicsInputs.TraceType)
390             Ветка ETraceType::Spherecast
392               Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VehicleSim_ShapeSweep)
393               Объявляет — ChaosInterface::FPTSweepHit SweepResult = ChaosInterface::FPTSweepHit();
394               Объявляет — FSweepParameters SweepParams;
395               Записывает в SweepParams.bComputeMTD значение false
396               Записывает в SweepParams.bSweepComplex значение TraceParams.bTraceComplex
397               Объявляет — FTransform SphereStart(FQuat::Identity,TraceStart);
398               Объявляет — const FPhysicsShapeAdapter SphereShapeAdapter(FQuat::Identity, FCollisionShape::MakeSphere(WheelRadius));
399               Записывает в bHasActualHit значение CollisionInterface.ShapeSweep(BlockingPhysicsObjects, SphereShapeAdapter.GetGeometry(), SphereStart, TraceEnd, SweepParams, SweepResult)
400               Если (bHasActualHit)
402                 Записывает в HitResult.WorldPosition значение SweepResult.WorldPosition
403                 Записывает в HitResult.WorldNormal значение SweepResult.WorldNormal
404                 Записывает в HitResult.Distance значение SweepResult.Distance
405                 Записывает в HitResult.Actor значение SweepResult.Actor
406                 Записывает в HitResult.Shape значение SweepResult.Shape
407                 Записывает в HitResult.FaceIndex значение SweepResult.FaceIndex
408                 Записывает в HitResult.ElementIndex значение SweepResult.ElementIndex
409                 Записывает в HitResult.Flags значение SweepResult.Flags
410                 Записывает в HitResult.FaceNormal значение SweepResult.FaceNormal
413               Выходит из ближайшего цикла или switch — break;
414             Ветка ETraceType::Raycast
415             Ветка default
417               Объявляет — ChaosInterface::FPTRaycastHit RayResult = ChaosInterface::FPTRaycastHit();
418               Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VehicleSim_LineTrace)
419               Записывает в bHasActualHit значение CollisionInterface.LineTrace(BlockingPhysicsObjects, TraceStart, TraceEnd, TraceParams.bTraceComplex, RayResult)
420               Если (bHasActualHit)
422                 Записывает в HitResult.WorldPosition значение RayResult.WorldPosition
423                 Записывает в HitResult.WorldNormal значение RayResult.WorldNormal
424                 Записывает в HitResult.Distance значение RayResult.Distance
425                 Записывает в HitResult.Actor значение RayResult.Actor
426                 Записывает в HitResult.Shape значение RayResult.Shape
427                 Записывает в HitResult.FaceIndex значение RayResult.FaceIndex
428                 Записывает в HitResult.ElementIndex значение RayResult.ElementIndex
429                 Записывает в HitResult.Flags значение RayResult.Flags
430                 Записывает в HitResult.FaceNormal значение RayResult.FaceNormal
433               Выходит из ближайшего цикла или switch — break;
437         Объявляет — FOverlapResult ActualHitOverlapResult;
438         Объявляет — FConstPhysicsObjectHandle ActualHitObjectHandle;
439         Если (bHasActualHit)
441           Если (!HitResult.Actor)
443             Записывает в bHasActualHit значение false
445           Иначе
447             Цикл — for (int32 Idx = 0; Idx < BlockingPhysicsObjects.Num(); ++Idx)
450               Если (HitResult.Actor->PhysicsProxy() == BlockingPhysicsObjects[Idx]->PhysicsProxy())
452                 Записывает в ActualHitOverlapResult значение BlockingOverlaps[Idx]
453                 Записывает в ActualHitObjectHandle значение BlockingPhysicsObjects[Idx]
454                 Выходит из ближайшего цикла или switch — break;
457             Если (!ActualHitOverlapResult.bBlockingHit)
459               Записывает в bHasActualHit значение false
464         Объявляет — float Offset = Suspension->GetMaxSpringLength();
465         Если (bHasActualHit && GModularVehicleDebugParams.SuspensionRaycastsEnabled)
467           Записывает в Offset значение HitResult.Distance - WheelRadius
469           Если (Suspension->GetWheelSimTreeIndex() != Chaos::ISimulationModuleBase::INVALID_IDX)
471             Объявляет — const Chaos::FSimModuleTree::FSimModuleNode& WheelNode = ModuleArray[Suspension->GetWheelSimTreeIndex()];
473             Объявляет — Chaos::FWheelBaseInterface* Wheel = static_cast<Chaos::FWheelBaseInterface*>(WheelNode.SimModule);
474             Если (Wheel)
476               Если (GModularVehicleDebugParams.FrictionOverride > 0)
478                 Вызывает Wheel->SetSurfaceFriction(GModularVehicleDebugParams.FrictionOverride)
480               Иначе
482                 Если (HitResult.Shape && HitResult.Actor && HitResult.Actor->PhysicsProxy() && HitResult.FaceIndex >= 0)
484                   Если (const FPhysicsMaterial* Material = GetMaterialFromInternalFaceIndex_InternalHelper(*HitResult.Shape, *HitResult.Actor, HitResult.FaceIndex))
486                     Вызывает Wheel->SetSurfaceFriction(Material->Friction)
492               Объявляет — IPhysicsProxyBase* HitProxy = nullptr;
493               Если (InWorld)
495                 Записывает в HitProxy значение Chaos::FPhysicsObjectInterface::GetProxy({ &ActualHitObjectHandle, 1 })
497                 Если (HitProxy && HitProxy->GetType() == EPhysicsProxyType::SingleParticleProxy)
499                   Если (FSingleParticlePhysicsProxy* ParticleProxy = static_cast<FSingleParticlePhysicsProxy*>(HitProxy))
501                     Объявляет — Chaos::FPBDRigidParticleHandle* GroundParticle = HitResult.Actor->CastToRigidParticle();
502                     Вызывает Wheel->SetGroundInteraction(GroundParticle, HitResult.WorldPosition, HitResult.WorldNormal)
510           Ветка препроцессора — #if CHAOS_DEBUG_DRAW
511             Если (GModularVehicleDebugParams.ShowSuspensionRaycasts)
513               Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(HitResult.WorldPosition, 3, 16, FColor::Red, false, -1.f, 0, 10.f)
516             Если (Suspension->GetWheelSimTreeIndex() != Chaos::ISimulationModuleBase::INVALID_IDX)
518               Объявляет — Chaos::FWheelBaseInterface* Wheel = static_cast<Chaos::FWheelBaseInterface*>(ModuleArray[Suspension->GetWheelSimTreeIndex()].SimModule);
519               Если (Wheel)
521                 Если (GModularVehicleDebugParams.ShowWheelData)
523                   Объявляет — FString TextOut = FString::Format(TEXT("{0}"), { Wheel->GetForceIntoSurface() });
524                   Объявляет — FColor Col = FColor::White;
525                   Если (InWorld)
527                     Если (InWorld->GetNetMode() == ENetMode::NM_Client)
529                       Записывает в Col значение FColor::Blue
531                     Иначе
533                       Записывает в Col значение FColor::Red
536                   Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugString(HitResult.WorldNormal + FVec3(0, 50, 50), TextOut, nullptr, Col, -1.f, true, 1.0f)
544         Ветка препроцессора — #if CHAOS_DEBUG_DRAW
545           Если (GModularVehicleDebugParams.ShowSuspensionRaycasts)
547             Объявляет — FColor DrawColor = FColor::Green;
548             Записывает в DrawColor значение (bHasActualHit) ? FColor::Red : FColor::Green
549             Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(TraceStart, TraceEnd, DrawColor, false, -1.f, 0, 2.f)
550             Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(TraceStart, 3, 16, FColor::White, false, -1.f, 0, 10.f)
551             Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(HitResult.WorldPosition, 1, 16, FColor::Red, false, -1.f, 0, 10.f)
552             Объявляет — FString TextOut = FString::Format(TEXT("{0}"), { HitResult.Distance });
554             Объявляет — FColor Col = FColor::White;
555             Если (InWorld)
557               Если (InWorld->GetNetMode() == ENetMode::NM_Client)
559                 Записывает в Col значение FColor::Blue
561               Иначе
563                 Записывает в Col значение FColor::Red
566             Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugString(HitResult.WorldPosition + FVector(0, 50, 50), TextOut, nullptr, Col, -1.f, true, 1.0f)
569           Если (GModularVehicleDebugParams.ShowRaycastMaterial)
571             Если (HitResult.Shape && HitResult.Actor && HitResult.Actor->PhysicsProxy() && HitResult.FaceIndex >= 0)
573               Если (const FPhysicsMaterial* Material = GetMaterialFromInternalFaceIndex_InternalHelper(*HitResult.Shape, *HitResult.Actor, HitResult.FaceIndex))
575                 Если (UPhysicalMaterial* GTMaterial = GetUserDataHelper(*Material))
577                   Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(HitResult.WorldPosition, GTMaterial->GetName(), nullptr, FColor::White, -1.f, true, 1.0f)
583           Если (GModularVehicleDebugParams.ShowWheelCollisionNormal)
585             Объявляет — FVector Pt = HitResult.WorldPosition;
586             Вызывает FDebugDrawQueue::GetInstance().DrawDebugLine(Pt, Pt + HitResult.WorldNormal * 20.0f, FColor::Yellow, false, 1.0f, 0, 1.0f)
587             Вызывает FDebugDrawQueue::GetInstance().DrawDebugSphere(Pt, 5.0f, 4, FColor::White, false, 1.0f, 0, 1.0f)
591         Вызывает Suspension->SetSpringLength(Offset, WheelRadius)
592         Объявляет — FVector Up = ClusterWorldTM.GetUnitAxis(EAxis::Z);
594         Объявляет — FVector HitPoint;
595         Объявляет — float HitDistance = Offset;
596         Если (InputData.PhysicsInputs.TraceType == ETraceType::Spherecast)
598           Записывает в HitPoint значение HitResult.WorldPosition
600         Иначе
602           Записывает в HitPoint значение HitResult.WorldPosition + Up * WheelRadius
605         Объявляет — TEnumAsByte<EPhysicalSurface> SurfaceType = EPhysicalSurface::SurfaceType_Default;
606         Если (HitResult.Shape && HitResult.Actor && HitResult.FaceIndex >= 0)
608           Если (const FPhysicsMaterial* Material = GetMaterialFromInternalFaceIndex_InternalHelper(*HitResult.Shape, *HitResult.Actor, HitResult.FaceIndex))
610             Если (UPhysicalMaterial* GTMaterial = GetUserDataHelper(*Material))
612               Записывает в SurfaceType значение GTMaterial->SurfaceType
617         Объявляет — FSuspensionTargetPoint TargetPoint( HitPoint , HitResult.WorldNormal , HitDistance , bHasActualHit , SurfaceType , bHasActualHit && HitResult.Actor ? HitResult.Actor->PhysicsProxy() : nullptr );
626         Вызывает Suspension->SetTargetPoint(TargetPoint)
```

<a id="sym-222045"></a>

## FModularVehicleSimulation::PerformAdditionalSimWork::__anon65f641080102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 324 · function

```
Chaos::FChaosPhysicsMaterial * FModularVehicleSimulation::PerformAdditionalSimWork::__anon65f641080102(const FPhysicsShape& Shape, const Chaos::FGeometryParticleHandle& PTActor, uint32 InternalFaceIndex)
```

Лямбда AST · строки 324–347

```
323 Захват лямбды — []
325 Объявляет — const auto& Materials = Shape.GetMaterials();
326 Если (Materials.Num() > 0 && PTActor.PhysicsProxy())
328   Объявляет — Chaos::FPBDRigidsSolver* Solver = PTActor.PhysicsProxy()->GetSolver<Chaos::FPBDRigidsSolver>();
330   Если (ensure(Solver))
332     Если (Materials.Num() == 1)
334       Возвращает Solver->GetSimMaterials().Get(Materials[0].InnerHandle)
337     Объявляет — uint8 Index = Shape.GetGeometry()->GetMaterialIndex(InternalFaceIndex);
339     Если (Materials.IsValidIndex(Index))
341       Возвращает Solver->GetSimMaterials().Get(Materials[Index].InnerHandle)
346 Возвращает nullptr
```

<a id="sym-222046"></a>

## FModularVehicleSimulation::PerformAdditionalSimWork::__anon65f641080202

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 350 · function

```
UPhysicalMaterial * FModularVehicleSimulation::PerformAdditionalSimWork::__anon65f641080202(const Chaos::FChaosPhysicsMaterial& Material)
```

Лямбда AST · строки 350–353

```
349 Захват лямбды — []
351 Объявляет — void* UserData = Material.UserData;
352 Возвращает UserData ? FChaosUserData::Get<UPhysicalMaterial>(UserData) : nullptr
```

<a id="sym-222047"></a>

## FModularVehicleSimulation::ApplyDeferredForces

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 636 · function

```
void FModularVehicleSimulation::ApplyDeferredForces(IPhysicsProxyBase * Proxy)
```

AST · строки 636–648

```
638 Объявляет — using namespace Chaos;
640 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
642 Если (SimModuleTree && Proxy)
645   Вызывает SimModuleTree->AccessDeferredForces().Apply(RootParticle)
```

<a id="sym-222048"></a>

## FModularVehicleSimulation::FillOutputState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 650 · function

```
void FModularVehicleSimulation::FillOutputState(FModularVehicleAsyncOutput & Output)
```

AST · строки 650–671

```
652 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_FModularVehicleSimulation_FillOutputState)
654 Записывает в Output.VehicleSimOutput.NewlyCreatedModuleGuids значение NewlyCreatedModuleGuids
655 Вызывает NewlyCreatedModuleGuids.Empty()
657 Если (Chaos::FSimModuleTree* SimTree = GetSimComponentTree().Get())
659   Цикл — for (int I = 0; I < SimTree->GetNumNodes(); I++)
661     Если (SimTree->GetSimModule(I))
663       Если (Chaos::FSimOutputData* OutData = SimTree->AccessSimModule(I)->GenerateOutputData())
665         Вызывает OutData->FillOutputState(SimTree->GetSimModule(I))
666         Вызывает Output.VehicleSimOutput.SimTreeOutputData.Add(OutData)
```

<a id="sym-222049"></a>

## FModularVehicleSimulation::AppendTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 674 · function

```
void FModularVehicleSimulation::AppendTreeUpdates(Chaos::FSimTreeUpdates * InNextTreeUpdatesInternal)
```

AST · строки 674–685

```
676 Вызывает Chaos::EnsureIsInGameThreadContext()
678 Если (InNextTreeUpdatesInternal == nullptr)
680   Завершает вызов без значения
683 Объявляет — UE::TWriteScopeLock InputConfigLock(TreeConfigurationLock);
684 Вызывает NextTreeUpdatesInternal.Add(*InNextTreeUpdatesInternal)
```

<a id="sym-222050"></a>

## FModularVehicleSimulation::ActionTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 687 · function

```
void FModularVehicleSimulation::ActionTreeUpdates()
```

AST · строки 687–737

```
689 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
691 Если (NextTreeUpdatesInternal.IsEmpty())
693   Завершает вызов без значения
696 Объявляет — UE::TReadScopeLock InputConfigLock(TreeConfigurationLock);
698 Если (SimModuleTree.IsValid())
700   Перебор — for (Chaos::FSimTreeUpdates& TreeUpdate : NextTreeUpdatesInternal)
702     Вызывает SimModuleTree->AppendTreeUpdates(TreeUpdate)
703     Вызывает FModularVehicleBuilder::FixupTreeLinks(SimModuleTree)
706     Перебор — for (const Chaos::FPendingModuleAdds& ModuleAdd : TreeUpdate.GetNewModules())
708       Если (ModuleAdd.NewSimModule)
710         Вызывает NewlyCreatedModuleGuids.Add(Chaos::FCreatedModule( ModuleAdd.NewSimModule->GetSimType(), ModuleAdd.NewSimModule->GetGuid(), ModuleAdd.NewSimModule->GetTreeIndex()))
718   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
719     Если (bModularVehicle_DumpModuleTreeStructure_Enabled)
721       Вызывает UE_LOGF(LogModularVehicleSim, Warning, "SimTreeModules:")
722       Цикл — for (int I = 0; I < SimModuleTree->GetNumNodes(); I++)
724         Если (Chaos::ISimulationModuleBase* Module = SimModuleTree->GetNode(I).SimModule)
726           Объявляет — FString String;
727           Вызывает Module->GetDebugString(String)
728           Вызывает UE_LOGF(LogModularVehicleSim, Warning, "..%ls", *String)
736 Вызывает NextTreeUpdatesInternal.Empty()
```

<a id="sym-222051"></a>

## FModularVehicleSimulation::GenerateReplicationStructure

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSimulationCU.cpp, строка 739 · function

```
void FModularVehicleSimulation::GenerateReplicationStructure(FNetworkModularVehicleStates & State)
```

AST · строки 739–751

```
741 Вызывает Chaos::EnsureIsInGameThreadContext()
744 Объявляет — UE::TReadScopeLock InputConfigLock(TreeConfigurationLock);
746 Вызывает State.ModuleData.Empty()
747 Если (SimModuleTree.IsValid())
749   Вызывает SimModuleTree->GenerateReplicationStructure(State.ModuleData)
```

<a id="sym-222052"></a>

## AModularVehicleSkeletalPawn::AModularVehicleSkeletalPawn

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSkeletalPawn.cpp, строка 10 · function

```
AModularVehicleSkeletalPawn::AModularVehicleSkeletalPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–22

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SkeletalMeshComponent значение CreateDefaultSubobject<USkeletalMeshComponent>(TEXT("SkeletalMeshComponent0"))
14 Вызывает SetRootComponent(SkeletalMeshComponent)
16 Записывает в VehicleSimComponent значение CreateDefaultSubobject<UModularVehicleBaseComponent>(TEXT("VehicleSimComponent0"))
17 Вызывает VehicleSimComponent->SetClusterComponent(nullptr)
19 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
20 Записывает в bReplicates значение true
21 Вызывает SetReplicatingMovement(true)
```

<a id="sym-222053"></a>

## FModularVehicleSocket::FModularVehicleSocket

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSocket.cpp, строка 8 · function

```
FModularVehicleSocket::FModularVehicleSocket()
```

AST · строки 8–12

```
10 Записывает в RelativeLocation значение FVector::ZeroVector
11 Записывает в RelativeRotation значение FRotator::ZeroRotator
```

<a id="sym-222054"></a>

## FModularVehicleSocket::GetLocation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSocket.cpp, строка 14 · function

```
FVector FModularVehicleSocket::GetLocation(const class UClusterUnionVehicleComponent * Component) const
```

AST · строки 14–23

```
16 Если (ensure(Component))
18   Объявляет — const FTransform& LocalT = GetLocalTransform();
19   Объявляет — FTransform ComponentT = Component->GetComponentTransform();
20   Возвращает (LocalT * ComponentT).GetLocation()
22 Возвращает FVector(0.f)
```

<a id="sym-222055"></a>

## FModularVehicleSocket::GetLocalTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSocket.cpp, строка 25 · function

```
FTransform FModularVehicleSocket::GetLocalTransform() const
```

Возвращает результат FTransform с аргументами RelativeRotation, RelativeLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FTransform(RelativeRotation, RelativeLocation)
```

<a id="sym-222056"></a>

## FModularVehicleSocket::GetTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleSocket.cpp, строка 30 · function

```
FTransform FModularVehicleSocket::GetTransform(const class UClusterUnionVehicleComponent * Component) const
```

AST · строки 30–39

```
32 Если (Component)
34   Объявляет — const FTransform& LocalT = GetLocalTransform();
35   Объявляет — FTransform ComponentT = Component->GetComponentTransform();
36   Возвращает (LocalT * ComponentT)
38 Возвращает FTransform::Identity
```

<a id="sym-222057"></a>

## ASimModuleActor::ASimModuleActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SimModuleActor.cpp, строка 7 · function

```
ASimModuleActor::ASimModuleActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-222058"></a>

## FSuspensionSimModule::FSuspensionSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 21 · function

```
FSuspensionSimModule::FSuspensionSimModule(const FSuspensionSettings & Settings)
```

AST · строки 21–28

```
22 Инициализирует — : TSimModuleSettings<FSuspensionSettings>(Settings) , SpringDisplacement(0.f) , LastDisplacement(0.f) , SpringSpeed(0.f)
27 Записывает в AccessSetup().MaxLength значение FMath::Abs(Settings.MaxRaise + Settings.MaxDrop)
```

<a id="sym-222059"></a>

## FSuspensionSimModule::~FSuspensionSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 29 · function

```
FSuspensionSimModule::~FSuspensionSimModule()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-222060"></a>

## FSuspensionSimModule::GetSpringLength

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 33 · function

```
float FSuspensionSimModule::GetSpringLength() const
```

AST · строки 33–36

```
35 Возвращает -(Setup().MaxLength - SpringDisplacement)
```

<a id="sym-222061"></a>

## FSuspensionSimModule::SetSpringLength

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 38 · function

```
void FSuspensionSimModule::SetSpringLength(float InLength,float WheelRadius)
```

AST · строки 38–43

```
40 Объявляет — float DisplacementInput = InLength;
41 Записывает в DisplacementInput значение FMath::Max(0.f, DisplacementInput)
42 Записывает в SpringDisplacement значение Setup().MaxLength - DisplacementInput
```

<a id="sym-222062"></a>

## FSuspensionSimModule::GetWorldTraceEndpoints

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 45 · function

```
void FSuspensionSimModule::GetWorldTraceEndpoints(float DeltaSeconds,const FTransform & BodyTransform,const FVector & Velocity,float WheelRadius,FSpringTrace & OutTrace) const
```

AST · строки 45–62

```
47 Объявляет — FVector LocalDirection = Setup().SuspensionAxis;
48 Объявляет — FVector Local = GetParentRelativeTransform().GetLocation();
49 Объявляет — FVector WorldLocation = BodyTransform.TransformPosition(Local);
50 Объявляет — FVector WorldDirection = BodyTransform.TransformVector(LocalDirection);
52 Объявляет — FVector MovementExpansion = FVector::ZeroVector;
54 Если (CurrentTimeDilation < 1.0f)
56   Объявляет — float Amount = FMath::Abs(WorldDirection.Dot(Velocity));
57   Обновляет MovementExpansion операцией += с WorldDirection * (Amount * DeltaSeconds / CurrentTimeDilation)
60 Записывает в OutTrace.Start значение WorldLocation - WorldDirection * (Setup().MaxRaise)
61 Записывает в OutTrace.End значение WorldLocation + WorldDirection * (Setup().MaxDrop + WheelRadius) + MovementExpansion
```

<a id="sym-222063"></a>

## FSuspensionSimModule::OnConstruction_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 64 · function

```
void FSuspensionSimModule::OnConstruction_External(const Chaos::FPhysicsObjectHandle & PhysicsObject)
```

AST · строки 64–68

```
66 Вызывает Chaos::EnsureIsInGameThreadContext()
67 Вызывает CreateConstraint(PhysicsObject)
```

<a id="sym-222064"></a>

## FSuspensionSimModule::OnTermination_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 70 · function

```
void FSuspensionSimModule::OnTermination_External()
```

AST · строки 70–74

```
72 Вызывает Chaos::EnsureIsInGameThreadContext()
73 Вызывает DestroyConstraint()
```

<a id="sym-222065"></a>

## FSuspensionSimModule::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 76 · function

```
void FSuspensionSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 76–122

```
79 Записывает в CurrentTimeDilation значение FMath::Max(Inputs.CurrentTimeDilation, SMALL_NUMBER)
80 Объявляет — float ForceIntoSurface = 0.0f;
81 Если (SpringDisplacement > 0)
83   Объявляет — float Damping = Setup().SpringDamping;
84   Записывает в DeltaTime значение FMath::Max(DeltaTime, SMALL_NUMBER)
85   Записывает в SpringSpeed значение (LastDisplacement - SpringDisplacement) / DeltaTime
87   Объявляет — float StiffnessForce = SpringDisplacement * Setup().SpringRate;
88   Объявляет — float DampingForce = SpringSpeed * Damping;
89   Объявляет — float SuspensionForce = StiffnessForce - DampingForce;
90   Записывает в LastDisplacement значение SpringDisplacement
92   Если (SuspensionForce > 0)
94     Записывает в ForceIntoSurface значение SuspensionForce * Setup().SuspensionForceEffect
96     Если (!ConstraintHandle.IsValid())
98       Вызывает AddLocalForce(Setup().SuspensionAxis * -SuspensionForce, true, false, true, FColor::Green)
104 Если (SimModuleTree && WheelSimTreeIndex != INVALID_IDX)
106   Если (Chaos::ISimulationModuleBase* Module = SimModuleTree->AccessSimModule(WheelSimTreeIndex))
108     Если (Chaos::FWheelBaseInterface* Wheel = Module->Cast<Chaos::FWheelBaseInterface>())
110       Вызывает Wheel->SetForceIntoSurface(ForceIntoSurface)
117 Если (ConstraintHandle.IsValid())
119   Вызывает UpdateConstraint()
```

<a id="sym-222066"></a>

## FSuspensionSimModule::Animate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 124 · function

```
void FSuspensionSimModule::Animate()
```

AST · строки 124–130

```
126 Объявляет — FVector Movement = -Setup().SuspensionAxis * (Setup().MaxRaise + GetSpringLength());
128 Записывает в AnimationData.AnimFlags значение EAnimationFlags::AnimatePosition
129 Записывает в AnimationData.AnimationLocOffset значение Movement
```

<a id="sym-222067"></a>

## FSuspensionSimModule::CreateConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 133 · function

```
void FSuspensionSimModule::CreateConstraint(const Chaos::FPhysicsObjectHandle & PhysicsObject)
```

AST · строки 133–161

```
135 Вызывает Chaos::EnsureIsInGameThreadContext()
137 Объявляет — const FVector& LocalOffset = GetInitialParticleTransform().GetLocation();
139 Если (FChaosScene* Scene = static_cast<FChaosScene*>(FPhysicsObjectExternalInterface::GetScene({ &PhysicsObject, 1 })))
141   Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(Scene);
142   Если (const FGeometryParticle* Particle = Interface->GetParticle(PhysicsObject))
144     Записывает в ConstraintHandle значение FPhysicsInterface::CreateSuspension(PhysicsObject, LocalOffset)
146     Если (ConstraintHandle.IsValid())
148       Если (FSuspensionConstraint* Constraint = static_cast<FSuspensionConstraint*>(ConstraintHandle.Constraint))
150         Вызывает Constraint->SetHardstopStiffness(1.0f)
151         Вызывает Constraint->SetSpringStiffness(Setup().SpringRate * 0.25f)
152         Вызывает Constraint->SetSpringPreload(Setup().SpringPreload)
153         Вызывает Constraint->SetSpringDamping(Setup().SpringDamping * 5.0f)
154         Вызывает Constraint->SetMinLength(-Setup().MaxRaise)
155         Вызывает Constraint->SetMaxLength(Setup().MaxDrop)
156         Вызывает Constraint->SetAxis(-Setup().SuspensionAxis)
```

<a id="sym-222068"></a>

## FSuspensionSimModule::DestroyConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 163 · function

```
void FSuspensionSimModule::DestroyConstraint()
```

AST · строки 163–170

```
165 Вызывает Chaos::EnsureIsInGameThreadContext()
166 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::ReleaseConstraint(ConstraintHandle); })
```

<a id="sym-222069"></a>

## FSuspensionSimModule::DestroyConstraint::__anonf57466dd0102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 167 · function

```
FSuspensionSimModule::DestroyConstraint::__anonf57466dd0102(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&]
168 Вызывает FPhysicsInterface::ReleaseConstraint(ConstraintHandle)
```

<a id="sym-222070"></a>

## FSuspensionSimModule::UpdateConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 172 · function

```
void FSuspensionSimModule::UpdateConstraint()
```

AST · строки 172–189

```
174 Если (Chaos::FSuspensionConstraint* Constraint = static_cast<Chaos::FSuspensionConstraint*>(ConstraintHandle.Constraint))
176   Если (Constraint && Constraint->IsValid())
178     Если (FSuspensionConstraintPhysicsProxy* Proxy = Constraint->GetProxy<FSuspensionConstraintPhysicsProxy>())
180       Объявляет — Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>();
181       Объявляет — const FVector& CurrentTargetPosition = GetTargetPosition();
182       Объявляет — const FVector& CurrentImpactNormal = GetImpactNormal();
183       Объявляет — const IPhysicsProxyBase* GroundProxy = GetHitProxy();
184       Объявляет — const bool bCurrentWheelInContact = IsWheelInContact();
185       Вызывает Solver->SetSuspensionTarget(Constraint, CurrentTargetPosition, CurrentImpactNormal, bCurrentWheelInContact, GroundProxy)
```

<a id="sym-222071"></a>

## FSuspensionSimModuleData::FillSimState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 191 · function

```
void FSuspensionSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 191–198

```
193 Если (FSuspensionSimModule* Sim = SimModule->Cast<FSuspensionSimModule>())
195   Записывает в Sim->SpringDisplacement значение SpringDisplacement
196   Записывает в Sim->LastDisplacement значение LastDisplacement
```

<a id="sym-222072"></a>

## FSuspensionSimModuleData::FillNetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 200 · function

```
void FSuspensionSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 200–207

```
202 Если (const FSuspensionSimModule* Sim = SimModule->Cast<const FSuspensionSimModule>())
204   Записывает в SpringDisplacement значение Sim->SpringDisplacement
205   Записывает в LastDisplacement значение Sim->LastDisplacement
```

<a id="sym-222073"></a>

## FSuspensionSimModuleData::Lerp

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 209 · function

```
void FSuspensionSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

AST · строки 209–216

```
211 Объявляет — const FSuspensionSimModuleData& MinData = static_cast<const FSuspensionSimModuleData&>(Min);
212 Объявляет — const FSuspensionSimModuleData& MaxData = static_cast<const FSuspensionSimModuleData&>(Max);
214 Записывает в SpringDisplacement значение FMath::Lerp(MinData.SpringDisplacement, MaxData.SpringDisplacement, LerpFactor)
215 Записывает в LastDisplacement значение FMath::Lerp(MinData.LastDisplacement, MaxData.LastDisplacement, LerpFactor)
```

<a id="sym-222074"></a>

## FSuspensionSimModuleData::ToString

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 219 · function

```
FString FSuspensionSimModuleData::ToString() const
```

AST · строки 219–223

```
221 Возвращает FString::Printf(TEXT("Module:%s SpringDisplacement:%f LastDisplacement:%f"), *DebugString, SpringDisplacement, LastDisplacement)
```

<a id="sym-222075"></a>

## FSuspensionOutputData::FillOutputState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 226 · function

```
void FSuspensionOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 226–245

```
228 Вызывает FSimOutputData::FillOutputState(SimModule)
230 Если (const FSuspensionSimModule* Sim = SimModule->Cast<const FSuspensionSimModule>())
232   Записывает в SpringDisplacement значение Sim->SpringDisplacement
233   Записывает в SpringDisplacementVector значение -Sim->Setup().SuspensionAxis * Sim->SpringDisplacement + Sim->GetAnimationOffset()
234   Записывает в SpringSpeed значение Sim->SpringSpeed
235   Записывает в ImpactNormal значение Sim->GetImpactNormal()
238   Записывает в ImpactPosition значение Sim->GetTargetPosition()
239   Записывает в ModuleLocalPosition значение Sim->GetParentRelativeTransform().GetLocation()
240   Записывает в LocalSuspensionAxis значение Sim->Setup().SuspensionAxis
241   Записывает в MaxRaise значение Sim->Setup().MaxRaise
242   Записывает в MaxDrop значение Sim->Setup().MaxDrop
243   Записывает в bWheelHit значение Sim->IsWheelInContact()
```

<a id="sym-222076"></a>

## FSuspensionOutputData::Lerp

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 247 · function

```
void FSuspensionOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

AST · строки 247–265

```
249 Вызывает FSimOutputData::Lerp(InCurrent, InNext, Alpha)
251 Объявляет — const FSuspensionOutputData& Current = static_cast<const FSuspensionOutputData&>(InCurrent);
252 Объявляет — const FSuspensionOutputData& Next = static_cast<const FSuspensionOutputData&>(InNext);
254 Записывает в SpringDisplacement значение FMath::Lerp(Current.SpringDisplacement, Next.SpringDisplacement, Alpha)
255 Записывает в SpringSpeed значение FMath::Lerp(Current.SpringSpeed, Next.SpringSpeed, Alpha)
256 Записывает в ImpactNormal значение FMath::Lerp(Current.ImpactNormal, Next.ImpactNormal, Alpha)
258 Записывает в ImpactPosition значение Next.ImpactPosition
259 Записывает в ModuleLocalPosition значение FMath::Lerp(Current.ModuleLocalPosition, Next.ModuleLocalPosition, Alpha)
260 Записывает в LocalSuspensionAxis значение FMath::Lerp(Current.LocalSuspensionAxis, Next.LocalSuspensionAxis, Alpha)
261 Записывает в MaxRaise значение FMath::Lerp(Current.MaxRaise, Next.MaxRaise, Alpha)
262 Записывает в MaxDrop значение FMath::Lerp(Current.MaxDrop, Next.MaxDrop, Alpha)
263 Записывает в bWheelHit значение Next.bWheelHit
```

<a id="sym-222077"></a>

## FSuspensionOutputData::GetFinalAnimDataGameThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 268 · function

```
void FSuspensionOutputData::GetFinalAnimDataGameThread(const FTransform & NewTransform,Chaos::FSimModuleAnimationData & AnimDataOut)
```

AST · строки 268–287

```
270 Вызывает FSimOutputData::GetFinalAnimDataGameThread(NewTransform, AnimDataOut)
272 Объявляет — FVector WorldLocation = NewTransform.TransformPosition(ModuleLocalPosition);
273 Объявляет — FVector WorldDirection = NewTransform.TransformVector(LocalSuspensionAxis);
274 Объявляет — FVector NewStart = WorldLocation - WorldDirection * (MaxRaise);
275 Объявляет — FVector NewEnd = ImpactPosition;
276 Объявляет — float Length = FVector::DotProduct(NewStart - NewEnd, WorldDirection);
277 Записывает в Length значение FMath::Clamp(Length, -(MaxDrop+MaxRaise), 0)
278 Объявляет — FVector Movement = -LocalSuspensionAxis * (Length + MaxRaise);
280 Если (!bWheelHit)
282   Записывает в Movement значение LocalSuspensionAxis * MaxDrop
285 Записывает в AnimDataOut.AnimFlags значение EAnimationFlags::AnimatePosition
286 Записывает в AnimDataOut.AnimationLocOffset значение Movement
```

<a id="sym-222078"></a>

## FSuspensionOutputData::ToString

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/SuspensionSimModule.cpp, строка 290 · function

```
FString FSuspensionOutputData::ToString()
```

AST · строки 290–293

```
292 Возвращает FString::Printf(TEXT("%s, SpringDisplacement=%3.3f, SpringSpeed=%3.3f"), *DebugString, SpringDisplacement, SpringSpeed)
```

<a id="sym-222079"></a>

## UVehicleSimAerofoilComponent::UVehicleSimAerofoilComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimAerofoilComponent.cpp, строка 10 · function

```
UVehicleSimAerofoilComponent::UVehicleSimAerofoilComponent()
```

AST · строки 10–25

```
13 Записывает в Offset значение FVector::ZeroVector
14 Записывает в ForceAxis значение FVector(0, 0, 1)
15 Записывает в ControlRotationAxis значение FVector(0, 1, 0)
16 Записывает в Area значение 10.0f
17 Записывает в Camber значение 10.0f
18 Записывает в MaxControlAngle значение 30.0f
19 Записывает в StallAngle значение 20.0f
20 Записывает в Type значение EModuleAerofoilType::Wing
21 Записывает в LiftMultiplier значение 1.0f
22 Записывает в DragMultiplier значение 1.0f
23 Записывает в AnimationMagnitudeMultiplier значение 1.0f
24 Записывает в bAnimationEnabled значение true
```

<a id="sym-222080"></a>

## UVehicleSimAerofoilComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimAerofoilComponent.cpp, строка 27 · function

```
Chaos::ISimulationModuleBase * UVehicleSimAerofoilComponent::CreateNewCoreModule() const
```

AST · строки 27–47

```
29 Объявляет — Chaos::FAerofoilSettings Settings;
31 Записывает в Settings.Offset значение Offset
32 Записывает в Settings.ForceAxis значение ForceAxis
33 Записывает в Settings.ControlRotationAxis значение ControlRotationAxis
34 Записывает в Settings.Area значение Area
35 Записывает в Settings.Camber значение Camber
36 Записывает в Settings.MaxControlAngle значение MaxControlAngle
37 Записывает в Settings.StallAngle значение StallAngle
38 Записывает в Settings.Type значение static_cast<Chaos::EAerofoil>(Type)
39 Записывает в Settings.LiftMultiplier значение LiftMultiplier
40 Записывает в Settings.DragMultiplier значение DragMultiplier
41 Записывает в Settings.AnimationMagnitudeMultiplier значение AnimationMagnitudeMultiplier
43 Объявляет — Chaos::ISimulationModuleBase* Aerofoil = new Chaos::FAerofoilSimModule(Settings);
44 Вызывает Aerofoil->SetAnimationEnabled(bAnimationEnabled)
46 Возвращает Aerofoil
```

<a id="sym-222081"></a>

## UVehicleSimBaseComponent::SetTreeIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimBaseComponent.cpp, строка 7 · function

```
void UVehicleSimBaseComponent::SetTreeIndex(const int32 NewValue)
```

Выполняет присваивание TreeIndex из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в TreeIndex значение NewValue
```

<a id="sym-222082"></a>

## UVehicleSimChassisComponent::UVehicleSimChassisComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimChassisComponent.cpp, строка 9 · function

```
UVehicleSimChassisComponent::UVehicleSimChassisComponent()
```

AST · строки 9–17

```
11 Записывает в AreaMetresSquared значение 0.0f
12 Записывает в DragCoefficient значение 0.5f
13 Записывает в DensityOfMedium значение Chaos::RealWorldConsts::AirDensity()
14 Записывает в XAxisMultiplier значение 1.0f
15 Записывает в YAxisMultiplier значение 1.0f
16 Записывает в AngularDamping значение 0.0f
```

<a id="sym-222083"></a>

## UVehicleSimChassisComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimChassisComponent.cpp, строка 19 · function

```
Chaos::ISimulationModuleBase * UVehicleSimChassisComponent::CreateNewCoreModule() const
```

AST · строки 19–32

```
21 Объявляет — Chaos::FChassisSettings Settings;
22 Записывает в Settings.AreaMetresSquared значение AreaMetresSquared
23 Записывает в Settings.DragCoefficient значение DragCoefficient
24 Записывает в Settings.DensityOfMedium значение DensityOfMedium
25 Записывает в Settings.XAxisMultiplier значение XAxisMultiplier
26 Записывает в Settings.YAxisMultiplier значение YAxisMultiplier
27 Записывает в Settings.AngularDamping значение AngularDamping
29 Объявляет — Chaos::ISimulationModuleBase* Chassis = new Chaos::FChassisSimModule(Settings);
31 Возвращает Chassis
```

<a id="sym-222084"></a>

## UVehicleSimClutchComponent::UVehicleSimClutchComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimClutchComponent.cpp, строка 9 · function

```
UVehicleSimClutchComponent::UVehicleSimClutchComponent()
```

Выполняет присваивание ClutchStrength из 1.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–13

```
12 Записывает в ClutchStrength значение 1.0f
```

<a id="sym-222085"></a>

## UVehicleSimClutchComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimClutchComponent.cpp, строка 15 · function

```
Chaos::ISimulationModuleBase * UVehicleSimClutchComponent::CreateNewCoreModule() const
```

AST · строки 15–23

```
18 Объявляет — Chaos::FClutchSettings Settings;
20 Записывает в Settings.ClutchStrength значение ClutchStrength
21 Объявляет — Chaos::ISimulationModuleBase* Clutch = new Chaos::FClutchSimModule(Settings);
22 Возвращает Clutch
```

<a id="sym-222086"></a>

## UVehicleSimEngineComponent::UVehicleSimEngineComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimEngineComponent.cpp, строка 9 · function

```
UVehicleSimEngineComponent::UVehicleSimEngineComponent()
```

AST · строки 9–21

```
13 Вызывает TorqueCurve.GetRichCurve()->AddKey(0, 0.5f)
14 Вызывает TorqueCurve.GetRichCurve()->AddKey(0.5, 1.0f)
15 Вызывает TorqueCurve.GetRichCurve()->AddKey(1.0f, 0.75f)
16 Записывает в MaxTorque значение 200
17 Записывает в MaxRPM значение 5000
18 Записывает в EngineIdleRPM значение 1200
19 Записывает в EngineBrakeEffect значение 150.0f
20 Записывает в EngineInertia значение 1000.0f
```

<a id="sym-222087"></a>

## UVehicleSimEngineComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimEngineComponent.cpp, строка 23 · function

```
Chaos::ISimulationModuleBase * UVehicleSimEngineComponent::CreateNewCoreModule() const
```

AST · строки 23–46

```
26 Объявляет — Chaos::FEngineSettings Settings;
28 Записывает в Settings.MaxTorque значение Chaos::TorqueMToCm(MaxTorque)
30 Объявляет — float NumSamples = 20;
31 Цикл — for (float X = 0; X <= MaxRPM; X += (MaxRPM / NumSamples))
33   Объявляет — float MinVal = 0.f, MaxVal = 0.f;
34   Вызывает TorqueCurve.GetRichCurveConst()->GetValueRange(MinVal, MaxVal)
35   Объявляет — float Y = this->TorqueCurve.GetRichCurveConst()->Eval(X) / MaxVal;
36   Вызывает Settings.TorqueCurve.AddNormalized(Y)
39 Записывает в Settings.MaxRPM значение MaxRPM
40 Записывает в Settings.IdleRPM значение EngineIdleRPM
41 Записывает в Settings.EngineBrakeEffect значение EngineBrakeEffect
42 Записывает в Settings.EngineInertia значение EngineInertia
44 Объявляет — Chaos::ISimulationModuleBase* Engine = new Chaos::FEngineSimModule(Settings);
45 Возвращает Engine
```

<a id="sym-222088"></a>

## UVehicleSimEngineComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimEngineComponent.cpp, строка 48 · function

```
void UVehicleSimEngineComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-222089"></a>

## UVehicleSimSuspensionComponent::UVehicleSimSuspensionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimSuspensionComponent.cpp, строка 11 · function

```
UVehicleSimSuspensionComponent::UVehicleSimSuspensionComponent()
```

AST · строки 11–22

```
14 Записывает в SuspensionAxis значение FVector(0, 0, -1)
15 Записывает в SuspensionMaxRaise значение 5.0f
16 Записывает в SuspensionMaxDrop значение 5.0f
17 Записывает в SpringRate значение 100.0f
18 Записывает в SpringPreload значение 50.0f
19 Записывает в SpringDamping значение 0.9f
20 Записывает в SuspensionForceEffect значение 100.0f
21 Записывает в bAnimationEnabled значение true
```

<a id="sym-222090"></a>

## UVehicleSimSuspensionComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimSuspensionComponent.cpp, строка 24 · function

```
Chaos::ISimulationModuleBase * UVehicleSimSuspensionComponent::CreateNewCoreModule() const
```

AST · строки 24–43

```
27 Объявляет — FSuspensionSettings Settings;
29 Записывает в Settings.SuspensionAxis значение SuspensionAxis
30 Записывает в Settings.MaxRaise значение SuspensionMaxRaise
31 Записывает в Settings.MaxDrop значение SuspensionMaxDrop
32 Записывает в Settings.SpringRate значение Chaos::MToCm(SpringRate)
33 Записывает в Settings.SpringPreload значение Chaos::MToCm(SpringPreload)
34 Записывает в Settings.SpringDamping значение SpringDamping
35 Записывает в Settings.SuspensionForceEffect значение SuspensionForceEffect
39 Объявляет — Chaos::ISimulationModuleBase* Suspension = new FSuspensionSimModule(Settings);
40 Вызывает Suspension->SetAnimationEnabled(bAnimationEnabled)
41 Возвращает Suspension
```

<a id="sym-222091"></a>

## UVehicleSimThrusterComponent::UVehicleSimThrusterComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimThrusterComponent.cpp, строка 9 · function

```
UVehicleSimThrusterComponent::UVehicleSimThrusterComponent()
```

AST · строки 9–20

```
11 Записывает в MaxThrustForce значение 10000.0f
12 Записывает в ForceAxis значение FVector(1.0f, 0.0f, 0.0f)
13 Записывает в ForceOffset значение FVector::ZeroVector
14 Записывает в bSteeringEnabled значение false
15 Записывает в SteeringAxis значение FVector(0.0f, 0.0f, 1.0f)
16 Записывает в MaxSteeringAngle значение 0.0f
17 Записывает в SteeringForceEffect значение 0.5f
18 Записывает в BoostMultiplierEffect значение 2.0f
19 Записывает в bAnimationEnabled значение true
```

<a id="sym-222092"></a>

## UVehicleSimThrusterComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimThrusterComponent.cpp, строка 22 · function

```
Chaos::ISimulationModuleBase * UVehicleSimThrusterComponent::CreateNewCoreModule() const
```

AST · строки 22–39

```
24 Объявляет — Chaos::FThrusterSettings Settings;
26 Записывает в Settings.MaxThrustForce значение MaxThrustForce
27 Записывает в Settings.ForceAxis значение ForceAxis
28 Записывает в Settings.ForceOffset значение ForceOffset
29 Записывает в Settings.SteeringEnabled значение bSteeringEnabled
30 Записывает в Settings.SteeringAxis значение SteeringAxis
31 Записывает в Settings.MaxSteeringAngle значение MaxSteeringAngle
32 Записывает в Settings.SteeringForceEffect значение SteeringForceEffect
33 Записывает в Settings.BoostMultiplier значение BoostMultiplierEffect
35 Объявляет — Chaos::ISimulationModuleBase* Thruster = new Chaos::FThrusterSimModule(Settings);
36 Вызывает Thruster->SetAnimationEnabled(bAnimationEnabled)
38 Возвращает Thruster
```

<a id="sym-222093"></a>

## UVehicleSimTransmissionComponent::UVehicleSimTransmissionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimTransmissionComponent.cpp, строка 10 · function

```
UVehicleSimTransmissionComponent::UVehicleSimTransmissionComponent()
```

AST · строки 10–29

```
13 Вызывает ForwardRatios.Add(2.85f)
14 Вызывает ForwardRatios.Add(2.02f)
15 Вызывает ForwardRatios.Add(1.35f)
16 Вызывает ForwardRatios.Add(1.0f)
18 Вызывает ReverseRatios.Add(2.86f)
20 Записывает в FinalDriveRatio значение 3.08f
22 Записывает в ChangeUpRPM значение 4500
23 Записывает в ChangeDownRPM значение 1600
24 Записывает в GearChangeTime значение 0.5f
25 Записывает в GearHysteresisTime значение 2.0f
26 Записывает в TransmissionEfficiency значение 0.9f
27 Записывает в TransmissionType значение EModuleTransType::Automatic
28 Записывает в AutoReverse значение true
```

<a id="sym-222094"></a>

## UVehicleSimTransmissionComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimTransmissionComponent.cpp, строка 31 · function

```
Chaos::ISimulationModuleBase * UVehicleSimTransmissionComponent::CreateNewCoreModule() const
```

AST · строки 31–50

```
34 Объявляет — Chaos::FTransmissionSettings Settings;
36 Записывает в Settings.ForwardRatios значение ForwardRatios
37 Записывает в Settings.ReverseRatios значение ReverseRatios
38 Записывает в Settings.FinalDriveRatio значение FinalDriveRatio
39 Записывает в Settings.ChangeUpRPM значение ChangeUpRPM
40 Записывает в Settings.ChangeDownRPM значение ChangeDownRPM
41 Записывает в Settings.GearChangeTime значение GearChangeTime
42 Записывает в Settings.GearHysteresisTime значение GearHysteresisTime
43 Записывает в Settings.TransmissionEfficiency значение TransmissionEfficiency
44 Записывает в Settings.TransmissionType значение static_cast<Chaos::FTransmissionSettings::ETransType>(TransmissionType)
46 Записывает в Settings.AutoReverse значение AutoReverse
48 Объявляет — Chaos::ISimulationModuleBase* Transmission = new Chaos::FTransmissionSimModule(Settings);
49 Возвращает Transmission
```

<a id="sym-222095"></a>

## UVehicleSimTransmissionComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimTransmissionComponent.cpp, строка 52 · function

```
void UVehicleSimTransmissionComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

AST · строки 52–63

```
54 Если (OutputData)
56   Объявляет — const Chaos::FTransmissionOutputData* TransOutData = static_cast<const Chaos::FTransmissionOutputData*>(OutputData);
58   Перебор — for (const Chaos::FGearChangeEvent& Event : TransOutData->GearChangeEvents)
60     Вызывает OnGearChangeNativeEvent.Broadcast(TransOutData->ModuleGuid, Event.ChangedToGear)
```

<a id="sym-222096"></a>

## UVehicleSimWheelComponent::UVehicleSimWheelComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimWheelComponent.cpp, строка 10 · function

```
UVehicleSimWheelComponent::UVehicleSimWheelComponent()
```

AST · строки 10–32

```
13 Записывает в WheelRadius значение 30.0f
14 Записывает в WheelWidth значение 20.0f
15 Записывает в WheelInertia значение 10.0f
16 Записывает в FrictionMultiplier значение 2.0f
17 Записывает в CorneringStiffness значение 1000.0f
18 Записывает в SlipAngleLimit значение 8.0f
20 Записывает в MaxBrakeTorque значение 2000.0f
21 Записывает в bHandbrakeEnabled значение false
22 Записывает в HandbrakeTorque значение 2000.0f
23 Записывает в bSteeringEnabled значение false
24 Записывает в MaxSteeringAngle значение 35
26 Записывает в bABSEnabled значение true
27 Записывает в bTractionControlEnabled значение true
28 Записывает в AxisType значение EWheelAxisType::Y
29 Записывает в ReverseDirection значение false
30 Записывает в ForceOffset значение FVector::ZeroVector
31 Записывает в bAnimationEnabled значение true
```

<a id="sym-222097"></a>

## UVehicleSimWheelComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimWheelComponent.cpp, строка 34 · function

```
Chaos::ISimulationModuleBase * UVehicleSimWheelComponent::CreateNewCoreModule() const
```

AST · строки 34–60

```
37 Объявляет — Chaos::FWheelSettings Settings;
38 Записывает в Settings.Radius значение WheelRadius
39 Записывает в Settings.Width значение WheelWidth
40 Записывает в Settings.WheelInertia значение WheelInertia
41 Записывает в Settings.FrictionMultiplier значение FrictionMultiplier
42 Записывает в Settings.CorneringStiffness значение CorneringStiffness * 10000.0f
43 Записывает в Settings.SlipAngleLimit значение SlipAngleLimit
45 Записывает в Settings.MaxBrakeTorque значение Chaos::TorqueMToCm(MaxBrakeTorque)
46 Записывает в Settings.HandbrakeEnabled значение bHandbrakeEnabled
47 Записывает в Settings.HandbrakeTorque значение Chaos::TorqueMToCm(HandbrakeTorque)
48 Записывает в Settings.SteeringEnabled значение bSteeringEnabled
49 Записывает в Settings.MaxSteeringAngle значение bSteeringEnabled ? MaxSteeringAngle : 0.0f
50 Записывает в Settings.ABSEnabled значение bABSEnabled
51 Записывает в Settings.TractionControlEnabled значение bTractionControlEnabled
52 Записывает в Settings.Axis значение (Chaos::EWheelAxis)(AxisType)
53 Записывает в Settings.ReverseDirection значение ReverseDirection
54 Записывает в Settings.ForceOffset значение ForceOffset
56 Объявляет — Chaos::ISimulationModuleBase* Wheel = new Chaos::FWheelSimModule(Settings);
57 Вызывает Wheel->SetAnimationEnabled(bAnimationEnabled)
59 Возвращает Wheel
```

<a id="sym-222098"></a>

## UVehicleSimWheelComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/VehicleSimWheelComponent.cpp, строка 62 · function

```
void UVehicleSimWheelComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

AST · строки 62–73

```
64 Если (OutputData)
66   Объявляет — const Chaos::FWheelOutputData* WheelOutData = static_cast<const Chaos::FWheelOutputData*>(OutputData);
68   Перебор — for (const Chaos::FWheelTouchChangeEvent& Event : WheelOutData->WheelTouchEvents)
70     Вызывает OnWheelTouchChangeNativeEvent.Broadcast(WheelOutData->ModuleGuid, Event.bIsInContact)
```

<a id="sym-222099"></a>

## FAnimNode_ModularVehicleController::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 21 · prototype

```
FAnimNode_ModularVehicleController::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-222100"></a>

## FAnimNode_ModularVehicleController::GatherDebugData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 26 · prototype

```
UE_API void FAnimNode_ModularVehicleController::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221860)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-222101"></a>

## FAnimNode_ModularVehicleController::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 30 · prototype

```
UE_API void FAnimNode_ModularVehicleController::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0222.md#sym-221861)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-222102"></a>

## FAnimNode_ModularVehicleController::IsValidToEvaluate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 31 · prototype

```
UE_API bool FAnimNode_ModularVehicleController::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0222.md#sym-221862)

<a id="sym-222103"></a>

## FAnimNode_ModularVehicleController::Initialize_AnyThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 32 · prototype

```
UE_API void FAnimNode_ModularVehicleController::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0222.md#sym-221865)

<a id="sym-222104"></a>

## FAnimNode_ModularVehicleController::InitializeBoneReferences

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/AnimNode_ModularVehicleController.h, строка 37 · prototype

```
UE_API void FAnimNode_ModularVehicleController::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0222.md#sym-221863)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-222105"></a>

## IChaosModularVehicleEnginePlugin::Get

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.h, строка 24 · function

```
IChaosModularVehicleEnginePlugin & IChaosModularVehicleEnginePlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IChaosModularVehicleEnginePlugin >( "ChaosModularVehicleEngine" )
```

<a id="sym-222106"></a>

## IChaosModularVehicleEnginePlugin::IsAvailable

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.h, строка 34 · function

```
bool IChaosModularVehicleEnginePlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosModularVehicleEngine" )
```

<a id="sym-222107"></a>

## IChaosModularVehicleEnginePlugin::PhysSceneInit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.h, строка 41 · prototype

```
void IChaosModularVehicleEnginePlugin::PhysSceneInit(FPhysScene * PhysScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-222108"></a>

## IChaosModularVehicleEnginePlugin::PhysSceneTerm

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.h, строка 42 · prototype

```
void IChaosModularVehicleEnginePlugin::PhysSceneTerm(FPhysScene * PhysScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-222109"></a>

## FSimModuleOutputRecord::ConsumeOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 28 · prototype

```
void FSimModuleOutputRecord::ConsumeOutput(Chaos::TSimCallbackOutputHandle<FChaosSimModuleManagerAsyncOutput> && Output)
```

[Разбор связанной реализации](symbols-0222.md#sym-221887)

Комментарий исходника

```
Consumes an async output. Assumes the output is dated later than previously consumed outputs.
Uses move semantics, and will replace the oldest stored output.
```

<a id="sym-222110"></a>

## FSimModuleOutputRecord::GetPreviousOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 31 · prototype

```
const FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetPreviousOutput() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221890)

Комментарий исходника

```
Returns the oldest stored output
```

<a id="sym-222111"></a>

## FSimModuleOutputRecord::GetPreviousOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 32 · prototype

```
FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetPreviousOutput()
```

[Разбор связанной реализации](symbols-0222.md#sym-221888)

<a id="sym-222112"></a>

## FSimModuleOutputRecord::GetNextOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 35 · prototype

```
const FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetNextOutput() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221891)

Комментарий исходника

```
Returns the most recent stored output
```

<a id="sym-222113"></a>

## FSimModuleOutputRecord::GetNextOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 36 · prototype

```
FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetNextOutput()
```

[Разбор связанной реализации](symbols-0222.md#sym-221889)

<a id="sym-222114"></a>

## FSimModuleOutputRecord::GetLatestOutputStartTime

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 39 · prototype

```
double FSimModuleOutputRecord::GetLatestOutputStartTime() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221892)

Комментарий исходника

```
Returns the start time (InternalTime) of the most recent output
```

<a id="sym-222115"></a>

## FSimModuleOutputRecord::GetInterpolationFactor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 42 · prototype

```
double FSimModuleOutputRecord::GetInterpolationFactor(double AtInternalTime) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221893)

Комментарий исходника

```
Returns the interpolation factor
```

<a id="sym-222116"></a>

## FSimModuleOutputRecord::Clear

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 45 · prototype

```
void FSimModuleOutputRecord::Clear()
```

[Разбор связанной реализации](symbols-0222.md#sym-221894)

Комментарий исходника

```
Clears (and deletes) stored outputs
```

<a id="sym-222117"></a>

## FChaosSimModuleManager::FChaosSimModuleManager

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 60 · prototype

```
UE_API FChaosSimModuleManager::FChaosSimModuleManager(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-0222.md#sym-221870)

<a id="sym-222118"></a>

## FChaosSimModuleManager::~FChaosSimModuleManager

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 61 · prototype

```
UE_API FChaosSimModuleManager::~FChaosSimModuleManager()
```

[Разбор связанной реализации](symbols-0222.md#sym-221871)

<a id="sym-222119"></a>

## FChaosSimModuleManager::OnPostWorldInitialization

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 63 · prototype

```
UE_API void FChaosSimModuleManager::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0222.md#sym-221872)

<a id="sym-222120"></a>

## FChaosSimModuleManager::OnWorldCleanup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 64 · prototype

```
UE_API void FChaosSimModuleManager::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0222.md#sym-221873)

<a id="sym-222121"></a>

## FChaosSimModuleManager::OnShowDebugInfo

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 65 · prototype

```
UE_API void FChaosSimModuleManager::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0222.md#sym-221874)

<a id="sym-222122"></a>

## FChaosSimModuleManager::GetScene

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 68 · function

```
FPhysScene_Chaos & FChaosSimModuleManager::GetScene() const
```

Границы Ctags · строки 68–68

```
68 Возвращает Scene
```

<a id="sym-222123"></a>

## FChaosSimModuleManager::AddVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 73 · prototype

```
UE_API void FChaosSimModuleManager::AddVehicle(TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle)
```

[Разбор связанной реализации](symbols-0222.md#sym-221881)

Комментарий исходника

```
Register a Physics vehicle for processing
```

<a id="sym-222124"></a>

## FChaosSimModuleManager::RemoveVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 78 · prototype

```
UE_API void FChaosSimModuleManager::RemoveVehicle(TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle)
```

[Разбор связанной реализации](symbols-0222.md#sym-221882)

Комментарий исходника

```
Unregister a Physics vehicle from processing
```

<a id="sym-222125"></a>

## FChaosSimModuleManager::ScenePreTick

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 83 · prototype

```
UE_API void FChaosSimModuleManager::ScenePreTick(FPhysScene * PhysScene,float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221883)

Комментарий исходника

```
Update vehicle tuning and other state such as input
```

<a id="sym-222126"></a>

## FChaosSimModuleManager::DetachFromPhysScene

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 86 · prototype

```
UE_API void FChaosSimModuleManager::DetachFromPhysScene(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-0222.md#sym-221875)

Комментарий исходника

```
Detach this vehicle manager from a FPhysScene (remove delegates, remove from map etc)
```

<a id="sym-222127"></a>

## FChaosSimModuleManager::Update

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 89 · prototype

```
UE_API void FChaosSimModuleManager::Update(FPhysScene * PhysScene,float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221884)

Комментарий исходника

```
Update simulation of registered vehicles
```

<a id="sym-222128"></a>

## FChaosSimModuleManager::PostUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 92 · prototype

```
UE_API void FChaosSimModuleManager::PostUpdate(FChaosScene * PhysScene)
```

[Разбор связанной реализации](symbols-0222.md#sym-221885)

Комментарий исходника

```
Post update step
```

<a id="sym-222129"></a>

## FChaosSimModuleManager::OnNetDriverCreated

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 94 · prototype

```
UE_API void FChaosSimModuleManager::OnNetDriverCreated(UWorld * InWorld,UNetDriver * InNetDriver)
```

[Разбор связанной реализации](symbols-0222.md#sym-221876)

<a id="sym-222130"></a>

## FChaosSimModuleManager::RegisterNetTokenDataStores

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 95 · prototype

```
UE_API void FChaosSimModuleManager::RegisterNetTokenDataStores(UNetDriver * InNetDriver)
```

[Разбор связанной реализации](symbols-0222.md#sym-221877)

<a id="sym-222131"></a>

## FChaosSimModuleManager::InjectInputs_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 98 · prototype

```
UE_API void FChaosSimModuleManager::InjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

[Разбор связанной реализации](symbols-0222.md#sym-221886)

Комментарий исходника

```
Called on GT but before Physics thread runs - PT tick rate
```

<a id="sym-222132"></a>

## FChaosSimModuleManager::ParallelUpdateVehicles

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 100 · prototype

```
UE_API void FChaosSimModuleManager::ParallelUpdateVehicles()
```

[Разбор связанной реализации](symbols-0222.md#sym-221895)

<a id="sym-222133"></a>

## FChaosSimModuleManager::GetManagerFromScene

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 103 · prototype

```
UE_API FChaosSimModuleManager * FChaosSimModuleManager::GetManagerFromScene(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-0222.md#sym-221880)

Комментарий исходника

```
Find a vehicle manager from an FPhysScene
```

<a id="sym-222134"></a>

## FChaosSimModuleManager::RegisterCallbacks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 106 · prototype

```
UE_API void FChaosSimModuleManager::RegisterCallbacks(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0222.md#sym-221878)

<a id="sym-222135"></a>

## FChaosSimModuleManager::UnregisterCallbacks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManager.h, строка 107 · prototype

```
UE_API void FChaosSimModuleManager::UnregisterCallbacks()
```

[Разбор связанной реализации](symbols-0222.md#sym-221879)

<a id="sym-222136"></a>

## FModularVehicleInputs::FModularVehicleInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 54 · function

```
GENERATED_USTRUCT_BODY () FModularVehicleInputs::FModularVehicleInputs()
```

AST · строки 54–58

```
55 Инициализирует — : Reverse(false) , KeepAwake(false)
57 Пустое тело функции.
```

<a id="sym-222137"></a>

## FNetworkModularVehicleInputs::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 77 · prototype

```
FNetworkModularVehicleInputs::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-222138"></a>

## FNetworkModularVehicleInputs::ApplyData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 84 · prototype

```
UE_API void FNetworkModularVehicleInputs::ApplyData(UActorComponent * NetworkComponent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221908)

Комментарий исходника

```
Apply the data onto the network physics component
```

<a id="sym-222139"></a>

## FNetworkModularVehicleInputs::BuildData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 87 · prototype

```
UE_API void FNetworkModularVehicleInputs::BuildData(const UActorComponent * NetworkComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221909)

Комментарий исходника

```
Build the data from the network physics component
```

<a id="sym-222140"></a>

## FNetworkModularVehicleInputs::NetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 90 · prototype

```
UE_API bool FNetworkModularVehicleInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0222.md#sym-221907)

Комментарий исходника

```
Serialize data function that will be used to transfer the struct across the network
```

<a id="sym-222141"></a>

## FNetworkModularVehicleInputs::InterpolateData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 93 · prototype

```
UE_API void FNetworkModularVehicleInputs::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221910)

Комментарий исходника

```
Interpolate the data in between two inputs
```

<a id="sym-222142"></a>

## FNetworkModularVehicleInputs::MergeData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 96 · prototype

```
UE_API void FNetworkModularVehicleInputs::MergeData(const FNetworkPhysicsData & FromData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221911)

Комментарий исходника

```
Merge data when multiple inputs happen an same simulation tick
```

<a id="sym-222143"></a>

## FNetworkModularVehicleInputs::DecayData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 99 · prototype

```
UE_API void FNetworkModularVehicleInputs::DecayData(float DecayAmount)
```

[Разбор связанной реализации](symbols-0222.md#sym-221912)

Комментарий исходника

```
Decay data during resimulation by DecayAmount which increases over resimulation frames from 0.0 -> 1.0 when the input is being reused
```

<a id="sym-222144"></a>

## FNetworkModularVehicleStateNetTokenData::GetUniqueKey

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 124 · prototype

```
UE_API uint64 FNetworkModularVehicleStateNetTokenData::GetUniqueKey() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221913)

<a id="sym-222145"></a>

## FNetworkModularVehicleStateNetTokenData::Init

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 125 · prototype

```
UE_API void FNetworkModularVehicleStateNetTokenData::Init(const Chaos::FModuleNetDataArray & ModuleData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221914)

<a id="sym-222146"></a>

## FNetworkModularVehicleStates::ApplyData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 139 · prototype

```
UE_API void FNetworkModularVehicleStates::ApplyData(UActorComponent * NetworkComponent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221918)

Комментарий исходника

```
Apply the data onto the network physics component
```

<a id="sym-222147"></a>

## FNetworkModularVehicleStates::BuildData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 142 · prototype

```
UE_API void FNetworkModularVehicleStates::BuildData(const UActorComponent * NetworkComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221919)

Комментарий исходника

```
Build the data from the network physics component
```

<a id="sym-222148"></a>

## FNetworkModularVehicleStates::NetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 145 · prototype

```
UE_API bool FNetworkModularVehicleStates::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0222.md#sym-221915)

Комментарий исходника

```
Serialize data function that will be used to transfer the struct across the network
```

<a id="sym-222149"></a>

## FNetworkModularVehicleStates::DeltaNetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 146 · prototype

```
UE_API bool FNetworkModularVehicleStates::DeltaNetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0222.md#sym-221916)

<a id="sym-222150"></a>

## FNetworkModularVehicleStates::InterpolateData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 149 · prototype

```
UE_API void FNetworkModularVehicleStates::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221920)

Комментарий исходника

```
Interpolate the data in between two states
```

<a id="sym-222151"></a>

## FPhysicsVehicleOutput::FPhysicsVehicleOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 166 · function

```
FPhysicsVehicleOutput::FPhysicsVehicleOutput()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-222152"></a>

## FPhysicsVehicleOutput::~FPhysicsVehicleOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 170 · function

```
FPhysicsVehicleOutput::~FPhysicsVehicleOutput()
```

Передаёт управление Clean без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает Clean()
```

<a id="sym-222153"></a>

## FPhysicsVehicleOutput::Clean

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 175 · function

```
void FPhysicsVehicleOutput::Clean()
```

AST · строки 175–185

```
177 Перебор — for (Chaos::FSimOutputData* Data : SimTreeOutputData)
179   Если (Data)
181     Операция — delete Data
184 Вызывает SimTreeOutputData.Empty()
```

<a id="sym-222154"></a>

## FPhysicsVehicleOutput::GetOutputData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 187 · function

```
const Chaos::FSimOutputData * FPhysicsVehicleOutput::GetOutputData(int InModuleGuid)
```

AST · строки 187–205

```
189 Если (!SimTreeOutputData.IsEmpty())
191   Объявляет — int NumItems = SimTreeOutputData.Num();
192   Цикл — for (int I = 0; I < NumItems; I++)
194     Если (SimTreeOutputData[I])
196       Если (InModuleGuid == SimTreeOutputData[I]->ModuleGuid)
198         Возвращает SimTreeOutputData[I]
204 Возвращает nullptr
```

<a id="sym-222155"></a>

## FPhysicsModularVehicleInputs::FPhysicsModularVehicleInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 238 · function

```
FPhysicsModularVehicleInputs::FPhysicsModularVehicleInputs()
```

AST · строки 238–245

```
239 Инициализирует — : CollisionChannel(ECollisionChannel::ECC_WorldDynamic) , TraceParams() , TraceCollisionResponse() , TraceType(ETraceType::Raycast) , CurrentTimeDilation(1.0f)
244 Пустое тело функции.
```

<a id="sym-222156"></a>

## FModularVehicleAsyncInput::FModularVehicleAsyncInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 260 · function

```
FModularVehicleAsyncInput::FModularVehicleAsyncInput(EChaosAsyncVehicleDataType InType=EChaosAsyncVehicleDataType::AsyncInvalid)
```

AST · строки 260–265

```
261 Инициализирует — : Type(InType) , Vehicle(nullptr)
264 Записывает в Proxy значение nullptr
```

<a id="sym-222157"></a>

## FModularVehicleAsyncInput::~FModularVehicleAsyncInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 267 · prototype

```
FModularVehicleAsyncInput::~FModularVehicleAsyncInput()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222158"></a>

## FModularVehicleAsyncInput::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 272 · prototype

```
UE_API TUniquePtr<struct FModularVehicleAsyncOutput> FModularVehicleAsyncInput::Simulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,bool & bWakeOut) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221903)

Комментарий исходника

```
Vehicle simulation running on the Physics Thread
```

<a id="sym-222159"></a>

## FModularVehicleAsyncInput::OnContactModification

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 274 · prototype

```
UE_API void FModularVehicleAsyncInput::OnContactModification(Chaos::FCollisionContactModifier & Modifier) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221904)

<a id="sym-222160"></a>

## FModularVehicleAsyncInput::ApplyDeferredForces

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 275 · prototype

```
UE_API void FModularVehicleAsyncInput::ApplyDeferredForces() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221905)

<a id="sym-222161"></a>

## FModularVehicleAsyncInput::ProcessInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 276 · prototype

```
UE_API void FModularVehicleAsyncInput::ProcessInputs()
```

[Разбор связанной реализации](symbols-0222.md#sym-221906)

<a id="sym-222162"></a>

## FModularVehicleAsyncInput::SetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 278 · function

```
void FModularVehicleAsyncInput::SetVehicle(UModularVehicleBaseComponent * VehicleIn)
```

Выполняет присваивание Vehicle из VehicleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в Vehicle значение VehicleIn
```

<a id="sym-222163"></a>

## FModularVehicleAsyncInput::GetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 279 · function

```
UModularVehicleBaseComponent * FModularVehicleAsyncInput::GetVehicle() const
```

AST · строки 279–279

```
279 Возвращает Vehicle
```

<a id="sym-222164"></a>

## FChaosSimModuleManagerAsyncInput::Reset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 300 · function

```
void FChaosSimModuleManagerAsyncInput::Reset()
```

AST · строки 300–304

```
302 Вызывает VehicleInputs.Reset()
303 Вызывает World.Reset()
```

<a id="sym-222165"></a>

## FModularVehicleAsyncOutput::FModularVehicleAsyncOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 317 · function

```
FModularVehicleAsyncOutput::FModularVehicleAsyncOutput(EChaosAsyncVehicleDataType InType=EChaosAsyncVehicleDataType::AsyncInvalid)
```

AST · строки 317–321

```
318 Инициализирует — : Type(InType) , bValid(false) , Vehicle(nullptr)
321 Пустое тело функции.
```

<a id="sym-222166"></a>

## FModularVehicleAsyncOutput::~FModularVehicleAsyncOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 323 · function

```
FModularVehicleAsyncOutput::~FModularVehicleAsyncOutput()
```

Передаёт управление VehicleSimOutput.Clean без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает VehicleSimOutput.Clean()
```

<a id="sym-222167"></a>

## FChaosSimModuleManagerAsyncOutput::Reset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 338 · function

```
void FChaosSimModuleManagerAsyncOutput::Reset()
```

Передаёт управление VehicleOutputs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает VehicleOutputs.Reset()
```

<a id="sym-222168"></a>

## FChaosSimModuleManagerAsyncCallback::GetFNameForStatId

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 351 · prototype

```
UE_API FName FChaosSimModuleManagerAsyncCallback::GetFNameForStatId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-222169"></a>

## FChaosSimModuleManagerAsyncCallback::ProcessInputs_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 353 · prototype

```
UE_API void FChaosSimModuleManagerAsyncCallback::ProcessInputs_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-0222.md#sym-221898)

<a id="sym-222170"></a>

## FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 354 · prototype

```
UE_API void FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-0222.md#sym-221899)

<a id="sym-222171"></a>

## FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.h, строка 355 · prototype

```
UE_API void FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal(Chaos::FCollisionContactModifier & Modifications)
```

[Разбор связанной реализации](symbols-0222.md#sym-221901)

<a id="sym-222172"></a>

## UClusterUnionVehicleComponent::UClusterUnionVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ClusterUnionVehicleComponent.h, строка 17 · prototype

```
UClusterUnionVehicleComponent::UClusterUnionVehicleComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0222.md#sym-221921)

<a id="sym-222173"></a>

## UClusterUnionVehicleComponent::HasAnySockets

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ClusterUnionVehicleComponent.h, строка 20 · prototype

```
bool UClusterUnionVehicleComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221922)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-222174"></a>

## UClusterUnionVehicleComponent::DoesSocketExist

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ClusterUnionVehicleComponent.h, строка 21 · prototype

```
bool UClusterUnionVehicleComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221923)

<a id="sym-222175"></a>

## UClusterUnionVehicleComponent::GetSocketTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ClusterUnionVehicleComponent.h, строка 22 · prototype

```
FTransform UClusterUnionVehicleComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221924)

<a id="sym-222176"></a>

## UClusterUnionVehicleComponent::QuerySupportedSockets

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ClusterUnionVehicleComponent.h, строка 23 · prototype

```
void UClusterUnionVehicleComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221925)

<a id="sym-222177"></a>

## UInputModifier_ModularVehicleSmooth::ModifyRaw_Implementation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputModifier_ModularVehicleSmooth.h, строка 32 · prototype

```
UE_API FInputActionValue UInputModifier_ModularVehicleSmooth::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221926)

<a id="sym-222178"></a>

## UVehicleDefaultInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 19 · prototype

```
UE_API void UVehicleDefaultInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-0222.md#sym-221927)

Комментарий исходника

```
initialize the input buffer container
```

<a id="sym-222179"></a>

## UVehicleDefaultInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 22 · prototype

```
UE_API void UVehicleDefaultInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221928)

Комментарий исходника

```
capture input at game thread frequency
```

<a id="sym-222180"></a>

## UVehicleDefaultInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 25 · prototype

```
UE_API void UVehicleDefaultInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

[Разбор связанной реализации](symbols-0222.md#sym-221929)

Комментарий исходника

```
produce input for PT simulation at PT frequency
```

<a id="sym-222181"></a>

## UVehiclePlaybackInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 40 · prototype

```
UE_API void UVehiclePlaybackInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-0222.md#sym-221930)

Комментарий исходника

```
initialize the input buffer containers
```

<a id="sym-222182"></a>

## UVehiclePlaybackInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 43 · prototype

```
UE_API void UVehiclePlaybackInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221931)

Комментарий исходника

```
capture input at game thread frequency
```

<a id="sym-222183"></a>

## UVehiclePlaybackInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 46 · prototype

```
UE_API void UVehiclePlaybackInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

[Разбор связанной реализации](symbols-0222.md#sym-221932)

Комментарий исходника

```
produce input for PT simulation at PT frequency
```

<a id="sym-222184"></a>

## UVehiclePlaybackInputProducer::GetTestInputBuffer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 49 · function

```
TArray<FModuleInputContainer> * UVehiclePlaybackInputProducer::GetTestInputBuffer()
```

Применяет унарный оператор & к PlaybackBuffer и возвращает результат.

AST · строки 49–49

```
49 Возвращает &PlaybackBuffer
```

<a id="sym-222185"></a>

## UVehiclePlaybackInputProducer::IsLoopingTestInputBuffer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 52 · function

```
bool UVehiclePlaybackInputProducer::IsLoopingTestInputBuffer()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-222186"></a>

## UVehicleRandomInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 69 · prototype

```
UE_API void UVehicleRandomInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-0222.md#sym-221933)

Комментарий исходника

```
initialize the input buffer containers
```

<a id="sym-222187"></a>

## UVehicleRandomInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 72 · prototype

```
UE_API void UVehicleRandomInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221934)

Комментарий исходника

```
capture input at game thread frequency
```

<a id="sym-222188"></a>

## UVehicleRandomInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/InputProducer.h, строка 75 · prototype

```
UE_API void UVehicleRandomInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

[Разбор связанной реализации](symbols-0222.md#sym-221935)

Комментарий исходника

```
produce input for PT simulation at PT frequency
```

<a id="sym-222189"></a>

## FModularVehicleAnimationInstanceProxy::FModularVehicleAnimationInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 29 · function

```
FModularVehicleAnimationInstanceProxy::FModularVehicleAnimationInstanceProxy()
```

AST · строки 29–32

```
30 Инициализирует — : FAnimInstanceProxy()
31 Пустое тело функции.
```

<a id="sym-222190"></a>

## FModularVehicleAnimationInstanceProxy::FModularVehicleAnimationInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 34 · function

```
FModularVehicleAnimationInstanceProxy::FModularVehicleAnimationInstanceProxy(UAnimInstance * Instance)
```

AST · строки 34–37

```
35 Инициализирует — : FAnimInstanceProxy(Instance)
36 Пустое тело функции.
```

<a id="sym-222191"></a>

## FModularVehicleAnimationInstanceProxy::SetModularVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 41 · prototype

```
UE_API void FModularVehicleAnimationInstanceProxy::SetModularVehicleComponent(const UModularVehicleBaseComponent * InWheeledVehicleComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221941)

<a id="sym-222192"></a>

## FModularVehicleAnimationInstanceProxy::PreUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 44 · prototype

```
UE_API void FModularVehicleAnimationInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0222.md#sym-221942)

Комментарий исходника

```
FAnimInstanceProxy interface begin
```

<a id="sym-222193"></a>

## FModularVehicleAnimationInstanceProxy::GetModuleAnimData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 47 · function

```
const TArray<FModuleAnimationData> & FModularVehicleAnimationInstanceProxy::GetModuleAnimData() const
```

Границы Ctags · строки 47–50

```
49 Возвращает ModuleInstances
```

<a id="sym-222194"></a>

## UModularVehicleAnimationInstance::GetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 63 · prototype

```
UE_API class AModularVehicleClusterPawn * UModularVehicleAnimationInstance::GetVehicle()
```

[Разбор связанной реализации](symbols-0222.md#sym-221937)

Комментарий исходника

```
Makes a montage jump to the end of a named section.
```

<a id="sym-222195"></a>

## UModularVehicleAnimationInstance::SetModularVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 69 · function

```
void UModularVehicleAnimationInstance::SetModularVehicleComponent(const UModularVehicleBaseComponent * InWheeledVehicleComponent)
```

AST · строки 69–73

```
71 Записывает в ModularVehicleComponent значение InWheeledVehicleComponent
72 Вызывает AnimInstanceProxy.SetModularVehicleComponent(InWheeledVehicleComponent)
```

<a id="sym-222196"></a>

## UModularVehicleAnimationInstance::GetModularVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 75 · function

```
const UModularVehicleBaseComponent * UModularVehicleAnimationInstance::GetModularVehicleComponent() const
```

AST · строки 75–78

```
77 Возвращает ModularVehicleComponent
```

<a id="sym-222197"></a>

## UModularVehicleAnimationInstance::NativeInitializeAnimation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 82 · prototype

```
UE_API void UModularVehicleAnimationInstance::NativeInitializeAnimation()
```

[Разбор связанной реализации](symbols-0222.md#sym-221938)

Комментарий исходника

```
UAnimInstance interface begin
```

<a id="sym-222198"></a>

## UModularVehicleAnimationInstance::CreateAnimInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 83 · prototype

```
UE_API FAnimInstanceProxy * UModularVehicleAnimationInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0222.md#sym-221939)

<a id="sym-222199"></a>

## UModularVehicleAnimationInstance::DestroyAnimInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAnimationInstance.h, строка 84 · prototype

```
UE_API void UModularVehicleAnimationInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

[Разбор связанной реализации](symbols-0222.md#sym-221940)

<a id="sym-222200"></a>

## FModularVehicleAssetEdit::FModularVehicleAssetEdit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 29 · prototype

```
UE_API FModularVehicleAssetEdit::FModularVehicleAssetEdit(UModularVehicleAsset * InAsset)
```

[Разбор связанной реализации](symbols-0222.md#sym-221944)

Комментарий исходника

```
@param UModularVehicleAsset	The FAsset to edit
```

<a id="sym-222201"></a>

## FModularVehicleAssetEdit::~FModularVehicleAssetEdit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 30 · prototype

```
UE_API FModularVehicleAssetEdit::~FModularVehicleAssetEdit()
```

[Разбор связанной реализации](symbols-0222.md#sym-221945)

<a id="sym-222202"></a>

## FModularVehicleAssetEdit::GetAsset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 32 · prototype

```
UE_API UModularVehicleAsset * FModularVehicleAssetEdit::GetAsset()
```

[Разбор связанной реализации](symbols-0222.md#sym-221946)

<a id="sym-222203"></a>

## UModularVehicleAsset::UModularVehicleAsset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 52 · prototype

```
UE_API UModularVehicleAsset::UModularVehicleAsset(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221947)

<a id="sym-222204"></a>

## UModularVehicleAsset::EditRestCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 53 · function

```
FModularVehicleAssetEdit UModularVehicleAsset::EditRestCollection()
```

Возвращает результат FModularVehicleAssetEdit с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FModularVehicleAssetEdit(this)
```

<a id="sym-222205"></a>

## UModularVehicleAsset::Serialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleAsset.h, строка 55 · prototype

```
UE_API void UModularVehicleAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0222.md#sym-221948)

<a id="sym-222206"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogModularBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-222207"></a>

## FModularReplicatedState::FModularReplicatedState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 50 · function

```
GENERATED_USTRUCT_BODY () FModularReplicatedState::FModularReplicatedState()
```

AST · строки 50–52

```
50 Инициализирует — : FModularVehicleInputs()
51 Пустое тело функции.
```

<a id="sym-222208"></a>

## FConstructionData::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 60 · prototype

```
FConstructionData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-222209"></a>

## FModuleAnimationSetup::FModuleAnimationSetup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 75 · function

```
GENERATED_USTRUCT_BODY () FModuleAnimationSetup::FModuleAnimationSetup(FName BoneNameIn,int TransformIndexIn,int GuidIn=INDEX_NONE)
```

AST · строки 75–86

```
76 Инициализирует — : BoneName(BoneNameIn) , RotOffset(FRotator::ZeroRotator) , LocOffset(FVector::ZeroVector) , CombinedRotation(FQuat::Identity) , AnimFlags(0) , TransformIndex(TransformIndexIn) , ModuleGUID(GuidIn) , InitialRotOffset(FQuat::Identity) , InitialLocOffset(FVector::ZeroVector)
85 Пустое тело функции.
```

<a id="sym-222210"></a>

## FModuleAnimationSetup::FModuleAnimationSetup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 88 · function

```
FModuleAnimationSetup::FModuleAnimationSetup()
```

AST · строки 88–99

```
89 Инициализирует — : BoneName(NAME_None) , RotOffset(FRotator::ZeroRotator) , LocOffset(FVector::ZeroVector) , CombinedRotation(FQuat::Identity) , AnimFlags(0) , TransformIndex(INDEX_NONE) , ModuleGUID(INDEX_NONE) , InitialRotOffset(FQuat::Identity) , InitialLocOffset(FVector::ZeroVector)
98 Пустое тело функции.
```

<a id="sym-222211"></a>

## UModularVehicleBaseComponent::~UModularVehicleBaseComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 119 · prototype

```
UE_API UModularVehicleBaseComponent::~UModularVehicleBaseComponent()
```

[Разбор связанной реализации](symbols-0222.md#sym-221951)

<a id="sym-222212"></a>

## UModularVehicleBaseComponent::GetPlayerController

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 135 · prototype

```
UE_API APlayerController * UModularVehicleBaseComponent::GetPlayerController() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221952)

<a id="sym-222213"></a>

## UModularVehicleBaseComponent::IsLocallyControlled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 136 · prototype

```
UE_API bool UModularVehicleBaseComponent::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221953)

<a id="sym-222214"></a>

## UModularVehicleBaseComponent::SetTreeProcessingOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 137 · function

```
void UModularVehicleBaseComponent::SetTreeProcessingOrder(ESimTreeProcessingOrder TreeProcessingOrderIn)
```

Выполняет присваивание TreeProcessingOrder из TreeProcessingOrderIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в TreeProcessingOrder значение TreeProcessingOrderIn
```

<a id="sym-222215"></a>

## UModularVehicleBaseComponent::GetTreeProcessingOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 138 · function

```
ESimTreeProcessingOrder UModularVehicleBaseComponent::GetTreeProcessingOrder()
```

AST · строки 138–138

```
138 Возвращает TreeProcessingOrder
```

<a id="sym-222216"></a>

## UModularVehicleBaseComponent::GetLifetimeReplicatedProps

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 140 · prototype

```
UE_API void UModularVehicleBaseComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222030)

<a id="sym-222217"></a>

## UModularVehicleBaseComponent::ShouldCreatePhysicsState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 142 · function

```
bool UModularVehicleBaseComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-222218"></a>

## UModularVehicleBaseComponent::OnCreatePhysicsState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 143 · prototype

```
UE_API void UModularVehicleBaseComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0222.md#sym-221955)

<a id="sym-222219"></a>

## UModularVehicleBaseComponent::OnDestroyPhysicsState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 144 · prototype

```
UE_API void UModularVehicleBaseComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0222.md#sym-221956)

<a id="sym-222220"></a>

## UModularVehicleBaseComponent::SetClusterComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 145 · prototype

```
UE_API void UModularVehicleBaseComponent::SetClusterComponent(UClusterUnionComponent * InPhysicalComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221983)

<a id="sym-222221"></a>

## UModularVehicleBaseComponent::BeginPlay

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 147 · prototype

```
UE_API void UModularVehicleBaseComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0222.md#sym-221967)

<a id="sym-222222"></a>

## UModularVehicleBaseComponent::TickComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 148 · prototype

```
UE_API void UModularVehicleBaseComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221969)

<a id="sym-222223"></a>

## UModularVehicleBaseComponent::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 150 · prototype

```
UE_API void UModularVehicleBaseComponent::ProduceInput(int32 PhysicsStep,int32 NumSteps,FModularVehicleAsyncInput * AsyncInput)
```

[Разбор связанной реализации](symbols-0222.md#sym-221954)

<a id="sym-222224"></a>

## UModularVehicleBaseComponent::CreateAssociatedSimComponents

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 153 · prototype

```
UE_API void UModularVehicleBaseComponent::CreateAssociatedSimComponents(USceneComponent * ParentComponent,USceneComponent * AttachedComponent,int ParentIndex,int TransformIndex,Chaos::FSimTreeUpdates & TreeUpdatesOut)
```

[Разбор связанной реализации](symbols-0222.md#sym-221959)

Комментарий исходника

```
Create sim components hierarchy from parent component - used by original cluster code union path
```

<a id="sym-222225"></a>

## UModularVehicleBaseComponent::CreateIndependentSimComponents

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 156 · prototype

```
UE_API void UModularVehicleBaseComponent::CreateIndependentSimComponents(USceneComponent * RootComponent,USceneComponent * AttachedComponent,int ParentIndex,int TransformIndex,Chaos::FSimTreeUpdates & TreeUpdatesOut)
```

[Разбор связанной реализации](symbols-0222.md#sym-221961)

Комментарий исходника

```
Create sim components in hierarchy from parent component - used by code path that does not rely on cluster union
```

<a id="sym-222226"></a>

## UModularVehicleBaseComponent::PreTickGT

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 158 · prototype

```
UE_API void UModularVehicleBaseComponent::PreTickGT(float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221975)

<a id="sym-222227"></a>

## UModularVehicleBaseComponent::UpdateState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 159 · prototype

```
UE_API void UModularVehicleBaseComponent::UpdateState(float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221976)

<a id="sym-222228"></a>

## UModularVehicleBaseComponent::SetCurrentAsyncData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 160 · prototype

```
UE_API void UModularVehicleBaseComponent::SetCurrentAsyncData(FChaosSimModuleManagerAsyncOutput * CurOutput,FChaosSimModuleManagerAsyncOutput * NextOutput,float Alpha,int32 VehicleManagerTimestamp)
```

[Разбор связанной реализации](symbols-0222.md#sym-221979)

<a id="sym-222229"></a>

## UModularVehicleBaseComponent::ParallelUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 162 · prototype

```
UE_API void UModularVehicleBaseComponent::ParallelUpdate(const Chaos::FCreatedModules & ModuleEvents)
```

[Разбор связанной реализации](symbols-0222.md#sym-221984)

<a id="sym-222230"></a>

## UModularVehicleBaseComponent::Update

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 163 · prototype

```
UE_API void UModularVehicleBaseComponent::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221985)

<a id="sym-222231"></a>

## UModularVehicleBaseComponent::PostUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 164 · prototype

```
UE_API void UModularVehicleBaseComponent::PostUpdate()
```

[Разбор связанной реализации](symbols-0222.md#sym-221986)

<a id="sym-222232"></a>

## UModularVehicleBaseComponent::FinalizeSimCallbackData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 165 · prototype

```
UE_API void UModularVehicleBaseComponent::FinalizeSimCallbackData(FChaosSimModuleManagerAsyncInput & Input)
```

[Разбор связанной реализации](symbols-0222.md#sym-221987)

<a id="sym-222233"></a>

## UModularVehicleBaseComponent::ProcessControls

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 168 · prototype

```
UE_API void UModularVehicleBaseComponent::ProcessControls(float DeltaTime)
```

Комментарий исходника

```
handle stand-alone and networked mode control inputs
```

<a id="sym-222234"></a>

## UModularVehicleBaseComponent::ShowDebugInfo

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 170 · prototype

```
UE_API void UModularVehicleBaseComponent::ShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0223.md#sym-222031)

<a id="sym-222235"></a>

## UModularVehicleBaseComponent::PhysicsVehicleOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 172 · function

```
TUniquePtr<FPhysicsVehicleOutput> & UModularVehicleBaseComponent::PhysicsVehicleOutput()
```

Границы Ctags · строки 172–175

```
174 Возвращает PVehicleOutput
```

<a id="sym-222236"></a>

## UModularVehicleBaseComponent::GetComponentTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 177 · prototype

```
UE_API const FTransform & UModularVehicleBaseComponent::GetComponentTransform() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221988)

<a id="sym-222237"></a>

## UModularVehicleBaseComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 180 · prototype

```
UModularVehicleBaseComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnModuleAddedNative,const FName &,int,int)
```

Явное объявление · строки 180–180

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleAddedNative,const FName &,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-222238"></a>

## UModularVehicleBaseComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 183 · prototype

```
UModularVehicleBaseComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnModuleRemovedNative,const FName &,int,int)
```

Явное объявление · строки 183–183

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleRemovedNative,const FName &,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-222239"></a>

## UModularVehicleBaseComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 187 · prototype

```
UModularVehicleBaseComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnModuleAdded,const FName &,SimType,int,Guid,int,TreeIndex)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleAdded,const FName &,SimType,int,Guid,int,TreeIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-222240"></a>

## UModularVehicleBaseComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 191 · prototype

```
UModularVehicleBaseComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnModuleRemoved,const FName &,SimType,int,Guid,int,TreeIndex)
```

Явное объявление · строки 191–191

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleRemoved,const FName &,SimType,int,Guid,int,TreeIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-222241"></a>

## UModularVehicleBaseComponent::AddComponentToSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 222 · prototype

```
UE_API void UModularVehicleBaseComponent::AddComponentToSimulation(UPrimitiveComponent * Component,const TArray<FClusterUnionBoneData> & BonesData,const TArray<FClusterUnionBoneData> & RemovedBoneIDs,bool bIsNew)
```

[Разбор связанной реализации](symbols-0222.md#sym-221995)

Комментарий исходника

```
Adds any associated simulation components to the ModularVehicleSimulation
```

<a id="sym-222242"></a>

## UModularVehicleBaseComponent::RemoveComponentFromSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 226 · prototype

```
UE_API void UModularVehicleBaseComponent::RemoveComponentFromSimulation(UPrimitiveComponent * Component,const TArray<FClusterUnionBoneData> & RemovedBonesData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221997)

Комментарий исходника

```
Removes any associated simulation components from the ModularVehicleSimulation
```

<a id="sym-222243"></a>

## UModularVehicleBaseComponent::SetLocallyControlled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 229 · prototype

```
UE_API void UModularVehicleBaseComponent::SetLocallyControlled(bool bLocallyControlledIn)
```

[Разбор связанной реализации](symbols-0222.md#sym-222000)

<a id="sym-222244"></a>

## UModularVehicleBaseComponent::OnModuleInitialized

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 238 · prototype

```
UE_API void UModularVehicleBaseComponent::OnModuleInitialized(const FName & SimType,int Guid,int TreeIndex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221992)

<a id="sym-222245"></a>

## UModularVehicleBaseComponent::OnModuleRemoved

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 241 · prototype

```
UE_API void UModularVehicleBaseComponent::OnModuleRemoved(const FName & SimType,int Guid,int TreeIndex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221993)

<a id="sym-222246"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 247 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInput(const FName & Name,const bool Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222015)

Комментарий исходника

```
CONTROLS

void SetInput(const FName& Name, const FModuleInputValue& Value);
Control inputs are automatically quantized for networking
```

<a id="sym-222247"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 248 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInput(const FName & Name,const int32 Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

Реализация для этой записи пока не установлена.

<a id="sym-222248"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 249 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInput(const FName & Name,const double Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222016)

<a id="sym-222249"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 250 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInput(const FName & Name,const FVector2D & Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222017)

<a id="sym-222250"></a>

## UModularVehicleBaseComponent::SetInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 251 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInput(const FName & Name,const FVector & Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222018)

<a id="sym-222251"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 254 · prototype

```
UE_API void UModularVehicleBaseComponent::SetState(const FName & Name,const bool Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222019)

Комментарий исходника

```
The state inputs are not automatically quantized
```

<a id="sym-222252"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 255 · prototype

```
UE_API void UModularVehicleBaseComponent::SetState(const FName & Name,const int32 Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222020)

<a id="sym-222253"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 256 · prototype

```
UE_API void UModularVehicleBaseComponent::SetState(const FName & Name,const double Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222021)

<a id="sym-222254"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 257 · prototype

```
UE_API void UModularVehicleBaseComponent::SetState(const FName & Name,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222022)

<a id="sym-222255"></a>

## UModularVehicleBaseComponent::SetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 258 · prototype

```
UE_API void UModularVehicleBaseComponent::SetState(const FName & Name,const FVector & Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222023)

<a id="sym-222256"></a>

## UModularVehicleBaseComponent::SetupInputConfiguration

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 260 · prototype

```
UE_API void UModularVehicleBaseComponent::SetupInputConfiguration()
```

[Разбор связанной реализации](symbols-0222.md#sym-221968)

<a id="sym-222257"></a>

## UModularVehicleBaseComponent::SetInputProducerClass

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 264 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputProducerClass(TSubclassOf<UVehicleInputProducerBase> InInputProducerClass,bool bForceNewInstance=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222009)

Комментарий исходника

```
Sets the input producer class and creates an input producer if one doesn't exist, or if forced to create an instance with the new class.
```

<a id="sym-222258"></a>

## UModularVehicleBaseComponent::GetInputProducer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 266 · function

```
TObjectPtr<UVehicleInputProducerBase> UModularVehicleBaseComponent::GetInputProducer()
```

AST · строки 266–266

```
266 Возвращает InputProducer
```

<a id="sym-222259"></a>

## UModularVehicleBaseComponent::SetInputBool

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 269 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputBool(const FName Name,const bool Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222010)

<a id="sym-222260"></a>

## UModularVehicleBaseComponent::SetInputInteger

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 272 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputInteger(const FName Name,const int32 Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222011)

<a id="sym-222261"></a>

## UModularVehicleBaseComponent::SetInputAxis1D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 275 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputAxis1D(const FName Name,const double Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222012)

<a id="sym-222262"></a>

## UModularVehicleBaseComponent::SetInputAxis2D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 278 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputAxis2D(const FName Name,const FVector2D Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222013)

<a id="sym-222263"></a>

## UModularVehicleBaseComponent::SetInputAxis3D

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 281 · prototype

```
UE_API void UModularVehicleBaseComponent::SetInputAxis3D(const FName Name,const FVector Value,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

[Разбор связанной реализации](symbols-0223.md#sym-222014)

<a id="sym-222264"></a>

## UModularVehicleBaseComponent::SetGearInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 285 · prototype

```
UE_API void UModularVehicleBaseComponent::SetGearInput(int32 Gear)
```

[Разбор связанной реализации](symbols-0223.md#sym-222024)

Комментарий исходника

```
Set the gear directly
```

<a id="sym-222265"></a>

## UModularVehicleBaseComponent::GetCurrentGear

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 288 · prototype

```
UE_API int32 UModularVehicleBaseComponent::GetCurrentGear()
```

[Разбор связанной реализации](symbols-0223.md#sym-222025)

<a id="sym-222266"></a>

## UModularVehicleBaseComponent::IsReversing

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 291 · prototype

```
UE_API bool UModularVehicleBaseComponent::IsReversing()
```

[Разбор связанной реализации](symbols-0223.md#sym-222026)

<a id="sym-222267"></a>

## UModularVehicleBaseComponent::AddActorsToIgnore

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 294 · prototype

```
UE_API void UModularVehicleBaseComponent::AddActorsToIgnore(TArray<AActor * > & ActorsIn)
```

[Разбор связанной реализации](symbols-0222.md#sym-221973)

<a id="sym-222268"></a>

## UModularVehicleBaseComponent::RemoveActorsToIgnore

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 297 · prototype

```
UE_API void UModularVehicleBaseComponent::RemoveActorsToIgnore(TArray<AActor * > & ActorsIn)
```

[Разбор связанной реализации](symbols-0222.md#sym-221974)

<a id="sym-222269"></a>

## UModularVehicleBaseComponent::SetWheelTraceAllChannels

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 324 · function

```
void UModularVehicleBaseComponent::SetWheelTraceAllChannels(ECollisionResponse NewResponse)
```

Передаёт управление SuspensionTraceCollisionResponses.SetAllChannels с аргументами NewResponse. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает SuspensionTraceCollisionResponses.SetAllChannels(NewResponse)
```

<a id="sym-222270"></a>

## UModularVehicleBaseComponent::SetWheelTraceResponseToChannel

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 330 · function

```
void UModularVehicleBaseComponent::SetWheelTraceResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

Передаёт управление SuspensionTraceCollisionResponses.SetResponse с аргументами Channel, NewResponse. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает SuspensionTraceCollisionResponses.SetResponse(Channel, NewResponse)
```

<a id="sym-222271"></a>

## UModularVehicleBaseComponent::AccessModuleAnimationSetups

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 335 · function

```
TArray<FModuleAnimationSetup> & UModularVehicleBaseComponent::AccessModuleAnimationSetups()
```

Границы Ctags · строки 335–335

```
335 Возвращает ModuleAnimationSetups
```

<a id="sym-222272"></a>

## UModularVehicleBaseComponent::GetModuleAnimationSetups

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 336 · function

```
const TArray<FModuleAnimationSetup> & UModularVehicleBaseComponent::GetModuleAnimationSetups() const
```

Границы Ctags · строки 336–336

```
336 Возвращает ModuleAnimationSetups
```

<a id="sym-222273"></a>

## UModularVehicleBaseComponent::GetOutputData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 338 · prototype

```
UE_API const Chaos::FSimOutputData * UModularVehicleBaseComponent::GetOutputData(int ModuleGuid)
```

[Разбор связанной реализации](symbols-0222.md#sym-221994)

<a id="sym-222274"></a>

## UModularVehicleBaseComponent::SetPhysicsProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 340 · function

```
void UModularVehicleBaseComponent::SetPhysicsProxy(IPhysicsProxyBase * PhysicsProxy)
```

Выполняет присваивание CachedPhysicsProxy из PhysicsProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–340

```
340 Записывает в CachedPhysicsProxy значение PhysicsProxy
```

<a id="sym-222275"></a>

## UModularVehicleBaseComponent::SetPhysicsProxyIfNotAlreadySpecified

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 341 · function

```
void UModularVehicleBaseComponent::SetPhysicsProxyIfNotAlreadySpecified(IPhysicsProxyBase * PhysicsProxy)
```

AST · строки 341–347

```
343 Если (CachedPhysicsProxy == nullptr)
345   Записывает в CachedPhysicsProxy значение PhysicsProxy
```

<a id="sym-222276"></a>

## UModularVehicleBaseComponent::CreateVehicleSim

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 351 · prototype

```
UE_API void UModularVehicleBaseComponent::CreateVehicleSim()
```

[Разбор связанной реализации](symbols-0223.md#sym-222002)

<a id="sym-222277"></a>

## UModularVehicleBaseComponent::DestroyVehicleSim

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 352 · prototype

```
UE_API void UModularVehicleBaseComponent::DestroyVehicleSim()
```

[Разбор связанной реализации](symbols-0223.md#sym-222003)

<a id="sym-222278"></a>

## UModularVehicleBaseComponent::UpdatePhysicalProperties

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 353 · prototype

```
UE_API void UModularVehicleBaseComponent::UpdatePhysicalProperties()
```

[Разбор связанной реализации](symbols-0222.md#sym-221965)

<a id="sym-222279"></a>

## UModularVehicleBaseComponent::AddOverlappingComponentsToCluster

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 354 · prototype

```
UE_API void UModularVehicleBaseComponent::AddOverlappingComponentsToCluster()
```

[Разбор связанной реализации](symbols-0223.md#sym-222006)

<a id="sym-222280"></a>

## UModularVehicleBaseComponent::AddComponentToCluster

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 355 · prototype

```
UE_API void UModularVehicleBaseComponent::AddComponentToCluster(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0223.md#sym-222005)

<a id="sym-222281"></a>

## UModularVehicleBaseComponent::AddComponentsFromOwnedActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 356 · prototype

```
UE_API bool UModularVehicleBaseComponent::AddComponentsFromOwnedActor()
```

[Разбор связанной реализации](symbols-0223.md#sym-222007)

<a id="sym-222282"></a>

## UModularVehicleBaseComponent::SetupSkeletalAnimationStructure

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 357 · prototype

```
UE_API void UModularVehicleBaseComponent::SetupSkeletalAnimationStructure()
```

Реализация для этой записи пока не установлена.

<a id="sym-222283"></a>

## UModularVehicleBaseComponent::UpdateNonSkeletalAnimations

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 358 · prototype

```
UE_API void UModularVehicleBaseComponent::UpdateNonSkeletalAnimations()
```

[Разбор связанной реализации](symbols-0222.md#sym-221989)

<a id="sym-222284"></a>

## UModularVehicleBaseComponent::AssimilateComponentInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 359 · prototype

```
UE_API void UModularVehicleBaseComponent::AssimilateComponentInputs(TArray<FModuleInputSetup> & OutCombinedInputs)
```

[Разбор связанной реализации](symbols-0223.md#sym-222001)

<a id="sym-222285"></a>

## UModularVehicleBaseComponent::CacheRootPhysicsObject

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 360 · prototype

```
UE_API void UModularVehicleBaseComponent::CacheRootPhysicsObject(IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0222.md#sym-221958)

<a id="sym-222286"></a>

## UModularVehicleBaseComponent::AddSimulationComponentsFromOwnedActor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 362 · prototype

```
UE_API void UModularVehicleBaseComponent::AddSimulationComponentsFromOwnedActor()
```

[Разбор связанной реализации](symbols-0223.md#sym-222008)

<a id="sym-222287"></a>

## UModularVehicleBaseComponent::AddComponentToSimulationImpl

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 364 · prototype

```
UE_API void UModularVehicleBaseComponent::AddComponentToSimulationImpl(UPrimitiveComponent * Component,const TArray<FClusterUnionBoneData> & BonesData,const TArray<FClusterUnionBoneData> & RemovedBoneIDs,bool bIsNew)
```

[Разбор связанной реализации](symbols-0222.md#sym-221996)

<a id="sym-222288"></a>

## UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 365 · prototype

```
UE_API void UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl(UPrimitiveComponent * Component,const TArray<FClusterUnionBoneData> & RemovedBonesData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221998)

<a id="sym-222289"></a>

## UModularVehicleBaseComponent::ActionTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 367 · prototype

```
UE_API void UModularVehicleBaseComponent::ActionTreeUpdates(Chaos::FSimTreeUpdates * NextTreeUpdates)
```

[Разбор связанной реализации](symbols-0222.md#sym-221990)

<a id="sym-222290"></a>

## UModularVehicleBaseComponent::SetCurrentAsyncDataInternal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 369 · prototype

```
UE_API void UModularVehicleBaseComponent::SetCurrentAsyncDataInternal(FChaosSimModuleManagerAsyncOutput * CurOutput,FChaosSimModuleManagerAsyncOutput * NextOutput,float Alpha,int32 VehicleManagerTimestamp)
```

[Разбор связанной реализации](symbols-0222.md#sym-221980)

<a id="sym-222291"></a>

## UModularVehicleBaseComponent::FindParentsLastSimComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 370 · prototype

```
UE_API int32 UModularVehicleBaseComponent::FindParentsLastSimComponent(const USceneComponent * AttachedComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221991)

<a id="sym-222292"></a>

## UModularVehicleBaseComponent::GetPhysicsProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 372 · prototype

```
UE_API IPhysicsProxyBase * UModularVehicleBaseComponent::GetPhysicsProxy() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221981)

<a id="sym-222293"></a>

## UModularVehicleBaseComponent::GenerateNewGuid

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 373 · prototype

```
UE_API int UModularVehicleBaseComponent::GenerateNewGuid()
```

[Разбор связанной реализации](symbols-0222.md#sym-221957)

<a id="sym-222294"></a>

## UModularVehicleBaseComponent::FindComponentAddOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 375 · prototype

```
UE_API int32 UModularVehicleBaseComponent::FindComponentAddOrder(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221971)

<a id="sym-222295"></a>

## UModularVehicleBaseComponent::CreateOrUpdateComponentAddOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 376 · prototype

```
UE_API void UModularVehicleBaseComponent::CreateOrUpdateComponentAddOrder(USceneComponent * InComponent,int32 InComponentAddOrder)
```

[Разбор связанной реализации](symbols-0222.md#sym-221970)

<a id="sym-222296"></a>

## UModularVehicleBaseComponent::FindAndRemoveNextPendingUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 377 · prototype

```
UE_API bool UModularVehicleBaseComponent::FindAndRemoveNextPendingUpdate(int32 NextIndex,Chaos::FSimTreeUpdates * OutData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221972)

<a id="sym-222297"></a>

## UModularVehicleBaseComponent::BroadcastModuleAddedEvent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 379 · prototype

```
UE_API void UModularVehicleBaseComponent::BroadcastModuleAddedEvent(const FName & SimType,int Guid,int TreeIndex)
```

[Разбор связанной реализации](symbols-0223.md#sym-222027)

<a id="sym-222298"></a>

## UModularVehicleBaseComponent::BroadcastModuleRemovedEvent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 380 · prototype

```
UE_API void UModularVehicleBaseComponent::BroadcastModuleRemovedEvent(const FName & SimType,int Guid,int TreeIndex)
```

[Разбор связанной реализации](symbols-0223.md#sym-222028)

<a id="sym-222299"></a>

## UModularVehicleBaseComponent::FindModuleOutputFromGuid

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 382 · prototype

```
UE_API Chaos::FSimOutputData * UModularVehicleBaseComponent::FindModuleOutputFromGuid(const FPhysicsVehicleOutput & OutputContainer,int Guid) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221982)

<a id="sym-222300"></a>

## UModularVehicleBaseComponent::ServerUpdateState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 423 · prototype

```
UE_API void UModularVehicleBaseComponent::ServerUpdateState(const FModuleInputContainer & InputsIn,bool KeepAwake)
```

Комментарий исходника

```
Pass current state to server
```

<a id="sym-222301"></a>

## UModularVehicleBaseComponent::AddInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 425 · prototype

```
UE_API void UModularVehicleBaseComponent::AddInput(FModuleInputSetup InputSetup)
```

[Разбор связанной реализации](symbols-0223.md#sym-222029)

<a id="sym-222302"></a>

## UModularVehicleBaseComponent::LogInputSetup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 427 · prototype

```
UE_API void UModularVehicleBaseComponent::LogInputSetup()
```

[Разбор связанной реализации](symbols-0223.md#sym-222032)

<a id="sym-222303"></a>

## UModularVehicleBaseComponent::AddSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 429 · prototype

```
UE_API int UModularVehicleBaseComponent::AddSimModule(Chaos::ISimulationModuleBase * NewModule,const FTransform & ComponentTransform,int ParentIndex,int TransformIndex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221962)

<a id="sym-222304"></a>

## UModularVehicleBaseComponent::RemoveSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 430 · prototype

```
UE_API void UModularVehicleBaseComponent::RemoveSimModule(int ModuleGuid)
```

[Разбор связанной реализации](symbols-0222.md#sym-221963)

<a id="sym-222305"></a>

## UModularVehicleBaseComponent::FinalizeModuleUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 431 · prototype

```
UE_API void UModularVehicleBaseComponent::FinalizeModuleUpdates()
```

[Разбор связанной реализации](symbols-0222.md#sym-221964)

<a id="sym-222306"></a>

## UModularVehicleBaseComponent::FAsyncOutputWrapper::FAsyncOutputWrapper

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBaseComponent.h, строка 447 · function

```
UModularVehicleBaseComponent::FAsyncOutputWrapper::FAsyncOutputWrapper()
```

AST · строки 447–451

```
448 Инициализирует — : Idx(INDEX_NONE) , Timestamp(INDEX_NONE)
450 Пустое тело функции.
```

<a id="sym-222307"></a>

## FModularVehicleBuilder::GenerateSimTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBuilder.h, строка 13 · prototype

```
void FModularVehicleBuilder::GenerateSimTree(UModularVehicleBaseComponent * ModularVehicle)
```

[Разбор связанной реализации](symbols-0223.md#sym-222033)

<a id="sym-222308"></a>

## FModularVehicleBuilder::FixupTreeLinks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleBuilder.h, строка 14 · prototype

```
void FModularVehicleBuilder::FixupTreeLinks(TUniquePtr<Chaos::FSimModuleTree> & SimModuleTree)
```

[Разбор связанной реализации](symbols-0223.md#sym-222034)

<a id="sym-222309"></a>

## AModularVehicleClusterActor::GetClusterUnionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleClusterActor.h, строка 22 · function

```
UClusterUnionVehicleComponent * AModularVehicleClusterActor::GetClusterUnionComponent() const
```

AST · строки 22–22

```
22 Возвращает ClusterUnionVehicleComponent
```

<a id="sym-222310"></a>

## AModularVehicleClusterActor::GetVehicleSimulationComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleClusterActor.h, строка 25 · function

```
UModularVehicleBaseComponent * AModularVehicleClusterActor::GetVehicleSimulationComponent() const
```

AST · строки 25–25

```
25 Возвращает VehicleSimComponent
```

<a id="sym-222311"></a>

## AModularVehicleClusterPawn::GetClusterUnionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleClusterPawn.h, строка 20 · function

```
UClusterUnionVehicleComponent * AModularVehicleClusterPawn::GetClusterUnionComponent() const
```

AST · строки 20–20

```
20 Возвращает ClusterUnionVehicleComponent
```

<a id="sym-222312"></a>

## AModularVehicleClusterPawn::GetVehicleSimulationComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleClusterPawn.h, строка 23 · function

```
UModularVehicleBaseComponent * AModularVehicleClusterPawn::GetVehicleSimulationComponent() const
```

AST · строки 23–23

```
23 Возвращает VehicleSimComponent
```

<a id="sym-222313"></a>

## WriteCustomReport

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDebug.h, строка 9 · function

```
bool WriteCustomReport(FString FileName,TArray<FString> & FileLines)
```

AST · строки 9–42

```
12 Объявляет — bool ReportGenerated = false;
15 Если (FileLines.Num())
20   Объявляет — FString FullPath = FileName;
23   Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*FullPath, FILEWRITE_NoReplaceExisting | FILEWRITE_Append);
25   Если (LogFile != NULL)
27     Цикл — for (int32 Index = 0; Index < FileLines.Num(); ++Index)
29       Объявляет — FString LogEntry = FString::Printf(TEXT("%s"), *FileLines[Index]) + LINE_TERMINATOR;
30       Вызывает LogFile->Serialize(TCHAR_TO_ANSI(*LogEntry), LogEntry.Len())
33     Вызывает LogFile->Close()
34     Операция — delete LogFile
37     Записывает в ReportGenerated значение true
41 Возвращает ReportGenerated
```

<a id="sym-222314"></a>

## WriteNetReport

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDebug.h, строка 44 · function

```
bool WriteNetReport(bool IsServer,const FString & FileLine)
```

AST · строки 44–60

```
46 Объявляет — FString FileName;
48 Если (IsServer)
50   Записывает в FileName значение "D:\\Server.txt"
52 Иначе
54   Записывает в FileName значение "D:\\Client.txt"
57 Объявляет — TArray<FString> FileLines;
58 Вызывает FileLines.Add(FileLine)
59 Возвращает WriteCustomReport(FileName, FileLines)
```

<a id="sym-222315"></a>

## FModularVehicleDefaultAsyncInput::FModularVehicleDefaultAsyncInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDefaultAsyncInput.h, строка 14 · prototype

```
FModularVehicleDefaultAsyncInput::FModularVehicleDefaultAsyncInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-222316"></a>

## FModularVehicleDefaultAsyncInput::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDefaultAsyncInput.h, строка 16 · prototype

```
TUniquePtr<FModularVehicleAsyncOutput> FModularVehicleDefaultAsyncInput::Simulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,bool & bWakeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-222317"></a>

## FModularVehicleDefaultAsyncInput::ApplyDeferredForces

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDefaultAsyncInput.h, строка 17 · prototype

```
void FModularVehicleDefaultAsyncInput::ApplyDeferredForces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-222318"></a>

## FModularVehicleDefaultAsyncInput::SetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDefaultAsyncInput.h, строка 19 · function

```
void FModularVehicleDefaultAsyncInput::SetVehicle(UModularVehicleComponent * VehicleIn)
```

Выполняет присваивание GCVehicle из VehicleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в GCVehicle значение VehicleIn
```

<a id="sym-222319"></a>

## FModularVehicleDefaultAsyncInput::GetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleDefaultAsyncInput.h, строка 20 · function

```
UModularVehicleComponent * FModularVehicleDefaultAsyncInput::GetVehicle()
```

AST · строки 20–20

```
20 Возвращает GCVehicle
```

<a id="sym-222320"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogModularVehicleSim,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-222321"></a>

## DECLARE_MULTICAST_DELEGATE_EightParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 43 · prototype

```
DECLARE_MULTICAST_DELEGATE_EightParams(FModularVehicleSimulationCallback,FModularVehicleSimulation *,UWorld *,float,const FModularVehicleAsyncInput &,Chaos::FAllInputs &,IPhysicsProxyBase *,Chaos::FPBDRigidParticleHandle *,Chaos::FSimModuleTree *)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FModularVehicleSimulationCallback,FModularVehicleSimulation *,UWorld *,float,const FModularVehicleAsyncInput &,Chaos::FAllInputs &,IPhysicsProxyBase *,Chaos::FPBDRigidParticleHandle *,Chaos::FSimModuleTree *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:112  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type, Param8Type))
```

<a id="sym-222322"></a>

## FModularVehicleSimulation::FModularVehicleSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 50 · function

```
FModularVehicleSimulation::FModularVehicleSimulation(bool InUsingNetworkPhysicsPrediction,int8 InNetMode)
```

AST · строки 50–54

```
51 Инициализирует — : bUsingNetworkPhysicsPrediction(InUsingNetworkPhysicsPrediction) , NetMode(InNetMode)
53 Пустое тело функции.
```

<a id="sym-222323"></a>

## FModularVehicleSimulation::~FModularVehicleSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 56 · function

```
FModularVehicleSimulation::~FModularVehicleSimulation()
```

Передаёт управление Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Terminate()
```

<a id="sym-222324"></a>

## FModularVehicleSimulation::Initialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 61 · prototype

```
UE_API void FModularVehicleSimulation::Initialize(TUniquePtr<Chaos::FSimModuleTree> & InSimModuleTree)
```

[Разбор связанной реализации](symbols-0223.md#sym-222038)

<a id="sym-222325"></a>

## FModularVehicleSimulation::Terminate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 62 · prototype

```
UE_API void FModularVehicleSimulation::Terminate()
```

[Разбор связанной реализации](symbols-0223.md#sym-222039)

<a id="sym-222326"></a>

## FModularVehicleSimulation::SetInputQuantizationType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 64 · function

```
void FModularVehicleSimulation::SetInputQuantizationType(EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 64–68

```
66 Объявляет — UE::TWriteScopeLock InputConfigLock(InputConfigurationLock);
67 Записывает в InputQuantizationType значение InInputQuantizationType
```

<a id="sym-222327"></a>

## FModularVehicleSimulation::SetInputMappings

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 70 · function

```
void FModularVehicleSimulation::SetInputMappings(const FInputNameMap & InNameMap)
```

AST · строки 70–74

```
72 Объявляет — UE::TWriteScopeLock InputConfigLock(InputConfigurationLock);
73 Записывает в InputNameMap значение InNameMap
```

<a id="sym-222328"></a>

## FModularVehicleSimulation::SetStateMappings

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 76 · function

```
void FModularVehicleSimulation::SetStateMappings(const FInputNameMap & InNameMap)
```

AST · строки 76–80

```
78 Объявляет — UE::TWriteScopeLock InputConfigLock(InputConfigurationLock);
79 Записывает в StateNameMap значение InNameMap
```

<a id="sym-222329"></a>

## FModularVehicleSimulation::SetTestInputBuffer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 82 · function

```
void FModularVehicleSimulation::SetTestInputBuffer(TArray<FModuleInputContainer> & InTestInputBuffer,bool bInIsLoopBuffer,int32 InTestInputBufferStartFrame)
```

AST · строки 82–88

```
84 Объявляет — UE::TWriteScopeLock InputConfigLock(InputConfigurationLock);
85 Записывает в bIsLoopingTestInputBuffer значение bInIsLoopBuffer
86 Записывает в TestInputBuffer значение InTestInputBuffer
87 Записывает в TestInputBufferStartFrame значение InTestInputBufferStartFrame
```

<a id="sym-222330"></a>

## FModularVehicleSimulation::AppendTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 90 · prototype

```
UE_API void FModularVehicleSimulation::AppendTreeUpdates(Chaos::FSimTreeUpdates * InNextTreeUpdatesInternal)
```

[Разбор связанной реализации](symbols-0223.md#sym-222049)

<a id="sym-222331"></a>

## FModularVehicleSimulation::ActionTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 91 · prototype

```
UE_API void FModularVehicleSimulation::ActionTreeUpdates()
```

[Разбор связанной реализации](symbols-0223.md#sym-222050)

<a id="sym-222332"></a>

## FModularVehicleSimulation::GenerateReplicationStructure

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 92 · prototype

```
UE_API void FModularVehicleSimulation::GenerateReplicationStructure(FNetworkModularVehicleStates & State)
```

[Разбор связанной реализации](symbols-0223.md#sym-222051)

<a id="sym-222333"></a>

## FModularVehicleSimulation::CacheRootParticle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 94 · prototype

```
UE_API void FModularVehicleSimulation::CacheRootParticle(IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0223.md#sym-222043)

<a id="sym-222334"></a>

## FModularVehicleSimulation::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 97 · prototype

```
UE_API void FModularVehicleSimulation::Simulate(UWorld * InWorld,float DeltaSeconds,const FModularVehicleAsyncInput & InputData,FModularVehicleAsyncOutput & OutputData,IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0223.md#sym-222040)

Комментарий исходника

```
Update called from Physics Thread
```

<a id="sym-222335"></a>

## FModularVehicleSimulation::SimulateModuleTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 98 · prototype

```
UE_API void FModularVehicleSimulation::SimulateModuleTree(UWorld * InWorld,float DeltaSeconds,const FModularVehicleAsyncInput & InputData,FModularVehicleAsyncOutput & OutputData,IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0223.md#sym-222042)

<a id="sym-222336"></a>

## FModularVehicleSimulation::OnContactModification

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 100 · prototype

```
UE_API void FModularVehicleSimulation::OnContactModification(Chaos::FCollisionContactModifier & Modifier,IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0223.md#sym-222041)

<a id="sym-222337"></a>

## FModularVehicleSimulation::ApplyDeferredForces

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 102 · prototype

```
UE_API void FModularVehicleSimulation::ApplyDeferredForces(IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0223.md#sym-222047)

<a id="sym-222338"></a>

## FModularVehicleSimulation::PerformAdditionalSimWork

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 104 · prototype

```
UE_API void FModularVehicleSimulation::PerformAdditionalSimWork(float DeltaSeconds,UWorld * InWorld,const FModularVehicleAsyncInput & InputData,IPhysicsProxyBase * Proxy,Chaos::FAllInputs & AllInputs)
```

[Разбор связанной реализации](symbols-0223.md#sym-222044)

<a id="sym-222339"></a>

## FModularVehicleSimulation::FillOutputState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 106 · prototype

```
UE_API void FModularVehicleSimulation::FillOutputState(FModularVehicleAsyncOutput & Output)
```

[Разбор связанной реализации](symbols-0223.md#sym-222048)

<a id="sym-222340"></a>

## FModularVehicleSimulation::GetSimComponentTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 108 · function

```
const TUniquePtr<Chaos::FSimModuleTree> & FModularVehicleSimulation::GetSimComponentTree() const
```

Границы Ctags · строки 108–111

```
109 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
110 Возвращает SimModuleTree
```

<a id="sym-222341"></a>

## FModularVehicleSimulation::AccessSimComponentTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 113 · function

```
TUniquePtr<Chaos::FSimModuleTree> & FModularVehicleSimulation::AccessSimComponentTree()
```

Границы Ctags · строки 113–115

```
114 Возвращает SimModuleTree
```

<a id="sym-222342"></a>

## FModularVehicleSimulation::ImplementsTestBuffer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 133 · function

```
bool FModularVehicleSimulation::ImplementsTestBuffer()
```

AST · строки 133–133

```
133 Возвращает TestInputBuffer.Num() > 0
```

<a id="sym-222343"></a>

## FModularVehicleSimulation::ImplementsLoopingTestBuffer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSimulationCU.h, строка 134 · function

```
bool FModularVehicleSimulation::ImplementsLoopingTestBuffer()
```

AST · строки 134–134

```
134 Возвращает bIsLoopingTestInputBuffer
```

<a id="sym-222344"></a>

## AModularVehicleSkeletalPawn::GetSkeletalMeshComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSkeletalPawn.h, строка 20 · function

```
USkeletalMeshComponent * AModularVehicleSkeletalPawn::GetSkeletalMeshComponent() const
```

AST · строки 20–20

```
20 Возвращает SkeletalMeshComponent
```

<a id="sym-222345"></a>

## AModularVehicleSkeletalPawn::GetVehicleSimulationComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSkeletalPawn.h, строка 23 · function

```
UModularVehicleBaseComponent * AModularVehicleSkeletalPawn::GetVehicleSimulationComponent() const
```

AST · строки 23–23

```
23 Возвращает VehicleSimComponent
```

<a id="sym-222346"></a>

## FModularVehicleSocket::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSocket.h, строка 19 · prototype

```
FModularVehicleSocket::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-222347"></a>

## FModularVehicleSocket::GetLocation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSocket.h, строка 35 · prototype

```
UE_API FVector FModularVehicleSocket::GetLocation(const class UClusterUnionVehicleComponent * Component) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222054)

<a id="sym-222348"></a>

## FModularVehicleSocket::GetLocalTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSocket.h, строка 38 · prototype

```
UE_API FTransform FModularVehicleSocket::GetLocalTransform() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222055)

Комментарий исходника

```
returns FTransform of Socket local transform
```

<a id="sym-222349"></a>

## FModularVehicleSocket::GetTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModularVehicleSocket.h, строка 41 · prototype

```
UE_API FTransform FModularVehicleSocket::GetTransform(const class UClusterUnionVehicleComponent * Component) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222056)

Комментарий исходника

```
Utility that returns the current transform for this socket.
```

<a id="sym-222350"></a>

## FModuleInputNetTokenData::GetUniqueKey

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModuleInputTokenStore.h, строка 22 · function

```
FModuleInputNetTokenData::GetUniqueKey() const
```

AST · строки 22–27

```
24 Объявляет — uint64 HashOfTypes = GetTypeHash(Types);
25 Объявляет — uint64 HashOfDecayValues = GetTypeHash(DecayValues);
26 Возвращает (HashOfTypes<<32) ^ HashOfDecayValues
```

<a id="sym-222351"></a>

## FModuleInputNetTokenData::Init

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/ModuleInputTokenStore.h, строка 29 · function

```
void FModuleInputNetTokenData::Init(const TArray<FModuleInputValue> & ModuleInputs)
```

AST · строки 29–38

```
31 Вызывает Types.Reset(ModuleInputs.Num())
32 Вызывает DecayValues.Reset(ModuleInputs.Num())
33 Цикл — for (int32 Idx = 0; Idx < ModuleInputs.Num(); Idx++)
35   Вызывает Types.Add(static_cast<uint8>(ModuleInputs[Idx].GetValueType()))
36   Вызывает DecayValues.Add(ModuleInputs[Idx].ShouldApplyInputDecay())
```

<a id="sym-222352"></a>

## ASimModuleActor::TickSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SimModuleActor.h, строка 21 · function

```
void ASimModuleActor::TickSimulation(float DeltaTime)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-222353"></a>

## ASimModuleActor::Tick

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SimModuleActor.h, строка 22 · function

```
void ASimModuleActor::Tick(float DeltaSeconds)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-222354"></a>

## FSuspensionSimModuleData::FSuspensionSimModuleData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 24 · function

```
FSuspensionSimModuleData::FSuspensionSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 24–24

```
24 Инициализирует — : Chaos::FModuleNetData(NodeArrayIndex, InDebugString)
24 Пустое тело функции.
```

<a id="sym-222355"></a>

## FSuspensionSimModuleData::FillSimState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 29 · prototype

```
UE_API void FSuspensionSimModuleData::FillSimState(Chaos::ISimulationModuleBase * SimModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-222356"></a>

## FSuspensionSimModuleData::FillNetState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 31 · prototype

```
UE_API void FSuspensionSimModuleData::FillNetState(const Chaos::ISimulationModuleBase * SimModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-222357"></a>

## FSuspensionSimModuleData::Serialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 33 · function

```
void FSuspensionSimModuleData::Serialize(FArchive & Ar)
```

AST · строки 33–37

```
35 Операция — Ar << SpringDisplacement
36 Операция — Ar << LastDisplacement
```

<a id="sym-222358"></a>

## FSuspensionSimModuleData::Lerp

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 39 · prototype

```
UE_API void FSuspensionSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

[Разбор связанной реализации](symbols-0223.md#sym-222073)

<a id="sym-222359"></a>

## FSuspensionSimModuleData::ToString

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 42 · prototype

```
UE_API FString FSuspensionSimModuleData::ToString() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222074)

<a id="sym-222360"></a>

## FSuspensionOutputData::MakeNewData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 53 · function

```
FSimOutputData * FSuspensionOutputData::MakeNewData()
```

Возвращает результат FSuspensionOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FSuspensionOutputData::MakeNew()
```

<a id="sym-222361"></a>

## FSuspensionOutputData::MakeNew

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 54 · function

```
FSimOutputData * FSuspensionOutputData::MakeNew()
```

AST · строки 54–54

```
54 Возвращает new FSuspensionOutputData()
```

<a id="sym-222362"></a>

## FSuspensionOutputData::FillOutputState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 56 · prototype

```
UE_API void FSuspensionOutputData::FillOutputState(const Chaos::ISimulationModuleBase * SimModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-222363"></a>

## FSuspensionOutputData::Lerp

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 57 · prototype

```
UE_API void FSuspensionOutputData::Lerp(const FSimOutputData & InCurrent,const Chaos::FSimOutputData & InNext,float Alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-222364"></a>

## FSuspensionOutputData::GetFinalAnimDataGameThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 59 · prototype

```
UE_API void FSuspensionOutputData::GetFinalAnimDataGameThread(const FTransform & NewTransform,Chaos::FSimModuleAnimationData & AnimDataOut)
```

[Разбор связанной реализации](symbols-0223.md#sym-222077)

<a id="sym-222365"></a>

## FSuspensionOutputData::ToString

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 62 · prototype

```
UE_API FString FSuspensionOutputData::ToString()
```

[Разбор связанной реализации](symbols-0223.md#sym-222078)

<a id="sym-222366"></a>

## FSuspensionSettings::FSuspensionSettings

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 80 · function

```
FSuspensionSettings::FSuspensionSettings()
```

AST · строки 80–92

```
81 Инициализирует — : SuspensionAxis(FVector(0.f, 0.f, -1.f)) , RestOffset(FVector::ZeroVector) , MaxRaise(5.f) , MaxDrop(5.f) , MaxLength(0.f) , SpringRate(1.f) , SpringPreload(0.5f) , SpringDamping(0.9f) , SuspensionForceEffect(100.0f)
90 Пустое тело функции.
```

<a id="sym-222367"></a>

## FSuspensionFactory::GenerateNetData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 111 · function

```
TSharedPtr<Chaos::FModuleNetData> FSuspensionFactory::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 111–119

```
113 Возвращает MakeShared<FSuspensionSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , TEXT("ConstraintSuspension") #endif )
```

<a id="sym-222368"></a>

## FSuspensionSimModule::DEFINE_CHAOSSIMTYPENAME

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 131 · prototype

```
FSuspensionSimModule::DEFINE_CHAOSSIMTYPENAME(FSuspensionSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-222369"></a>

## FSuspensionSimModule::FSuspensionSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 132 · prototype

```
UE_API FSuspensionSimModule::FSuspensionSimModule(const FSuspensionSettings & Settings)
```

[Разбор связанной реализации](symbols-0223.md#sym-222058)

<a id="sym-222370"></a>

## FSuspensionSimModule::GenerateNetData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 134 · function

```
TSharedPtr<Chaos::FModuleNetData> FSuspensionSimModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 134–142

```
136 Возвращает MakeShared<FSuspensionSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , GetDebugName() #endif )
```

<a id="sym-222371"></a>

## FSuspensionSimModule::~FSuspensionSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 143 · prototype

```
UE_API FSuspensionSimModule::~FSuspensionSimModule()
```

[Разбор связанной реализации](symbols-0223.md#sym-222059)

<a id="sym-222372"></a>

## FSuspensionSimModule::GenerateOutputData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 146 · function

```
Chaos::FSimOutputData * FSuspensionSimModule::GenerateOutputData() const
```

Возвращает результат FSuspensionOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FSuspensionOutputData::MakeNew()
```

<a id="sym-222373"></a>

## FSuspensionSimModule::GetDebugName

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 151 · function

```
const FString FSuspensionSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Suspension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает TEXT("Suspension")
```

<a id="sym-222374"></a>

## FSuspensionSimModule::GetMaxSpringLength

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 153 · function

```
float FSuspensionSimModule::GetMaxSpringLength() const
```

AST · строки 153–153

```
153 Возвращает Setup().MaxLength
```

<a id="sym-222375"></a>

## FSuspensionSimModule::GetSpringLength

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 154 · prototype

```
UE_API float FSuspensionSimModule::GetSpringLength() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222060)

<a id="sym-222376"></a>

## FSuspensionSimModule::SetSpringLength

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 155 · prototype

```
UE_API void FSuspensionSimModule::SetSpringLength(float InLength,float WheelRadius)
```

[Разбор связанной реализации](symbols-0223.md#sym-222061)

<a id="sym-222377"></a>

## FSuspensionSimModule::GetWorldTraceEndpoints

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 156 · prototype

```
UE_API void FSuspensionSimModule::GetWorldTraceEndpoints(float DeltaSeconds,const FTransform & BodyTransform,const FVector & Velocity,float WheelRadius,Chaos::FSpringTrace & OutTrace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-222378"></a>

## FSuspensionSimModule::OnConstruction_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 157 · prototype

```
UE_API void FSuspensionSimModule::OnConstruction_External(const Chaos::FPhysicsObjectHandle & PhysicsObject)
```

[Разбор связанной реализации](symbols-0223.md#sym-222063)

<a id="sym-222379"></a>

## FSuspensionSimModule::OnTermination_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 158 · prototype

```
UE_API void FSuspensionSimModule::OnTermination_External()
```

[Разбор связанной реализации](symbols-0223.md#sym-222064)

<a id="sym-222380"></a>

## FSuspensionSimModule::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 160 · prototype

```
UE_API void FSuspensionSimModule::Simulate(float DeltaTime,const Chaos::FAllInputs & Inputs,Chaos::FSimModuleTree & VehicleModuleSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-222381"></a>

## FSuspensionSimModule::Animate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 162 · prototype

```
UE_API void FSuspensionSimModule::Animate()
```

[Разбор связанной реализации](symbols-0223.md#sym-222066)

<a id="sym-222382"></a>

## FSuspensionSimModule::GetRestLocation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 164 · function

```
const FVector & FSuspensionSimModule::GetRestLocation() const
```

Границы Ctags · строки 164–164

```
164 Возвращает Setup().RestOffset
```

<a id="sym-222383"></a>

## FSuspensionSimModule::UpdateConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 166 · prototype

```
UE_API void FSuspensionSimModule::UpdateConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222070)

<a id="sym-222384"></a>

## FSuspensionSimModule::CreateConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 169 · prototype

```
UE_API void FSuspensionSimModule::CreateConstraint(const Chaos::FPhysicsObjectHandle & PhysicsObject)
```

[Разбор связанной реализации](symbols-0223.md#sym-222067)

<a id="sym-222385"></a>

## FSuspensionSimModule::DestroyConstraint

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 170 · prototype

```
UE_API void FSuspensionSimModule::DestroyConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222068)

<a id="sym-222386"></a>

## FSuspensionSimFactory::FSuspensionSimFactory

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/SuspensionSimModule.h, строка 189 · function

```
FSuspensionSimFactory::FSuspensionSimFactory()
```

AST · строки 189–189

```
189 Инициализирует — : FSimFactoryModule(TEXT("SuspensionSimFactory"))
189 Пустое тело функции.
```

<a id="sym-222387"></a>

## UVehicleSimAerofoilComponent::UVehicleSimAerofoilComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimAerofoilComponent.h, строка 29 · prototype

```
UE_API UVehicleSimAerofoilComponent::UVehicleSimAerofoilComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222079)

<a id="sym-222388"></a>

## UVehicleSimAerofoilComponent::~UVehicleSimAerofoilComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimAerofoilComponent.h, строка 30 · prototype

```
UVehicleSimAerofoilComponent::~UVehicleSimAerofoilComponent()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222389"></a>

## UVehicleSimAerofoilComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimAerofoilComponent.h, строка 65 · function

```
ESimModuleType UVehicleSimAerofoilComponent::GetModuleType() const
```

AST · строки 65–65

```
65 Возвращает ESimModuleType::Aerofoil
```

<a id="sym-222390"></a>

## UVehicleSimAerofoilComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimAerofoilComponent.h, строка 67 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimAerofoilComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222080)

<a id="sym-222391"></a>

## IVehicleSimBaseComponentInterface::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 55 · function

```
ESimModuleType IVehicleSimBaseComponentInterface::GetModuleType() const
```

AST · строки 55–55

```
55 Возвращает ESimModuleType::Undefined
```

<a id="sym-222392"></a>

## IVehicleSimBaseComponentInterface::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 57 · function

```
Chaos::ISimulationModuleBase * IVehicleSimBaseComponentInterface::CreateNewCoreModule() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-222393"></a>

## IVehicleSimBaseComponentInterface::GetBoneName

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 58 · function

```
FName IVehicleSimBaseComponentInterface::GetBoneName() const
```

AST · строки 58–58

```
58 Возвращает NAME_None
```

<a id="sym-222394"></a>

## IVehicleSimBaseComponentInterface::GetAnimationOffset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 59 · function

```
const FVector & IVehicleSimBaseComponentInterface::GetAnimationOffset() const
```

Границы Ctags · строки 59–59

```
59 Возвращает FVector::ZeroVector
```

<a id="sym-222395"></a>

## IVehicleSimBaseComponentInterface::SetAnimationEnabled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 60 · function

```
void IVehicleSimBaseComponentInterface::SetAnimationEnabled(bool AnimationEnabledIn)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-222396"></a>

## IVehicleSimBaseComponentInterface::GetAnimationEnabled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 61 · function

```
bool IVehicleSimBaseComponentInterface::GetAnimationEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-222397"></a>

## IVehicleSimBaseComponentInterface::GetInputConfig

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 62 · function

```
TArray<FModuleInputSetup> IVehicleSimBaseComponentInterface::GetInputConfig() const
```

AST · строки 62–62

```
62 Возвращает TArray<FModuleInputSetup>()
```

<a id="sym-222398"></a>

## IVehicleSimBaseComponentInterface::GetAnimationSetupIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 63 · function

```
int32 IVehicleSimBaseComponentInterface::GetAnimationSetupIndex() const
```

AST · строки 63–63

```
63 Возвращает INDEX_NONE
```

<a id="sym-222399"></a>

## IVehicleSimBaseComponentInterface::SetTreeIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 64 · function

```
void IVehicleSimBaseComponentInterface::SetTreeIndex(const int32 NewValue)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-222400"></a>

## IVehicleSimBaseComponentInterface::GetTreeIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 65 · function

```
int32 IVehicleSimBaseComponentInterface::GetTreeIndex() const
```

AST · строки 65–65

```
65 Возвращает INDEX_NONE
```

<a id="sym-222401"></a>

## IVehicleSimBaseComponentInterface::OnAdded

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 66 · function

```
void IVehicleSimBaseComponentInterface::OnAdded()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-222402"></a>

## IVehicleSimBaseComponentInterface::OnRemoved

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 67 · function

```
void IVehicleSimBaseComponentInterface::OnRemoved()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-222403"></a>

## IVehicleSimBaseComponentInterface::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 68 · function

```
void IVehicleSimBaseComponentInterface::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-222404"></a>

## UVehicleSimBaseComponent::GetBoneName

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 99 · function

```
FName UVehicleSimBaseComponent::GetBoneName() const
```

AST · строки 99–99

```
99 Возвращает BoneName
```

<a id="sym-222405"></a>

## UVehicleSimBaseComponent::GetAnimationOffset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 100 · function

```
const FVector & UVehicleSimBaseComponent::GetAnimationOffset() const
```

Границы Ctags · строки 100–100

```
100 Возвращает AnimationOffset
```

<a id="sym-222406"></a>

## UVehicleSimBaseComponent::SetAnimationEnabled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 101 · function

```
void UVehicleSimBaseComponent::SetAnimationEnabled(bool AnimationEnabledIn)
```

Выполняет присваивание bAnimationEnabled из AnimationEnabledIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в bAnimationEnabled значение AnimationEnabledIn
```

<a id="sym-222407"></a>

## UVehicleSimBaseComponent::GetAnimationEnabled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 102 · function

```
bool UVehicleSimBaseComponent::GetAnimationEnabled() const
```

AST · строки 102–102

```
102 Возвращает bAnimationEnabled
```

<a id="sym-222408"></a>

## UVehicleSimBaseComponent::GetInputConfig

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 103 · function

```
TArray<FModuleInputSetup> UVehicleSimBaseComponent::GetInputConfig() const
```

AST · строки 103–103

```
103 Возвращает InputConfig
```

<a id="sym-222409"></a>

## UVehicleSimBaseComponent::GetAnimationSetupIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 104 · function

```
int32 UVehicleSimBaseComponent::GetAnimationSetupIndex() const
```

AST · строки 104–104

```
104 Возвращает AnimationSetupIndex
```

<a id="sym-222410"></a>

## UVehicleSimBaseComponent::SetTreeIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 105 · prototype

```
UE_API void UVehicleSimBaseComponent::SetTreeIndex(const int32 NewValue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222081)

<a id="sym-222411"></a>

## UVehicleSimBaseComponent::GetTreeIndex

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 106 · function

```
int32 UVehicleSimBaseComponent::GetTreeIndex() const
```

AST · строки 106–106

```
106 Возвращает TreeIndex
```

<a id="sym-222412"></a>

## UVehicleSimBaseSceneComponent::GetInputConfig

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimBaseComponent.h, строка 126 · function

```
TArray<FModuleInputSetup> UVehicleSimBaseSceneComponent::GetInputConfig() const
```

AST · строки 126–126

```
126 Возвращает InputConfig
```

<a id="sym-222413"></a>

## UVehicleSimChassisComponent::UVehicleSimChassisComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimChassisComponent.h, строка 19 · prototype

```
UE_API UVehicleSimChassisComponent::UVehicleSimChassisComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222082)

<a id="sym-222414"></a>

## UVehicleSimChassisComponent::~UVehicleSimChassisComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimChassisComponent.h, строка 20 · prototype

```
UVehicleSimChassisComponent::~UVehicleSimChassisComponent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222415"></a>

## UVehicleSimChassisComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimChassisComponent.h, строка 40 · function

```
ESimModuleType UVehicleSimChassisComponent::GetModuleType() const
```

AST · строки 40–40

```
40 Возвращает ESimModuleType::Chassis
```

<a id="sym-222416"></a>

## UVehicleSimChassisComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimChassisComponent.h, строка 42 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimChassisComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222083)

<a id="sym-222417"></a>

## UVehicleSimClutchComponent::UVehicleSimClutchComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimClutchComponent.h, строка 19 · prototype

```
UE_API UVehicleSimClutchComponent::UVehicleSimClutchComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222084)

<a id="sym-222418"></a>

## UVehicleSimClutchComponent::~UVehicleSimClutchComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimClutchComponent.h, строка 20 · prototype

```
UVehicleSimClutchComponent::~UVehicleSimClutchComponent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222419"></a>

## UVehicleSimClutchComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimClutchComponent.h, строка 25 · function

```
ESimModuleType UVehicleSimClutchComponent::GetModuleType() const
```

AST · строки 25–25

```
25 Возвращает ESimModuleType::Clutch
```

<a id="sym-222420"></a>

## UVehicleSimClutchComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimClutchComponent.h, строка 27 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimClutchComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222085)

<a id="sym-222421"></a>

## UVehicleSimEngineComponent::UVehicleSimEngineComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimEngineComponent.h, строка 20 · prototype

```
UE_API UVehicleSimEngineComponent::UVehicleSimEngineComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222086)

<a id="sym-222422"></a>

## UVehicleSimEngineComponent::~UVehicleSimEngineComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimEngineComponent.h, строка 21 · prototype

```
UVehicleSimEngineComponent::~UVehicleSimEngineComponent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222423"></a>

## UVehicleSimEngineComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimEngineComponent.h, строка 41 · function

```
ESimModuleType UVehicleSimEngineComponent::GetModuleType() const
```

AST · строки 41–41

```
41 Возвращает ESimModuleType::Engine
```

<a id="sym-222424"></a>

## UVehicleSimEngineComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimEngineComponent.h, строка 42 · prototype

```
void UVehicleSimEngineComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222088)

<a id="sym-222425"></a>

## UVehicleSimEngineComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimEngineComponent.h, строка 44 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimEngineComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222087)

<a id="sym-222426"></a>

## UVehicleSimSuspensionComponent::UVehicleSimSuspensionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimSuspensionComponent.h, строка 20 · prototype

```
UE_API UVehicleSimSuspensionComponent::UVehicleSimSuspensionComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222089)

<a id="sym-222427"></a>

## UVehicleSimSuspensionComponent::~UVehicleSimSuspensionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimSuspensionComponent.h, строка 21 · prototype

```
UVehicleSimSuspensionComponent::~UVehicleSimSuspensionComponent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222428"></a>

## UVehicleSimSuspensionComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimSuspensionComponent.h, строка 47 · function

```
ESimModuleType UVehicleSimSuspensionComponent::GetModuleType() const
```

AST · строки 47–47

```
47 Возвращает ESimModuleType::Suspension
```

<a id="sym-222429"></a>

## UVehicleSimSuspensionComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimSuspensionComponent.h, строка 48 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimSuspensionComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222090)

<a id="sym-222430"></a>

## UVehicleSimThrusterComponent::UVehicleSimThrusterComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimThrusterComponent.h, строка 20 · prototype

```
UE_API UVehicleSimThrusterComponent::UVehicleSimThrusterComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222091)

<a id="sym-222431"></a>

## UVehicleSimThrusterComponent::~UVehicleSimThrusterComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimThrusterComponent.h, строка 21 · prototype

```
UVehicleSimThrusterComponent::~UVehicleSimThrusterComponent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222432"></a>

## UVehicleSimThrusterComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimThrusterComponent.h, строка 47 · function

```
ESimModuleType UVehicleSimThrusterComponent::GetModuleType() const
```

AST · строки 47–47

```
47 Возвращает ESimModuleType::Thruster
```

<a id="sym-222433"></a>

## UVehicleSimThrusterComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimThrusterComponent.h, строка 49 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimThrusterComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222092)

<a id="sym-222434"></a>

## UVehicleSimTransmissionComponent::UVehicleSimTransmissionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 27 · prototype

```
UE_API UVehicleSimTransmissionComponent::UVehicleSimTransmissionComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222093)

<a id="sym-222435"></a>

## UVehicleSimTransmissionComponent::~UVehicleSimTransmissionComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 28 · prototype

```
UVehicleSimTransmissionComponent::~UVehicleSimTransmissionComponent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222436"></a>

## UVehicleSimTransmissionComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 31 · prototype

```
UVehicleSimTransmissionComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGearChangeNative,int,int)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGearChangeNative,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-222437"></a>

## UVehicleSimTransmissionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 35 · prototype

```
UVehicleSimTransmissionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnGearChange,int,Guid,int,CurrentGear)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGearChange,int,Guid,int,CurrentGear). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-222438"></a>

## UVehicleSimTransmissionComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 70 · function

```
ESimModuleType UVehicleSimTransmissionComponent::GetModuleType() const
```

AST · строки 70–70

```
70 Возвращает ESimModuleType::Transmission
```

<a id="sym-222439"></a>

## UVehicleSimTransmissionComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 71 · prototype

```
void UVehicleSimTransmissionComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222095)

<a id="sym-222440"></a>

## UVehicleSimTransmissionComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimTransmissionComponent.h, строка 73 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimTransmissionComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222094)

<a id="sym-222441"></a>

## UVehicleSimWheelComponent::UVehicleSimWheelComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 27 · prototype

```
UE_API UVehicleSimWheelComponent::UVehicleSimWheelComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222096)

<a id="sym-222442"></a>

## UVehicleSimWheelComponent::~UVehicleSimWheelComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 28 · prototype

```
UVehicleSimWheelComponent::~UVehicleSimWheelComponent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-222443"></a>

## UVehicleSimWheelComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 31 · prototype

```
UVehicleSimWheelComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWheelTouchChangeNative,int,bool)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWheelTouchChangeNative,int,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-222444"></a>

## UVehicleSimWheelComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 35 · prototype

```
UVehicleSimWheelComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnWheelTouchChange,int,Guid,bool,IsInContact)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWheelTouchChange,int,Guid,bool,IsInContact). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-222445"></a>

## UVehicleSimWheelComponent::GetModuleType

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 100 · function

```
ESimModuleType UVehicleSimWheelComponent::GetModuleType() const
```

AST · строки 100–100

```
100 Возвращает ESimModuleType::Wheel
```

<a id="sym-222446"></a>

## UVehicleSimWheelComponent::OnOutputReady

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 101 · prototype

```
void UVehicleSimWheelComponent::OnOutputReady(const Chaos::FSimOutputData * OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222098)

<a id="sym-222447"></a>

## UVehicleSimWheelComponent::CreateNewCoreModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Public/ChaosModularVehicle/VehicleSimWheelComponent.h, строка 103 · prototype

```
UE_API Chaos::ISimulationModuleBase * UVehicleSimWheelComponent::CreateNewCoreModule() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222097)

<a id="sym-222448"></a>

## UE::ChaosMover::FAsyncCallback::OnInjectInputs_External

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 16 · function

```
void UE::ChaosMover::FAsyncCallback::OnInjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

AST · строки 16–41

```
18 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_AsyncCallback_OnInjectInputs_External)
20 Если (Subsystem)
22   Объявляет — TArray<TWeakObjectPtr<UChaosMoverBackendComponent>>& Backends = Subsystem->ValidateAndGetBackends();
23   Объявляет — const FMoverTimeStep& TimeStep = Subsystem->GetMoverTimeStep();
24   Объявляет — const int32 NetPhysicsTickOffset = Subsystem->GetNetworkPhysicsTickOffset();
26   Объявляет — UE::ChaosMover::FAsyncCallbackInput* AsyncInput = GetProducerInputData_External();
27   Вызывает AsyncInput->Reset()
28   Вызывает AsyncInput->InputData.SetNum(Backends.Num())
29   Записывает в AsyncInput->PhysicsSolver значение static_cast<Chaos::FPhysicsSolver*>(GetSolver())
30   Записывает в AsyncInput->NetworkPhysicsTickOffset значение NetPhysicsTickOffset
31   Цикл — for (int Idx = 0; Idx < Backends.Num(); ++Idx)
33     Объявляет — TWeakObjectPtr<UChaosMoverBackendComponent>& Backend = Backends[Idx];
34     Вызывает AsyncInput->Backends.Add(Backend)
35     Если (Backend.Get())
37       Вызывает Backend->ProduceInputData(PhysicsStep, NumSteps, TimeStep, AsyncInput->InputData[Idx])
```

<a id="sym-222449"></a>

## UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 43 · function

```
void UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal(int32 PhysicsStep)
```

AST · строки 43–73

```
45 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_AsyncCallback_OnProcessInputs_Internal)
47 Объявляет — const FAsyncCallbackInput* AsyncInput = GetConsumerInput_Internal();
49 Если (!AsyncInput || AsyncInput->InputData.IsEmpty())
51   Завершает вызов без значения
54 Объявляет — FMoverTimeStep TimeStep;
55 Вызывает GetCurrentMoverTimeStep(AsyncInput, TimeStep)
58 Объявляет — const TArray<int32, TInlineAllocator<64>>* ResimulatedBackendIndicesPtr = TimeStep.bIsResimulating ? DetermineResimulatedBackendIndices(AsyncInput->Backends) : nullptr;
60 Объявляет — auto LambdaParallelUpdate = [&TimeStep, &AsyncInput, PhysicsStep, ResimulatedBackendIndicesPtr](int32 Idx) { int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx; if (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin()) { Backend->GetSimulation()->ProcessInputs(PhysicsStep, TimeStep, AsyncInput->InputData[BackendIndex]); } };
69 Объявляет — const int32 NumBackends = AsyncInput->Backends.Num();
70 Объявляет — const int32 NumSimulatedBackends = ResimulatedBackendIndicesPtr ? ResimulatedBackendIndicesPtr->Num() : NumBackends;
71 Объявляет — const bool ForceSingleThread = UE::ChaosMover::CVars::bForceSingleThreadedPT;
72 Вызывает Chaos::PhysicsParallelFor(NumSimulatedBackends, LambdaParallelUpdate, ForceSingleThread)
```

<a id="sym-222450"></a>

## UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal::__anonf06c67a60102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 60 · function

```
UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal::__anonf06c67a60102(int32 Idx)
```

Лямбда AST · строки 60–66

```
60 Захват лямбды — [&TimeStep, &AsyncInput, PhysicsStep, ResimulatedBackendIndicesPtr]
61 Объявляет — int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx;
62 Если (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin())
64   Вызывает Backend->GetSimulation()->ProcessInputs(PhysicsStep, TimeStep, AsyncInput->InputData[BackendIndex])
```

<a id="sym-222451"></a>

## UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 75 · function

```
void UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal()
```

AST · строки 75–125

```
77 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_AsyncCallback_OnPreSimulate_Internal)
79 Объявляет — const FAsyncCallbackInput* AsyncInput = GetConsumerInput_Internal();
81 Если (!AsyncInput || AsyncInput->InputData.IsEmpty())
83   Завершает вызов без значения
86 Объявляет — FMoverTimeStep TimeStep;
87 Вызывает GetCurrentMoverTimeStep(AsyncInput, TimeStep)
89 Объявляет — FAsyncCallbackOutput& AsyncOutput = GetProducerOutputData_Internal();
91 Объявляет — const int32 NumInputs = AsyncInput->InputData.Num();
92 Вызывает AsyncOutput.OutputData.SetNum(NumInputs)
93 Вызывает AsyncOutput.TimeStep.SetNum(NumInputs)
94 Вызывает AsyncOutput.RollbackNewSyncState.SetNum(NumInputs)
96 Объявляет — const int32 NumBackends = AsyncInput->Backends.Num();
97 Вызывает ensure(NumInputs == NumBackends)
98 Записывает в AsyncOutput.Backends значение AsyncInput->Backends
101 Объявляет — const TArray<int32, TInlineAllocator<64>>* ResimulatedBackendIndicesPtr = (TimeStep.bIsResimulating && Chaos::ResimConsoleVars::bIsBubbleResimEnabled) ? &ResimulatedBackendIndices : nullptr;
103 Объявляет — auto LambdaParallelUpdate = [&TimeStep, &AsyncInput, &AsyncOutput, ResimulatedBackendIndicesPtr, this](int32 Idx) { int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx; AsyncOutput.TimeStep[BackendIndex] = TimeStep; if (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin()) { FMoverSimContext SimContext; SimContext.Simulation = Backend->GetSimulation(); SimContext.Blackboard = SimContext.Simulation->GetRollbackBlackboardSimWrapper(); SimContext.SimulationOwner = nullptr; // Not required for ChaosMover modes if (TimeStep.bIsFirstResimFrame) { AsyncOutput.RollbackNewSyncState[BackendIndex] = Backend->GetSimulation()->GetCurrentSyncState(); } Backend->GetSimulation()->SimulationTick(SimContext, TimeStep, AsyncInput->InputData[BackendIndex], AsyncOutput.OutputData[BackendIndex]); } };
122 Объявляет — const bool ForceSingleThread = UE::ChaosMover::CVars::bForceSingleThreadedPT;
123 Объявляет — const int32 NumSimulatedBackends = ResimulatedBackendIndicesPtr ? ResimulatedBackendIndicesPtr->Num() : NumBackends;
124 Вызывает Chaos::PhysicsParallelFor(NumSimulatedBackends, LambdaParallelUpdate, ForceSingleThread)
```

<a id="sym-222452"></a>

## UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal::__anonf06c67a60202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 103 · function

```
UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal::__anonf06c67a60202(int32 Idx)
```

Лямбда AST · строки 103–120

```
103 Захват лямбды — [&TimeStep, &AsyncInput, &AsyncOutput, ResimulatedBackendIndicesPtr, this]
104 Объявляет — int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx;
105 Записывает в AsyncOutput.TimeStep[BackendIndex] значение TimeStep
106 Если (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin())
108   Объявляет — FMoverSimContext SimContext;
109   Записывает в SimContext.Simulation значение Backend->GetSimulation()
110   Записывает в SimContext.Blackboard значение SimContext.Simulation->GetRollbackBlackboardSimWrapper()
111   Записывает в SimContext.SimulationOwner значение nullptr
113   Если (TimeStep.bIsFirstResimFrame)
115     Записывает в AsyncOutput.RollbackNewSyncState[BackendIndex] значение Backend->GetSimulation()->GetCurrentSyncState()
118   Вызывает Backend->GetSimulation()->SimulationTick(SimContext, TimeStep, AsyncInput->InputData[BackendIndex], AsyncOutput.OutputData[BackendIndex])
```

<a id="sym-222453"></a>

## UE::ChaosMover::FAsyncCallback::OnContactModification_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 127 · function

```
void UE::ChaosMover::FAsyncCallback::OnContactModification_Internal(Chaos::FCollisionContactModifier & Modifier)
```

AST · строки 127–157

```
129 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_OnContactModification_Internal)
131 Объявляет — const FAsyncCallbackInput* AsyncInput = GetConsumerInput_Internal();
133 Если (!AsyncInput)
135   Завершает вызов без значения
138 Объявляет — FMoverTimeStep TimeStep;
139 Вызывает GetCurrentMoverTimeStep(AsyncInput, TimeStep)
142 Объявляет — const TArray<int32, TInlineAllocator<64>>* ResimulatedBackendIndicesPtr = (TimeStep.bIsResimulating && Chaos::ResimConsoleVars::bIsBubbleResimEnabled && !Chaos::ResimConsoleVars::bCanFrozenParticlesModifyContacts) ? &ResimulatedBackendIndices : nullptr;
146 Объявляет — const int32 NumSimulatedBackends = ResimulatedBackendIndicesPtr ? ResimulatedBackendIndicesPtr->Num() : AsyncInput->Backends.Num();
148 Объявляет — const FAsyncCallbackOutput& AsyncOutput = GetProducerOutputData_Internal();
149 Цикл — for (int Idx = 0; Idx < NumSimulatedBackends; ++Idx)
151   Объявляет — int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx;
152   Если (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin())
154     Вызывает Backend->GetSimulation()->ModifyContacts(TimeStep, AsyncInput->InputData[BackendIndex], AsyncOutput.OutputData[BackendIndex], Modifier)
```

<a id="sym-222454"></a>

## UE::ChaosMover::FAsyncCallback::OnPostSolve_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 159 · function

```
void UE::ChaosMover::FAsyncCallback::OnPostSolve_Internal()
```

AST · строки 159–194

```
161 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
162   Если (FChaosVisualDebuggerTrace::IsTracing())
164     Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_AsyncCallback_OnPostSolve_Internal)
166     Объявляет — const FAsyncCallbackInput* AsyncInput = GetConsumerInput_Internal();
168     Если (!AsyncInput || AsyncInput->InputData.IsEmpty())
170       Завершает вызов без значения
173     Объявляет — FMoverTimeStep TimeStep;
174     Вызывает GetCurrentMoverTimeStep(AsyncInput, TimeStep)
177     Объявляет — const TArray<int32, TInlineAllocator<64>>* ResimulatedBackendIndicesPtr = (TimeStep.bIsResimulating && Chaos::ResimConsoleVars::bIsBubbleResimEnabled && !Chaos::ResimConsoleVars::bCanFrozenParticlesModifyContacts) ? &ResimulatedBackendIndices : nullptr;
181     Объявляет — const int32 NumSimulatedBackends = ResimulatedBackendIndicesPtr ? ResimulatedBackendIndicesPtr->Num() : AsyncInput->Backends.Num();
183     Объявляет — const FAsyncCallbackOutput& AsyncOutput = GetProducerOutputData_Internal();
184     Цикл — for (int Idx = 0; Idx < NumSimulatedBackends; ++Idx)
186       Объявляет — int32 BackendIndex = ResimulatedBackendIndicesPtr ? (*ResimulatedBackendIndicesPtr)[Idx] : Idx;
187       Если (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = AsyncInput->Backends[BackendIndex].Pin())
189         Вызывает Backend->GetSimulation()->TraceMoverData(TimeStep, AsyncOutput.OutputData[BackendIndex])
```

<a id="sym-222455"></a>

## UE::ChaosMover::FAsyncCallback::GetCurrentMoverTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 196 · function

```
void UE::ChaosMover::FAsyncCallback::GetCurrentMoverTimeStep(const FAsyncCallbackInput * AsyncInput,FMoverTimeStep & OutMoverTimeStep) const
```

AST · строки 196–206

```
198 Записывает в OutMoverTimeStep.BaseSimTimeMs значение GetSimTime_Internal() * 1000.0
199 Записывает в OutMoverTimeStep.StepMs значение GetDeltaTime_Internal() * 1000.0f
200 Если (AsyncInput && AsyncInput->PhysicsSolver)
202   Записывает в OutMoverTimeStep.ServerFrame значение AsyncInput->PhysicsSolver->GetCurrentFrame() + AsyncInput->NetworkPhysicsTickOffset
203   Записывает в OutMoverTimeStep.bIsResimulating значение AsyncInput->PhysicsSolver->GetEvolution()->IsResimming()
204   Записывает в OutMoverTimeStep.bIsFirstResimFrame значение OutMoverTimeStep.bIsResimulating && (AsyncInput->PhysicsSolver->GetCurrentFrame() == AsyncInput->PhysicsSolver->GetRewindData()->GetResimFrame())
```

<a id="sym-222456"></a>

## UE::ChaosMover::FAsyncCallback::DetermineResimulatedBackendIndices

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.cpp, строка 208 · function

```
const TArray<int32,TInlineAllocator<64>> * UE::ChaosMover::FAsyncCallback::DetermineResimulatedBackendIndices(const TArray<TWeakObjectPtr<UChaosMoverBackendComponent>> & InBackends)
```

AST · строки 208–233

```
210 Если (Chaos::ResimConsoleVars::bIsBubbleResimEnabled)
212   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_DetermineResimulatedBackendIndices)
214   Объявляет — int32 NumBackends = InBackends.Num();
215   Вызывает ResimulatedBackendIndices.Reserve(NumBackends)
216   Вызывает ResimulatedBackendIndices.Empty()
218   Цикл — for (int32 BackendIndex = 0; BackendIndex < NumBackends; ++BackendIndex)
220     Если (TStrongObjectPtr<UChaosMoverBackendComponent> Backend = InBackends[BackendIndex].Pin())
222       Если (Backend->ShouldResim())
224         Вызывает ResimulatedBackendIndices.Add(BackendIndex)
229   Возвращает &ResimulatedBackendIndices
232 Возвращает nullptr
```

<a id="sym-222457"></a>

## UE::ChaosMover::FAsyncCallbackInput::Reset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 20 · function

```
void UE::ChaosMover::FAsyncCallbackInput::Reset()
```

AST · строки 20–26

```
22 Вызывает InputData.Empty()
23 Вызывает Backends.Empty()
24 Записывает в PhysicsSolver значение nullptr
25 Записывает в NetworkPhysicsTickOffset значение 0
```

<a id="sym-222458"></a>

## UE::ChaosMover::FAsyncCallbackOutput::Reset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 36 · function

```
void UE::ChaosMover::FAsyncCallbackOutput::Reset()
```

AST · строки 36–42

```
38 Вызывает OutputData.Empty()
39 Вызывает Backends.Empty()
40 Вызывает TimeStep.Empty()
41 Вызывает RollbackNewSyncState.Empty()
```

<a id="sym-222459"></a>

## UE::ChaosMover::FAsyncCallback::SetSubsystem

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 56 · function

```
void UE::ChaosMover::FAsyncCallback::SetSubsystem(UChaosMoverSubsystem * InSubsystem)
```

Выполняет присваивание Subsystem из InSubsystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Subsystem значение InSubsystem
```

<a id="sym-222460"></a>

## UE::ChaosMover::FAsyncCallback::OnInjectInputs_External

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 62 · prototype

```
void UE::ChaosMover::FAsyncCallback::OnInjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

[Разбор связанной реализации](symbols-0223.md#sym-222448)

<a id="sym-222461"></a>

## UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 63 · prototype

```
void UE::ChaosMover::FAsyncCallback::OnProcessInputs_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-0223.md#sym-222449)

<a id="sym-222462"></a>

## UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 64 · prototype

```
void UE::ChaosMover::FAsyncCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-0223.md#sym-222451)

<a id="sym-222463"></a>

## UE::ChaosMover::FAsyncCallback::OnContactModification_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 65 · prototype

```
void UE::ChaosMover::FAsyncCallback::OnContactModification_Internal(Chaos::FCollisionContactModifier & Modifier)
```

[Разбор связанной реализации](symbols-0223.md#sym-222453)

<a id="sym-222464"></a>

## UE::ChaosMover::FAsyncCallback::OnPostSolve_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 66 · prototype

```
void UE::ChaosMover::FAsyncCallback::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-0223.md#sym-222454)

<a id="sym-222465"></a>

## UE::ChaosMover::FAsyncCallback::GetCurrentMoverTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 68 · prototype

```
void UE::ChaosMover::FAsyncCallback::GetCurrentMoverTimeStep(const FAsyncCallbackInput * AsyncInput,FMoverTimeStep & OutMoverTimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222455)

<a id="sym-222466"></a>

## UE::ChaosMover::FAsyncCallback::DetermineResimulatedBackendIndices

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverAsyncCallback.h, строка 72 · prototype

```
const TArray<int32,TInlineAllocator<64>> * UE::ChaosMover::FAsyncCallback::DetermineResimulatedBackendIndices(const TArray<TWeakObjectPtr<UChaosMoverBackendComponent>> & InBackends)
```

[Разбор связанной реализации](symbols-0223.md#sym-222456)

Комментарий исходника

```
With bubble resim enabled, determines which backends should resimulate and returns a pointer to ResimulatedBackendIndices
Only call this function during resim frames
```

<a id="sym-222467"></a>

## UChaosMoverBackendComponent::UChaosMoverBackendComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 32 · function

```
UChaosMoverBackendComponent::UChaosMoverBackendComponent()
```

AST · строки 32–63

```
33 Инициализирует — : ActuationConstraintPhysicsUserData(&ActuationConstraintInstance)
35 Записывает в PrimaryComponentTick.bCanEverTick значение false
37 Записывает в bWantsInitializeComponent значение true
38 Записывает в bAutoActivate значение true
40 Записывает в SimulationClass значение UChaosMoverSimulation::StaticClass()
42 Если (const Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
44   Записывает в bIsUsingAsyncPhysics значение Solver->IsUsingAsyncResults()
47 Если (Chaos::FPhysicsSolverBase::IsNetworkPhysicsPredictionEnabled())
49   Вызывает SetIsReplicatedByDefault(true)
52   Объявляет — UWorld* World = GetWorld();
53   Объявляет — AActor* MyActor = GetOwner();
54   Если (MyActor && World && World->IsGameWorld() && (World->GetNetMode() != ENetMode::NM_Standalone))
56     Если (MyActor->GetPhysicsReplicationMode() != EPhysicsReplicationMode::Resimulation)
58       Вызывает MyActor->SetPhysicsReplicationMode(EPhysicsReplicationMode::Resimulation)
59       Вызывает UE_LOGF(LogChaosMover, Log, "ChaosMoverBackend: Setting Physics Replication Mode to Resimulation for %ls or movement will not replicate correctly", *GetNameSafe(MyActor))
```

<a id="sym-222468"></a>

## UChaosMoverBackendComponent::InitializeComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 65 · function

```
void UChaosMoverBackendComponent::InitializeComponent()
```

AST · строки 65–121

```
67 Вызывает Super::InitializeComponent()
69 Если (UWorld* World = GetWorld(); World && World->IsGameWorld())
71   Если (const Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
73     Записывает в bIsUsingAsyncPhysics значение Solver->IsUsingAsyncResults()
76   Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
78   Записывает в Simulation значение NewObject<UChaosMoverSimulation>(GetOwner(), SimulationClass, TEXT("ChaosMoverSimulation"), RF_Transient)
79   Вызывает Simulation->SetOwner(MoverComp.GetOwner())
80   Вызывает MoverComp.SetSimulation(*Simulation)
82   Записывает в NullMovementMode значение NewObject<UNullMovementMode>(&MoverComp, TEXT("NullMovementMode"), RF_Transient)
83   Записывает в ImmediateModeTransition значение NewObject<UImmediateMovementModeTransition>(&GetMoverComponent(), TEXT("ImmediateModeTransition"), RF_Transient)
84   Записывает в TransformOnInit значение GetMoverComponent().GetUpdatedComponentTransform()
87   Если ((World->GetNetMode() != ENetMode::NM_Standalone) && Chaos::FPhysicsSolverBase::IsNetworkPhysicsPredictionEnabled() && bIsUsingAsyncPhysics)
89     Записывает в NetworkPhysicsComponent значение NewObject<UNetworkPhysicsComponent>(GetOwner(), TEXT("PhysMover_NetworkPhysicsComponent"), RF_Transient)
92     Вызывает NetworkPhysicsComponent->SetNetAddressable()
93     Вызывает NetworkPhysicsComponent->SetIsReplicated(true)
94     Вызывает NetworkPhysicsComponent->RegisterComponent()
95     Если (!NetworkPhysicsComponent->HasBeenInitialized())
97       Вызывает NetworkPhysicsComponent->InitializeComponent()
99     Вызывает NetworkPhysicsComponent->Activate(/* bReset = */ true)
100     Вызывает NetworkPhysicsComponent->SetActionHandler(Simulation)
103     Вызывает NetworkPhysicsComponent->CreateDataHistory<UE::ChaosMover::FNetworkDataTraits>(this)
105     Если (NetworkPhysicsComponent->HasServerWorld())
107       Если (APawn* PawnOwner = Cast<APawn>(GetOwner()))
110         Вызывает PawnOwner->ReceiveControllerChangedDelegate.AddUniqueDynamic(this, &ThisClass::HandleOwningPawnControllerChanged_Server)
111         Вызывает HandleOwningPawnControllerChanged_Server(PawnOwner, nullptr, PawnOwner->Controller)
113       Иначе
116         Вызывает NetworkPhysicsComponent->SetIsRelayingLocalInputs(true)
```

<a id="sym-222469"></a>

## UChaosMoverBackendComponent::UninitializeComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 123 · function

```
void UChaosMoverBackendComponent::UninitializeComponent()
```

AST · строки 123–134

```
125 Если (NetworkPhysicsComponent)
127   Вызывает NetworkPhysicsComponent->SetActionHandler(nullptr)
128   Вызывает NetworkPhysicsComponent->RemoveDataHistory()
129   Вызывает NetworkPhysicsComponent->DestroyComponent()
130   Записывает в NetworkPhysicsComponent значение nullptr
133 Вызывает Super::UninitializeComponent()
```

<a id="sym-222470"></a>

## UChaosMoverBackendComponent::CreatePhysics

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 136 · function

```
void UChaosMoverBackendComponent::CreatePhysics()
```

AST · строки 136–152

```
139 Объявляет — Chaos::FPhysicsSolver* Solver = GetPhysicsSolver();
140 Объявляет — Chaos::FPBDRigidParticle* ControlledParticle = GetControlledParticle();
141 Объявляет — Chaos::FSingleParticlePhysicsProxy* ControlledParticleProxy = ControlledParticle ? static_cast<Chaos::FSingleParticlePhysicsProxy*>(ControlledParticle->GetProxy()) : nullptr;
142 Если (ControlledParticleProxy)
144   Вызывает ControlledParticle->SetSleepType(Chaos::ESleepType::NeverSleep)
149 Вызывает CreateCharacterGroundConstraint()
151 Вызывает CreateActuationConstraint()
```

<a id="sym-222471"></a>

## UChaosMoverBackendComponent::DestroyPhysics

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 154 · function

```
void UChaosMoverBackendComponent::DestroyPhysics()
```

AST · строки 154–159

```
157 Вызывает DestroyCharacterGroundConstraint()
158 Вызывает DestroyActuationConstraint()
```

<a id="sym-222472"></a>

## UChaosMoverBackendComponent::CreateCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 161 · function

```
void UChaosMoverBackendComponent::CreateCharacterGroundConstraint()
```

AST · строки 161–176

```
163 Если (Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
165   Если (Chaos::FPBDRigidParticle* ControlledParticle = GetControlledParticle())
167     Если (Chaos::FSingleParticlePhysicsProxy* ControlledParticleProxy = static_cast<Chaos::FSingleParticlePhysicsProxy*>(ControlledParticle->GetProxy()))
170       Записывает в CharacterGroundConstraint значение MakeUnique<Chaos::FCharacterGroundConstraint>()
171       Вызывает CharacterGroundConstraint->Init(ControlledParticleProxy)
172       Вызывает Solver->RegisterObject(CharacterGroundConstraint.Get())
```

<a id="sym-222473"></a>

## UChaosMoverBackendComponent::DestroyCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 178 · function

```
void UChaosMoverBackendComponent::DestroyCharacterGroundConstraint()
```

AST · строки 178–188

```
180 Если (Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
182   Если (CharacterGroundConstraint.IsValid())
185     Вызывает Solver->UnregisterObject(CharacterGroundConstraint.Release())
```

<a id="sym-222474"></a>

## UChaosMoverBackendComponent::CreateActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 190 · function

```
void UChaosMoverBackendComponent::CreateActuationConstraint()
```

AST · строки 190–223

```
192 Объявляет — const UMoverComponent& MoverComp = GetMoverComponent();
193 Если (Chaos::FPhysicsObject* PhysicsObject = GetPhysicsObject())
195   Объявляет — const FTransform ComponentWorldTransform = MoverComp.GetUpdatedComponent()->GetComponentTransform();
197   Объявляет — FPhysicsConstraintHandle Handle = FChaosEngineInterface::CreateConstraint(PhysicsObject, nullptr, FTransform::Identity, FTransform::Identity);
199   Объявляет — bool bIsConstraintValid = false;
200   Если (Handle.IsValid() && ensure(Handle->IsType(Chaos::EConstraintType::JointConstraintType)))
202     Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(Handle.Constraint))
205       Записывает в ActuationConstraintHandle значение Handle
206       Записывает в ActuationConstraintInstance.ConstraintHandle значение ActuationConstraintHandle
207       Вызывает Constraint->SetUserData(&ActuationConstraintPhysicsUserData/*has a (void*)FConstraintInstanceBase*/)
208       Записывает в bIsConstraintValid значение true
210       Если (Chaos::FPBDRigidParticle* EndpointParticle = Constraint->GetPhysicsBodies()[1]->GetParticle<Chaos::EThreadContext::External>()->CastToRigidParticle())
212         Вызывает EndpointParticle->SetX(ComponentWorldTransform.GetLocation())
213         Вызывает EndpointParticle->SetR(ComponentWorldTransform.GetRotation())
218   Если (!bIsConstraintValid)
220     Вызывает FChaosEngineInterface::ReleaseConstraint(Handle)
```

<a id="sym-222475"></a>

## UChaosMoverBackendComponent::DestroyActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 225 · function

```
void UChaosMoverBackendComponent::DestroyActuationConstraint()
```

AST · строки 225–231

```
227 Если (ActuationConstraintHandle.IsValid())
229   Вызывает FChaosEngineInterface::ReleaseConstraint(ActuationConstraintHandle)
```

<a id="sym-222476"></a>

## UChaosMoverBackendComponent::HandleOwningPawnControllerChanged_Server

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 233 · function

```
void UChaosMoverBackendComponent::HandleOwningPawnControllerChanged_Server(APawn * OwnerPawn,AController * OldController,AController * NewController)
```

AST · строки 233–240

```
236 Если (NetworkPhysicsComponent)
238   Вызывает NetworkPhysicsComponent->SetIsRelayingLocalInputs(!OwnerPawn->IsPlayerControlled())
```

<a id="sym-222477"></a>

## UChaosMoverBackendComponent::HandleUpdatedComponentPhysicsStateChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 242 · function

```
void UChaosMoverBackendComponent::HandleUpdatedComponentPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

AST · строки 242–254

```
244 Если (StateChange == EComponentPhysicsStateChange::Destroyed)
246   Записывает в bWantsDestroySim значение true
247   Вызывает DestroyPhysics()
249 Иначе
249   Если (StateChange == EComponentPhysicsStateChange::Created)
251     Записывает в bWantsCreateSim значение true
252     Вызывает CreatePhysics()
```

<a id="sym-222478"></a>

## UChaosMoverBackendComponent::GetPhysicsSolver

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 256 · function

```
Chaos::FPhysicsSolver * UChaosMoverBackendComponent::GetPhysicsSolver() const
```

AST · строки 256–266

```
258 Если (UWorld* World = GetWorld())
260   Если (FPhysScene* Scene = World->GetPhysicsScene())
262     Возвращает Scene->GetSolver()
265 Возвращает nullptr
```

<a id="sym-222479"></a>

## UChaosMoverBackendComponent::GetMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 268 · function

```
UMoverComponent & UChaosMoverBackendComponent::GetMoverComponent() const
```

Границы Ctags · строки 268–271

```
270 Возвращает *GetOuterUMoverComponent()
```

<a id="sym-222480"></a>

## UChaosMoverBackendComponent::GetPhysicsObject

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 273 · function

```
Chaos::FPhysicsObject * UChaosMoverBackendComponent::GetPhysicsObject() const
```

AST · строки 273–277

```
275 Объявляет — IPhysicsComponent* PhysicsComponent = Cast<IPhysicsComponent>(GetMoverComponent().GetUpdatedComponent());
276 Возвращает PhysicsComponent ? PhysicsComponent->GetPhysicsObjectByName(NAME_None) : nullptr
```

<a id="sym-222481"></a>

## UChaosMoverBackendComponent::GetControlledParticle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 279 · function

```
Chaos::FPBDRigidParticle * UChaosMoverBackendComponent::GetControlledParticle() const
```

AST · строки 279–289

```
281 Вызывает Chaos::EnsureIsInGameThreadContext()
283 Если (Chaos::FPhysicsObject* PhysicsObject = GetPhysicsObject())
285   Возвращает FPhysicsObjectExternalInterface::LockRead(PhysicsObject)->GetRigidParticle(PhysicsObject)
288 Возвращает nullptr
```

<a id="sym-222482"></a>

## UChaosMoverBackendComponent::InitSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 291 · function

```
void UChaosMoverBackendComponent::InitSimulation()
```

AST с фрагментами · строки 291–383

```
293 Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
295 Объявляет — Chaos::FCharacterGroundConstraintHandle* CharacterGroundConstraintHandle = nullptr;
296 Если (CharacterGroundConstraint)
298   Если (Chaos::FCharacterGroundConstraintProxy* Proxy = CharacterGroundConstraint->GetProxy<Chaos::FCharacterGroundConstraintProxy>())
300     Записывает в CharacterGroundConstraintHandle значение Proxy->GetPhysicsThreadAPI()
303 Если (!CharacterGroundConstraintHandle)
305   Завершает вызов без значения
308 Объявляет — Chaos::FPBDJointConstraintHandle* JointConstraintHandle = nullptr;
309 Объявляет — Chaos::FKinematicGeometryParticleHandle* JointEndPointParticle = nullptr;
310 Если (ActuationConstraintHandle.IsValid())
312   Если (Chaos::FJointConstraintPhysicsProxy* Proxy = ActuationConstraintHandle->GetProxy<Chaos::FJointConstraintPhysicsProxy>())
314     Записывает в JointConstraintHandle значение Proxy->GetHandle()
315     Если (Chaos::FSingleParticlePhysicsProxy* EndPointProxy = Proxy->GetConstraint()->GetKinematicEndPoint())
317       Записывает в JointEndPointParticle значение EndPointProxy->GetHandle_LowLevel()->CastToKinematicParticle()
321 Если (!JointConstraintHandle || !JointEndPointParticle)
323   Завершает вызов без значения
326 Объявляет — UChaosMoverSimulation::FInitParams Params;
327 Перебор — for (const TPair<FName, TObjectPtr<UBaseMovementMode>>& Pair : MoverComp.MovementModes)
329   Вызывает Params.ModesToRegister.Add(Pair.Key, TWeakObjectPtr<UBaseMovementMode>(Pair.Value.Get()))
331 Перебор — for (const TObjectPtr<UBaseMovementModeTransition>& Transition : MoverComp.Transitions)
333   Вызывает Params.TransitionsToRegister.Add(TWeakObjectPtr<UBaseMovementModeTransition>(Transition.Get()))
335 Записывает в Params.MovementMixer значение TWeakObjectPtr<UMovementMixer>(MoverComp.MovementMixer.Get())
336 Записывает в Params.ImmediateModeTransition значение TWeakObjectPtr<UImmediateMovementModeTransition>(ImmediateModeTransition.Get())
337 Записывает в Params.NullMovementMode значение TWeakObjectPtr<UNullMovementMode>(NullMovementMode.Get())
338 Записывает в Params.StartingMovementMode значение MoverComp.StartingMovementMode
339 Записывает в Params.CharacterGroundConstraintHandle значение CharacterGroundConstraintHandle
340 Записывает в Params.ActuationConstraintHandle значение JointConstraintHandle
341 Записывает в Params.ActuationConstraintEndPointParticleHandle значение JointEndPointParticle
342 Записывает в Params.TransformOnInit значение TransformOnInit
343 Записывает в Params.PhysicsObject значение GetPhysicsObject()
344 Записывает в Params.Solver значение GetPhysicsSolver()
345 Записывает в Params.World значение GetWorld()
346 Записывает в Params.bIsUsingAsyncPhysics значение bIsUsingAsyncPhysics
348 Вызывает SimOutputRecord.Clear()
350 Ветка препроцессора — #if !NO_LOGGING
353   Объявляет — const AActor* DebugOwner = MoverComp.GetOwner();
354   Объявляет — const UWorld* DebugWorld = DebugOwner ? DebugOwner->GetWorld() : nullptr;
355   Записывает в SimOutputRecord.DebugOwnerName значение FString::Printf(TEXT("%s[%s]"), *GetNameSafe(DebugOwner), DebugWorld ? *DebugWorld->GetOutermost()->GetName() : TEXT("null"))
357   Записывает в SimOutputRecord.DebugOwnerRole значение MoverComp.GetOwner() ? StaticEnum<ENetRole>()->GetNameStringByValue((int64)MoverComp.GetOwner()->GetLocalRole()) : TEXT("null")
358   Записывает в Simulation->DebugOwnerName значение SimOutputRecord.DebugOwnerName
359   Записывает в Simulation->DebugOwnerRole значение SimOutputRecord.DebugOwnerRole
362 Объявляет — UE::ChaosMover::FSimulationOutputData OutputData;
363 Объявляет — FMoverInputCmdContext UnusedInputCmd;
364 Объявляет — FMoverAuxStateContext UnusedAuxState;
365 Вызывает MoverComp.GetDefaultInputAndState(OUT UnusedInputCmd, OUT OutputData.SyncState, OUT UnusedAuxState)
366 Вызывает MoverComp.OnSimulationStateInitialized(OutputData.SyncState, UnusedAuxState)
368 Объявляет — FMoverTimeStep TimeStep;
369 Если (Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
371   Записывает в TimeStep.BaseSimTimeMs значение Solver->GetPhysicsResultsTime_External() * 1000.0
372   Записывает в TimeStep.ServerFrame значение Solver->GetCurrentFrame()
373   Записывает в TimeStep.StepMs значение Solver->GetAsyncDeltaTime() * 1000.0f
376 Вызывает SimOutputRecord.Add(TimeStep, OutputData)
378 Записывает в Params.InitialSyncState значение OutputData.SyncState
380 Вызывает Simulation->Init(Params)
382 Записывает в bWantsCreateSim значение false
```

<a id="sym-222483"></a>

## UChaosMoverBackendComponent::DeinitSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 385 · function

```
void UChaosMoverBackendComponent::DeinitSimulation()
```

AST · строки 385–389

```
387 Вызывает Simulation->Deinit()
388 Записывает в bWantsDestroySim значение false
```

<a id="sym-222484"></a>

## UChaosMoverBackendComponent::BeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 391 · function

```
void UChaosMoverBackendComponent::BeginPlay()
```

AST · строки 391–419

```
393 Вызывает Super::BeginPlay()
395 Если (UWorld* World = GetWorld(); World && World->IsGameWorld())
397   Если (UPrimitiveComponent* UpdatedPrimitiveComp = Cast<UPrimitiveComponent>(GetMoverComponent().GetUpdatedComponent()))
399     Если (!UpdatedPrimitiveComp->IsSimulatingPhysics())
401       Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosMoverBackend: Updated primitive component '%ls' on actor '%ls' does not have Simulate Physics enabled. ChaosMover requires updating the primitive component through physics, so 'Simulate Physics' must be enabled on the updated primitive component.", *GetNameSafe(UpdatedPrimitiveComp), *GetNameSafe(GetOwner()))
405   Вызывает CreatePhysics()
408   Если (UChaosMoverSubsystem* ChaosMoverSubsystem = UWorld::GetSubsystem<UChaosMoverSubsystem>(GetWorld()))
410     Вызывает ChaosMoverSubsystem->Register(this)
414   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(GetMoverComponent().GetUpdatedComponent()))
416     Вызывает PrimComp->OnComponentPhysicsStateChanged.AddUniqueDynamic(this, &ThisClass::HandleUpdatedComponentPhysicsStateChanged)
```

<a id="sym-222485"></a>

## UChaosMoverBackendComponent::EndPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 421 · function

```
void UChaosMoverBackendComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 421–437

```
423 Вызывает DeinitSimulation()
424 Вызывает DestroyPhysics()
426 Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(GetMoverComponent().GetUpdatedComponent()))
428   Вызывает PrimComp->OnComponentPhysicsStateChanged.RemoveDynamic(this, &ThisClass::HandleUpdatedComponentPhysicsStateChanged)
431 Если (UChaosMoverSubsystem* ChaosMoverSubsystem = UWorld::GetSubsystem<UChaosMoverSubsystem>(GetWorld()))
433   Вызывает ChaosMoverSubsystem->Unregister(this)
436 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-222486"></a>

## UChaosMoverBackendComponent::GetCurrentSimTimeMs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 439 · function

```
double UChaosMoverBackendComponent::GetCurrentSimTimeMs()
```

AST · строки 439–447

```
442 Если (const Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
444   Возвращает Solver->IsUsingAsyncResults() ? Solver->GetAsyncDeltaTime() * GetCurrentSimFrame() * 1000.0 : Solver->GetSolverTime() * 1000.0
446 Возвращает 0.0
```

<a id="sym-222487"></a>

## UChaosMoverBackendComponent::GetCurrentSimFrame

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 449 · function

```
int32 UChaosMoverBackendComponent::GetCurrentSimFrame()
```

AST · строки 449–457

```
452 Если (UWorld* World = GetWorld())
454   Возвращает UE::NetworkPhysicsUtils::GetUpcomingServerFrame_External(World)
456 Возвращает 0
```

<a id="sym-222488"></a>

## UChaosMoverBackendComponent::GetEventSchedulingMinDelaySeconds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 459 · function

```
float UChaosMoverBackendComponent::GetEventSchedulingMinDelaySeconds() const
```

AST · строки 459–474

```
463 Объявляет — float EventSchedulingMinDelaySeconds = 0.3f;
464 Если (UNetworkPhysicsSettingsComponent* NetworkPhysicsSettingsComponent = GetOwner()->FindComponentByClass<UNetworkPhysicsSettingsComponent>())
466   Записывает в EventSchedulingMinDelaySeconds значение NetworkPhysicsSettingsComponent->GetSettings().GeneralSettings.EventSchedulingMinDelaySeconds
468 Иначе
470   Записывает в EventSchedulingMinDelaySeconds значение UPhysicsSettings::Get()->PhysicsPrediction.MaxSupportedLatencyPrediction
473 Возвращает EventSchedulingMinDelaySeconds
```

<a id="sym-222489"></a>

## UChaosMoverBackendComponent::GetScheduledNetworkTime

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 476 · function

```
FMoverTime UChaosMoverBackendComponent::GetScheduledNetworkTime(const FMoverTime & Time) const
```

AST · строки 476–489

```
478 Объявляет — UWorld* World = GetWorld();
479 Объявляет — FPhysScene* Scene = World ? World->GetPhysicsScene() : nullptr;
480 Если (Chaos::FPhysicsSolver* Solver = Scene ? Scene->GetSolver() : nullptr)
482   Объявляет — const double DeltaTime = Solver->GetAsyncDeltaTime();
483   Объявляет — const int32 DelayFrames = (DeltaTime > UE_SMALL_NUMBER) ? FMath::CeilToInt32(GetEventSchedulingMinDelaySeconds() / DeltaTime) : 0;
484   Объявляет — const int32 ScheduledFrame = Time.FrameCount + DelayFrames;
486   Возвращает FMoverTime(ScheduledFrame, ScheduledFrame * DeltaTime * 1000)
488 Возвращает IMoverBackendLiaisonInterface::GetScheduledNetworkTime(Time)
```

<a id="sym-222490"></a>

## UChaosMoverBackendComponent::IsAsync

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 491 · function

```
bool UChaosMoverBackendComponent::IsAsync() const
```

AST · строки 491–494

```
493 Возвращает bIsUsingAsyncPhysics
```

<a id="sym-222491"></a>

## UChaosMoverBackendComponent::IsFixedDt

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 496 · function

```
bool UChaosMoverBackendComponent::IsFixedDt() const
```

AST · строки 496–499

```
498 Возвращает bIsUsingAsyncPhysics
```

<a id="sym-222492"></a>

## UChaosMoverBackendComponent::ShouldResim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 501 · function

```
bool UChaosMoverBackendComponent::ShouldResim() const
```

AST · строки 501–504

```
503 Возвращает Simulation ? Simulation->ShouldResim() : IMoverBackendLiaisonInterface::ShouldResim()
```

<a id="sym-222493"></a>

## UChaosMoverBackendComponent::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 506 · function

```
UChaosMoverSimulation * UChaosMoverBackendComponent::GetSimulation()
```

AST · строки 506–509

```
508 Возвращает Simulation
```

<a id="sym-222494"></a>

## UChaosMoverBackendComponent::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 511 · function

```
const UChaosMoverSimulation * UChaosMoverBackendComponent::GetSimulation() const
```

AST · строки 511–514

```
513 Возвращает Simulation
```

<a id="sym-222495"></a>

## UChaosMoverBackendComponent::ProduceInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 516 · function

```
void UChaosMoverBackendComponent::ProduceInputData(int32 PhysicsStep,int32 NumSteps,const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

AST · строки 516–643

```
518 Вызывает Chaos::EnsureIsInGameThreadContext()
521 Если (bWantsDestroySim)
523   Вызывает DeinitSimulation()
524   Завершает вызов без значения
526 Если (bWantsCreateSim)
528   Вызывает InitSimulation()
531 Если (bWantsCreateSim)
533   Завершает вызов без значения
536 Объявляет — const bool bIsGeneratingInputsLocally = !NetworkPhysicsComponent || NetworkPhysicsComponent->IsLocallyControlled();
537 Если (bIsGeneratingInputsLocally)
539   Вызывает GenerateInput(TimeStep, InputData)
542 Если (UE::ChaosMover::CVars::bEnableServerLaunchOverride)
544   Объявляет — const bool bIsServer = NetworkPhysicsComponent && NetworkPhysicsComponent->HasServerWorld();
545   Если (bIsServer)
547     Вызывает GenerateServerInput(TimeStep, InputData)
551 Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
554 Объявляет — FChaosMoverSimulationDefaultInputs& SimInputs = Simulation->GetLocalSimInput_Mutable().FindOrAddMutableDataByType<FChaosMoverSimulationDefaultInputs>();
555 Записывает в SimInputs.Gravity значение MoverComp.GetGravityAcceleration()
556 Записывает в SimInputs.UpDir значение MoverComp.GetUpDirection()
557 Записывает в SimInputs.bIsGeneratingInputsLocally значение bIsGeneratingInputsLocally
558 Объявляет — APawn* OwnerAsPawn = Cast<APawn>(GetOwner());
559 Записывает в SimInputs.bIsRemotelyControlled значение OwnerAsPawn ? (OwnerAsPawn->GetController() && !OwnerAsPawn->IsLocallyControlled()) : false
560 Записывает в SimInputs.OwningActor значение GetOwner()
561 Записывает в SimInputs.World значение GetWorld()
562 Записывает в SimInputs.AsyncNetworkPhysicsComponent значение NetworkPhysicsComponent ? NetworkPhysicsComponent->GetNetworkPhysicsComponent_Internal() : nullptr
563 Записывает в SimInputs.PrimaryVisualComponentRelativeTransform значение MoverComp.GetBaseVisualComponentTransform()
568 Если (bIsGeneratingInputsLocally)
570   Объявляет — FMoverMotionWarpingInputs& WarpInputs = InputData.InputCmd.InputCollection.FindOrAddMutableDataByType<FMoverMotionWarpingInputs>();
571   Вызывает WarpInputs.WarpTargets.Reset()
572   Если (const UMotionWarpingComponent* WarpComp = MoverComp.GetOwner()->GetComponentByClass<UMotionWarpingComponent>())
574     Перебор — for (const FMotionWarpingTarget& Target : WarpComp->GetWarpTargets())
576       Объявляет — FMoverResolvedWarpTarget& Resolved = WarpInputs.WarpTargets.AddDefaulted_GetRef();
577       Записывает в Resolved.Name значение Target.Name
578       Объявляет — const FTransform TargetTransform = Target.GetTargetTrasform();
579       Записывает в Resolved.Location значение TargetTransform.GetLocation()
580       Записывает в Resolved.Rotation значение TargetTransform.GetRotation()
585 Если (USceneComponent* UpdatedComponent = MoverComp.GetUpdatedComponent())
587   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(UpdatedComponent))
589     Записывает в SimInputs.CollisionQueryParams значение FCollisionQueryParams(SCENE_QUERY_STAT(ChaosMoverQuery), false, PrimComp->GetOwner())
590     Записывает в SimInputs.CollisionQueryParams.bTraceIntoSubComponents значение false
591     Записывает в SimInputs.CollisionResponseParams значение FCollisionResponseParams(ECR_Overlap)
592     Вызывает SimInputs.CollisionResponseParams.CollisionResponse.SetResponse(ECC_WorldStatic, ECR_Block)
593     Вызывает SimInputs.CollisionResponseParams.CollisionResponse.SetResponse(ECC_WorldDynamic, ECR_Block)
594     Вызывает SimInputs.CollisionResponseParams.CollisionResponse.SetResponse(ECC_Vehicle, ECR_Block)
595     Вызывает SimInputs.CollisionResponseParams.CollisionResponse.SetResponse(ECC_Destructible, ECR_Block)
596     Вызывает SimInputs.CollisionResponseParams.CollisionResponse.SetResponse(ECC_PhysicsBody, ECR_Block)
597     Вызывает PrimComp->InitSweepCollisionParams(SimInputs.CollisionQueryParams, SimInputs.CollisionResponseParams)
599     Записывает в SimInputs.CollisionChannel значение PrimComp->GetCollisionObjectType()
600     Вызывает PrimComp->CalcBoundingCylinder(SimInputs.PawnCollisionRadius, SimInputs.PawnCollisionHalfHeight)
602   Если (IPhysicsComponent* PhysComp = Cast<IPhysicsComponent>(UpdatedComponent))
604     Записывает в SimInputs.PhysicsObject значение PhysComp->GetPhysicsObjectById(0)
606   Если (const APhysicsVolume* CurPhysVolume = UpdatedComponent->GetPhysicsVolume())
608     Записывает в SimInputs.PhysicsObjectGravity значение CurPhysVolume->GetGravityZ()
614 Вызывает MoverComp.FlushPendingMoveRegistrations()
618 Если (const TArray<TObjectPtr<ULayeredMoveLogic>>* RegisteredMoves = MoverComp.GetRegisteredMoves())
620   Вызывает Simulation->SetRegisteredMoves(*RegisteredMoves)
624 Вызывает CullPastDueLocalSimInputMoves()
629 Вызывает InjectInstantMovementEffectsIntoSim(InputData)
630 Вызывает InjectLayeredMovesIntoSim(InputData)
631 Вызывает InjectLayeredMoveInstancesIntoSim(InputData)
634 Если (const UChaosCharacterMoverComponent* ChaosCharacterMoverComp = Cast<UChaosCharacterMoverComponent>(&MoverComp))
636   Вызывает ChaosCharacterMoverComp->ProduceLocalInput(Simulation->GetLocalSimInput_Mutable())
639 Если (MoverComp.OnPreSimulationTick.IsBound())
641   Вызывает MoverComp.OnPreSimulationTick.Broadcast(TimeStep, InputData.InputCmd)
```

<a id="sym-222496"></a>

## UChaosMoverBackendComponent::GenerateInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 645 · function

```
void UChaosMoverBackendComponent::GenerateInput(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

AST · строки 645–649

```
647 Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
648 Вызывает MoverComp.ProduceInput(TimeStep.StepMs, &InputData.InputCmd)
```

<a id="sym-222497"></a>

## UChaosMoverBackendComponent::GenerateServerInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 651 · function

```
void UChaosMoverBackendComponent::GenerateServerInput(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

AST · строки 651–659

```
653 Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
655 Если (UChaosCharacterMoverComponent* CharacterMoverComp = Cast<UChaosCharacterMoverComponent>(&MoverComp))
657   Вызывает CharacterMoverComp->ProduceServerInput(TimeStep.StepMs, &InputData.InputCmd)
```

<a id="sym-222498"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 661 · function

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

AST · строки 661–690

```
663 Объявляет — const bool bIsGeneratingInputsLocally = !NetworkPhysicsComponent || NetworkPhysicsComponent->IsLocallyControlled();
665 Объявляет — TArray<FScheduledInstantMovementEffect> Effects = Simulation->ConsumeQueuedInstantMovementEffects();
666 Если (!Effects.IsEmpty())
668   Если (UE::ChaosMover::CVars::bNetworkInstantMovementEffectsWithSimActions && NetworkPhysicsComponent)
673     Вызывает InjectInstantMovementEffectsAsActions(Effects)
675   Иначе
675     Если (bIsGeneratingInputsLocally)
680       Вызывает InjectInstantMovementEffectsIntoInput(OutInputData, Effects)
682     Иначе
687       Вызывает InjectInstantMovementEffectsIntoLocalSimInput(Effects)
```

<a id="sym-222499"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 692 · function

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FScheduledInstantMovementEffect> & Effects)
```

AST · строки 692–696

```
694 Объявляет — FChaosNetInstantMovementEffectsQueue& NetInstantMovementEffectsQueue = OutInputData.InputCmd.InputCollection.FindOrAddMutableDataByType<FChaosNetInstantMovementEffectsQueue>();
695 Вызывает ConvertToSerializable(Effects, NetInstantMovementEffectsQueue)
```

<a id="sym-222500"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 698 · function

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoLocalSimInput(const TArray<FScheduledInstantMovementEffect> & Effects)
```

AST · строки 698–708

```
700 Объявляет — FMoverDataCollection& LocalSimInput = Simulation->GetLocalSimInput_Mutable();
701 Объявляет — FChaosMoverSimulationDefaultInputs& SimInputs = LocalSimInput.FindOrAddMutableDataByType<FChaosMoverSimulationDefaultInputs>();
702 Объявляет — ENetMode NetMode = SimInputs.OwningActor ? SimInputs.OwningActor->GetNetMode() : NM_MAX;
703 Если (NetMode == NM_DedicatedServer || (NetMode == NM_ListenServer && !SimInputs.bIsRemotelyControlled))
705   Объявляет — FChaosNetInstantMovementEffectsQueue& NetInstantMovementEffectsQueue = LocalSimInput.FindOrAddMutableDataByType<FChaosNetInstantMovementEffectsQueue>();
706   Вызывает ConvertToSerializable(Effects, NetInstantMovementEffectsQueue)
```

<a id="sym-222501"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 710 · function

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsAsActions(const TArray<FScheduledInstantMovementEffect> & Effects)
```

AST · строки 710–746

```
712 Если (!NetworkPhysicsComponent)
714   Завершает вызов без значения
717 Перебор — for (const FScheduledInstantMovementEffect& Scheduled : Effects)
719   Если (!Scheduled.Effect.IsValid())
721     Переходит к следующей итерации — continue;
724   Объявляет — const UScriptStruct* ScriptStruct = Scheduled.Effect->GetScriptStruct();
725   Если (!ensure(ScriptStruct))
727     Переходит к следующей итерации — continue;
730   Объявляет — FChaosMoverInstantMovementEffectAction Action;
733   Записывает в Action.AuthorStyle значение FNetworkPhysicsActionPayload::EActionAuthorStyle::Proposed
735   Объявляет — TUniquePtr<FInstantMovementEffect> Cloned(Scheduled.Effect.Get()->Clone());
736   Вызывает Action.Effect.InitializeAsScriptStruct(ScriptStruct, reinterpret_cast<const uint8*>(Cloned.Get()))
739   Вызывает NetworkPhysicsComponent->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, 0.f, /* bReliable = */ true)
741   Ветка препроцессора — #if !UE_BUILD_SHIPPING
742     Вызывает UE_LOGF(LogChaosMover, Verbose, "UChaosMoverBackendComponent: Scheduling instant effect as sim action [%ls]: %ls.", *Scheduled.SchedulingInfo.ToString(), Scheduled.Effect.IsValid() ? *Scheduled.Effect->ToSimpleString() : TEXT("INVALID INSTANT EFFECT"))
```

<a id="sym-222502"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 748 · function

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FScheduledInstantMovementEffect> & ScheduledInstantMovementEffects,FChaosNetInstantMovementEffectsQueue & OutNetInstantMovementEffectsQueue)
```

AST · строки 748–765

```
750 Вызывает OutNetInstantMovementEffectsQueue.Effects.Empty()
751 Перебор — for (const FScheduledInstantMovementEffect& ScheduledEffect : ScheduledInstantMovementEffects)
753   Объявляет — uint8 UniqueID = GetNextUniqueSimCommandID();
756   Вызывает OutNetInstantMovementEffectsQueue.Add(ScheduledEffect, /*bShouldRollBack = */false, UniqueID)
758   Ветка препроцессора — #if !UE_BUILD_SHIPPING
759     Объявляет — ENetMode NetMode = GetWorld() ? GetWorld()->GetNetMode() : NM_MAX;
760     Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) UChaosMoverBackendComponent: Transferring Instant Effect Scheduled [%ls] (Assigning Net ID %d) from the mover component to the async simulation: %ls.", *ToString(NetMode), *ScheduledEffect.SchedulingInfo.ToString(), UniqueID, ScheduledEffect.Effect.IsValid() ? *ScheduledEffect.Effect->ToSimpleString() : TEXT("INVALID INSTANT EFFECT"))
```

<a id="sym-222503"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 767 · function

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

AST · строки 767–796

```
769 Объявляет — const bool bIsGeneratingInputsLocally = !NetworkPhysicsComponent || NetworkPhysicsComponent->IsLocallyControlled();
771 Объявляет — TArray<FScheduledLayeredMove> Moves = Simulation->ConsumeQueuedLayeredMoves();
772 Если (!Moves.IsEmpty())
774   Если (UE::ChaosMover::CVars::bNetworkMovesWithSimActions && NetworkPhysicsComponent)
779     Вызывает InjectLayeredMovesAsActions(Moves)
781   Иначе
781     Если (bIsGeneratingInputsLocally)
786       Вызывает InjectLayeredMovesIntoInput(OutInputData, Moves)
788     Иначе
793       Вызывает InjectLayeredMovesIntoLocalSimInput(Moves)
```

<a id="sym-222504"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 800 · function

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FScheduledLayeredMove> & Moves)
```

AST · строки 800–804

```
802 Объявляет — FChaosNetLayeredMovesQueue& NetLayeredMovesQueue = OutInputData.InputCmd.InputCollection.FindOrAddMutableDataByType<FChaosNetLayeredMovesQueue>();
803 Вызывает ConvertToSerializable(Moves, NetLayeredMovesQueue)
```

<a id="sym-222505"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 808 · function

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoLocalSimInput(const TArray<FScheduledLayeredMove> & Moves)
```

AST · строки 808–818

```
810 Объявляет — FMoverDataCollection& LocalSimInput = Simulation->GetLocalSimInput_Mutable();
811 Объявляет — FChaosMoverSimulationDefaultInputs& SimInputs = LocalSimInput.FindOrAddMutableDataByType<FChaosMoverSimulationDefaultInputs>();
812 Объявляет — ENetMode NetMode = SimInputs.OwningActor ? SimInputs.OwningActor->GetNetMode() : NM_MAX;
813 Если (NetMode == NM_DedicatedServer || (NetMode == NM_ListenServer && !SimInputs.bIsRemotelyControlled))
815   Объявляет — FChaosNetLayeredMovesQueue& NetLayeredMovesQueue = LocalSimInput.FindOrAddMutableDataByType<FChaosNetLayeredMovesQueue>();
816   Вызывает ConvertToSerializable(Moves, NetLayeredMovesQueue)
```

<a id="sym-222506"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 820 · function

```
void UChaosMoverBackendComponent::InjectLayeredMovesAsActions(const TArray<FScheduledLayeredMove> & Moves)
```

AST · строки 820–859

```
822 Если (!NetworkPhysicsComponent)
824   Завершает вызов без значения
827 Объявляет — const TArray<FScheduledLayeredMove>& ScheduledLayeredMoves = Moves;
829 Перебор — for (const FScheduledLayeredMove& Scheduled : ScheduledLayeredMoves)
831   Если (!Scheduled.Move.IsValid())
833     Переходит к следующей итерации — continue;
836   Объявляет — const FLayeredMoveBase* MovePtr = Scheduled.Move.Get();
837   Объявляет — const UScriptStruct* ScriptStruct = MovePtr->GetScriptStruct();
838   Если (!ensure(ScriptStruct))
840     Переходит к следующей итерации — continue;
843   Объявляет — FChaosMoverLayeredMoveAction Action;
846   Записывает в Action.AuthorStyle значение FNetworkPhysicsActionPayload::EActionAuthorStyle::Proposed
848   Объявляет — TUniquePtr<FLayeredMoveBase> Cloned(MovePtr->Clone());
849   Вызывает Action.Move.InitializeAsScriptStruct(ScriptStruct, reinterpret_cast<const uint8*>(Cloned.Get()))
852   Вызывает NetworkPhysicsComponent->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, 0.f, /* bReliable = */ true)
854   Ветка препроцессора — #if !UE_BUILD_SHIPPING
855     Вызывает UE_LOGF(LogChaosMover, Verbose, "UChaosMoverBackendComponent: Scheduling layered move as sim action [%ls]: %ls.", *Scheduled.SchedulingInfo.ToString(), MovePtr->ToSimpleString().IsEmpty() ? TEXT("UNKNOWN MOVE") : *MovePtr->ToSimpleString())
```

<a id="sym-222507"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 861 · function

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesAsActions(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

AST · строки 861–904

```
863 Если (!NetworkPhysicsComponent)
865   Завершает вызов без значения
868 Перебор — for (const FChaosScheduledLayeredMoveInstance& Scheduled : ScheduledInstances)
870   Если (!Scheduled.Move.IsValid() || !Scheduled.Move->HasLogic())
872     Переходит к следующей итерации — continue;
875   Объявляет — const FLayeredMoveInstancedData* DataPtr = Scheduled.Move->GetMoveData();
876   Если (!ensure(DataPtr))
878     Переходит к следующей итерации — continue;
881   Объявляет — const UScriptStruct* DataScriptStruct = DataPtr->GetScriptStruct();
882   Если (!ensure(DataScriptStruct))
884     Переходит к следующей итерации — continue;
887   Объявляет — FChaosMoverLayeredMoveInstanceAction Action;
890   Записывает в Action.AuthorStyle значение FNetworkPhysicsActionPayload::EActionAuthorStyle::Proposed
891   Записывает в Action.MoveLogicClass значение const_cast<UClass*>(Scheduled.Move->GetLogicClass())
893   Объявляет — TUniquePtr<FLayeredMoveInstancedData> Cloned(DataPtr->Clone());
894   Вызывает Action.InstancedData.InitializeAsScriptStruct(DataScriptStruct, reinterpret_cast<const uint8*>(Cloned.Get()))
897   Вызывает NetworkPhysicsComponent->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, 0.f, /* bReliable = */ true)
899   Ветка препроцессора — #if !UE_BUILD_SHIPPING
900     Вызывает UE_LOGF(LogChaosMover, Verbose, "UChaosMoverBackendComponent: Scheduling layered move instance as sim action [%ls]: LogicClass=%ls.", *Scheduled.SchedulingInfo.ToString(), Scheduled.Move->GetLogicClass() ? *Scheduled.Move->GetLogicClass()->GetName() : TEXT("null"))
```

<a id="sym-222508"></a>

## UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 906 · function

```
void UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves()
```

AST · строки 906–926

```
908 Объявляет — const int32 CurrentServerFrame = GetCurrentSimFrame();
909 Объявляет — FMoverDataCollection& LocalSimInput = Simulation->GetLocalSimInput_Mutable();
911 Если (FChaosNetLayeredMovesQueue* Queue = LocalSimInput.FindMutableDataByType<FChaosNetLayeredMovesQueue>())
913   Вызывает Queue->Moves.RemoveAll([CurrentServerFrame](const FChaosNetLayeredMove& Move) { return Move.ExecutionServerFrame < CurrentServerFrame; })
919 Если (FChaosNetLayeredMoveInstancesQueue* Queue = LocalSimInput.FindMutableDataByType<FChaosNetLayeredMoveInstancesQueue>())
921   Вызывает Queue->Moves.RemoveAll([CurrentServerFrame](const FChaosNetLayeredMoveInstance& Move) { return Move.ExecutionServerFrame < CurrentServerFrame; })
```

<a id="sym-222509"></a>

## UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves::__anonb1c20b230102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 914 · function

```
UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves::__anonb1c20b230102(const FChaosNetLayeredMove& Move)
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — [CurrentServerFrame]
915 Возвращает Move.ExecutionServerFrame < CurrentServerFrame
```

<a id="sym-222510"></a>

## UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves::__anonb1c20b230202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 922 · function

```
UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves::__anonb1c20b230202(const FChaosNetLayeredMoveInstance& Move)
```

Лямбда AST · строки 922–924

```
921 Захват лямбды — [CurrentServerFrame]
923 Возвращает Move.ExecutionServerFrame < CurrentServerFrame
```

<a id="sym-222511"></a>

## UChaosMoverBackendComponent::QueueLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 928 · function

```
void UChaosMoverBackendComponent::QueueLayeredMoveInstance(TSharedPtr<FLayeredMoveInstance> Move)
```

AST · строки 928–935

```
930 Вызывает ensure(IsInGameThread())
931 Если (Simulation)
933   Вызывает Simulation->QueueLayeredMoveInstance(Move)
```

<a id="sym-222512"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 937 · function

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

AST · строки 937–975

```
939 Объявляет — TArray<TSharedPtr<FLayeredMoveInstance>> RawInstances = Simulation->ConsumeQueuedLayeredMoveInstances();
940 Если (RawInstances.IsEmpty())
942   Завершает вызов без значения
947 Объявляет — const FMoverTime IssuanceTime = FMoverTime(GetCurrentSimFrame(), /* TimeMs = */ 0.0);
948 Объявляет — const FMoverTime ExecutionTime = GetScheduledNetworkTime(IssuanceTime);
949 Объявляет — TArray<FChaosScheduledLayeredMoveInstance> ScheduledInstances;
950 Вызывает ScheduledInstances.Reserve(RawInstances.Num())
951 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& MoveInstance : RawInstances)
953   Объявляет — FChaosScheduledLayeredMoveInstance& Scheduled = ScheduledInstances.AddDefaulted_GetRef();
954   Записывает в Scheduled.bShouldRollBack значение false
955   Записывает в Scheduled.SchedulingInfo значение FMoverSchedulingInfo(IssuanceTime, ExecutionTime, /* bIsFixedDt = */ true)
956   Записывает в Scheduled.Move значение MoveInstance
959 Объявляет — const bool bIsGeneratingInputsLocally = !NetworkPhysicsComponent || NetworkPhysicsComponent->IsLocallyControlled();
960 Если (UE::ChaosMover::CVars::bNetworkMovesWithSimActions && NetworkPhysicsComponent)
965   Вызывает InjectLayeredMoveInstancesAsActions(ScheduledInstances)
967 Иначе
967   Если (bIsGeneratingInputsLocally)
969     Вызывает InjectLayeredMoveInstancesIntoInput(OutInputData, ScheduledInstances)
971   Иначе
973     Вызывает InjectLayeredMoveInstancesIntoLocalSimInput(ScheduledInstances)
```

<a id="sym-222513"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 977 · function

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

AST · строки 977–981

```
979 Объявляет — FChaosNetLayeredMoveInstancesQueue& NetQueue = OutInputData.InputCmd.InputCollection.FindOrAddMutableDataByType<FChaosNetLayeredMoveInstancesQueue>();
980 Вызывает ConvertToSerializable(ScheduledInstances, NetQueue)
```

<a id="sym-222514"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 983 · function

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoLocalSimInput(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

AST · строки 983–993

```
985 Объявляет — FMoverDataCollection& LocalSimInput = Simulation->GetLocalSimInput_Mutable();
986 Объявляет — FChaosMoverSimulationDefaultInputs& SimInputs = LocalSimInput.FindOrAddMutableDataByType<FChaosMoverSimulationDefaultInputs>();
987 Объявляет — ENetMode NetMode = SimInputs.OwningActor ? SimInputs.OwningActor->GetNetMode() : NM_MAX;
988 Если (NetMode == NM_DedicatedServer || (NetMode == NM_ListenServer && !SimInputs.bIsRemotelyControlled))
990   Объявляет — FChaosNetLayeredMoveInstancesQueue& NetQueue = LocalSimInput.FindOrAddMutableDataByType<FChaosNetLayeredMoveInstancesQueue>();
991   Вызывает ConvertToSerializable(ScheduledInstances, NetQueue)
```

<a id="sym-222515"></a>

## UChaosMoverBackendComponent::GetNextUniqueSimCommandID

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 995 · function

```
uint8 UChaosMoverBackendComponent::GetNextUniqueSimCommandID()
```

AST · строки 995–1004

```
997 Объявляет — uint8 UniqueID = NextUniqueSimCommandID++;
998 Если (UniqueID == 0xFF)
1000   Записывает в UniqueID значение 0
1001   Записывает в NextUniqueSimCommandID значение 1
1003 Возвращает UniqueID
```

<a id="sym-222516"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 1006 · function

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FScheduledLayeredMove> & ScheduledLayeredMoves,FChaosNetLayeredMovesQueue & OutNetLayeredMovesQueue)
```

AST · строки 1006–1023

```
1008 Вызывает OutNetLayeredMovesQueue.Moves.Empty()
1009 Перебор — for (const FScheduledLayeredMove& ScheduledMove : ScheduledLayeredMoves)
1011   Объявляет — uint8 UniqueID = GetNextUniqueSimCommandID();
1014   Вызывает OutNetLayeredMovesQueue.Add(ScheduledMove, /*bShouldRollBack = */false, UniqueID)
1016   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1017     Объявляет — ENetMode NetMode = GetWorld() ? GetWorld()->GetNetMode() : NM_MAX;
1018     Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) UChaosMoverBackendComponent: Transferring move scheduled [%ls] (Assigning Net ID %d) from the mover component to the async simulation: %ls.", *ToString(NetMode), *ScheduledMove.SchedulingInfo.ToString(), UniqueID, ScheduledMove.Move.IsValid() ? *ScheduledMove.Move->ToSimpleString() : TEXT("INVALID MOVE"))
```

<a id="sym-222517"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 1025 · function

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledMoveInstances,FChaosNetLayeredMoveInstancesQueue & OutNetQueue)
```

AST · строки 1025–1038

```
1027 Вызывает OutNetQueue.Moves.Empty()
1028 Перебор — for (const FChaosScheduledLayeredMoveInstance& ScheduledMove : ScheduledMoveInstances)
1030   Объявляет — uint8 UniqueID = GetNextUniqueSimCommandID();
1031   Вызывает OutNetQueue.Add(ScheduledMove, ScheduledMove.bShouldRollBack, UniqueID)
1032   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1033     Объявляет — ENetMode NetMode = GetWorld() ? GetWorld()->GetNetMode() : NM_MAX;
1034     Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) UChaosMoverBackendComponent: Transferring Move Instance scheduled [%ls] (Assigning Net ID %d) from the backend to the async simulation.", *ToString(NetMode), *ScheduledMove.SchedulingInfo.ToString(), UniqueID)
```

<a id="sym-222518"></a>

## UChaosMoverBackendComponent::ConsumeOutputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 1040 · function

```
void UChaosMoverBackendComponent::ConsumeOutputData(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 1040–1062

```
1042 Вызывает Chaos::EnsureIsInGameThreadContext()
1044 Если (bWantsCreateSim)
1046   Завершает вызов без значения
1049 Если (OutputData.IsValid())
1051   Вызывает SimOutputRecord.Add(TimeStep, OutputData)
1053   Если (!TimeStep.bIsResimulating)
1055     Записывает в PreRollbackTimeStep значение TimeStep
1059   Вызывает MOVER_TAG_LOG(LogChaosMover, "[GT:Consume] Actor=%s Role=%s Frame=%d TimeMs=%.3f IsResim=%d IsFirstResim=%d | EventsInRecord=%d", *Simulation->DebugOwnerName, *Simulation->DebugOwnerRole, TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, (int32)TimeStep.bIsResimulating, (int32)TimeStep.bIsFirstResimFrame, 0)
```

<a id="sym-222519"></a>

## UChaosMoverBackendComponent::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 1064 · function

```
void UChaosMoverBackendComponent::OnSimulationRollback(const FMoverSyncState & NewSyncState,const FMoverTimeStep & NewBaseTimeStep,const FMoverTimeStep & InPreRollbackTimeStep)
```

AST · строки 1064–1077

```
1066 Вызывает Chaos::EnsureIsInGameThreadContext()
1072 Вызывает SimOutputRecord.PruneEventsFromFrame(NewBaseTimeStep.ServerFrame)
1075 Вызывает MOVER_TAG_LOG(LogChaosMover, "[GT:SimRecordPrune] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d | pruned events with ServerFrame>=%d", *Simulation->DebugOwnerName, *Simulation->DebugOwnerRole, NewBaseTimeStep.ServerFrame, (int32)NewBaseTimeStep.bIsResimulating, (int32)true, NewBaseTimeStep.ServerFrame)
```

<a id="sym-222520"></a>

## UChaosMoverBackendComponent::FinalizeFrame

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverBackend.cpp, строка 1079 · function

```
void UChaosMoverBackendComponent::FinalizeFrame(double ResultsTimeInMs)
```

AST · строки 1079–1137

```
1081 Вызывает Chaos::EnsureIsInGameThreadContext()
1083 Если (bWantsCreateSim)
1085   Завершает вызов без значения
1088 Объявляет — Chaos::FPhysicsSolver* Solver = GetPhysicsSolver();
1089 Если (!Solver)
1091   Завершает вызов без значения
1094 Объявляет — UMoverComponent& MoverComp = GetMoverComponent();
1096 Объявляет — FMoverTimeStep TimeStep;
1097 Объявляет — UE::ChaosMover::FSimulationOutputData InterpolatedOutput;
1099 Объявляет — const double AtBaseTimeMs = ResultsTimeInMs - Solver->GetAsyncDeltaTime() * 1000.0;
1102 Вызывает MOVER_TAG_LOG(LogChaosMover, "[GT:Finalize] Actor=%s Role=%s AtTimeMs=%.3f", *SimOutputRecord.DebugOwnerName, *Simulation->DebugOwnerRole, AtBaseTimeMs)
1104 Вызывает SimOutputRecord.CreateInterpolatedResult(AtBaseTimeMs, /*OUT*/ TimeStep, /*OUT*/ InterpolatedOutput)
1108 Объявляет — FMoverDefaultSyncState& TransformSyncState = InterpolatedOutput.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
1109 Если (Chaos::FPBDRigidParticle* Particle = GetControlledParticle())
1111   Вызывает TransformSyncState.SetTransforms_WorldSpace( Particle->GetX(), FRotator(Particle->GetR()), Particle->GetV(), FMath::RadiansToDegrees(Particle->GetW()), TransformSyncState.GetMovementBase(), TransformSyncState.GetMovementBaseBoneName())
1119   Если (!Chaos::FVec3::IsNearlyEqual(Chaos::FVec3(TransformSyncState.GetLocation_WorldSpace()), Particle->GetX(), UE_KINDA_SMALL_NUMBER))
1121     Вызывает UE_LOGF(LogChaosMover, Warning, "SyncState location (%ls) differs from particle location (%ls)", *TransformSyncState.GetLocation_WorldSpace().ToString(), *Particle->GetX().ToString())
1125 Вызывает MoverComp.SetSimulationOutput(TimeStep, InterpolatedOutput)
1127 Если (MoverComp.OnPostSimulationTick.IsBound())
1129   Вызывает MoverComp.OnPostSimulationTick.Broadcast(TimeStep)
1132 Если (MoverComp.OnPostFinalize.IsBound())
1134   Объявляет — FMoverAuxStateContext UnusedAuxStateContext;
1135   Вызывает MoverComp.OnPostFinalize.Broadcast(InterpolatedOutput.SyncState, UnusedAuxStateContext)
```

<a id="sym-222521"></a>

## UChaosMoverSubsystem::DoesSupportWorldType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 18 · function

```
bool UChaosMoverSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 18–21

```
20 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::PIE
```

<a id="sym-222522"></a>

## UChaosMoverSubsystem::OnWorldBeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 23 · function

```
void UChaosMoverSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 23–37

```
25 Вызывает Super::OnWorldBeginPlay(InWorld)
27 Если (FPhysScene* PhysScene = InWorld.GetPhysicsScene())
29   Записывает в PhysScenePostTickCallbackHandle значение PhysScene->OnPhysScenePostTick.AddUObject(this, &UChaosMoverSubsystem::OnPostPhysicsTick)
31   Если (Chaos::FPhysicsSolver* Solver = PhysScene->GetSolver())
33     Записывает в AsyncCallback значение Solver->CreateAndRegisterSimCallbackObject_External<UE::ChaosMover::FAsyncCallback>()
34     Вызывает AsyncCallback->SetSubsystem(this)
```

<a id="sym-222523"></a>

## UChaosMoverSubsystem::Deinitialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 39 · function

```
void UChaosMoverSubsystem::Deinitialize()
```

AST · строки 39–63

```
41 Если (UWorld* World = GetWorld())
43   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
45     Если (PhysScenePostTickCallbackHandle.IsValid())
47       Вызывает PhysScene->OnPhysScenePostTick.Remove(PhysScenePostTickCallbackHandle)
50     Если (Chaos::FPhysicsSolver* Solver = PhysScene->GetSolver())
52       Если (AsyncCallback)
54         Вызывает AsyncCallback->SetSubsystem(nullptr)
55         Вызывает Solver->UnregisterAndFreeSimCallbackObject_External(AsyncCallback)
56         Записывает в AsyncCallback значение nullptr
62 Вызывает Super::Deinitialize()
```

<a id="sym-222524"></a>

## UChaosMoverSubsystem::Register

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 65 · function

```
void UChaosMoverSubsystem::Register(TWeakObjectPtr<UChaosMoverBackendComponent> InBackend)
```

AST · строки 65–100

```
67 Если (Backends.Num() == 0 && InBackend.IsValid())
69   Если (UWorld* World = GetWorld())
71     Объявляет — UPhysicsSettings* PhysicsSettings = UPhysicsSettings::Get();
72     Объявляет — bool bProjectSettingAsyncEnabled = PhysicsSettings ? PhysicsSettings->bTickPhysicsAsync : false;
73     Объявляет — bool bProjectSettingPhysicsPredictionEnabled = PhysicsSettings ? PhysicsSettings->PhysicsPrediction.bEnablePhysicsPrediction : false;
75     Если (PhysicsSettings)
77       Если (World->GetNetMode() != ENetMode::NM_Standalone)
79         Если (!bProjectSettingAsyncEnabled)
81           Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosMoverSubsystem: bTickPhysicsAsync project setting is disabled. bTickPhysicsAsync is required for networked physics to replicate correctly. Enable 'Tick Physics Async' in Project Settings > Engine > Physics.")
82           Ветка препроцессора — #if !UE_BUILD_SHIPPING
83             Вызывает UE_DEBUG_BREAK()
87         Если (!bProjectSettingPhysicsPredictionEnabled)
89           Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosMoverSubsystem: bEnablePhysicsPrediction project setting is disabled. Enable 'Enable Physics Prediction' in Project Settings > Engine > Physics.")
90           Ветка препроцессора — #if !UE_BUILD_SHIPPING
91             Вызывает UE_DEBUG_BREAK()
99 Вызывает Backends.AddUnique(InBackend)
```

<a id="sym-222525"></a>

## UChaosMoverSubsystem::Unregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 102 · function

```
void UChaosMoverSubsystem::Unregister(TWeakObjectPtr<UChaosMoverBackendComponent> InBackend)
```

Передаёт управление Backends.Remove с аргументами InBackend. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Backends.Remove(InBackend)
```

<a id="sym-222526"></a>

## UChaosMoverSubsystem::ValidateAndGetBackends

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 107 · function

```
TArray<TWeakObjectPtr<UChaosMoverBackendComponent>> & UChaosMoverSubsystem::ValidateAndGetBackends()
```

Границы Ctags · строки 107–115

```
110 Вызывает Backends.RemoveAllSwap([](const TWeakObjectPtr<UChaosMoverBackendComponent> Backend) { return !Backend.IsValid(); })
114 Возвращает Backends
```

<a id="sym-222527"></a>

## UChaosMoverSubsystem::ValidateAndGetBackends::__anone53e3f8a0102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 110 · function

```
UChaosMoverSubsystem::ValidateAndGetBackends::__anone53e3f8a0102(const TWeakObjectPtr<UChaosMoverBackendComponent> Backend)
```

Лямбда AST · строки 110–112

```
110 Захват лямбды — []
111 Возвращает !Backend.IsValid()
```

<a id="sym-222528"></a>

## UChaosMoverSubsystem::OnPostPhysicsTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 117 · function

```
void UChaosMoverSubsystem::OnPostPhysicsTick(FChaosScene * Scene)
```

AST · строки 117–170

```
119 Если (!AsyncCallback)
121   Завершает вызов без значения
124 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMover_OnPostPhysicsTick)
126 Объявляет — const bool ForceSingleThread = UE::ChaosMover::CVars::bForceSingleThreadedGT;
131 Цикл с условием — while (Chaos::TSimCallbackOutputHandle<UE::ChaosMover::FAsyncCallbackOutput> AsyncOutput = AsyncCallback->PopOutputData_External())
133   Объявляет — auto LambdaParallelUpdate = [&AsyncOutput](int32 Idx) { if (UChaosMoverBackendComponent* Backend = AsyncOutput->Backends[Idx].Get()) { // In the async path, UMoverComponent::OnSimulationRollback is never called on the GT. // The subsystem is the first to know about a rollback via bIsFirstResimFrame, so // notify the backend here before consuming output for this resim sequence. if (AsyncOutput->TimeStep[Idx].bIsFirstResimFrame) { Backend->OnSimulationRollback(AsyncOutput->RollbackNewSyncState[Idx], AsyncOutput->TimeStep[Idx], Backend->GetPreRollbackTimeStep()); } Backend->ConsumeOutputData(AsyncOutput->TimeStep[Idx], AsyncOutput->OutputData[Idx]); } };
149   Вызывает Chaos::PhysicsParallelFor(AsyncOutput->Backends.Num(), LambdaParallelUpdate, ForceSingleThread)
152 Объявляет — double ResultsTimeInMs = 0.0;
153 Если (Scene)
155   Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
157     Записывает в ResultsTimeInMs значение Solver->GetPhysicsResultsTime_External() * 1000.0
162 Объявляет — auto LambdaParallelUpdate = [this, ResultsTimeInMs](int32 Idx) { if (UChaosMoverBackendComponent* Backend = Backends[Idx].Get()) { Backend->FinalizeFrame(ResultsTimeInMs); } };
169 Вызывает Chaos::PhysicsParallelFor(Backends.Num(), LambdaParallelUpdate, ForceSingleThread)
```

<a id="sym-222529"></a>

## UChaosMoverSubsystem::OnPostPhysicsTick::__anone53e3f8a0202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 133 · function

```
UChaosMoverSubsystem::OnPostPhysicsTick::__anone53e3f8a0202(int32 Idx)
```

Лямбда AST · строки 133–146

```
133 Захват лямбды — [&AsyncOutput]
134 Если (UChaosMoverBackendComponent* Backend = AsyncOutput->Backends[Idx].Get())
139   Если (AsyncOutput->TimeStep[Idx].bIsFirstResimFrame)
141     Вызывает Backend->OnSimulationRollback(AsyncOutput->RollbackNewSyncState[Idx], AsyncOutput->TimeStep[Idx], Backend->GetPreRollbackTimeStep())
144   Вызывает Backend->ConsumeOutputData(AsyncOutput->TimeStep[Idx], AsyncOutput->OutputData[Idx])
```

<a id="sym-222530"></a>

## UChaosMoverSubsystem::OnPostPhysicsTick::__anone53e3f8a0302

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 162 · function

```
UChaosMoverSubsystem::OnPostPhysicsTick::__anone53e3f8a0302(int32 Idx)
```

Лямбда AST · строки 162–167

```
162 Захват лямбды — [this, ResultsTimeInMs]
163 Если (UChaosMoverBackendComponent* Backend = Backends[Idx].Get())
165   Вызывает Backend->FinalizeFrame(ResultsTimeInMs)
```

<a id="sym-222531"></a>

## UChaosMoverSubsystem::GetNetworkPhysicsTickOffset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 172 · function

```
int32 UChaosMoverSubsystem::GetNetworkPhysicsTickOffset() const
```

AST · строки 172–183

```
174 Если (UWorld* World = GetWorld())
176   Если (APlayerController* PlayerController = World->GetFirstPlayerController())
178     Возвращает PlayerController->GetNetworkPhysicsTickOffset()
182 Возвращает 0
```

<a id="sym-222532"></a>

## UChaosMoverSubsystem::GetMoverTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.cpp, строка 185 · function

```
FMoverTimeStep UChaosMoverSubsystem::GetMoverTimeStep() const
```

AST · строки 185–222

```
187 Объявляет — FMoverTimeStep TimeStep;
188 Если (UWorld* World = GetWorld())
190   Если (FPhysScene* Scene = World->GetPhysicsScene())
192     Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
194       Записывает в TimeStep.BaseSimTimeMs значение Solver->GetPhysicsResultsTime_External() * 1000.0
196       Если (Solver->IsUsingAsyncResults())
198         Объявляет — const float AsyncDt = Solver->GetAsyncDeltaTime();
199         Если (AsyncDt > UE_SMALL_NUMBER)
201           Записывает в TimeStep.ServerFrame значение FMath::FloorToInt(Solver->GetPhysicsResultsTime_External() / AsyncDt)
203         Иначе
205           Записывает в TimeStep.ServerFrame значение Solver->GetCurrentFrame()
208         Записывает в TimeStep.StepMs значение AsyncDt * 1000.0f
210       Иначе
212         Записывает в TimeStep.ServerFrame значение Solver->GetCurrentFrame()
213         Записывает в TimeStep.StepMs значение FMath::Clamp(World->GetDeltaSeconds(), Solver->GetMinDeltaTime_External(), Solver->GetMaxDeltaTime_External()) * 1000.0f
216       Обновляет TimeStep.ServerFrame операцией += с GetNetworkPhysicsTickOffset()
221 Возвращает TimeStep
```

<a id="sym-222533"></a>

## UChaosMoverSubsystem::Register

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 26 · prototype

```
void UChaosMoverSubsystem::Register(TWeakObjectPtr<UChaosMoverBackendComponent> Backend)
```

[Разбор связанной реализации](symbols-0223.md#sym-222524)

<a id="sym-222534"></a>

## UChaosMoverSubsystem::Unregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 27 · prototype

```
void UChaosMoverSubsystem::Unregister(TWeakObjectPtr<UChaosMoverBackendComponent> Backend)
```

[Разбор связанной реализации](symbols-0223.md#sym-222525)

<a id="sym-222535"></a>

## UChaosMoverSubsystem::ValidateAndGetBackends

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 30 · prototype

```
TArray<TWeakObjectPtr<UChaosMoverBackendComponent>> & UChaosMoverSubsystem::ValidateAndGetBackends()
```

[Разбор связанной реализации](symbols-0223.md#sym-222526)

Комментарий исходника

```
Remove invalid backends before returning
```

<a id="sym-222536"></a>

## UChaosMoverSubsystem::GetMoverTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 32 · prototype

```
FMoverTimeStep UChaosMoverSubsystem::GetMoverTimeStep() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222532)

<a id="sym-222537"></a>

## UChaosMoverSubsystem::GetNetworkPhysicsTickOffset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 33 · prototype

```
int32 UChaosMoverSubsystem::GetNetworkPhysicsTickOffset() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222531)

<a id="sym-222538"></a>

## UChaosMoverSubsystem::DoesSupportWorldType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 36 · prototype

```
bool UChaosMoverSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222521)

<a id="sym-222539"></a>

## UChaosMoverSubsystem::OnWorldBeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 37 · prototype

```
void UChaosMoverSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0223.md#sym-222522)

<a id="sym-222540"></a>

## UChaosMoverSubsystem::Deinitialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 38 · prototype

```
void UChaosMoverSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0223.md#sym-222523)

<a id="sym-222541"></a>

## UChaosMoverSubsystem::OnPostPhysicsTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/ChaosMoverSubsystem.h, строка 40 · prototype

```
void UChaosMoverSubsystem::OnPostPhysicsTick(FChaosScene * Scene)
```

[Разбор связанной реализации](symbols-0223.md#sym-222528)

<a id="sym-222542"></a>

## FNetworkChaosMoverInputData::ApplyData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 10 · function

```
void FNetworkChaosMoverInputData::ApplyData(UActorComponent * NetworkComponent) const
```

AST · строки 10–16

```
12 Если (UChaosMoverBackendComponent* BackendComp = Cast<UChaosMoverBackendComponent>(NetworkComponent))
14   Вызывает BackendComp->GetSimulation()->ApplyNetInputData(InputCmdContext)
```

<a id="sym-222543"></a>

## FNetworkChaosMoverInputData::BuildData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 18 · function

```
void FNetworkChaosMoverInputData::BuildData(const UActorComponent * NetworkComponent)
```

AST · строки 18–24

```
20 Если (const UChaosMoverBackendComponent* BackendComp = Cast<const UChaosMoverBackendComponent>(NetworkComponent))
22   Вызывает BackendComp->GetSimulation()->BuildNetInputData(InputCmdContext)
```

<a id="sym-222544"></a>

## FNetworkChaosMoverInputData::DecayData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 26 · function

```
void FNetworkChaosMoverInputData::DecayData(float DecayAmount)
```

Передаёт управление InputCmdContext.InputCollection.Decay с аргументами DecayAmount. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает InputCmdContext.InputCollection.Decay(DecayAmount)
```

<a id="sym-222545"></a>

## FNetworkChaosMoverInputData::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 31 · function

```
bool FNetworkChaosMoverInputData::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

AST · строки 31–45

```
33 Вызывает SerializeFrames(Ar)
34 Если (PackageMap)
36   Вызывает InputCmdContext.NetSerialize(FNetSerializeParams(Ar, PackageMap))
37   Записывает в bOutSuccess значение !Ar.IsError()
39 Иначе
41   Записывает в bOutSuccess значение false
44 Возвращает bOutSuccess
```

<a id="sym-222546"></a>

## FNetworkChaosMoverInputData::InterpolateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 47 · function

```
void FNetworkChaosMoverInputData::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

AST · строки 47–54

```
49 Объявляет — const FNetworkChaosMoverInputData& MinDataInput = static_cast<const FNetworkChaosMoverInputData&>(MinData);
50 Объявляет — const FNetworkChaosMoverInputData& MaxDataInput = static_cast<const FNetworkChaosMoverInputData&>(MaxData);
52 Объявляет — const float LerpFactor = (LocalFrame - MinDataInput.LocalFrame) / (MaxDataInput.LocalFrame - MinDataInput.LocalFrame);
53 Вызывает InputCmdContext.InputCollection.Interpolate(MinDataInput.InputCmdContext.InputCollection, MaxDataInput.InputCmdContext.InputCollection, LerpFactor)
```

<a id="sym-222547"></a>

## FNetworkChaosMoverInputData::MergeData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 56 · function

```
void FNetworkChaosMoverInputData::MergeData(const FNetworkPhysicsData & FromData)
```

AST · строки 56–60

```
58 Объявляет — const FNetworkChaosMoverInputData& TypedFrom = static_cast<const FNetworkChaosMoverInputData&>(FromData);
59 Вызывает InputCmdContext.InputCollection.Merge(TypedFrom.InputCmdContext.InputCollection)
```

<a id="sym-222548"></a>

## FNetworkChaosMoverInputData::ValidateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 62 · function

```
void FNetworkChaosMoverInputData::ValidateData(const UActorComponent * NetworkComponent)
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-222549"></a>

## FNetworkChaosMoverInputData::CompareData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 67 · function

```
bool FNetworkChaosMoverInputData::CompareData(const FNetworkPhysicsData & PredictedData)
```

AST · строки 67–71

```
69 Объявляет — const FMoverInputCmdContext& PredictedInputCmd = static_cast<const FNetworkChaosMoverInputData&>(PredictedData).InputCmdContext;
70 Возвращает !PredictedInputCmd.InputCollection.ShouldReconcile(InputCmdContext.InputCollection)
```

<a id="sym-222550"></a>

## FNetworkChaosMoverInputData::DebugData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 73 · function

```
const FString FNetworkChaosMoverInputData::DebugData()
```

AST · строки 73–78

```
75 Объявляет — TAnsiStringBuilder<256> StringBuilder;
76 Вызывает InputCmdContext.ToString(StringBuilder)
77 Возвращает FString::Printf(TEXT("FNetworkChaosMoverInputData:\n%hs"), *StringBuilder)
```

<a id="sym-222551"></a>

## FNetworkChaosMoverStateData::ApplyData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 83 · function

```
void FNetworkChaosMoverStateData::ApplyData(UActorComponent * NetworkComponent) const
```

AST · строки 83–92

```
85 Если (NetworkComponent)
87   Если (UChaosMoverBackendComponent* BackendComp = Cast<UChaosMoverBackendComponent>(NetworkComponent))
89     Вызывает BackendComp->GetSimulation()->ApplyNetStateData(SyncState)
```

<a id="sym-222552"></a>

## FNetworkChaosMoverStateData::BuildData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 94 · function

```
void FNetworkChaosMoverStateData::BuildData(const UActorComponent * NetworkComponent)
```

AST · строки 94–103

```
96 Если (NetworkComponent)
98   Если (const UChaosMoverBackendComponent* BackendComp = Cast<const UChaosMoverBackendComponent>(NetworkComponent))
100     Вызывает BackendComp->GetSimulation()->BuildNetStateData(SyncState)
```

<a id="sym-222553"></a>

## FNetworkChaosMoverStateData::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 105 · function

```
bool FNetworkChaosMoverStateData::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

AST · строки 105–120

```
107 Вызывает SerializeFrames(Ar)
108 Если (PackageMap)
110   Объявляет — FNetSerializeParams Params(Ar, PackageMap);
111   Вызывает SyncState.NetSerialize(Params)
112   Записывает в bOutSuccess значение !Ar.IsError()
114 Иначе
116   Записывает в bOutSuccess значение false
119 Возвращает bOutSuccess
```

<a id="sym-222554"></a>

## FNetworkChaosMoverStateData::InterpolateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 122 · function

```
void FNetworkChaosMoverStateData::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

AST · строки 122–129

```
124 Объявляет — const FNetworkChaosMoverStateData& MinState = static_cast<const FNetworkChaosMoverStateData&>(MinData);
125 Объявляет — const FNetworkChaosMoverStateData& MaxState = static_cast<const FNetworkChaosMoverStateData&>(MaxData);
127 Объявляет — const float LerpFactor = (LocalFrame - MinState.LocalFrame) / (MaxState.LocalFrame - MinState.LocalFrame);
128 Вызывает SyncState.Interpolate(&MinState.SyncState, &MaxState.SyncState, LerpFactor)
```

<a id="sym-222555"></a>

## FNetworkChaosMoverStateData::CompareData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 131 · function

```
bool FNetworkChaosMoverStateData::CompareData(const FNetworkPhysicsData & PredictedData)
```

AST · строки 131–135

```
133 Объявляет — const FMoverSyncState& PredictedSyncState = static_cast<const FNetworkChaosMoverStateData&>(PredictedData).SyncState;
134 Возвращает !PredictedSyncState.ShouldReconcile(SyncState)
```

<a id="sym-222556"></a>

## FNetworkChaosMoverStateData::DebugData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.cpp, строка 137 · function

```
const FString FNetworkChaosMoverStateData::DebugData()
```

AST · строки 137–142

```
139 Объявляет — TAnsiStringBuilder<256> StringBuilder;
140 Вызывает SyncState.ToString(StringBuilder)
141 Возвращает FString::Printf(TEXT("FNetworkChaosMoverStateData:\n%hs"), *StringBuilder)
```

<a id="sym-222557"></a>

## FNetworkChaosMoverInputData::ApplyData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 19 · prototype

```
void FNetworkChaosMoverInputData::ApplyData(UActorComponent * NetworkComponent) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222542)

Комментарий исходника

```
Apply the data onto the network physics component
```

<a id="sym-222558"></a>

## FNetworkChaosMoverInputData::BuildData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 22 · prototype

```
void FNetworkChaosMoverInputData::BuildData(const UActorComponent * NetworkComponent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222543)

Комментарий исходника

```
Build the data from the network physics component
```

<a id="sym-222559"></a>

## FNetworkChaosMoverInputData::DecayData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 25 · prototype

```
void FNetworkChaosMoverInputData::DecayData(float DecayAmount)
```

[Разбор связанной реализации](symbols-0223.md#sym-222544)

Комментарий исходника

```
Decay input during resimulation and forward prediction
```

<a id="sym-222560"></a>

## FNetworkChaosMoverInputData::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 28 · prototype

```
bool FNetworkChaosMoverInputData::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222545)

Комментарий исходника

```
Serialize data function that will be used to transfer the struct across the network
```

<a id="sym-222561"></a>

## FNetworkChaosMoverInputData::InterpolateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 31 · prototype

```
void FNetworkChaosMoverInputData::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222546)

Комментарий исходника

```
Interpolate the data in between two inputs data
```

<a id="sym-222562"></a>

## FNetworkChaosMoverInputData::MergeData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 34 · prototype

```
void FNetworkChaosMoverInputData::MergeData(const FNetworkPhysicsData & FromData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222547)

Комментарий исходника

```
Merge data into this input
```

<a id="sym-222563"></a>

## FNetworkChaosMoverInputData::ValidateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 37 · prototype

```
void FNetworkChaosMoverInputData::ValidateData(const UActorComponent * NetworkComponent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222548)

Комментарий исходника

```
Check input data is valid - Input is send from client to server, no need to make sure it's reasonable
```

<a id="sym-222564"></a>

## FNetworkChaosMoverInputData::CompareData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 39 · prototype

```
bool FNetworkChaosMoverInputData::CompareData(const FNetworkPhysicsData & PredictedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222549)

<a id="sym-222565"></a>

## FNetworkChaosMoverInputData::DebugData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 42 · prototype

```
const FString FNetworkChaosMoverInputData::DebugData()
```

[Разбор связанной реализации](symbols-0223.md#sym-222550)

Комментарий исходника

```
Return string with debug information
```

<a id="sym-222566"></a>

## FNetworkChaosMoverStateData::ApplyData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 63 · prototype

```
void FNetworkChaosMoverStateData::ApplyData(UActorComponent * NetworkComponent) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222551)

Комментарий исходника

```
Apply the data onto the network physics component
```

<a id="sym-222567"></a>

## FNetworkChaosMoverStateData::BuildData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 66 · prototype

```
void FNetworkChaosMoverStateData::BuildData(const UActorComponent * NetworkComponent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222552)

Комментарий исходника

```
Build the data from the network physics component
```

<a id="sym-222568"></a>

## FNetworkChaosMoverStateData::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 69 · prototype

```
bool FNetworkChaosMoverStateData::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222553)

Комментарий исходника

```
Serialize data function that will be used to transfer the struct across the network
```

<a id="sym-222569"></a>

## FNetworkChaosMoverStateData::InterpolateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 72 · prototype

```
void FNetworkChaosMoverStateData::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222554)

Комментарий исходника

```
Interpolate the data in between two inputs data
```

<a id="sym-222570"></a>

## FNetworkChaosMoverStateData::CompareData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 74 · prototype

```
bool FNetworkChaosMoverStateData::CompareData(const FNetworkPhysicsData & PredictedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222555)

<a id="sym-222571"></a>

## FNetworkChaosMoverStateData::DebugData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Backends/NetworkChaosMoverData.h, строка 77 · prototype

```
const FString FNetworkChaosMoverStateData::DebugData()
```

[Разбор связанной реализации](symbols-0223.md#sym-222556)

Комментарий исходника

```
Return string with debug information
```

<a id="sym-222572"></a>

## UChaosCompositeMovementMode::UChaosCompositeMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 11 · function

```
UChaosCompositeMovementMode::UChaosCompositeMovementMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bSupportsAsync значение true
```

<a id="sym-222573"></a>

## UChaosCompositeMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 17 · function

```
void UChaosCompositeMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 17–30

```
19 Вызывает Super::OnRegistered(ModeName, SimContext)
21 Если (MoveExecutor && Simulation)
23   Вызывает MoveExecutor->SetSimulation(Simulation)
26 Если (MoveExecutor)
28   Вызывает MoveExecutor->OnModeRegistered(ModeName)
```

<a id="sym-222574"></a>

## UChaosCompositeMovementMode::OnUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 32 · function

```
void UChaosCompositeMovementMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 32–41

```
34 Если (MoveExecutor)
36   Вызывает MoveExecutor->OnModeUnregistered()
37   Вызывает MoveExecutor->SetSimulation(nullptr)
40 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-222575"></a>

## UChaosCompositeMovementMode::Activate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 43 · function

```
void UChaosCompositeMovementMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 43–56

```
45 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
47 Записывает в bMoveSourceEnded значение false
49 Если (MoveSource && Simulation)
51   Объявляет — FMoverTime SimTime;
52   Записывает в SimTime.TimeMs значение Context.EventTimeMs
53   Записывает в SimTime.FrameCount значение Context.ServerFrame
54   Вызывает MoveSource->OnStart_Async(Simulation->GetBlackboard_Mutable(), SimTime)
```

<a id="sym-222576"></a>

## UChaosCompositeMovementMode::Deactivate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 58 · function

```
void UChaosCompositeMovementMode::Deactivate(const FMoverEventContext & Context,FName InNextModeName,const FMoverSimContext & SimContext)
```

AST · строки 58–66

```
60 Если (MoveSource && Simulation && !bMoveSourceEnded)
62   Вызывает MoveSource->OnEnd_Async(Simulation->GetBlackboard_Mutable(), Context.EventTimeMs)
65 Вызывает Super::Deactivate(Context, InNextModeName, SimContext)
```

<a id="sym-222577"></a>

## UChaosCompositeMovementMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 68 · function

```
void UChaosCompositeMovementMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 68–77

```
70 Если (!MoveSource)
72   Завершает вызов без значения
75 Объявляет — UMoverBlackboard* SimBlackboard = Simulation ? Simulation->GetBlackboard_Mutable() : nullptr;
76 Вызывает MoveSource->GenerateMove_Async(StartState, TimeStep, SimBlackboard, OutProposedMove)
```

<a id="sym-222578"></a>

## UChaosCompositeMovementMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 79 · function

```
void UChaosCompositeMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 79–104

```
81 Если (MoveExecutor)
83   Вызывает MoveExecutor->ExecuteMove_Async(Params, OutputState)
85 Иначе
87   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCompositeMovementMode (%ls): No MoveExecutor set. Mode will do nothing.", *GetName())
90 Если (MoveSource)
92   Объявляет — const double CurrentSimTimeMs = Params.TimeStep.BaseSimTimeMs;
93   Если (!bMoveSourceEnded && MoveSource->IsFinished(CurrentSimTimeMs))
95     Записывает в bMoveSourceEnded значение true
96     Вызывает MoveSource->OnEnd_Async(Params.SimBlackboard, CurrentSimTimeMs)
98     Если (!NextModeName.IsNone())
100       Записывает в OutputState.MovementEndState.NextModeName значение NextModeName
```

<a id="sym-222579"></a>

## UChaosCompositeMovementMode::CollectSimulationInterfaces

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosCompositeMovementMode.cpp, строка 106 · function

```
void UChaosCompositeMovementMode::CollectSimulationInterfaces(FChaosMoverSimulationInterfaceCache & OutCache)
```

AST · строки 106–118

```
108 Вызывает Super::CollectSimulationInterfaces(OutCache)
110 Если (IChaosPreSimulationTickInterface* PreSim = Cast<IChaosPreSimulationTickInterface>(MoveExecutor))
112   Вызывает OutCache.PreSimInterfaces.AddUnique(PreSim)
114 Если (IChaosPostSimulationTickInterface* PostSim = Cast<IChaosPostSimulationTickInterface>(MoveExecutor))
116   Вызывает OutCache.PostSimInterfaces.AddUnique(PostSim)
```

<a id="sym-222580"></a>

## UChaosLayeredMoveSource::OnStart_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosLayeredMoveSource.cpp, строка 9 · function

```
void UChaosLayeredMoveSource::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

AST · строки 9–15

```
11 Если (FLayeredMoveBase* Move = LayeredMove.GetMutablePtr<FLayeredMoveBase>())
13   Вызывает Move->StartMove_Async(SimBlackboard, SimTime)
```

<a id="sym-222581"></a>

## UChaosLayeredMoveSource::GenerateMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosLayeredMoveSource.cpp, строка 17 · function

```
void UChaosLayeredMoveSource::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 17–23

```
19 Если (FLayeredMoveBase* Move = LayeredMove.GetMutablePtr<FLayeredMoveBase>())
21   Вызывает Move->GenerateMove_Async(StartState, TimeStep, SimBlackboard, OutProposedMove)
```

<a id="sym-222582"></a>

## UChaosLayeredMoveSource::IsFinished

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosLayeredMoveSource.cpp, строка 25 · function

```
bool UChaosLayeredMoveSource::IsFinished(double CurrentSimTimeMs) const
```

AST · строки 25–33

```
27 Если (const FLayeredMoveBase* Move = LayeredMove.GetPtr<FLayeredMoveBase>())
29   Возвращает Move->IsFinished(CurrentSimTimeMs)
32 Возвращает true
```

<a id="sym-222583"></a>

## UChaosLayeredMoveSource::OnEnd_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosLayeredMoveSource.cpp, строка 35 · function

```
void UChaosLayeredMoveSource::OnEnd_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

AST · строки 35–41

```
37 Если (FLayeredMoveBase* Move = LayeredMove.GetMutablePtr<FLayeredMoveBase>())
39   Вызывает Move->EndMove_Async(SimBlackboard, CurrentSimTimeMs)
```

<a id="sym-222584"></a>

## UChaosLayeredMoveSource::AppendMontageOutputEntry

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosLayeredMoveSource.cpp, строка 43 · function

```
void UChaosLayeredMoveSource::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

AST · строки 43–49

```
45 Если (const FLayeredMove_MontageStateProvider* MontageMove = LayeredMove.GetPtr<FLayeredMove_MontageStateProvider>())
47   Вызывает MontageMove->AppendMontageOutputEntry(OutEntries, TimeStep)
```

<a id="sym-222585"></a>

## UChaosMovementMode::UChaosMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementMode.cpp, строка 18 · function

```
UChaosMovementMode::UChaosMovementMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer) , Simulation(nullptr)
21 Пустое тело функции.
```

<a id="sym-222586"></a>

## UChaosMovementMode::SetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementMode.cpp, строка 24 · function

```
void UChaosMovementMode::SetSimulation(UChaosMoverSimulation * InSimulation)
```

AST · строки 24–34

```
26 Записывает в Simulation значение InSimulation
27 Перебор — for (TObjectPtr<UBaseMovementModeTransition>& Transition : Transitions)
29   Если (UChaosMovementModeTransition* ChaosTransition = Cast<UChaosMovementModeTransition>(Transition.Get()))
31     Вызывает ChaosTransition->SetSimulation(InSimulation)
```

<a id="sym-222587"></a>

## UChaosMovementMode::CollectSimulationInterfaces

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementMode.cpp, строка 36 · function

```
void UChaosMovementMode::CollectSimulationInterfaces(FChaosMoverSimulationInterfaceCache & OutCache)
```

AST · строки 36–46

```
38 Если (IChaosPreSimulationTickInterface* PreSim = Cast<IChaosPreSimulationTickInterface>(this))
40   Вызывает OutCache.PreSimInterfaces.AddUnique(PreSim)
42 Если (IChaosPostSimulationTickInterface* PostSim = Cast<IChaosPostSimulationTickInterface>(this))
44   Вызывает OutCache.PostSimInterfaces.AddUnique(PostSim)
```

<a id="sym-222588"></a>

## UChaosMovementMode::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementMode.cpp, строка 49 · function

```
EDataValidationResult UChaosMovementMode::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 49–64

```
51 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
53 Если (const UMoverComponent* MoverComponent = GetMoverComponent())
55   Объявляет — const UClass* BackendClass = MoverComponent->BackendClass;
56   Если (BackendClass && !BackendClass->IsChildOf<UChaosMoverBackendComponent>())
58     Вызывает Context.AddError(NSLOCTEXT("ChaosMover", "ChaosMovementModeHasValidBackend", "Chaos movement modes need to have a backend class that supports Chaos Physics (UChaosMoverBackendComponent)."))
59     Записывает в Result значение EDataValidationResult::Invalid
63 Возвращает Result
```

<a id="sym-222589"></a>

## UChaosMovementModeTransition::UChaosMovementModeTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementModeTransition.cpp, строка 17 · function

```
UChaosMovementModeTransition::UChaosMovementModeTransition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer) , Simulation(nullptr)
20 Пустое тело функции.
```

<a id="sym-222590"></a>

## UChaosMovementModeTransition::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMovementModeTransition.cpp, строка 24 · function

```
EDataValidationResult UChaosMovementModeTransition::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 24–39

```
26 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
28 Если (const UMoverComponent* MoverComponent = GetMoverComponent())
30   Объявляет — const UClass* BackendClass = MoverComponent->BackendClass;
31   Если (BackendClass && !BackendClass->IsChildOf<UChaosMoverBackendComponent>())
33     Вызывает Context.AddError(NSLOCTEXT("ChaosMover", "ChaosMovementModeTransitionHasValidBackend", "Chaos movement mode transitions need to have a backend class that supports Chaos Physics (UChaosMoverBackendComponent)."))
34     Записывает в Result значение EDataValidationResult::Invalid
38 Возвращает Result
```

<a id="sym-222591"></a>

## __anone75e3fdb0111::GetNetworkPhysicsComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 17 · function

```
UNetworkPhysicsComponent * __anone75e3fdb0111::GetNetworkPhysicsComponent(UMoverComponent * MoverComponent)
```

AST · строки 17–21

```
19 Объявляет — AActor* Owner = MoverComponent ? MoverComponent->GetOwner() : nullptr;
20 Возвращает Owner ? Owner->FindComponentByClass<UNetworkPhysicsComponent>() : nullptr
```

<a id="sym-222592"></a>

## __anone75e3fdb0111::GetSchedulingDelaySeconds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 23 · function

```
float __anone75e3fdb0111::GetSchedulingDelaySeconds(UMoverComponent * MoverComponent)
```

AST · строки 23–33

```
25 Объявляет — AActor* Owner = MoverComponent ? MoverComponent->GetOwner() : nullptr;
26 Если (!Owner)
26   Возвращает 0.3f
28 Если (UNetworkPhysicsSettingsComponent* SettingsComp = Owner->FindComponentByClass<UNetworkPhysicsSettingsComponent>())
30   Возвращает SettingsComp->GetSettings().GeneralSettings.EventSchedulingMinDelaySeconds
32 Возвращает UPhysicsSettings::Get()->PhysicsPrediction.MaxSupportedLatencyPrediction
```

<a id="sym-222593"></a>

## __anone75e3fdb0111::EnqueueLayeredMoveAction_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 35 · function

```
void __anone75e3fdb0111::EnqueueLayeredMoveAction_Authority(UMoverComponent * MoverComponent,void * MovePtr,FStructProperty * StructProp,FProperty * MostRecentProp,float DelaySeconds,const TCHAR * CallerName)
```

AST · строки 35–59

```
38 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FLayeredMoveBase::StaticStruct());
39 Если (!ensureMsgf(bHasValidStructProp && MovePtr, TEXT("An invalid type (%s) was sent to %s. A struct derived from FLayeredMoveBase is required."), StructProp ? *GetNameSafe(StructProp->Struct) : *MostRecentProp->GetClass()->GetName(), CallerName))
43   Завершает вызов без значения
46 Объявляет — AActor* Owner = MoverComponent ? MoverComponent->GetOwner() : nullptr;
47 Если (!MoverComponent || !Owner || !Owner->HasAuthority())
47   Завершает вызов без значения
49 Объявляет — UNetworkPhysicsComponent* NetPhysics = GetNetworkPhysicsComponent(MoverComponent);
50 Если (!ensure(NetPhysics))
50   Завершает вызов без значения
52 Операция — using EActionAuthorStyle = FNetworkPhysicsActionPayload::EActionAuthorStyle;
53 Объявляет — FChaosMoverLayeredMoveAction Action;
54 Записывает в Action.AuthorStyle значение EActionAuthorStyle::Authority
55 Объявляет — TUniquePtr<FLayeredMoveBase> Cloned(reinterpret_cast<FLayeredMoveBase*>(MovePtr)->Clone());
56 Вызывает Action.Move.InitializeAsScriptStruct(StructProp->Struct, reinterpret_cast<const uint8*>(Cloned.Get()))
58 Вызывает NetPhysics->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, DelaySeconds, /* bReliable = */ true)
```

<a id="sym-222594"></a>

## __anone75e3fdb0111::EnqueueLayeredMoveInstanceAction_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 61 · function

```
void __anone75e3fdb0111::EnqueueLayeredMoveInstanceAction_Authority(UMoverComponent * MoverComponent,TSubclassOf<ULayeredMoveLogic> MoveLogicClass,FLayeredMoveInstancedData & InstancedData,float DelaySeconds)
```

AST · строки 61–78

```
64 Объявляет — AActor* Owner = MoverComponent ? MoverComponent->GetOwner() : nullptr;
65 Если (!MoverComponent || !Owner || !Owner->HasAuthority())
65   Завершает вызов без значения
67 Объявляет — UNetworkPhysicsComponent* NetPhysics = GetNetworkPhysicsComponent(MoverComponent);
68 Если (!ensure(NetPhysics))
68   Завершает вызов без значения
70 Операция — using EActionAuthorStyle = FNetworkPhysicsActionPayload::EActionAuthorStyle;
71 Объявляет — FChaosMoverLayeredMoveInstanceAction Action;
72 Записывает в Action.AuthorStyle значение EActionAuthorStyle::Authority
73 Записывает в Action.MoveLogicClass значение MoveLogicClass
74 Объявляет — TUniquePtr<FLayeredMoveInstancedData> Cloned(InstancedData.Clone());
75 Вызывает Action.InstancedData.InitializeAsScriptStruct(Cloned->GetScriptStruct(), reinterpret_cast<const uint8*>(Cloned.Get()))
77 Вызывает NetPhysics->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, DelaySeconds, /* bReliable = */ true)
```

<a id="sym-222595"></a>

## __anone75e3fdb0111::EnqueueInstantMovementEffectAction_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 80 · function

```
void __anone75e3fdb0111::EnqueueInstantMovementEffectAction_Authority(UMoverComponent * MoverComponent,void * EffectPtr,FStructProperty * StructProp,FProperty * MostRecentProp,float DelaySeconds,const TCHAR * CallerName)
```

AST · строки 80–104

```
83 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FInstantMovementEffect::StaticStruct());
84 Если (!ensureMsgf(bHasValidStructProp && EffectPtr, TEXT("An invalid type (%s) was sent to %s. A struct derived from FInstantMovementEffect is required."), StructProp ? *GetNameSafe(StructProp->Struct) : *MostRecentProp->GetClass()->GetName(), CallerName))
88   Завершает вызов без значения
91 Объявляет — AActor* Owner = MoverComponent ? MoverComponent->GetOwner() : nullptr;
92 Если (!MoverComponent || !Owner || !Owner->HasAuthority())
92   Завершает вызов без значения
94 Объявляет — UNetworkPhysicsComponent* NetPhysics = GetNetworkPhysicsComponent(MoverComponent);
95 Если (!ensure(NetPhysics))
95   Завершает вызов без значения
97 Операция — using EActionAuthorStyle = FNetworkPhysicsActionPayload::EActionAuthorStyle;
98 Объявляет — FChaosMoverInstantMovementEffectAction Action;
99 Записывает в Action.AuthorStyle значение EActionAuthorStyle::Authority
100 Объявляет — TUniquePtr<FInstantMovementEffect> Cloned(reinterpret_cast<FInstantMovementEffect*>(EffectPtr)->Clone());
101 Вызывает Action.Effect.InitializeAsScriptStruct(StructProp->Struct, reinterpret_cast<const uint8*>(Cloned.Get()))
103 Вызывает NetPhysics->EnqueueScheduledAction_External(Action, /* SourceId = */ 0u, DelaySeconds, /* bReliable = */ true)
```

<a id="sym-222596"></a>

## UChaosMoverBlueprintLibrary::IsNetworkingMovesWithSimActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 107 · function

```
bool UChaosMoverBlueprintLibrary::IsNetworkingMovesWithSimActions()
```

AST · строки 107–110

```
109 Возвращает UE::ChaosMover::CVars::bNetworkMovesWithSimActions
```

<a id="sym-222597"></a>

## UChaosMoverBlueprintLibrary::IsNetworkingInstantMovementEffectsWithSimActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 112 · function

```
bool UChaosMoverBlueprintLibrary::IsNetworkingInstantMovementEffectsWithSimActions()
```

AST · строки 112–115

```
114 Возвращает UE::ChaosMover::CVars::bNetworkInstantMovementEffectsWithSimActions
```

<a id="sym-222598"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 117 · function

```
DEFINE_FUNCTION(UChaosMoverBlueprintLibrary::execK2_QueueLayeredMove_Authority)
```

AST · строки 117–128

```
119 Вызывает P_GET_OBJECT(UMoverComponent, MoverComponent)
120 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
121 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
122 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
123 Объявляет — FProperty* MostRecentProp = Stack.MostRecentProperty;
124 Операция — P_FINISH
125 Операция — P_NATIVE_BEGIN
126 Вызывает EnqueueLayeredMoveAction_Authority(MoverComponent, MovePtr, StructProp, MostRecentProp, 0.0f, TEXT("Queue Layered Move (Authority)"))
127 Операция — P_NATIVE_END
```

<a id="sym-222599"></a>

## UChaosMoverBlueprintLibrary::QueueLayeredMoveInstance_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 130 · function

```
void UChaosMoverBlueprintLibrary::QueueLayeredMoveInstance_Authority(UMoverComponent * MoverComponent,TSubclassOf<ULayeredMoveLogic> MoveLogicClass,FLayeredMoveInstancedData & InstancedData)
```

Передаёт управление EnqueueLayeredMoveInstanceAction_Authority с аргументами MoverComponent, MoveLogicClass, InstancedData, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 130–134

```
133 Вызывает EnqueueLayeredMoveInstanceAction_Authority(MoverComponent, MoveLogicClass, InstancedData, 0.0f)
```

<a id="sym-222600"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 136 · function

```
DEFINE_FUNCTION(UChaosMoverBlueprintLibrary::execK2_QueueInstantMovementEffect_Authority)
```

AST · строки 136–147

```
138 Вызывает P_GET_OBJECT(UMoverComponent, MoverComponent)
139 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
140 Объявляет — void* EffectPtr = Stack.MostRecentPropertyAddress;
141 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
142 Объявляет — FProperty* MostRecentProp = Stack.MostRecentProperty;
143 Операция — P_FINISH
144 Операция — P_NATIVE_BEGIN
145 Вызывает EnqueueInstantMovementEffectAction_Authority(MoverComponent, EffectPtr, StructProp, MostRecentProp, 0.0f, TEXT("Queue Instant Movement Effect (Authority)"))
146 Операция — P_NATIVE_END
```

<a id="sym-222601"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 149 · function

```
DEFINE_FUNCTION(UChaosMoverBlueprintLibrary::execK2_ScheduleLayeredMove_Authority)
```

AST · строки 149–160

```
151 Вызывает P_GET_OBJECT(UMoverComponent, MoverComponent)
152 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
153 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
154 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
155 Объявляет — FProperty* MostRecentProp = Stack.MostRecentProperty;
156 Операция — P_FINISH
157 Операция — P_NATIVE_BEGIN
158 Вызывает EnqueueLayeredMoveAction_Authority(MoverComponent, MovePtr, StructProp, MostRecentProp, GetSchedulingDelaySeconds(MoverComponent), TEXT("Schedule Layered Move (Authority)"))
159 Операция — P_NATIVE_END
```

<a id="sym-222602"></a>

## UChaosMoverBlueprintLibrary::ScheduleLayeredMoveInstance_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 162 · function

```
void UChaosMoverBlueprintLibrary::ScheduleLayeredMoveInstance_Authority(UMoverComponent * MoverComponent,TSubclassOf<ULayeredMoveLogic> MoveLogicClass,FLayeredMoveInstancedData & InstancedData)
```

AST · строки 162–166

```
165 Вызывает EnqueueLayeredMoveInstanceAction_Authority(MoverComponent, MoveLogicClass, InstancedData, GetSchedulingDelaySeconds(MoverComponent))
```

<a id="sym-222603"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverBlueprintLibrary.cpp, строка 168 · function

```
DEFINE_FUNCTION(UChaosMoverBlueprintLibrary::execK2_ScheduleInstantMovementEffect_Authority)
```

AST · строки 168–179

```
170 Вызывает P_GET_OBJECT(UMoverComponent, MoverComponent)
171 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
172 Объявляет — void* EffectPtr = Stack.MostRecentPropertyAddress;
173 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
174 Объявляет — FProperty* MostRecentProp = Stack.MostRecentProperty;
175 Операция — P_FINISH
176 Операция — P_NATIVE_BEGIN
177 Вызывает EnqueueInstantMovementEffectAction_Authority(MoverComponent, EffectPtr, StructProp, MostRecentProp, GetSchedulingDelaySeconds(MoverComponent), TEXT("Schedule Instant Movement Effect (Authority)"))
178 Операция — P_NATIVE_END
```

<a id="sym-222604"></a>

## UE::ChaosMover::CVars::__anon2eb2be9d0102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverConsoleVariables.cpp, строка 85 · function

```
UE::ChaosMover::CVars::__anon2eb2be9d0102(UWorld* World)
```

Лямбда AST · строки 85–114

```
84 Захват лямбды — []
86 Объявляет — APlayerController* LocalPlayerController = World ? World->GetFirstPlayerController() : nullptr;
87 Объявляет — APawn* LocalPawn = LocalPlayerController ? LocalPlayerController->GetPawn().Get() : nullptr;
88 Объявляет — UMoverComponent* MoverComponent = LocalPawn ? LocalPawn->FindComponentByClass<UMoverComponent>() : nullptr;
89 Если (!MoverComponent)
91   Завершает вызов без значения
94 Объявляет — auto TeleportLambda = [](FApplyMovementEffectParams_Async& ApplyEffectParams, FMoverSyncState& OutputState)->bool { if (UChaosMoverSimulation* ChaosMoverSimulation = Cast<UChaosMoverSimulation>(ApplyEffectParams.Simulation)) { if (const FMoverDefaultSyncState* DefaultSyncState = OutputState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>()) { static FVector TeleportDeltaLocation(0, 0, 500); FVector TargetLocation = DefaultSyncState->GetLocation_WorldSpace() + TeleportDeltaLocation; ChaosMoverSimulation->AttemptTeleport(*ApplyEffectParams.TimeStep, FTransform(DefaultSyncState->GetOrientation_WorldSpace(), TargetLocation), /* bUseActorRotation = */ true, OutputState); return true; } } return false; };
109 Объявляет — TSharedPtr<FAsyncLocalOnlyInstantMovementEffect> EffectPtr = MakeShared<FAsyncLocalOnlyInstantMovementEffect>();
110 Объявляет — static FName EffectName("TeleportLocalOnlyInstantMovementEffect");
111 Записывает в EffectPtr->OptionalName значение EffectName
112 Записывает в EffectPtr->AsyncFunction значение TeleportLambda
113 Вызывает MoverComponent->QueueInstantMovementEffect(EffectPtr)
```

<a id="sym-222605"></a>

## UE::ChaosMover::CVars::__anon2eb2be9d0102::__anon2eb2be9d0202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverConsoleVariables.cpp, строка 95 · function

```
bool UE::ChaosMover::CVars::__anon2eb2be9d0102::__anon2eb2be9d0202(FApplyMovementEffectParams_Async& ApplyEffectParams, FMoverSyncState& OutputState)
```

Лямбда AST · строки 95–107

```
94 Захват лямбды — []
96 Если (UChaosMoverSimulation* ChaosMoverSimulation = Cast<UChaosMoverSimulation>(ApplyEffectParams.Simulation))
98   Если (const FMoverDefaultSyncState* DefaultSyncState = OutputState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
100     Объявляет — static FVector TeleportDeltaLocation(0, 0, 500);
101     Объявляет — FVector TargetLocation = DefaultSyncState->GetLocation_WorldSpace() + TeleportDeltaLocation;
102     Вызывает ChaosMoverSimulation->AttemptTeleport(*ApplyEffectParams.TimeStep, FTransform(DefaultSyncState->GetOrientation_WorldSpace(), TargetLocation), /* bUseActorRotation = */ true, OutputState)
103     Возвращает true
106 Возвращает false
```

<a id="sym-222606"></a>

## UE::ChaosMover::__anon2eb2be9d0302

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverConsoleVariables.cpp, строка 122 · function

```
UE::ChaosMover::__anon2eb2be9d0302(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 122–158

```
121 Захват лямбды — []
123 Если (APlayerController* LocalPlayerController = World ? World->GetFirstPlayerController() : nullptr)
125   Объявляет — TObjectPtr<APawn> LocalPawn = LocalPlayerController->GetPawn();
126   Объявляет — UMoverComponent* MoverComponent = LocalPawn ? LocalPawn->FindComponentByClass<UMoverComponent>() : nullptr;
127   Если (MoverComponent)
129     Объявляет — TSharedPtr<FDebugTeleportToInstantMovementEffect> EffectPtr = MakeShared<FDebugTeleportToInstantMovementEffect>();
131     Если (Args.Num() > 0 && Args[0].Len() > 0 && Args[0][0] != '=')
133       Вызывает LexFromString(EffectPtr->TeleportLocation.X, *Args[0])
135     Если (Args.Num() > 1 && Args[1].Len() > 0 && Args[1][0] != '=')
137       Вызывает LexFromString(EffectPtr->TeleportLocation.Y, *Args[1])
139     Если (Args.Num() > 2 && Args[2].Len() > 0 && Args[2][0] != '=')
141       Вызывает LexFromString(EffectPtr->TeleportLocation.Z, *Args[2])
143     Если (Args.Num() > 3 && Args[3].Len() > 0 && Args[3][0] != '=')
145       Вызывает LexFromString(EffectPtr->TeleportRotation.Yaw, *Args[3])
147     Если (Args.Num() > 4 && Args[4].Len() > 0 && Args[4][0] != '=')
149       Вызывает LexFromString(EffectPtr->TeleportRotation.Pitch, *Args[4])
151     Если (Args.Num() > 5 && Args[5].Len() > 0 && Args[5][0] != '=')
153       Вызывает LexFromString(EffectPtr->TeleportRotation.Roll, *Args[5])
155     Вызывает MoverComponent->ScheduleInstantMovementEffect(EffectPtr)
```

<a id="sym-222607"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosMover)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-222608"></a>

## UChaosMoverSimulation::UChaosMoverSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 53 · function

```
UChaosMoverSimulation::UChaosMoverSimulation()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-222609"></a>

## UChaosMoverSimulation::GetLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 57 · function

```
const FMoverDataCollection & UChaosMoverSimulation::GetLocalSimInput() const
```

Границы Ctags · строки 57–60

```
59 Возвращает LocalSimInput
```

<a id="sym-222610"></a>

## UChaosMoverSimulation::GetLocalSimInput_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 62 · function

```
FMoverDataCollection & UChaosMoverSimulation::GetLocalSimInput_Mutable()
```

Границы Ctags · строки 62–68

```
65 Вызывает Chaos::EnsureIsInGameThreadContext()
67 Возвращает LocalSimInput
```

<a id="sym-222611"></a>

## UChaosMoverSimulation::GetDebugSimData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 70 · function

```
FMoverDataCollection & UChaosMoverSimulation::GetDebugSimData()
```

Границы Ctags · строки 70–73

```
72 Возвращает DebugSimData
```

<a id="sym-222612"></a>

## UChaosMoverSimulation::GetCurrentMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 75 · function

```
TWeakObjectPtr<const UBaseMovementMode> UChaosMoverSimulation::GetCurrentMovementMode() const
```

Возвращает результат StateMachine.GetCurrentMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает StateMachine.GetCurrentMode()
```

<a id="sym-222613"></a>

## UChaosMoverSimulation::FindMovementModeByName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 80 · function

```
TWeakObjectPtr<const UBaseMovementMode> UChaosMoverSimulation::FindMovementModeByName(const FName & Name) const
```

Возвращает результат StateMachine.FindMovementMode с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает StateMachine.FindMovementMode(Name)
```

<a id="sym-222614"></a>

## UChaosMoverSimulation::GetCurrentMovementMode_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 85 · function

```
TWeakObjectPtr<UBaseMovementMode> UChaosMoverSimulation::GetCurrentMovementMode_Mutable()
```

Возвращает результат StateMachine.GetCurrentMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает StateMachine.GetCurrentMode()
```

<a id="sym-222615"></a>

## UChaosMoverSimulation::FindMovementModeByName_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 90 · function

```
TWeakObjectPtr<UBaseMovementMode> UChaosMoverSimulation::FindMovementModeByName_Mutable(const FName & Name)
```

Возвращает результат StateMachine.FindMovementMode_Mutable с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает StateMachine.FindMovementMode_Mutable(Name)
```

<a id="sym-222616"></a>

## UChaosMoverSimulation::QueueNextMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 95 · function

```
void UChaosMoverSimulation::QueueNextMovementMode(FName ModeName)
```

Передаёт управление StateMachine.QueueNextMode с аргументами ModeName. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает StateMachine.QueueNextMode(ModeName)
```

<a id="sym-222617"></a>

## UChaosMoverSimulation::HasMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 100 · function

```
bool UChaosMoverSimulation::HasMovementMode(const FName & Name) const
```

AST · строки 100–103

```
102 Возвращает StateMachine.FindMovementMode(Name) != nullptr
```

<a id="sym-222618"></a>

## UChaosMoverSimulation::ApplyNetInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 105 · function

```
void UChaosMoverSimulation::ApplyNetInputData(const FMoverInputCmdContext & InNetInputCmd)
```

AST · строки 105–109

```
107 Записывает в NetInputCmd значение InNetInputCmd
108 Записывает в bInputCmdOverridden значение true
```

<a id="sym-222619"></a>

## UChaosMoverSimulation::BuildNetInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 111 · function

```
void UChaosMoverSimulation::BuildNetInputData(FMoverInputCmdContext & OutNetInputCmd) const
```

Выполняет присваивание OutNetInputCmd из NetInputCmd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в OutNetInputCmd значение NetInputCmd
```

<a id="sym-222620"></a>

## UChaosMoverSimulation::ApplyNetStateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 116 · function

```
void UChaosMoverSimulation::ApplyNetStateData(const FMoverSyncState & InNetSyncState)
```

AST · строки 116–120

```
118 Записывает в NetSyncState значение InNetSyncState
119 Записывает в bSyncStateOverridden значение true
```

<a id="sym-222621"></a>

## UChaosMoverSimulation::BuildNetStateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 122 · function

```
void UChaosMoverSimulation::BuildNetStateData(FMoverSyncState & OutNetSyncState) const
```

Выполняет присваивание OutNetSyncState из CurrentSyncState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в OutNetSyncState значение CurrentSyncState
```

<a id="sym-222622"></a>

## UChaosMoverSimulation::Init

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 127 · function

```
void UChaosMoverSimulation::Init(const FInitParams & InitParams)
```

AST · строки 127–189

```
130 Вызывает Chaos::EnsureIsInGameThreadContext()
132 Записывает в MovementMixerWeakPtr значение InitParams.MovementMixer.Get()
133 Записывает в CharacterGroundConstraintHandle значение InitParams.CharacterGroundConstraintHandle
134 Записывает в ActuationConstraintHandle значение InitParams.ActuationConstraintHandle
135 Записывает в ActuationConstraintEndPointParticleHandle значение InitParams.ActuationConstraintEndPointParticleHandle
136 Записывает в PhysicsObject значение InitParams.PhysicsObject
137 Записывает в Solver значение InitParams.Solver
138 Записывает в World значение InitParams.World
139 Записывает в bIsUsingAsyncPhysics значение InitParams.bIsUsingAsyncPhysics
141 Записывает в CurrentSyncState значение InitParams.InitialSyncState
145 Объявляет — FTransform NewMovementBasisTransform(InitParams.TransformOnInit.GetRotation(), InitParams.TransformOnInit.GetLocation());
146 Вызывает SetMovementBasisTransform(NewMovementBasisTransform)
148 Объявляет — UE::ChaosMover::FMoverStateMachine::FInitParams StateMachineInitParams;
149 Записывает в StateMachineInitParams.ImmediateMovementModeTransition значение InitParams.ImmediateModeTransition
150 Записывает в StateMachineInitParams.NullMovementMode значение InitParams.NullMovementMode
151 Записывает в StateMachineInitParams.Simulation значение this
152 Вызывает StateMachine.Init(StateMachineInitParams)
154 Перебор — for (const TPair<FName, TWeakObjectPtr<UBaseMovementMode>>& Element : InitParams.ModesToRegister)
156   Объявляет — const FName& ModeName = Element.Key;
157   Объявляет — TWeakObjectPtr<UBaseMovementMode> Mode = Element.Value;
159   Если (Mode.Get() == nullptr)
161     Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid Movement Mode type '%ls' detected. Mover actor will not function correctly.", *ModeName.ToString())
162     Переходит к следующей итерации — continue;
165   Если (UChaosMovementMode* ChaosMode = Cast<UChaosMovementMode>(Mode.Get()))
167     Вызывает ChaosMode->SetSimulation(this)
170   Объявляет — bool bIsDefaultMode = (InitParams.StartingMovementMode == ModeName);
171   Вызывает StateMachine.RegisterMovementMode(ModeName, Mode, bIsDefaultMode)
174 Перебор — for (const TWeakObjectPtr<UBaseMovementModeTransition>& Transition : InitParams.TransitionsToRegister)
176   Если (UChaosMovementModeTransition* ChaosTransition = Cast<UChaosMovementModeTransition>(Transition.Get()))
178     Вызывает ChaosTransition->SetSimulation(this)
181   Вызывает StateMachine.RegisterGlobalTransition(Transition)
184 Вызывает StateMachine.QueueNextMode(StateMachine.GetDefaultModeName())
186 Вызывает OnInit()
188 Записывает в bInitialized значение true
```

<a id="sym-222623"></a>

## UChaosMoverSimulation::SetOwner

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 191 · function

```
void UChaosMoverSimulation::SetOwner(const AActor * Owner)
```

AST · строки 191–199

```
193 Если (ensure(Owner))
195   Записывает в OwnerLocalRole значение Owner->GetLocalRole()
196   Вызывает StateMachine.SetOwnerActorName(Owner->GetName())
197   Вызывает StateMachine.SetOwnerActorLocalNetRole(OwnerLocalRole)
```

<a id="sym-222624"></a>

## UChaosMoverSimulation::Deinit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 201 · function

```
void UChaosMoverSimulation::Deinit()
```

AST · строки 201–206

```
203 Записывает в bInitialized значение false
205 Вызывает OnDeinit()
```

<a id="sym-222625"></a>

## UChaosMoverSimulation::BackupState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 208 · function

```
void UChaosMoverSimulation::BackupState(FChaosMoverPredictionStateBackup & Out) const
```

AST · строки 208–237

```
211 Объявляет — const UMoverBlackboard* BB = GetBlackboard();
212 Если (!BB)
214   Завершает вызов без значения
218 Записывает в Out значение FChaosMoverPredictionStateBackup()
220 Объявляет — FFloorCheckResult FloorResult;
221 Если (BB->TryGet(CommonBlackboard::LastFloorResult, FloorResult))
223   Записывает в Out.BlackboardLastFloorResult значение FloorResult
226 Объявляет — FWaterCheckResult WaterResult;
227 Если (BB->TryGet(CommonBlackboard::LastWaterResult, WaterResult))
229   Записывает в Out.BlackboardLastWaterResult значение WaterResult
232 Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundInfo;
233 Если (BB->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundInfo))
235   Записывает в Out.BlackboardGroundDynamicsInfo значение GroundInfo
```

<a id="sym-222626"></a>

## UChaosMoverSimulation::RestoreState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 239 · function

```
void UChaosMoverSimulation::RestoreState(const FChaosMoverPredictionStateBackup & In)
```

AST · строки 239–273

```
241 Объявляет — UMoverBlackboard* BB = GetBlackboard_Mutable();
242 Если (!BB)
244   Завершает вызов без значения
247 Если (In.BlackboardLastFloorResult.IsSet())
249   Вызывает BB->Set(CommonBlackboard::LastFloorResult, In.BlackboardLastFloorResult.GetValue())
251 Иначе
253   Вызывает BB->Invalidate(CommonBlackboard::LastFloorResult)
256 Если (In.BlackboardLastWaterResult.IsSet())
258   Вызывает BB->Set(CommonBlackboard::LastWaterResult, In.BlackboardLastWaterResult.GetValue())
260 Иначе
262   Вызывает BB->Invalidate(CommonBlackboard::LastWaterResult)
265 Если (In.BlackboardGroundDynamicsInfo.IsSet())
267   Вызывает BB->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, In.BlackboardGroundDynamicsInfo.GetValue())
269 Иначе
271   Вызывает BB->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222627"></a>

## UChaosMoverSimulation::PredictTrajectory

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 275 · function

```
void UChaosMoverSimulation::PredictTrajectory(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const FChaosMoverTrajectoryPredictionInputs * PredInputs,const FMoverSyncState & StartSyncState,UE::ChaosMover::FSimulationOutputData & OutputData) const
```

AST · строки 275–403

```
277 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
279 Объявляет — constexpr int32 MinNumSteps = 1;
280 Объявляет — constexpr int32 MaxNumSteps = 120;
281 Объявляет — constexpr float MinDt = 0.001f;
284 Объявляет — const float Dt = TimeStep.StepMs * 0.001f;
286 Объявляет — int32 NumSteps = 0;
287 Если (PredInputs)
290   Объявляет — const float RequestedHorizonSec = static_cast<float>(PredInputs->NumPredictionSteps) * PredInputs->SecondsPerStep;
291   Записывает в NumSteps значение FMath::Clamp(FMath::CeilToInt(RequestedHorizonSec / Dt), MinNumSteps, MaxNumSteps)
293   Объявляет — const float NewHorizonSec = NumSteps * Dt;
294   Если (NewHorizonSec < RequestedHorizonSec - UE_KINDA_SMALL_NUMBER)
296     Вызывает UE_LOGF(LogChaosMover, Warning, "Predicted trajectory shorter than requested %.2f s, limited to %.2f s.", RequestedHorizonSec, NewHorizonSec)
301 Если (FMath::IsNearlyZero(Dt) || NumSteps == 0)
303   Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid predicted trajectory parameters detected, exiting trajectory prediction.")
304   Завершает вызов без значения
307 Объявляет — const TStrongObjectPtr<const UBaseMovementMode> ModePtr = FindMovementModeByName(StartSyncState.MovementMode).Pin();
308 Объявляет — const UBaseMovementMode* Mode = ModePtr.Get();
309 Если (!Mode)
311   Вызывает UE_LOGF(LogChaosMover, Warning, "No active movement mode found, exiting trajectory prediction.")
312   Завершает вызов без значения
315 Объявляет — FMoverTickStartData StepState;
316 Записывает в StepState.InputCmd значение InputData.InputCmd
317 Записывает в StepState.SyncState значение StartSyncState
318 Записывает в StepState.AuxState значение InputData.AuxInputState
320 Объявляет — FMoverSimContext SimContext;
324 Записывает в SimContext.Simulation значение const_cast<UChaosMoverSimulation*>(this)
325 Записывает в SimContext.Blackboard значение SimContext.Simulation->GetRollbackBlackboardPredictionWrapper()
326 Записывает в SimContext.SimulationOwner значение nullptr
328 Объявляет — FMoverDefaultSyncState* StepDefaultSyncState = StepState.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>();
329 Если (!StepDefaultSyncState)
331   Завершает вызов без значения
334 Объявляет — FMoverTimeStep FutureTimeStep = TimeStep;
335 Записывает в FutureTimeStep.StepMs значение Dt * 1000.0f
337 Объявляет — FChaosMoverPredictedTrajectoryData& TrajOut = OutputData.AdditionalOutputData.FindOrAddMutableDataByType<FChaosMoverPredictedTrajectoryData>();
338 Вызывает TrajOut.Deltas.SetNumUninitialized(NumSteps + 1)
340 Объявляет — FTransform PrevWorldTransform(StepDefaultSyncState->GetOrientation_WorldSpace(), StepDefaultSyncState->GetLocation_WorldSpace());
341 Записывает в TrajOut.BaseTransform значение PrevWorldTransform
342 Объявляет — FVector PriorVelocity = StepDefaultSyncState->GetVelocity_WorldSpace();
343 Объявляет — FRotator PriorOrientation = StepDefaultSyncState->GetOrientation_WorldSpace();
345 Цикл — for (int32 i = 0; i < NumSteps + 1; ++i)
347   Вызывает RollbackBlackboard->BeginPredictionFrame(FutureTimeStep)
349   Объявляет — FTrajectorySampleInfo& Sample = TrajOut.Deltas[i];
350   Объявляет — const FTransform CurrentWorldTransform(StepDefaultSyncState->GetOrientation_WorldSpace(), StepDefaultSyncState->GetLocation_WorldSpace());
351   Если (i == 0)
353     Записывает в Sample.Transform значение FTransform::Identity
355   Иначе
357     Записывает в Sample.Transform значение CurrentWorldTransform.GetRelativeTransform(PrevWorldTransform)
359   Записывает в Sample.LinearVelocity значение StepDefaultSyncState->GetVelocity_WorldSpace()
360   Записывает в Sample.SimTimeMs значение FutureTimeStep.BaseSimTimeMs
362   Если (i == 0)
364     Записывает в Sample.InstantaneousAcceleration значение FVector::ZeroVector
365     Записывает в Sample.AngularVelocity значение FRotator::ZeroRotator
367   Иначе
369     Записывает в Sample.InstantaneousAcceleration значение (Sample.LinearVelocity - PriorVelocity) / Dt
370     Записывает в Sample.AngularVelocity значение (StepDefaultSyncState->GetOrientation_WorldSpace() - PriorOrientation) * (1.f / Dt)
373   Записывает в PrevWorldTransform значение CurrentWorldTransform
374   Записывает в PriorVelocity значение Sample.LinearVelocity
375   Записывает в PriorOrientation значение StepDefaultSyncState->GetOrientation_WorldSpace()
377   Если (i == NumSteps)
379     Выходит из ближайшего цикла или switch — break;
382   Объявляет — FProposedMove Proposed;
383   Вызывает Mode->GenerateMove(SimContext, StepState, FutureTimeStep, Proposed)
386   Объявляет — const FVector NextPos = StepDefaultSyncState->GetLocation_WorldSpace() + (Proposed.LinearVelocity * Dt);
387   Объявляет — const FRotator NextRot = UMovementUtils::ApplyAngularVelocityToRotator(StepDefaultSyncState->GetOrientation_WorldSpace(), Proposed.AngularVelocityDegrees, Dt);
389   Вызывает StepDefaultSyncState->SetTransforms_WorldSpace( NextPos, NextRot, Proposed.LinearVelocity, Proposed.AngularVelocityDegrees, StepDefaultSyncState->GetMovementBase(), StepDefaultSyncState->GetMovementBaseBoneName())
397   Обновляет FutureTimeStep.BaseSimTimeMs операцией += с FutureTimeStep.StepMs
398   Операция — ++FutureTimeStep.ServerFrame
401 Вызывает RollbackBlackboard->EndPrediction()
```

<a id="sym-222628"></a>

## UChaosMoverSimulation::OnInit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 405 · function

```
void UChaosMoverSimulation::OnInit()
```

AST · строки 405–408

```
406 Пустое тело функции.
```

<a id="sym-222629"></a>

## UChaosMoverSimulation::OnDeinit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 410 · function

```
void UChaosMoverSimulation::OnDeinit()
```

AST · строки 410–413

```
411 Пустое тело функции.
```

<a id="sym-222630"></a>

## UChaosMoverSimulation::ProcessInputs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 415 · function

```
void UChaosMoverSimulation::ProcessInputs(int32 PhysicsStep,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData)
```

AST · строки 415–468

```
417 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_ProcessInputs)
419 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
424 Если (bInputCmdOverridden)
428   Если (UE::ChaosMover::CVars::bEnableServerLaunchOverride)
430     Если (const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>())
432       Если (SimInputs->AsyncNetworkPhysicsComponent && SimInputs->AsyncNetworkPhysicsComponent->IsServer())
434         Если (const FChaosMoverLaunchInputs* NetLaunchInputs = NetInputCmd.InputCollection.FindDataByType<FChaosMoverLaunchInputs>())
436           Вызывает UE_LOGF(LogTemp, Warning, "Removed Launch. Frame=%u, Value=%ls", TimeStep.ServerFrame, *NetLaunchInputs->LaunchVelocityOrImpulse.ToCompactString())
437           Вызывает NetInputCmd.InputCollection.RemoveDataByType(FChaosMoverLaunchInputs::StaticStruct())
440         Если (const FChaosMoverLaunchInputs* LocalLaunchInputs = InputData.InputCmd.InputCollection.FindDataByType<FChaosMoverLaunchInputs>())
442           Вызывает UE_LOGF(LogTemp, Warning, "Added Launch. Frame=%u, Value=%ls", TimeStep.ServerFrame, *LocalLaunchInputs->LaunchVelocityOrImpulse.ToCompactString())
443           Объявляет — FChaosMoverLaunchInputs& LaunchInputs = NetInputCmd.InputCollection.FindOrAddMutableDataByType<FChaosMoverLaunchInputs>();
444           Записывает в LaunchInputs значение *LocalLaunchInputs
450   Записывает в InputData.InputCmd значение NetInputCmd
451   Записывает в bInputCmdOverridden значение false
453 Иначе
455   Записывает в NetInputCmd значение InputData.InputCmd
461 Если (bSyncStateOverridden)
463   Объявляет — const FMoverSyncState PrevSyncState = CurrentSyncState;
464   Записывает в CurrentSyncState значение NetSyncState
465   Вызывает OnSimulationRollback(TimeStep, PrevSyncState)
466   Записывает в bSyncStateOverridden значение false
```

<a id="sym-222631"></a>

## UChaosMoverSimulation::SimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 470 · function

```
void UChaosMoverSimulation::SimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 470–489

```
472 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_SimulationTick)
474 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
476 Объявляет — const bool bIsBubbleResim = Chaos::ResimConsoleVars::bIsBubbleResimEnabled && TimeStep.bIsResimulating;
477 Объявляет — const bool bShouldTick = bInitialized && (!bIsBubbleResim || ShouldResim());
479 Если (bShouldTick)
481   Вызывает RollbackBlackboard->BeginSimulationFrame(TimeStep)
483   Вызывает OnPreSimulationTick(TimeStep, InputData)
484   Вызывает OnSimulationTick(SimContext, TimeStep, InputData, OutputData)
485   Вызывает OnPostSimulationTick(TimeStep, OutputData)
487   Вызывает RollbackBlackboard->EndSimulationFrame()
```

<a id="sym-222632"></a>

## UChaosMoverSimulation::ShouldResim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 491 · function

```
bool UChaosMoverSimulation::ShouldResim() const
```

AST · строки 491–495

```
493 Объявляет — const Chaos::FPBDRigidParticleHandle* ControlledParticle = GetControlledParticle();
494 Возвращает ControlledParticle ? (ControlledParticle->ResimType() != Chaos::EResimType::FrozenDuringResim) : true
```

<a id="sym-222633"></a>

## UChaosMoverSimulation::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 497 · function

```
void UChaosMoverSimulation::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier)
```

AST · строки 497–568

```
499 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_ModifyContacts)
501 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
503 Если (!bInitialized)
505   Завершает вызов без значения
508 Если (TStrongObjectPtr<const UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin())
510   Если (const UChaosMovementMode* ChaosMode = Cast<UChaosMovementMode>(CurrentModePtr.Get()))
514     Если (ChaosMode->IgnoredCollisionMode == EChaosMoverIgnoredCollisionMode::DisableCollisionsWithIgnored)
516       Объявляет — Chaos::FGeometryParticleHandle* UpdatedParticle = nullptr;
517       Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>();
518       Если (SimInputs)
520         Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
521         Записывает в UpdatedParticle значение ReadInterface.GetParticle(SimInputs->PhysicsObject)
524       Если (!UpdatedParticle)
526         Завершает вызов без значения
529       Перебор — for (Chaos::FContactPairModifier& PairModifier : Modifier.GetContacts(UpdatedParticle))
531         Объявляет — const int32 OtherIdx = UpdatedParticle == PairModifier.GetParticlePair()[0] ? 1 : 0;
533         Если (const Chaos::FShapeInstance* Shape = PairModifier.GetShape(OtherIdx))
535           Объявляет — const Chaos::Filter::FCombinedShapeFilterData& CombinedShapeFilter = ChaosInterface::GetCombinedShapeFilterData(*Shape);
536           Объявляет — const Chaos::Filter::FInstanceData& InstanceData = CombinedShapeFilter.GetInstanceData();
537           Объявляет — const Chaos::Filter::FShapeFilterData& FilterData = CombinedShapeFilter.GetShapeFilterData();
538           Объявляет — uint32 ComponentID = InstanceData.GetComponentId();
539           Если (SimInputs->CollisionQueryParams.GetIgnoredComponents().Contains(ComponentID))
541             Вызывает PairModifier.Disable()
542             Переходит к следующей итерации — continue;
545           Объявляет — uint32 ActorID = InstanceData.GetOwnerId();
546           Если (SimInputs->CollisionQueryParams.GetIgnoredSourceObjects().Contains(ActorID))
548             Вызывает PairModifier.Disable()
549             Переходит к следующей итерации — continue;
552           Объявляет — FMaskFilter ShapeMaskFilter = FilterData.GetMaskFilter();
553           Если (SimInputs->CollisionQueryParams.IgnoreMask & ShapeMaskFilter)
555             Вызывает PairModifier.Disable()
556             Переходит к следующей итерации — continue;
563     Вызывает ChaosMode->ModifyContacts(TimeStep, InputData, OutputData, Modifier)
567 Вызывает OnModifyContacts(TimeStep, InputData, OutputData, Modifier)
```

<a id="sym-222634"></a>

## UChaosMoverSimulation::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 571 · function

```
void UChaosMoverSimulation::OnSimulationRollback(const FMoverTimeStep & NewTimeStep,const FMoverSyncState & PrevSyncState)
```

AST · строки 571–600

```
573 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_OnSimulationRollback)
576 Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:RollbackTrigger] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d | rolling back to this frame", *DebugOwnerName, *DebugOwnerRole, NewTimeStep.ServerFrame, (int32)NewTimeStep.bIsResimulating, (int32)true)
580 Вызывает Blackboard->Invalidate(EInvalidationReason::Rollback)
581 Вызывает RollbackBlackboard->BeginRollback(NewTimeStep)
584 Вызывает Events.Empty()
587 Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:EventBufClear] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d | in-flight Events cleared", *DebugOwnerName, *DebugOwnerRole, NewTimeStep.ServerFrame, (int32)NewTimeStep.bIsResimulating, (int32)true)
592 Если (FChaosMovementBasis* MovementBasis = CurrentSyncState.SyncStateCollection.FindMutableDataByType<FChaosMovementBasis>())
594   Вызывает SetMovementBasisTransform(FTransform(MovementBasis->BasisRotation, MovementBasis->BasisLocation))
597 Вызывает StateMachine.OnSimulationRollback(NewTimeStep, PrevSyncState, CurrentSyncState)
599 Вызывает RollbackBlackboard->EndRollback()
```

<a id="sym-222635"></a>

## UChaosMoverSimulation::OnPreSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 602 · function

```
void UChaosMoverSimulation::OnPreSimulationTick(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData)
```

AST · строки 602–633

```
604 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_OnPreSimulationTick)
606 Записывает в InternalServerFrame значение TimeStep.ServerFrame
609 Объявляет — FMoverDefaultSyncState& PreSimDefaultSyncState = CurrentSyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
610 Вызывает PreSimDefaultSyncState.SetMovementBase(nullptr)
611 Если (const Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle())
613   Вызывает PreSimDefaultSyncState.SetTransforms_WorldSpace(ParticleHandle->GetX(), FRotator(ParticleHandle->GetR()), ParticleHandle->GetV(), FMath::RadiansToDegrees(ParticleHandle->GetW()))
616 Если (TStrongObjectPtr<UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin())
618   Объявляет — FChaosMoverSimulationInterfaceCache Cache;
619   Если (UChaosMovementMode* ChaosMode = Cast<UChaosMovementMode>(CurrentModePtr.Get()))
621     Вызывает ChaosMode->CollectSimulationInterfaces(Cache)
624   Объявляет — FChaosMoverPreSimContext Context{ TimeStep, InputData, this };
625   Перебор — for (IChaosPreSimulationTickInterface* Interface : Cache.PreSimInterfaces)
627     Если (Interface)
629       Вызывает Interface->PreSimulationTick_Async(Context)
```

<a id="sym-222636"></a>

## UChaosMoverSimulation::OnSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 635 · function

```
void UChaosMoverSimulation::OnSimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 635–659

```
637 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_OnSimulationTick)
639 Вызывает check(Blackboard.Get())
641 Объявляет — FMoverTickStartData TickStartData(InputData.InputCmd, CurrentSyncState, InputData.AuxInputState);
642 Объявляет — FMoverTickEndData TickEndData(&CurrentSyncState, &InputData.AuxInputState);
644 Вызывает StateMachine.OnSimulationTick(SimContext, TimeStep, TickStartData, Blackboard.Get(), MovementMixerWeakPtr.Get(), TickEndData)
646 Если (const FChaosMoverTrajectoryPredictionInputs* PredInputs = LocalSimInput.FindDataByType<FChaosMoverTrajectoryPredictionInputs>())
649   Объявляет — FChaosMoverPredictionStateBackup PredictionStateBackup;
650   Вызывает BackupState(PredictionStateBackup)
651   Вызывает PredictTrajectory(TimeStep, InputData, PredInputs, TickEndData.SyncState, OutputData)
652   Вызывает RestoreState(PredictionStateBackup)
656 Записывает в OutputData.SyncState значение TickEndData.SyncState
657 Записывает в OutputData.LastUsedInputCmd значение InputData.InputCmd
658 Записывает в OutputData.InternalGameplayTags значение StateMachine.GetLastKnownGameplayTags()
```

<a id="sym-222637"></a>

## UChaosMoverSimulation::BuildPostSimContext

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 661 · function

```
FChaosMoverPostSimContext UChaosMoverSimulation::BuildPostSimContext(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 661–669

```
664 Возвращает FChaosMoverPostSimContext{ .TimeStep = TimeStep, .OutputData = OutputData, .Simulation = this, }
```

<a id="sym-222638"></a>

## UChaosMoverSimulation::SetActuationTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 671 · function

```
void UChaosMoverSimulation::SetActuationTargetTransform(const FTransform & TargetTransform)
```

AST · строки 671–691

```
673 Объявляет — Chaos::FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr;
674 Если (!Evolution)
676   Завершает вызов без значения
679 Объявляет — Chaos::FKinematicTarget KinematicPathTarget = Chaos::FKinematicTarget::MakePositionTarget(TargetTransform);
680 Если (ActuationConstraintEndPointParticleHandle)
682   Вызывает Evolution->SetParticleKinematicTarget(ActuationConstraintEndPointParticleHandle, KinematicPathTarget)
684 Если (IsControlledParticleKinematic())
686   Если (Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle())
688     Вызывает Evolution->SetParticleKinematicTarget(ParticleHandle, KinematicPathTarget)
```

<a id="sym-222639"></a>

## UChaosMoverSimulation::TeleportActuationTarget

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 693 · function

```
void UChaosMoverSimulation::TeleportActuationTarget(const FTransform & TargetTransform,bool AlsoTeleportControlledParticle)
```

AST · строки 693–712

```
695 Объявляет — Chaos::FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr;
696 Если (!Evolution)
698   Завершает вызов без значения
701 Если (ActuationConstraintEndPointParticleHandle)
703   Вызывает Evolution->SetParticleTransform(ActuationConstraintEndPointParticleHandle, TargetTransform.GetTranslation(), TargetTransform.GetRotation(), /*bIsTeleport=*/true)
705 Если (AlsoTeleportControlledParticle)
707   Если (Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle())
709     Вызывает Evolution->SetParticleTransform(ParticleHandle, TargetTransform.GetTranslation(), TargetTransform.GetRotation(), /*bIsTeleport=*/true)
```

<a id="sym-222640"></a>

## UChaosMoverSimulation::GetMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 714 · function

```
const FTransform & UChaosMoverSimulation::GetMovementBasisTransform() const
```

Границы Ctags · строки 714–717

```
716 Возвращает MovementBasisTransform
```

<a id="sym-222641"></a>

## UChaosMoverSimulation::SetMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 719 · function

```
void UChaosMoverSimulation::SetMovementBasisTransform(const FTransform & InMovementBasisTransform)
```

Выполняет присваивание MovementBasisTransform из InMovementBasisTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 719–722

```
721 Записывает в MovementBasisTransform значение InMovementBasisTransform
```

<a id="sym-222642"></a>

## UChaosMoverSimulation::CanTeleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 724 · function

```
bool UChaosMoverSimulation::CanTeleport(const FTransform & TargetTransform,bool bUseActorRotation,const FMoverSyncState & SyncState)
```

AST · строки 724–746

```
726 Объявляет — Chaos::FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr;
727 Объявляет — Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle();
728 Если (!Evolution || !ParticleHandle)
730   Возвращает false
737 Объявляет — const FMoverDefaultSyncState* DefaultSyncState = SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
738 Если (!DefaultSyncState)
740   Возвращает false
742 Объявляет — FTransform FinalTargetTransform(bUseActorRotation ? FQuat(DefaultSyncState->GetOrientation_WorldSpace()) : TargetTransform.GetRotation(), TargetTransform.GetLocation());
743 Объявляет — TStrongObjectPtr<UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin();
744 Объявляет — UChaosMovementMode* ChaosMovementMode = Cast<UChaosMovementMode>(CurrentModePtr.Get());
745 Возвращает !ChaosMovementMode || ChaosMovementMode->CanTeleport(FinalTargetTransform, CurrentSyncState)
```

<a id="sym-222643"></a>

## UChaosMoverSimulation::Teleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 748 · function

```
void UChaosMoverSimulation::Teleport(const FTransform & TargetTransform,const FMoverTimeStep & TimeStep,FMoverSyncState & OutputState)
```

AST · строки 748–816

```
750 Объявляет — Chaos::FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr;
751 Объявляет — Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle();
752 Если (!Evolution || !ParticleHandle)
754   Завершает вызов без значения
757 Объявляет — FMoverDefaultSyncState& DefaultSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
758 Объявляет — FTransform CurrentTransform(FQuat(DefaultSyncState.GetOrientation_WorldSpace()), DefaultSyncState.GetLocation_WorldSpace());
759 Объявляет — FTransform TeleportDeltaTransform = CurrentTransform.Inverse() * TargetTransform;
761 Объявляет — TStrongObjectPtr<UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin();
762 Объявляет — UChaosMovementMode* ChaosMovementMode = Cast<UChaosMovementMode>(CurrentModePtr.Get());
765 Если (ChaosMovementMode && ChaosMovementMode->UsesMovementBasisTransform())
768   Объявляет — FTransform NewMovementBasisTransform = MovementBasisTransform * TeleportDeltaTransform;
769   Вызывает SetMovementBasisTransform(NewMovementBasisTransform)
773   Объявляет — FChaosMovementBasis& MovementBasis = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FChaosMovementBasis>();
774   Записывает в MovementBasis.BasisLocation значение NewMovementBasisTransform.GetLocation()
775   Записывает в MovementBasis.BasisRotation значение NewMovementBasisTransform.GetRotation()
779 Если (IsActuationConstraintEnabled())
781   Вызывает TeleportActuationTarget(TargetTransform, /* AlsoTeleportControlledParticle = */ false)
787 Если (IsCharacterGroundConstraintEnabled())
789   Вызывает DisableCharacterGroundConstraint()
790   Вызывает StateMachine.SetModeImmediately(TimeStep, StateMachine.GetDefaultModeName())
794 Вызывает Blackboard->Invalidate(CommonBlackboard::LastFloorResult)
795 Вызывает Blackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
798 Объявляет — FVector NewLinearVelocity = TeleportDeltaTransform.TransformVector(ParticleHandle->GetV());
799 Объявляет — FVector NewAngularVelocity = TeleportDeltaTransform.TransformVector(ParticleHandle->GetW());
803 Вызывает Evolution->DisableParticle(ParticleHandle)
805 Вызывает Evolution->SetParticleTransform(ParticleHandle, TargetTransform.GetTranslation(), TargetTransform.GetRotation(), /*bIsTeleport=*/true)
806 Вызывает Evolution->SetParticleVelocities(ParticleHandle, NewLinearVelocity, NewAngularVelocity)
808 Вызывает Evolution->EnableParticle(ParticleHandle)
811 Вызывает DefaultSyncState.SetMovementBase(nullptr)
813 Вызывает DefaultSyncState.SetTransforms_WorldSpace(ParticleHandle->GetX(), FRotator(ParticleHandle->GetR()), ParticleHandle->GetV(), FMath::RadiansToDegrees(ParticleHandle->GetW()))
815 Записывает в DefaultSyncState.MoveDirectionIntent значение TeleportDeltaTransform.TransformVector(DefaultSyncState.MoveDirectionIntent)
```

<a id="sym-222644"></a>

## UChaosMoverSimulation::OnPostSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 818 · function

```
void UChaosMoverSimulation::OnPostSimulationTick(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 818–907

```
820 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_OnPostSimulationTick)
822 Если (TStrongObjectPtr<UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin())
825   Объявляет — FChaosMoverSimulationInterfaceCache Cache;
826   Если (UChaosMovementMode* ChaosMode = Cast<UChaosMovementMode>(CurrentModePtr.Get()))
828     Вызывает ChaosMode->CollectSimulationInterfaces(Cache)
832   Вызывает DisableCharacterGroundConstraint()
833   Вызывает DisableActuationConstraint()
836   Объявляет — FChaosMoverPostSimContext Context = BuildPostSimContext(TimeStep, OutputData);
837   Объявляет — bool bAnyDispatched = false;
838   Перебор — for (IChaosPostSimulationTickInterface* Interface : Cache.PostSimInterfaces)
840     Если (Interface)
842       Вызывает Interface->PostSimulationTick_Async(Context)
843       Записывает в bAnyDispatched значение true
855   Если (!bAnyDispatched || Context.bApplyFallbackVelocity)
857     Если (const FMoverDefaultSyncState* PostSimSyncState = OutputData.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
860       Если ((TimeStep.bIsResimulating || !IsNonResimSimProxy()))
862         Если (Chaos::FPBDRigidParticleHandle* ParticleHandle = GetControlledParticle())
864           Вызывает ParticleHandle->SetV(PostSimSyncState->GetVelocity_WorldSpace())
876 Объявляет — FMoverSimDrivenMontageData& MontageOutputData = OutputData.AdditionalOutputData.FindOrAddMutableDataByType<FMoverSimDrivenMontageData>();
877 Вызывает MontageOutputData.MontageStates.Reset()
879 Вызывает OutputData.SyncState.LayeredMoves.ForEachActiveMoveOfType<FLayeredMove_MontageStateProvider>( [&MontageOutputData, &TimeStep](const FLayeredMove_MontageStateProvider& Move) { Move.AppendMontageOutputEntry(MontageOutputData.MontageStates, TimeStep); })
888 Если (TStrongObjectPtr<UBaseMovementMode> CurrentModePtr = StateMachine.GetCurrentMode().Pin())
890   Если (const UChaosCompositeMovementMode* CompositeMode = Cast<UChaosCompositeMovementMode>(CurrentModePtr.Get()))
892     Если (CompositeMode->MoveSource)
894       Вызывает CompositeMode->MoveSource->AppendMontageOutputEntry(MontageOutputData.MontageStates, TimeStep)
900 Записывает в CurrentSyncState значение OutputData.SyncState
903 Вызывает UpdateEvents(TimeStep, OutputData)
906 Записывает в OutputData.bIsValid значение true
```

<a id="sym-222645"></a>

## UChaosMoverSimulation::OnPostSimulationTick::__anon9ea372b60102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 881 · function

```
UChaosMoverSimulation::OnPostSimulationTick::__anon9ea372b60102(const FLayeredMove_MontageStateProvider& Move)
```

Лямбда AST · строки 881–883

```
880 Захват лямбды — [&MontageOutputData, &TimeStep]
882 Вызывает Move.AppendMontageOutputEntry(MontageOutputData.MontageStates, TimeStep)
```

<a id="sym-222646"></a>

## UChaosMoverSimulation::UpdateEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 909 · function

```
void UChaosMoverSimulation::UpdateEvents(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 909–973

```
911 Если (!UE::ChaosMover::CVars::bDisableResimDuplicateEventChecking)
913   Если (const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>())
918     Если (SimInputs->AsyncNetworkPhysicsComponent && !SimInputs->AsyncNetworkPhysicsComponent->IsServer())
921       Объявляет — const int32 LatestReceivedStateServerFrame = SimInputs->AsyncNetworkPhysicsComponent->GetLatestReceivedStateFrame() + SimInputs->AsyncNetworkPhysicsComponent->GetNetworkPhysicsTickOffset();
922       Если (LatestReceivedStateServerFrame > 0)
924         Вызывает ProcessedEvents.RemoveAllSwap([&LatestReceivedStateServerFrame](const TSharedPtr<FMoverSimulationEventData> Event) { return Event->Context.ServerFrame <= LatestReceivedStateServerFrame; })
929       Если (TimeStep.bIsResimulating)
934         Вызывает Events.RemoveAll([this](const TSharedPtr<FMoverSimulationEventData> Event) { if (Event->bReEmitOnResim) { return false; } const int32 AllowedDiff = UE::ChaosMover::CVars::FrameDifferenceLeniencyForEventTimeComparison; for (TSharedPtr<FMoverSimulationEventData>& ProcessedEvent : ProcessedEvents) { if (const FMoverSimulationEventData* ProcessedEventPtr = ProcessedEvent.Get()) { if (Event->IsEqual(*ProcessedEventPtr, AllowedDiff)) { return true; } } } return false; })
954       Иначе
958         Перебор — for (TSharedPtr<FMoverSimulationEventData>& Event : Events)
960           Если (!Event->bReEmitOnResim)
962             Вызывает ProcessedEvents.Add(Event)
971 Записывает в OutputData.Events значение Events
972 Вызывает Events.Empty()
```

<a id="sym-222647"></a>

## UChaosMoverSimulation::UpdateEvents::__anon9ea372b60202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 924 · function

```
UChaosMoverSimulation::UpdateEvents::__anon9ea372b60202(const TSharedPtr<FMoverSimulationEventData> Event)
```

Лямбда AST · строки 924–926

```
924 Захват лямбды — [&LatestReceivedStateServerFrame]
925 Возвращает Event->Context.ServerFrame <= LatestReceivedStateServerFrame
```

<a id="sym-222648"></a>

## UChaosMoverSimulation::UpdateEvents::__anon9ea372b60302

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 934 · function

```
UChaosMoverSimulation::UpdateEvents::__anon9ea372b60302(const TSharedPtr<FMoverSimulationEventData> Event)
```

Лямбда AST · строки 934–952

```
934 Захват лямбды — [this]
935 Если (Event->bReEmitOnResim)
937   Возвращает false
939 Объявляет — const int32 AllowedDiff = UE::ChaosMover::CVars::FrameDifferenceLeniencyForEventTimeComparison;
940 Перебор — for (TSharedPtr<FMoverSimulationEventData>& ProcessedEvent : ProcessedEvents)
942   Если (const FMoverSimulationEventData* ProcessedEventPtr = ProcessedEvent.Get())
944     Если (Event->IsEqual(*ProcessedEventPtr, AllowedDiff))
946       Возвращает true
951 Возвращает false
```

<a id="sym-222649"></a>

## UChaosMoverSimulation::TraceMoverData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 975 · function

```
void UChaosMoverSimulation::TraceMoverData(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationOutputData & OutputData)
```

AST · строки 975–1042

```
977 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverSimulation_TraceMoverData)
980 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
981   Если (FChaosVisualDebuggerTrace::IsTracing())
984     Объявляет — FChaosMoverTimeStepDebugData& TimeStepDebugData = DebugSimData.FindOrAddMutableDataByType<FChaosMoverTimeStepDebugData>();
985     Вызывает TimeStepDebugData.SetTimeStep(TimeStep)
988     Если (const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>())
990       Объявляет — FNetworkPhysicsDebugData& NetworkPhysicsDebugData = DebugSimData.FindOrAddMutableDataByType<FNetworkPhysicsDebugData>();
991       Вызывает NetworkPhysicsDebugData.Set(SimInputs->AsyncNetworkPhysicsComponent)
996     Объявляет — FChaosMoverSimulationEventsDebugData& EventsDebugData = DebugSimData.FindOrAddMutableDataByType<FChaosMoverSimulationEventsDebugData>();
997     Вызывает EventsDebugData.Events.Reset(OutputData.Events.Num())
998     Перебор — for (const TSharedPtr<FMoverSimulationEventData>& Event : OutputData.Events)
1000       Если (Event.IsValid())
1002         Объявляет — FInstancedStruct& Slot = EventsDebugData.Events.AddDefaulted_GetRef();
1003         Вызывает Slot.InitializeAs(Event->GetScriptStruct(), reinterpret_cast<const uint8*>(Event.Get()))
1009     Объявляет — static FName NAME_LocalSimInput("LocalSimInput");
1010     Объявляет — static FName NAME_InternalSimData("InternalSimData");
1011     Объявляет — static FName NAME_DebugSimData("DebugSimData");
1012     Объявляет — static FName NAME_AdditionalOutputData("AdditionalOutputData");
1013     Объявляет — UE::MoverUtils::NamedDataCollections LocalSimDataCollections ( { { NAME_LocalSimInput, &LocalSimInput}, { NAME_InternalSimData, &InternalSimData}, { NAME_DebugSimData, &DebugSimData}, { NAME_AdditionalOutputData, &OutputData.AdditionalOutputData} });
1021     Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
1022     Объявляет — const Chaos::FGeometryParticleHandle* ParticleHandle = PhysicsObject? Interface.GetParticle(PhysicsObject) : nullptr;
1023     Объявляет — int32 ParticleID = ParticleHandle ? ParticleHandle->UniqueIdx().Idx : INDEX_NONE;
1025     Объявляет — int32 SolverID = CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(World);
1028     Вызывает OutputData.SyncState.LayeredMoves.PrepareCVDMirror()
1030     Вызывает UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData(SolverID, ParticleID, &OutputData.LastUsedInputCmd, &OutputData.SyncState, &LocalSimDataCollections)
1033     Вызывает DebugSimData.Empty()
1039     Вызывает StateMachine.OnEndTraceMoverData()
```

<a id="sym-222650"></a>

## UChaosMoverSimulation::OnModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1044 · function

```
void UChaosMoverSimulation::OnModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier)
```

AST · строки 1044–1046

```
1045 Пустое тело функции.
```

<a id="sym-222651"></a>

## UChaosMoverSimulation::AddEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1048 · function

```
void UChaosMoverSimulation::AddEvent(TSharedPtr<FMoverSimulationEventData> Event)
```

AST · строки 1048–1058

```
1052 Вызывает Events.Add(Event)
1054 Если (const FMoverSimulationEventData* EventData = Event.Get())
1056   Вызывает ProcessSimulationEvent(*EventData)
```

<a id="sym-222652"></a>

## UChaosMoverSimulation::GetEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1060 · function

```
const TArray<TSharedPtr<FMoverSimulationEventData>> & UChaosMoverSimulation::GetEvents() const
```

Границы Ctags · строки 1060–1063

```
1062 Возвращает Events
```

<a id="sym-222653"></a>

## UChaosMoverSimulation::ProcessSimulationEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1065 · function

```
void UChaosMoverSimulation::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

AST · строки 1065–1071

```
1067 Если (const FMovementModeChangedEventData* ModeChangedEventData = EventData.CastTo<FMovementModeChangedEventData>())
1069   Вызывает OnMovementModeChanged(*ModeChangedEventData)
```

<a id="sym-222654"></a>

## UChaosMoverSimulation::OnMovementModeChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1073 · function

```
void UChaosMoverSimulation::OnMovementModeChanged(const FMovementModeChangedEventData & ModeChangedData)
```

AST · строки 1073–1147

```
1075 Объявляет — TStrongObjectPtr<UBaseMovementMode> PreviousModePtr = StateMachine.FindMovementMode(ModeChangedData.PreviousModeName).Pin();
1076 Объявляет — TStrongObjectPtr<UBaseMovementMode> NextModePtr = StateMachine.FindMovementMode(ModeChangedData.NewModeName).Pin();
1078 Если (PreviousModePtr && NextModePtr)
1080   Если (IChaosCharacterConstraintMovementModeInterface* NextCharacterConstraintMode = Cast<IChaosCharacterConstraintMovementModeInterface>(NextModePtr.Get()))
1082     Если (CharacterGroundConstraintHandle)
1086       Если (!IsControlledParticleDynamic())
1088         Вызывает SetControlledParticleDynamic()
1093   Если (IChaosMovementActuationInterface* NextMovementActuationInterface = Cast<IChaosMovementActuationInterface>(NextModePtr.Get()))
1096     Объявляет — FChaosPathedMovementState* PresimPathedMovementState = CurrentSyncState.SyncStateCollection.FindMutableDataByType<FChaosPathedMovementState>();
1097     Если (PresimPathedMovementState)
1099       Записывает в *PresimPathedMovementState значение FChaosPathedMovementState()
1102     Если (ActuationConstraintHandle)
1104       Если (NextMovementActuationInterface->ShouldUseConstraint())
1107         Если (!ActuationConstraintHandle->IsEnabled())
1109           Вызывает EnableActuationConstraint()
1112         Если (!IsControlledParticleDynamic())
1114           Вызывает SetControlledParticleDynamic()
1119         Вызывает ActuationConstraintHandle->SetSettings(NextMovementActuationInterface->GetConstraintSettings())
1123         Объявляет — IChaosPathedMovementModeInterface* NextPathedMovementMode = Cast<IChaosPathedMovementModeInterface>(NextMovementActuationInterface);
1124         Если (NextPathedMovementMode)
1126           Объявляет — const float PathProgress = PresimPathedMovementState ? PresimPathedMovementState->LastChangePathProgress : 0.0f;
1129           Объявляет — FTransform TargetLastFrame = NextPathedMovementMode->CalcTargetTransform(PathProgress, MovementBasisTransform);
1130           Вызывает TeleportActuationTarget(TargetLastFrame)
1133       Иначе
1135         Если (ActuationConstraintHandle->IsEnabled())
1137           Вызывает DisableActuationConstraint()
1139         Если (!IsControlledParticleKinematic())
1141           Вызывает SetControlledParticleKinematic()
```

<a id="sym-222655"></a>

## UChaosMoverSimulation::GetControlledParticle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1149 · function

```
Chaos::FPBDRigidParticleHandle * UChaosMoverSimulation::GetControlledParticle() const
```

AST · строки 1149–1157

```
1151 Если (PhysicsObject)
1153   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
1154   Возвращает Interface.GetRigidParticle(PhysicsObject)
1156 Возвращает nullptr
```

<a id="sym-222656"></a>

## UChaosMoverSimulation::GetCharacterGroundConstraintHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1159 · function

```
Chaos::FCharacterGroundConstraintHandle * UChaosMoverSimulation::GetCharacterGroundConstraintHandle() const
```

AST · строки 1159–1162

```
1161 Возвращает CharacterGroundConstraintHandle
```

<a id="sym-222657"></a>

## UChaosMoverSimulation::GetActuationConstraintHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1164 · function

```
Chaos::FPBDJointConstraintHandle * UChaosMoverSimulation::GetActuationConstraintHandle() const
```

AST · строки 1164–1167

```
1166 Возвращает ActuationConstraintHandle
```

<a id="sym-222658"></a>

## UChaosMoverSimulation::IsNonResimSimProxy

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1169 · function

```
bool UChaosMoverSimulation::IsNonResimSimProxy() const
```

AST · строки 1169–1175

```
1171 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>();
1173 Возвращает SimInputs && SimInputs->AsyncNetworkPhysicsComponent && SimInputs->AsyncNetworkPhysicsComponent->IsNonResimSimProxy()
```

<a id="sym-222659"></a>

## UChaosMoverSimulation::SetControlledParticleDynamic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1177 · function

```
void UChaosMoverSimulation::SetControlledParticleDynamic()
```

AST · строки 1177–1185

```
1179 Если (Chaos::FPBDRigidParticleHandle* ControlledParticle = GetControlledParticle())
1181   Вызывает check(Solver)
1182   Объявляет — Chaos::FPBDRigidsEvolution& Evolution = *Solver->GetEvolution();
1183   Вызывает Evolution.SetParticleObjectState(ControlledParticle, Chaos::EObjectStateType::Dynamic)
```

<a id="sym-222660"></a>

## UChaosMoverSimulation::SetControlledParticleKinematic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1187 · function

```
void UChaosMoverSimulation::SetControlledParticleKinematic()
```

AST · строки 1187–1204

```
1189 Если (Chaos::FPBDRigidParticleHandle* ControlledParticle = GetControlledParticle())
1191   Вызывает check(Solver)
1192   Объявляет — Chaos::FPBDRigidsEvolution& Evolution = *Solver->GetEvolution();
1193   Вызывает Evolution.SetParticleObjectState(ControlledParticle, Chaos::EObjectStateType::Kinematic)
1195   Если (const Chaos::TPBDRigidParticleHandleImp<Chaos::FReal, 3, true>* ControlledRigidParticle = ControlledParticle->CastToRigidParticle())
1197     Если (ControlledRigidParticle->UpdateKinematicFromSimulation() == true)
1200       Вызывает UE_LOGF(LogChaosMover, Warning, "The updated component for %ls is not set to Update Kinematic from Simulation but is being moved kinematically", *GetClass()->GetName())
```

<a id="sym-222661"></a>

## UChaosMoverSimulation::IsControlledParticleDynamic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1206 · function

```
bool UChaosMoverSimulation::IsControlledParticleDynamic() const
```

AST · строки 1206–1210

```
1208 Объявляет — const Chaos::FPBDRigidParticleHandle* ControlledParticle = GetControlledParticle();
1209 Возвращает ControlledParticle ? ControlledParticle->IsDynamic() : false
```

<a id="sym-222662"></a>

## UChaosMoverSimulation::IsControlledParticleKinematic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1212 · function

```
bool UChaosMoverSimulation::IsControlledParticleKinematic() const
```

AST · строки 1212–1216

```
1214 Объявляет — const Chaos::FPBDRigidParticleHandle* ControlledParticle = GetControlledParticle();
1215 Возвращает ControlledParticle ? ControlledParticle->IsKinematic() : false
```

<a id="sym-222663"></a>

## UChaosMoverSimulation::EnableCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1218 · function

```
void UChaosMoverSimulation::EnableCharacterGroundConstraint()
```

AST · строки 1218–1227

```
1220 Если (CharacterGroundConstraintHandle)
1222   Если (CharacterGroundConstraintHandle->GetCharacterParticle())
1224     Вызывает CharacterGroundConstraintHandle->SetEnabled(true)
```

<a id="sym-222664"></a>

## UChaosMoverSimulation::DisableCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1229 · function

```
void UChaosMoverSimulation::DisableCharacterGroundConstraint()
```

AST · строки 1229–1235

```
1231 Если (CharacterGroundConstraintHandle)
1233   Вызывает CharacterGroundConstraintHandle->SetEnabled(false)
```

<a id="sym-222665"></a>

## UChaosMoverSimulation::IsCharacterGroundConstraintEnabled

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1237 · function

```
bool UChaosMoverSimulation::IsCharacterGroundConstraintEnabled() const
```

AST · строки 1237–1240

```
1239 Возвращает (CharacterGroundConstraintHandle && CharacterGroundConstraintHandle->IsEnabled())
```

<a id="sym-222666"></a>

## UChaosMoverSimulation::EnableActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1242 · function

```
void UChaosMoverSimulation::EnableActuationConstraint()
```

AST · строки 1242–1248

```
1244 Если (ActuationConstraintHandle)
1246   Вызывает ActuationConstraintHandle->SetConstraintEnabled(true)
```

<a id="sym-222667"></a>

## UChaosMoverSimulation::DisableActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1250 · function

```
void UChaosMoverSimulation::DisableActuationConstraint()
```

AST · строки 1250–1257

```
1253 Если (ActuationConstraintHandle)
1255   Вызывает ActuationConstraintHandle->SetConstraintEnabled(false)
```

<a id="sym-222668"></a>

## UChaosMoverSimulation::IsActuationConstraintEnabled

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1259 · function

```
bool UChaosMoverSimulation::IsActuationConstraintEnabled() const
```

AST · строки 1259–1262

```
1261 Возвращает (ActuationConstraintHandle && ActuationConstraintHandle->IsEnabled())
```

<a id="sym-222669"></a>

## UChaosMoverSimulation::K2_QueueInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1264 · function

```
void UChaosMoverSimulation::K2_QueueInstantMovementEffect(const int32 & EffectAsRawData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1268

```
1267 Вызывает checkNoEntry()
```

<a id="sym-222670"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1270 · function

```
DEFINE_FUNCTION(UChaosMoverSimulation::execK2_QueueInstantMovementEffect)
```

AST · строки 1270–1293

```
1272 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1273 Объявляет — void* EffectPtr = Stack.MostRecentPropertyAddress;
1274 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1276 Операция — P_FINISH
1278 Операция — P_NATIVE_BEGIN
1280 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FInstantMovementEffect::StaticStruct());
1282 Если (ensureMsgf((bHasValidStructProp && EffectPtr), TEXT("An invalid type (%s) was sent to a QueueInstantMovementEffect node. A struct derived from FInstantMovementEffect is required. No Movement Effect will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1286   Объявляет — FInstantMovementEffect* EffectAsBasePtr = reinterpret_cast<FInstantMovementEffect*>(EffectPtr);
1287   Объявляет — FInstantMovementEffect* ClonedMove = EffectAsBasePtr->Clone();
1289   Вызывает P_THIS->QueueInstantMovementEffect_Internal(TSharedPtr<FInstantMovementEffect>(ClonedMove), /*bShouldRollBack =*/ true)
1292 Операция — P_NATIVE_END
```

<a id="sym-222671"></a>

## UChaosMoverSimulation::QueueInstantMovementEffect_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1295 · function

```
void UChaosMoverSimulation::QueueInstantMovementEffect_Internal(TSharedPtr<FInstantMovementEffect> InstantMovementEffect,bool bShouldRollBack)
```

Передаёт управление QueueInstantMovementEffect_Internal с аргументами FScheduledInstantMovementEffect{ FMoverSchedulingInfo{ /* ServerIssuanceTime = */ FMoverTime{InternalServerFrame, 0.0}, /* ServerExecutionTime = */ FMoverTime{InternalServerFrame, 0.0}, /* bIsFixedDt = */ true}, InstantMovementEffect }, bShouldRollBack. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1306

```
1299 Вызывает QueueInstantMovementEffect_Internal(FScheduledInstantMovementEffect{ FMoverSchedulingInfo{ /* ServerIssuanceTime = */ FMoverTime{InternalServerFrame, 0.0}, /* ServerExecutionTime = */ FMoverTime{InternalServerFrame, 0.0}, /* bIsFixedDt = */ true}, InstantMovementEffect }, bShouldRollBack)
```

<a id="sym-222672"></a>

## UChaosMoverSimulation::QueueInstantMovementEffect_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1308 · function

```
void UChaosMoverSimulation::QueueInstantMovementEffect_Internal(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect,bool bShouldRollBack)
```

Передаёт управление StateMachine.QueueInstantMovementEffect с аргументами FChaosScheduledInstantMovementEffect{ bShouldRollBack, ScheduledInstantMovementEffect }. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает StateMachine.QueueInstantMovementEffect(FChaosScheduledInstantMovementEffect{ bShouldRollBack, ScheduledInstantMovementEffect })
```

<a id="sym-222673"></a>

## UChaosMoverSimulation::K2_QueueLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1313 · function

```
void UChaosMoverSimulation::K2_QueueLayeredMove(const int32 & MoveAsRawData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1317

```
1316 Вызывает checkNoEntry()
```

<a id="sym-222674"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1319 · function

```
DEFINE_FUNCTION(UChaosMoverSimulation::execK2_QueueLayeredMove)
```

AST · строки 1319–1342

```
1321 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1322 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
1323 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1325 Операция — P_FINISH
1327 Операция — P_NATIVE_BEGIN
1329 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FLayeredMoveBase::StaticStruct());
1331 Если (ensureMsgf((bHasValidStructProp && MovePtr), TEXT("An invalid type (%s) was sent to a QueueLayeredMove node. A struct derived from FLayeredMoveBase is required. No Move will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1335   Объявляет — FLayeredMoveBase* MoveAsBasePtr = reinterpret_cast<FLayeredMoveBase*>(MovePtr);
1336   Объявляет — FLayeredMoveBase* ClonedMove = MoveAsBasePtr->Clone();
1338   Вызывает P_THIS->QueueLayeredMove_Internal(TSharedPtr<FLayeredMoveBase>(ClonedMove), /*bShouldRollBack =*/ true)
1341 Операция — P_NATIVE_END
```

<a id="sym-222675"></a>

## UChaosMoverSimulation::QueueLayeredMove_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1344 · function

```
void UChaosMoverSimulation::QueueLayeredMove_Internal(TSharedPtr<FLayeredMoveBase> LayeredMove,bool bShouldRollBack)
```

Передаёт управление QueueLayeredMove_Internal с аргументами FScheduledLayeredMove{ FMoverSchedulingInfo{ /* ServerIssuanceTime = */ FMoverTime{InternalServerFrame, 0.0}, /* ServerExecutionTime = */ FMoverTime{InternalServerFrame, 0.0}, /* bIsFixedDt = */ true}, LayeredMove }, bShouldRollBack. Сам вызов записан как отдельная инструкция.

AST · строки 1344–1355

```
1348 Вызывает QueueLayeredMove_Internal(FScheduledLayeredMove{ FMoverSchedulingInfo{ /* ServerIssuanceTime = */ FMoverTime{InternalServerFrame, 0.0}, /* ServerExecutionTime = */ FMoverTime{InternalServerFrame, 0.0}, /* bIsFixedDt = */ true}, LayeredMove }, bShouldRollBack)
```

<a id="sym-222676"></a>

## UChaosMoverSimulation::QueueLayeredMove_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1357 · function

```
void UChaosMoverSimulation::QueueLayeredMove_Internal(const FScheduledLayeredMove & ScheduledLayeredMove,bool bShouldRollBack)
```

Передаёт управление StateMachine.QueueLayeredMove с аргументами FChaosScheduledLayeredMove{ bShouldRollBack, ScheduledLayeredMove }. Сам вызов записан как отдельная инструкция.

AST · строки 1357–1360

```
1359 Вызывает StateMachine.QueueLayeredMove(FChaosScheduledLayeredMove{ bShouldRollBack, ScheduledLayeredMove })
```

<a id="sym-222677"></a>

## UChaosMoverSimulation::QueueLayeredMoveInstance_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1362 · function

```
void UChaosMoverSimulation::QueueLayeredMoveInstance_Internal(TSubclassOf<ULayeredMoveLogic> MoveLogicClass,TSharedRef<FLayeredMoveInstancedData> Data,bool bShouldRollBack)
```

AST · строки 1362–1388

```
1364 Объявляет — ULayeredMoveLogic* FoundLogic = nullptr;
1365 Перебор — for (const TObjectPtr<ULayeredMoveLogic>& RegisteredMove : StateMachine.GetRegisteredMoves())
1367   Если (RegisteredMove && RegisteredMove->GetClass() == MoveLogicClass)
1369     Записывает в FoundLogic значение RegisteredMove
1370     Выходит из ближайшего цикла или switch — break;
1374 Если (!ensure(FoundLogic))
1376   Завершает вызов без значения
1379 Объявляет — TSharedPtr<FLayeredMoveInstance> MoveInst = MakeShared<FLayeredMoveInstance>(Data, FoundLogic);
1380 Объявляет — FChaosScheduledLayeredMoveInstance Scheduled;
1381 Записывает в Scheduled.bShouldRollBack значение bShouldRollBack
1382 Записывает в Scheduled.SchedulingInfo значение FMoverSchedulingInfo( /* ServerIssuanceTime = */ FMoverTime{InternalServerFrame, 0.0}, /* ServerExecutionTime = */ FMoverTime{InternalServerFrame, 0.0}, /* bIsFixedDt = */ true)
1386 Записывает в Scheduled.Move значение MoveInst
1387 Вызывает StateMachine.QueueLayeredMoveInstance(Scheduled)
```

<a id="sym-222678"></a>

## UChaosMoverSimulation::SetRegisteredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1390 · function

```
void UChaosMoverSimulation::SetRegisteredMoves(const TArray<TObjectPtr<ULayeredMoveLogic>> & Moves)
```

Передаёт управление StateMachine.SetRegisteredMoves с аргументами Moves. Сам вызов записан как отдельная инструкция.

AST · строки 1390–1393

```
1392 Вызывает StateMachine.SetRegisteredMoves(Moves)
```

<a id="sym-222679"></a>

## DEFINE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1395 · function

```
DEFINE_FUNCTION(UChaosMoverSimulation::execK2_QueueMovementModifier)
```

AST · строки 1395–1419

```
1397 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1398 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
1399 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1401 Операция — P_FINISH
1403 Операция — P_NATIVE_BEGIN
1405 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FMovementModifierBase::StaticStruct());
1407 Если (ensureMsgf((bHasValidStructProp && MovePtr), TEXT("An invalid type (%s) was sent to a QueueMovementModifier node. A struct derived from FMovementModifierBase is required. No modifier will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1411   Объявляет — FMovementModifierBase* MoveAsBasePtr = reinterpret_cast<FMovementModifierBase*>(MovePtr);
1412   Объявляет — FMovementModifierBase* ClonedMove = MoveAsBasePtr->Clone();
1414   Объявляет — FMovementModifierHandle ModifierID = P_THIS->QueueMovementModifier(TSharedPtr<FMovementModifierBase>(ClonedMove));
1415   Записывает в *static_cast<FMovementModifierHandle*>(RESULT_PARAM) значение ModifierID
1418 Операция — P_NATIVE_END
```

<a id="sym-222680"></a>

## UChaosMoverSimulation::QueueMovementModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1421 · function

```
FMovementModifierHandle UChaosMoverSimulation::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

Возвращает результат StateMachine.QueueMovementModifier с аргументами Modifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает StateMachine.QueueMovementModifier(Modifier)
```

<a id="sym-222681"></a>

## UChaosMoverSimulation::CancelModifierFromHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1426 · function

```
void UChaosMoverSimulation::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

Передаёт управление StateMachine.CancelModifierFromHandle с аргументами ModifierHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1426–1429

```
1428 Вызывает StateMachine.CancelModifierFromHandle(ModifierHandle)
```

<a id="sym-222682"></a>

## UChaosMoverSimulation::HasGameplayTag

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1431 · function

```
bool UChaosMoverSimulation::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 1431–1464

```
1434 Если (TStrongObjectPtr<const UBaseMovementMode> ActiveMovementMode = FindMovementModeByName(CurrentSyncState.MovementMode).Pin())
1436   Если (ActiveMovementMode->HasGameplayTag(TagToFind, bExactMatch))
1438     Возвращает true
1443 Цикл — for (auto ModifierFromSyncStateIt = CurrentSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromSyncStateIt; ++ModifierFromSyncStateIt)
1445   Если (const TSharedPtr<FMovementModifierBase> ModifierFromSyncState = *ModifierFromSyncStateIt)
1447     Если (ModifierFromSyncState.IsValid() && ModifierFromSyncState->HasGameplayTag(TagToFind, bExactMatch))
1449       Возвращает true
1455 Перебор — for (const TSharedPtr<FLayeredMoveBase>& LayeredMove : CurrentSyncState.LayeredMoves.GetActiveMoves())
1457   Если (LayeredMove->HasGameplayTag(TagToFind, bExactMatch))
1459     Возвращает true
1463 Возвращает false
```

<a id="sym-222683"></a>

## UChaosMoverSimulation::FindMovementModifierByType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1466 · function

```
const FMovementModifierBase * UChaosMoverSimulation::FindMovementModifierByType(const UScriptStruct * DataStructType) const
```

AST · строки 1466–1480

```
1469 Цикл — for (auto ActiveModifierFromSyncStateIt = CurrentSyncState.MovementModifiers.GetActiveModifiersIterator(); ActiveModifierFromSyncStateIt; ++ActiveModifierFromSyncStateIt)
1471   Объявляет — const TSharedPtr<FMovementModifierBase> ActiveModifierFromSyncState = *ActiveModifierFromSyncStateIt;
1473   Если (ActiveModifierFromSyncState->GetScriptStruct()->IsChildOf(DataStructType))
1475     Возвращает ActiveModifierFromSyncState.Get()
1479 Возвращает StateMachine.FindQueuedModifierByType(DataStructType)
```

<a id="sym-222684"></a>

## UChaosMoverSimulation::AttemptTeleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1482 · function

```
void UChaosMoverSimulation::AttemptTeleport(const FMoverTimeStep & TimeStep,const FTransform & TargetTransform,bool bUseActorRotation,FMoverSyncState & OutputState)
```

AST · строки 1482–1523

```
1484 Объявляет — const FMoverDefaultSyncState* DefaultSyncState = OutputState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
1486 Объявляет — FTransform FromTransform = DefaultSyncState ? DefaultSyncState->GetTransform_WorldSpace() : FTransform::Identity;
1487 Объявляет — const FVector& ToLocation = TargetTransform.GetLocation();
1488 Объявляет — FQuat ToRotation = (DefaultSyncState && bUseActorRotation) ? FromTransform.GetRotation() : TargetTransform.GetRotation();
1489 Объявляет — FTransform TeleportTransform(ToRotation, TargetTransform.GetLocation());
1490 Если (CanTeleport(TeleportTransform, false, OutputState))
1493   Вызывает Teleport(TeleportTransform, TimeStep, OutputState)
1495   Вызывает AddEvent(MakeShared<FTeleportSucceededEventData>(TimeStep, FromTransform.GetLocation(), FromTransform.GetRotation(), ToLocation, ToRotation))
1497   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1498     Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>();
1499     Если (SimInputs && SimInputs->OwningActor)
1501       Вызывает UE_LOGF(LogChaosMover, Log, "%ls: Actor %ls teleported to %ls, %ls, teleport frame = %d)", *ToString(SimInputs->OwningActor->GetNetMode()), *GetNameSafe(SimInputs->OwningActor), *ToLocation.ToString(), *FRotator(ToRotation).ToString(), TimeStep.ServerFrame)
1507 Иначе
1509   Объявляет — ETeleportFailureReason FailureReason = ETeleportFailureReason::Reason_NotAvailable;
1510   Вызывает AddEvent(MakeShared<FTeleportFailedEventData>(TimeStep, FromTransform.GetLocation(), FromTransform.GetRotation(), ToLocation, ToRotation, FailureReason))
1512   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1513     Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = LocalSimInput.FindDataByType<FChaosMoverSimulationDefaultInputs>();
1514     Если (SimInputs && SimInputs->OwningActor)
1516       Вызывает UE_LOGF(LogChaosMover, Log, "%ls: Actor %ls could NOT teleport to %ls, %ls, teleport frame = %d. Reason = %ls", *ToString(SimInputs->OwningActor->GetNetMode()), *GetNameSafe(SimInputs->OwningActor), *ToLocation.ToString(), *FRotator(ToRotation).ToString(), TimeStep.ServerFrame, *StaticEnum<ETeleportFailureReason>()->GetNameStringByValue(static_cast<int64>(FailureReason)))
```

<a id="sym-222685"></a>

## UChaosMoverSimulation::ApplyAction_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulation.cpp, строка 1525 · function

```
void UChaosMoverSimulation::ApplyAction_Internal(const TInstancedStruct<FNetworkPhysicsActionPayload> & ActionInstance)
```

AST · строки 1525–1556

```
1527 Если (const FChaosMoverInstantMovementEffectAction* Action = ActionInstance.GetPtr<FChaosMoverInstantMovementEffectAction>())
1529   Если (ensure(Action->Effect.IsValid()))
1531     Объявляет — TSharedPtr<FInstantMovementEffect> Effect(Action->Effect.Get().Clone());
1532     Вызывает QueueInstantMovementEffect_Internal(MoveTemp(Effect), /* bShouldRollBack = */ true)
1534   Завершает вызов без значения
1537 Если (const FChaosMoverLayeredMoveAction* Action = ActionInstance.GetPtr<FChaosMoverLayeredMoveAction>())
1539   Если (ensure(Action->Move.IsValid()))
1541     Объявляет — TSharedPtr<FLayeredMoveBase> Move(Action->Move.Get().Clone());
1542     Вызывает QueueLayeredMove_Internal(MoveTemp(Move), /* bShouldRollBack = */ true)
1544   Завершает вызов без значения
1547 Если (const FChaosMoverLayeredMoveInstanceAction* Action = ActionInstance.GetPtr<FChaosMoverLayeredMoveInstanceAction>())
1549   Если (ensure(Action->MoveLogicClass && Action->InstancedData.IsValid()))
1551     Объявляет — TSharedRef<FLayeredMoveInstancedData> Data(Action->InstancedData.Get().Clone());
1552     Вызывает QueueLayeredMoveInstance_Internal(Action->MoveLogicClass, MoveTemp(Data), /* bShouldRollBack = */ true)
1554   Завершает вызов без значения
```

<a id="sym-222686"></a>

## UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 23 · function

```
UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo()
```

AST · строки 23–30

```
24 Инициализирует — : LinearVelocity(FVector::ZeroVector) , AngularVelocityDegrees(FVector::ZeroVector) , bIsMoving(0) , bIsDynamic(0) , bIsGravityEnabled(0)
29 Пустое тело функции.
```

<a id="sym-222687"></a>

## UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 32 · function

```
UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo(const FFloorCheckResult & InFloorResult)
```

AST · строки 32–52

```
33 Инициализирует — : FGroundDynamicsInfo()
35 Если (Chaos::FPhysicsObjectHandle PhysicsObject = InFloorResult.HitResult.PhysicsObject)
37   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
38   Если (const Chaos::FPBDRigidParticleHandle* ParticleHandle = Interface.GetRigidParticle(PhysicsObject))
40     Записывает в bIsDynamic значение ParticleHandle->IsDynamic()
42     Объявляет — FVector Offset = InFloorResult.HitResult.ImpactPoint - ParticleHandle->GetTransformXRCom().GetLocation();
43     Записывает в Offset значение FVector::VectorPlaneProject(Offset, InFloorResult.HitResult.ImpactNormal)
45     Записывает в LinearVelocity значение ParticleHandle->GetV() + ParticleHandle->GetW().Cross(Offset)
46     Записывает в AngularVelocityDegrees значение FMath::RadiansToDegrees(ParticleHandle->GetW())
48     Записывает в bIsMoving значение (LinearVelocity.SizeSquared() > UE_SMALL_NUMBER) || (AngularVelocityDegrees.SizeSquared() > UE_SMALL_NUMBER)
49     Записывает в bIsGravityEnabled значение ParticleHandle->GravityEnabled()
```

<a id="sym-222688"></a>

## FChaosMoverSimulationDefaultInputs::Reset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 55 · function

```
void FChaosMoverSimulationDefaultInputs::Reset()
```

AST · строки 55–69

```
57 Записывает в CollisionResponseParams значение FCollisionResponseParams()
58 Записывает в CollisionQueryParams значение FCollisionQueryParams()
59 Записывает в UpDir значение FVector::UpVector
60 Записывает в Gravity значение -980.7 * UpDir
61 Записывает в PhysicsObjectGravity значение 0.0f
62 Записывает в PawnCollisionHalfHeight значение 40.0f
63 Записывает в PawnCollisionRadius значение 30.0f
64 Записывает в PhysicsObject значение nullptr
65 Записывает в OwningActor значение nullptr
66 Записывает в World значение nullptr
67 Записывает в AsyncNetworkPhysicsComponent значение nullptr
68 Записывает в CollisionChannel значение ECC_Pawn
```

<a id="sym-222689"></a>

## UE::ChaosMover::GetDebugSimData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 71 · function

```
FMoverDataCollection & UE::ChaosMover::GetDebugSimData(UChaosMoverSimulation * Simulation)
```

Границы Ctags · строки 71–75

```
73 Вызывает check(Simulation)
74 Возвращает Simulation->GetDebugSimData()
```

<a id="sym-222690"></a>

## FChaosMovementBasis::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 77 · function

```
bool FChaosMovementBasis::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 77–84

```
80 Операция — Ar << BasisLocation
81 Операция — Ar << BasisRotation
82 Записывает в bOutSuccess значение true
83 Возвращает true
```

<a id="sym-222691"></a>

## FChaosMovementBasis::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 86 · function

```
FMoverDataStructBase * FChaosMovementBasis::Clone() const
```

AST · строки 86–89

```
88 Возвращает new FChaosMovementBasis(*this)
```

<a id="sym-222692"></a>

## FChaosMovementBasis::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 91 · function

```
UScriptStruct * FChaosMovementBasis::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает StaticStruct()
```

<a id="sym-222693"></a>

## FChaosMovementBasis::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 96 · function

```
void FChaosMovementBasis::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 96–99

```
98 Вызывает Out.Appendf("Movement Basis: X = %s, R = %s (as rotator = %s)\n", *BasisLocation.ToString(), *BasisRotation.ToString(), *FRotator(BasisRotation).ToString())
```

<a id="sym-222694"></a>

## FChaosMovementBasis::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 101 · function

```
bool FChaosMovementBasis::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 101–108

```
103 Объявляет — const FChaosMovementBasis& TypedAuthority = static_cast<const FChaosMovementBasis&>(AuthorityState);
104 Объявляет — static float LocationTolerance = 1e-3f;
105 Объявляет — static float AngularTolerance = 1e-3f;
106 Возвращает !BasisLocation.Equals(TypedAuthority.BasisLocation, LocationTolerance) || !FMath::IsNearlyZero(BasisRotation.AngularDistance(TypedAuthority.BasisRotation), AngularTolerance)
```

<a id="sym-222695"></a>

## FChaosMovementBasis::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 110 · function

```
void FChaosMovementBasis::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 110–113

```
112 Записывает в *this значение static_cast<const FChaosMovementBasis&>((Pct < .5f) ? From : To)
```

<a id="sym-222696"></a>

## FChaosMovementBasis::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 115 · function

```
void FChaosMovementBasis::Merge(const FMoverDataStructBase & From)
```

AST · строки 115–118

```
116 Пустое тело функции.
```

<a id="sym-222697"></a>

## FChaosMoverTimeStepDebugData::SetTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 120 · function

```
void FChaosMoverTimeStepDebugData::SetTimeStep(const FMoverTimeStep & InTimeStep)
```

AST · строки 120–125

```
122 Записывает в TimeStep значение InTimeStep
123 Записывает в bIsResimulating значение InTimeStep.bIsResimulating
124 Записывает в bIsFirstResimFrame значение InTimeStep.bIsFirstResimFrame
```

<a id="sym-222698"></a>

## FChaosMoverTimeStepDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 127 · function

```
FMoverDataStructBase * FChaosMoverTimeStepDebugData::Clone() const
```

AST · строки 127–130

```
129 Возвращает new FChaosMoverTimeStepDebugData(*this)
```

<a id="sym-222699"></a>

## FChaosMoverTimeStepDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 132 · function

```
UScriptStruct * FChaosMoverTimeStepDebugData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает StaticStruct()
```

<a id="sym-222700"></a>

## FNetworkPhysicsDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 137 · function

```
FMoverDataStructBase * FNetworkPhysicsDebugData::Clone() const
```

AST · строки 137–140

```
139 Возвращает new FNetworkPhysicsDebugData(*this)
```

<a id="sym-222701"></a>

## FNetworkPhysicsDebugData::Set

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 142 · function

```
void FNetworkPhysicsDebugData::Set(const FAsyncNetworkPhysicsComponent * NetworkPhysicsComponent)
```

AST · строки 142–154

```
144 Если (NetworkPhysicsComponent)
146   Записывает в bIsLocallyControlled значение NetworkPhysicsComponent->IsLocallyControlled()
147   Записывает в PhysicsReplicationMode значение NetworkPhysicsComponent->GetPhysicsReplicationMode()
148   Записывает в NetworkPhysicsTickOffset значение NetworkPhysicsComponent->GetNetworkPhysicsTickOffset()
149   Записывает в LatestReceivedStateFrame значение NetworkPhysicsComponent->GetLatestReceivedStateFrame()
150   Записывает в ForwardPredictionTime значение NetworkPhysicsComponent->GetForwardPredictionTime()
151   Записывает в CurrentSimProxyInputDecayAtRuntime значение NetworkPhysicsComponent->GetCurrentSimProxyInputDecayAtRuntime()
152   Записывает в CurrentInputDecay значение NetworkPhysicsComponent->GetCurrentInputDecay()
```

<a id="sym-222702"></a>

## FNetworkPhysicsDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 156 · function

```
UScriptStruct * FNetworkPhysicsDebugData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает StaticStruct()
```

<a id="sym-222703"></a>

## FChaosWaterResultData::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 161 · function

```
void FChaosWaterResultData::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 161–170

```
163 Вызывает Super::ToString(Out)
165 Вызывает Out.Appendf("bSwimmableVolume: %i | ", WaterResult.bSwimmableVolume)
166 Вызывает Out.Appendf("ImmersionDepth: %.2f | ", WaterResult.WaterSplineData.ImmersionDepth)
167 Вызывает Out.Appendf("ImmersionPercent: %.2f | ", WaterResult.WaterSplineData.ImmersionPercent)
168 Вызывает Out.Appendf("WaterDepth: %.2f/n", WaterResult.WaterSplineData.WaterDepth)
169 Вызывает Out.Appendf("HitResult: %s/n", *WaterResult.HitResult.ToString())
```

<a id="sym-222704"></a>

## FChaosWaterResultData::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 172 · function

```
bool FChaosWaterResultData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-222705"></a>

## FChaosWaterResultData::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 177 · function

```
void FChaosWaterResultData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 177–180

```
179 Записывает в *this значение static_cast<const FChaosWaterResultData&>((Pct < 0.5f) ? From : To)
```

<a id="sym-222706"></a>

## FChaosWaterResultData::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 182 · function

```
void FChaosWaterResultData::Merge(const FMoverDataStructBase & From)
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-222707"></a>

## FChaosWaterResultData::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 186 · function

```
void FChaosWaterResultData::Decay(float DecayAmount)
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-222708"></a>

## FChaosNetInstantMovementEffectsQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 190 · function

```
void FChaosNetInstantMovementEffectsQueue::Add(const FScheduledInstantMovementEffect & InScheduledEffect,bool bShouldRollBack,uint8 UniqueID)
```

AST · строки 190–202

```
192 Объявляет — TCheckedObjPtr<FInstantMovementEffect> InstantMovementEffect = InScheduledEffect.Effect.Get();
193 Если (ensure(InstantMovementEffect.IsValid() && InstantMovementEffect->GetScriptStruct()))
195   Объявляет — FChaosNetInstantMovementEffect& AddedInstancedEffect = Effects.AddDefaulted_GetRef();
196   Записывает в AddedInstancedEffect.ExecutionServerFrame значение InScheduledEffect.SchedulingInfo.ServerExecutionTime.FrameCount
197   Записывает в AddedInstancedEffect.IssuanceServerFrame значение InScheduledEffect.SchedulingInfo.ServerIssuanceTime.FrameCount
198   Записывает в AddedInstancedEffect.UniqueID значение UniqueID
199   Записывает в AddedInstancedEffect.bShouldRollBack значение bShouldRollBack
200   Вызывает AddedInstancedEffect.Effect.InitializeAsScriptStruct(InstantMovementEffect->GetScriptStruct(), (const uint8*)InScheduledEffect.Effect.Get())
```

<a id="sym-222709"></a>

## FChaosNetInstantMovementEffectsQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 204 · function

```
FChaosNetInstantMovementEffectsQueue & FChaosNetInstantMovementEffectsQueue::operator =(const TArray<FChaosScheduledInstantMovementEffect> & ScheduledInstantEffects)
```

Границы Ctags · строки 204–212

```
206 Вызывает Effects.Empty(/*Slack =*/ ScheduledInstantEffects.Num())
207 Перебор — for (const FChaosScheduledInstantMovementEffect& ScheduledInstantEffect : ScheduledInstantEffects)
209   Вызывает Add(ScheduledInstantEffect.ScheduledEffect, ScheduledInstantEffect.bShouldRollBack, 0xFF/* This is used for debugging, unique ID doesn't apply */)
211 Возвращает *this
```

<a id="sym-222710"></a>

## FChaosNetInstantMovementEffectsQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 214 · function

```
bool FChaosNetInstantMovementEffectsQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 214–305

```
216 Записывает в bOutSuccess значение true
218 Объявляет — uint8 NumEffectsToSerialize;
219 Если (Ar.IsSaving())
221   Вызывает ensureMsgf(Effects.Num() <= 255, TEXT("More than 255 effects to serialize, some effects will be dropped"))
222   Записывает в NumEffectsToSerialize значение FMath::Min(Effects.Num(), 255)
224 Операция — Ar << NumEffectsToSerialize
226 Если (Ar.IsLoading())
228   Вызывает Effects.SetNumZeroed(NumEffectsToSerialize)
231 Цикл — for (int32 EffectIndex = 0; EffectIndex < NumEffectsToSerialize && !Ar.IsError(); ++EffectIndex)
233   Объявляет — FChaosNetInstantMovementEffect& ScheduledEffect = Effects[EffectIndex];
234   Объявляет — FInstantMovementEffect* Effect = ScheduledEffect.Effect.IsValid() ? &ScheduledEffect.Effect.GetMutable() : nullptr;
235   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = Ar.IsLoading() ? FInstantMovementEffect::StaticStruct() : (Effect ? Effect->GetScriptStruct() : nullptr);
237   Операция — Ar << ScriptStruct
239   Если (ScriptStruct.IsValid())
246     Объявляет — bool bIsDerivedFromBase = false;
247     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
248     Цикл с условием — while (CurrentSuperStruct)
250       Если (CurrentSuperStruct == FInstantMovementEffect::StaticStruct())
252         Записывает в bIsDerivedFromBase значение true
253         Выходит из ближайшего цикла или switch — break;
255       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
258     Если (bIsDerivedFromBase)
260       Операция — Ar << ScheduledEffect.ExecutionServerFrame
261       Операция — Ar << ScheduledEffect.IssuanceServerFrame
262       Операция — Ar << ScheduledEffect.UniqueID
264       Если (Ar.IsLoading())
266         Вызывает ScheduledEffect.Effect.InitializeAsScriptStruct(ScriptStruct.Get())
267         Записывает в ScheduledEffect.bShouldRollBack значение true
269         Если (ensure(ScheduledEffect.Effect.IsValid()))
271           Записывает в Effect значение &ScheduledEffect.Effect.GetMutable()
275       Если (ensure(Effect))
277         Вызывает Effect->NetSerialize(Ar)
279       Иначе
281         Вызывает UE_LOGF(LogMover, Error, "FInstantMovementEffectsQueue::NetSerialize: Failed to serialize effect")
282         Вызывает Ar.SetError()
283         Записывает в bOutSuccess значение false
284         Возвращает false
287     Иначе
289       Вызывает UE_LOGF(LogMover, Error, "FInstantMovementEffectsQueue::NetSerialize: ScriptStruct not derived from FInstantMovementEffect attempted to serialize.")
290       Вызывает Ar.SetError()
291       Записывает в bOutSuccess значение false
292       Возвращает false
295   Иначе
295     Если (ScriptStruct.IsError())
297       Вызывает UE_LOGF(LogMover, Error, "FInstantMovementEffectsQueue::NetSerialize: Invalid ScriptStruct serialized.")
298       Вызывает Ar.SetError()
299       Записывает в bOutSuccess значение false
300       Возвращает false
304 Возвращает true
```

<a id="sym-222711"></a>

## FChaosNetInstantMovementEffectsQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 307 · function

```
FMoverDataStructBase * FChaosNetInstantMovementEffectsQueue::Clone() const
```

AST · строки 307–311

```
309 Объявляет — FChaosNetInstantMovementEffectsQueue* CopyPtr = new FChaosNetInstantMovementEffectsQueue(*this);
310 Возвращает CopyPtr
```

<a id="sym-222712"></a>

## FChaosNetInstantMovementEffectsQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 313 · function

```
void FChaosNetInstantMovementEffectsQueue::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 313–326

```
315 Вызывает Out.Appendf("Instant Movement Effects Queue -------------------------------------------------\n")
316 Цикл — for (int32 EffectIndex = 0; EffectIndex < Effects.Num(); ++EffectIndex)
318   Объявляет — const FChaosNetInstantMovementEffect& ScheduledEffect = Effects[EffectIndex];
319   Вызывает Out.Appendf("Effect Index %d: ServerFrame %d, %s", EffectIndex, ScheduledEffect.ExecutionServerFrame, ScheduledEffect.Effect.IsValid() ? TCHAR_TO_ANSI(*ScheduledEffect.Effect.Get().ToSimpleString()) : "INVALID INSTANCED STRUCT EFFECT")
323   Вызывает Out.AppendChar('\n')
325 Вызывает Out.Appendf("--------------------------------------------------------------------------------\n")
```

<a id="sym-222713"></a>

## FChaosNetInstantMovementEffectsQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 328 · function

```
void FChaosNetInstantMovementEffectsQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 328–334

```
330 Объявляет — const FChaosNetInstantMovementEffectsQueue& TypedFrom = static_cast<const FChaosNetInstantMovementEffectsQueue&>(From);
331 Объявляет — const FChaosNetInstantMovementEffectsQueue& TypedTo = static_cast<const FChaosNetInstantMovementEffectsQueue&>(To);
333 Записывает в Effects значение (Pct < 0.5f) ? TypedFrom.Effects : TypedTo.Effects
```

<a id="sym-222714"></a>

## FChaosNetInstantMovementEffectsQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 336 · function

```
UScriptStruct * FChaosNetInstantMovementEffectsQueue::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает StaticStruct()
```

<a id="sym-222715"></a>

## FChaosNetInstantMovementEffectsQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 341 · function

```
bool FChaosNetInstantMovementEffectsQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 341–385

```
343 Объявляет — const FChaosNetInstantMovementEffectsQueue& TypedAuthority = static_cast<const FChaosNetInstantMovementEffectsQueue&>(AuthorityState);
344 Если (Effects.Num() != TypedAuthority.Effects.Num())
346   Возвращает true
349 Цикл — for (int EffectIndex = 0; EffectIndex < Effects.Num(); ++EffectIndex)
351   Объявляет — const FChaosNetInstantMovementEffect& ScheduledEffect = Effects[EffectIndex];
352   Объявляет — const FChaosNetInstantMovementEffect& AuthorityScheduledEffect = TypedAuthority.Effects[EffectIndex];
354   Если (ScheduledEffect.ExecutionServerFrame != AuthorityScheduledEffect.ExecutionServerFrame)
356     Возвращает true
359   Если (ScheduledEffect.Effect.IsValid() != AuthorityScheduledEffect.Effect.IsValid())
361     Возвращает true
364   Если (ScheduledEffect.Effect.IsValid())
366     Если (ScheduledEffect.Effect.GetScriptStruct() != AuthorityScheduledEffect.Effect.GetScriptStruct())
368       Возвращает true
372     Объявляет — FArchiveCrc32 Crc1;
373     Вызывает (const_cast<FChaosNetInstantMovementEffect&>(ScheduledEffect)).Effect.GetMutable().NetSerialize(Crc1)
374     Объявляет — FArchiveCrc32 Crc2;
375     Вызывает (const_cast<FChaosNetInstantMovementEffect&>(AuthorityScheduledEffect)).Effect.GetMutable().NetSerialize(Crc2)
376     Объявляет — bool bAreEqual = (Crc1.GetCrc() == Crc2.GetCrc());
377     Если (!bAreEqual)
379       Возвращает true
384 Возвращает false
```

<a id="sym-222716"></a>

## FChaosNetInstantMovementEffectsQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 387 · function

```
void FChaosNetInstantMovementEffectsQueue::Merge(const FMoverDataStructBase & From)
```

AST · строки 387–391

```
389 Объявляет — const FChaosNetInstantMovementEffectsQueue& TypedFrom = static_cast<const FChaosNetInstantMovementEffectsQueue&>(From);
390 Вызывает Effects.Append(TypedFrom.Effects)
```

<a id="sym-222717"></a>

## FChaosNetInstantMovementEffectsQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 393 · function

```
void FChaosNetInstantMovementEffectsQueue::Decay(float DecayAmount)
```

AST · строки 393–396

```
394 Пустое тело функции.
```

<a id="sym-222718"></a>

## FChaosNetLayeredMovesQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 398 · function

```
void FChaosNetLayeredMovesQueue::Add(const FScheduledLayeredMove & InScheduledLayeredMove,bool bShouldRollBack,uint8 UniqueID)
```

AST · строки 398–410

```
400 Объявляет — TCheckedObjPtr<FLayeredMoveBase> LayeredMove = InScheduledLayeredMove.Move.Get();
401 Если (ensure(LayeredMove.IsValid() && LayeredMove->GetScriptStruct()))
403   Объявляет — FChaosNetLayeredMove& AddedInstancedEffect = Moves.AddDefaulted_GetRef();
404   Записывает в AddedInstancedEffect.ExecutionServerFrame значение InScheduledLayeredMove.SchedulingInfo.ServerExecutionTime.FrameCount
405   Записывает в AddedInstancedEffect.IssuanceServerFrame значение InScheduledLayeredMove.SchedulingInfo.ServerIssuanceTime.FrameCount
406   Записывает в AddedInstancedEffect.UniqueID значение UniqueID
407   Записывает в AddedInstancedEffect.bShouldRollBack значение bShouldRollBack
408   Вызывает AddedInstancedEffect.Move.InitializeAsScriptStruct(LayeredMove->GetScriptStruct(), (const uint8*)InScheduledLayeredMove.Move.Get())
```

<a id="sym-222719"></a>

## FChaosNetLayeredMovesQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 413 · function

```
FChaosNetLayeredMovesQueue & FChaosNetLayeredMovesQueue::operator =(const TArray<FChaosScheduledLayeredMove> & ScheduledMoves)
```

Границы Ctags · строки 413–421

```
415 Вызывает Moves.Empty(/*Slack =*/ ScheduledMoves.Num())
416 Перебор — for (const FChaosScheduledLayeredMove& ScheduledMove : ScheduledMoves)
418   Вызывает Add(ScheduledMove.ScheduledLayeredMove, ScheduledMove.bShouldRollBack, 0xFF/* This is used for debugging, unique ID doesn't apply */)
420 Возвращает *this
```

<a id="sym-222720"></a>

## FChaosNetLayeredMovesQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 423 · function

```
FMoverDataStructBase * FChaosNetLayeredMovesQueue::Clone() const
```

AST · строки 423–427

```
425 Объявляет — FChaosNetLayeredMovesQueue* CopyPtr = new FChaosNetLayeredMovesQueue(*this);
426 Возвращает CopyPtr
```

<a id="sym-222721"></a>

## FChaosNetLayeredMovesQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 429 · function

```
bool FChaosNetLayeredMovesQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 429–520

```
431 Записывает в bOutSuccess значение true
433 Объявляет — uint8 NumMovesToSerialize = 0;
434 Если (Ar.IsSaving())
436   Вызывает ensureMsgf(Moves.Num() <= 255, TEXT("More than 255 moves to serialize, some moves will be dropped"))
437   Записывает в NumMovesToSerialize значение FMath::Min(Moves.Num(), 255)
439 Операция — Ar << NumMovesToSerialize
441 Если (Ar.IsLoading())
443   Вызывает Moves.SetNumZeroed(NumMovesToSerialize)
446 Цикл — for (int32 MoveIndex = 0; MoveIndex < NumMovesToSerialize && !Ar.IsError(); ++MoveIndex)
448   Объявляет — FChaosNetLayeredMove& ScheduledMove = Moves[MoveIndex];
449   Объявляет — FLayeredMoveBase* Move = ScheduledMove.Move.IsValid() ? &ScheduledMove.Move.GetMutable() : nullptr;
450   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = Ar.IsLoading() ? FLayeredMoveBase::StaticStruct() : (Move ? Move->GetScriptStruct() : nullptr);
452   Операция — Ar << ScriptStruct
454   Если (ScriptStruct.IsValid())
461     Объявляет — bool bIsDerivedFromBase = false;
462     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
463     Цикл с условием — while (CurrentSuperStruct)
465       Если (CurrentSuperStruct == FLayeredMoveBase::StaticStruct())
467         Записывает в bIsDerivedFromBase значение true
468         Выходит из ближайшего цикла или switch — break;
470       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
473     Если (bIsDerivedFromBase)
475       Операция — Ar << ScheduledMove.ExecutionServerFrame
476       Операция — Ar << ScheduledMove.IssuanceServerFrame
477       Операция — Ar << ScheduledMove.UniqueID
479       Если (Ar.IsLoading())
481         Вызывает ScheduledMove.Move.InitializeAsScriptStruct(ScriptStruct.Get())
482         Записывает в ScheduledMove.bShouldRollBack значение true
484         Если (ensure(ScheduledMove.Move.IsValid()))
486           Записывает в Move значение &ScheduledMove.Move.GetMutable()
490       Если (ensure(Move))
492         Вызывает Move->NetSerialize(Ar)
494       Иначе
496         Вызывает UE_LOGF(LogMover, Error, "FChaosNetLayeredMovesQueue::NetSerialize: Failed to serialize move")
497         Вызывает Ar.SetError()
498         Записывает в bOutSuccess значение false
499         Возвращает false
502     Иначе
504       Вызывает UE_LOGF(LogMover, Error, "FChaosNetLayeredMovesQueue::NetSerialize: ScriptStruct not derived from FLayeredMoveBase attempted to serialize.")
505       Вызывает Ar.SetError()
506       Записывает в bOutSuccess значение false
507       Возвращает false
510   Иначе
510     Если (ScriptStruct.IsError())
512       Вызывает UE_LOGF(LogMover, Error, "FChaosNetLayeredMovesQueue::NetSerialize: Invalid ScriptStruct serialized.")
513       Вызывает Ar.SetError()
514       Записывает в bOutSuccess значение false
515       Возвращает false
519 Возвращает true
```

<a id="sym-222722"></a>

## FChaosNetLayeredMovesQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 522 · function

```
UScriptStruct * FChaosNetLayeredMovesQueue::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает StaticStruct()
```

<a id="sym-222723"></a>

## FChaosNetLayeredMovesQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 527 · function

```
void FChaosNetLayeredMovesQueue::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 527–540

```
529 Вызывает Out.Appendf("Layered Moves Queue -------------------------------------------------\n")
530 Цикл — for (int32 MoveIndex = 0; MoveIndex < Moves.Num(); ++MoveIndex)
532   Объявляет — const FChaosNetLayeredMove& ScheduledMove = Moves[MoveIndex];
533   Вызывает Out.Appendf("Move Index %d: ServerFrame %d, %s", MoveIndex, ScheduledMove.ExecutionServerFrame, ScheduledMove.Move.IsValid() ? TCHAR_TO_ANSI(*ScheduledMove.Move.Get().ToSimpleString()) : "INVALID INSTANCED STRUCT MOVE")
537   Вызывает Out.AppendChar('\n')
539 Вызывает Out.Appendf("--------------------------------------------------------------------------------\n")
```

<a id="sym-222724"></a>

## FChaosNetLayeredMovesQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 542 · function

```
bool FChaosNetLayeredMovesQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 542–586

```
544 Объявляет — const FChaosNetLayeredMovesQueue& TypedAuthority = static_cast<const FChaosNetLayeredMovesQueue&>(AuthorityState);
545 Если (Moves.Num() != TypedAuthority.Moves.Num())
547   Возвращает true
550 Цикл — for (int MoveIndex = 0; MoveIndex < Moves.Num(); ++MoveIndex)
552   Объявляет — const FChaosNetLayeredMove& ScheduledMove = Moves[MoveIndex];
553   Объявляет — const FChaosNetLayeredMove& AuthorityScheduledMove = TypedAuthority.Moves[MoveIndex];
555   Если (ScheduledMove.ExecutionServerFrame != AuthorityScheduledMove.ExecutionServerFrame)
557     Возвращает true
560   Если (ScheduledMove.Move.IsValid() != AuthorityScheduledMove.Move.IsValid())
562     Возвращает true
565   Если (ScheduledMove.Move.IsValid())
567     Если (ScheduledMove.Move.GetScriptStruct() != AuthorityScheduledMove.Move.GetScriptStruct())
569       Возвращает true
573     Объявляет — FArchiveCrc32 Crc1;
574     Вызывает (const_cast<FChaosNetLayeredMove&>(ScheduledMove)).Move.GetMutable().NetSerialize(Crc1)
575     Объявляет — FArchiveCrc32 Crc2;
576     Вызывает (const_cast<FChaosNetLayeredMove&>(AuthorityScheduledMove)).Move.GetMutable().NetSerialize(Crc2)
577     Объявляет — bool bAreEqual = (Crc1.GetCrc() == Crc2.GetCrc());
578     Если (!bAreEqual)
580       Возвращает true
585 Возвращает false
```

<a id="sym-222725"></a>

## FChaosNetLayeredMovesQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 588 · function

```
void FChaosNetLayeredMovesQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 588–595

```
590 Объявляет — const FChaosNetLayeredMovesQueue& TypedFrom = static_cast<const FChaosNetLayeredMovesQueue&>(From);
591 Объявляет — const FChaosNetLayeredMovesQueue& TypedTo = static_cast<const FChaosNetLayeredMovesQueue&>(To);
593 Записывает в Moves значение (Pct < 0.5f) ? TypedFrom.Moves : TypedTo.Moves
```

<a id="sym-222726"></a>

## FChaosNetLayeredMovesQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 597 · function

```
void FChaosNetLayeredMovesQueue::Merge(const FMoverDataStructBase & From)
```

AST · строки 597–601

```
599 Объявляет — const FChaosNetLayeredMovesQueue& TypedFrom = static_cast<const FChaosNetLayeredMovesQueue&>(From);
600 Вызывает Moves.Append(TypedFrom.Moves)
```

<a id="sym-222727"></a>

## FChaosNetLayeredMovesQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 603 · function

```
void FChaosNetLayeredMovesQueue::Decay(float DecayAmount)
```

AST · строки 603–606

```
604 Пустое тело функции.
```

<a id="sym-222728"></a>

## FChaosNetLayeredMoveInstancesQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 608 · function

```
void FChaosNetLayeredMoveInstancesQueue::Add(const FChaosScheduledLayeredMoveInstance & Scheduled,bool bShouldRollBack,uint8 UniqueID)
```

AST · строки 608–622

```
610 Если (!ensure(Scheduled.Move.IsValid() && Scheduled.Move->HasLogic()))
612   Завершает вызов без значения
615 Объявляет — FChaosNetLayeredMoveInstance& Added = Moves.AddDefaulted_GetRef();
616 Записывает в Added.ExecutionServerFrame значение Scheduled.SchedulingInfo.ServerExecutionTime.FrameCount
617 Записывает в Added.IssuanceServerFrame значение Scheduled.SchedulingInfo.ServerIssuanceTime.FrameCount
618 Записывает в Added.UniqueID значение UniqueID
619 Записывает в Added.bShouldRollBack значение bShouldRollBack
620 Записывает в Added.MoveLogicClass значение const_cast<UClass*>(Scheduled.Move->GetLogicClass())
621 Записывает в Added.Move значение Scheduled.Move
```

<a id="sym-222729"></a>

## FChaosNetLayeredMoveInstancesQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 624 · function

```
FChaosNetLayeredMoveInstancesQueue & FChaosNetLayeredMoveInstancesQueue::operator =(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledMoves)
```

Границы Ctags · строки 624–632

```
626 Вызывает Moves.Empty(/* Slack = */ ScheduledMoves.Num())
627 Перебор — for (const FChaosScheduledLayeredMoveInstance& ScheduledMove : ScheduledMoves)
629   Вызывает Add(ScheduledMove, ScheduledMove.bShouldRollBack, 0xFF/* debugging -- unique ID does not apply */)
631 Возвращает *this
```

<a id="sym-222730"></a>

## FChaosNetLayeredMoveInstancesQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 634 · function

```
FMoverDataStructBase * FChaosNetLayeredMoveInstancesQueue::Clone() const
```

AST · строки 634–637

```
636 Возвращает new FChaosNetLayeredMoveInstancesQueue(*this)
```

<a id="sym-222731"></a>

## FChaosNetLayeredMoveInstancesQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 639 · function

```
bool FChaosNetLayeredMoveInstancesQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 639–688

```
641 Записывает в bOutSuccess значение true
643 Объявляет — uint8 NumMovesToSerialize = 0;
644 Если (Ar.IsSaving())
646   Вызывает ensureMsgf(Moves.Num() <= 255, TEXT("More than 255 instance moves to serialize, some will be dropped"))
647   Записывает в NumMovesToSerialize значение FMath::Min(Moves.Num(), 255)
649 Операция — Ar << NumMovesToSerialize
651 Если (Ar.IsLoading())
653   Вызывает Moves.SetNumZeroed(NumMovesToSerialize)
656 Цикл — for (int32 MoveIndex = 0; MoveIndex < NumMovesToSerialize && !Ar.IsError(); ++MoveIndex)
658   Объявляет — FChaosNetLayeredMoveInstance& NetMove = Moves[MoveIndex];
660   Операция — Ar << NetMove.ExecutionServerFrame
661   Операция — Ar << NetMove.IssuanceServerFrame
662   Операция — Ar << NetMove.UniqueID
664   Если (Ar.IsLoading())
666     Записывает в NetMove.Move значение MakeShared<FLayeredMoveInstance>(MakeShared<FLayeredMoveInstancedData>(), nullptr)
667     Вызывает NetMove.Move->NetSerialize(Ar)
668     Записывает в NetMove.bShouldRollBack значение true
669     Записывает в NetMove.MoveLogicClass значение const_cast<UClass*>(NetMove.Move->GetSerializedMoveLogicClass())
671   Иначе
673     Если (ensure(NetMove.Move.IsValid()))
675       Вызывает NetMove.Move->NetSerialize(Ar)
677     Иначе
679       Вызывает UE_LOGF(LogMover, Error, "FChaosNetLayeredMoveInstancesQueue::NetSerialize: Move is invalid")
680       Вызывает Ar.SetError()
681       Записывает в bOutSuccess значение false
682       Возвращает false
687 Возвращает true
```

<a id="sym-222732"></a>

## FChaosNetLayeredMoveInstancesQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 690 · function

```
UScriptStruct * FChaosNetLayeredMoveInstancesQueue::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает StaticStruct()
```

<a id="sym-222733"></a>

## FChaosNetLayeredMoveInstancesQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 695 · function

```
void FChaosNetLayeredMoveInstancesQueue::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 695–709

```
697 Вызывает Out.Appendf("Layered Move Instances Queue -------------------------------------------------\n")
698 Цикл — for (int32 MoveIndex = 0; MoveIndex < Moves.Num(); ++MoveIndex)
700   Объявляет — const FChaosNetLayeredMoveInstance& NetMove = Moves[MoveIndex];
701   Объявляет — const UClass* LogicClass = NetMove.MoveLogicClass.Get();
702   Вызывает Out.Appendf("Move Index %d: ServerFrame %d, LogicClass %s", MoveIndex, NetMove.ExecutionServerFrame, LogicClass ? TCHAR_TO_ANSI(*LogicClass->GetName()) : "null")
706   Вызывает Out.AppendChar('\n')
708 Вызывает Out.Appendf("--------------------------------------------------------------------------------\n")
```

<a id="sym-222734"></a>

## FChaosNetLayeredMoveInstancesQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 711 · function

```
bool FChaosNetLayeredMoveInstancesQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 711–753

```
713 Объявляет — const FChaosNetLayeredMoveInstancesQueue& TypedAuthority = static_cast<const FChaosNetLayeredMoveInstancesQueue&>(AuthorityState);
714 Если (Moves.Num() != TypedAuthority.Moves.Num())
716   Возвращает true
719 Цикл — for (int32 MoveIndex = 0; MoveIndex < Moves.Num(); ++MoveIndex)
721   Объявляет — const FChaosNetLayeredMoveInstance& NetMove = Moves[MoveIndex];
722   Объявляет — const FChaosNetLayeredMoveInstance& AuthorityNetMove = TypedAuthority.Moves[MoveIndex];
724   Если (NetMove.ExecutionServerFrame != AuthorityNetMove.ExecutionServerFrame)
726     Возвращает true
729   Если (NetMove.Move.IsValid() != AuthorityNetMove.Move.IsValid())
731     Возвращает true
734   Если (NetMove.Move.IsValid())
736     Если (NetMove.Move->GetDataStructType() != AuthorityNetMove.Move->GetDataStructType())
738       Возвращает true
741     Объявляет — FArchiveCrc32 Crc1;
742     Вызывает const_cast<FLayeredMoveInstance*>(NetMove.Move.Get())->NetSerialize(Crc1)
743     Объявляет — FArchiveCrc32 Crc2;
744     Вызывает const_cast<FLayeredMoveInstance*>(AuthorityNetMove.Move.Get())->NetSerialize(Crc2)
745     Если (Crc1.GetCrc() != Crc2.GetCrc())
747       Возвращает true
752 Возвращает false
```

<a id="sym-222735"></a>

## FChaosNetLayeredMoveInstancesQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 755 · function

```
void FChaosNetLayeredMoveInstancesQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 755–761

```
757 Объявляет — const FChaosNetLayeredMoveInstancesQueue& TypedFrom = static_cast<const FChaosNetLayeredMoveInstancesQueue&>(From);
758 Объявляет — const FChaosNetLayeredMoveInstancesQueue& TypedTo = static_cast<const FChaosNetLayeredMoveInstancesQueue&>(To);
760 Записывает в Moves значение (Pct < 0.5f) ? TypedFrom.Moves : TypedTo.Moves
```

<a id="sym-222736"></a>

## FChaosNetLayeredMoveInstancesQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 763 · function

```
void FChaosNetLayeredMoveInstancesQueue::Merge(const FMoverDataStructBase & From)
```

AST · строки 763–767

```
765 Объявляет — const FChaosNetLayeredMoveInstancesQueue& TypedFrom = static_cast<const FChaosNetLayeredMoveInstancesQueue&>(From);
766 Вызывает Moves.Append(TypedFrom.Moves)
```

<a id="sym-222737"></a>

## FChaosNetLayeredMoveInstancesQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 769 · function

```
void FChaosNetLayeredMoveInstancesQueue::Decay(float DecayAmount)
```

AST · строки 769–771

```
770 Пустое тело функции.
```

<a id="sym-222738"></a>

## FAsyncLocalOnlyInstantMovementEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 773 · function

```
bool FAsyncLocalOnlyInstantMovementEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 773–781

```
776 Если (AsyncFunction.IsSet())
778   Возвращает AsyncFunction(ApplyEffectParams, OutputState)
780 Возвращает false
```

<a id="sym-222739"></a>

## FAsyncLocalOnlyInstantMovementEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 783 · function

```
FInstantMovementEffect * FAsyncLocalOnlyInstantMovementEffect::Clone() const
```

AST · строки 783–786

```
785 Возвращает new FAsyncLocalOnlyInstantMovementEffect(*this)
```

<a id="sym-222740"></a>

## FAsyncLocalOnlyInstantMovementEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 788 · function

```
UScriptStruct * FAsyncLocalOnlyInstantMovementEffect::GetScriptStruct() const
```

Возвращает результат FAsyncLocalOnlyInstantMovementEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–791

```
790 Возвращает FAsyncLocalOnlyInstantMovementEffect::StaticStruct()
```

<a id="sym-222741"></a>

## FAsyncLocalOnlyInstantMovementEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 793 · function

```
FString FAsyncLocalOnlyInstantMovementEffect::ToSimpleString() const
```

AST · строки 793–796

```
795 Возвращает FString::Printf(TEXT("FAsyncLocalOnlyInstantMovementEffect %s"), *OptionalName.ToString())
```

<a id="sym-222742"></a>

## FDebugTeleportToInstantMovementEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 798 · function

```
bool FDebugTeleportToInstantMovementEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 798–817

```
800 Если (UChaosMoverSimulation* ChaosMoverSimulation = Cast<UChaosMoverSimulation>(ApplyEffectParams.Simulation))
802   Если (const FMoverDefaultSyncState* DefaultSyncState = OutputState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
804     Объявляет — FVector FinalTeleportLocation = DefaultSyncState->GetLocation_WorldSpace();
805     Записывает в FinalTeleportLocation.X значение (TeleportLocation.X != MAX_FLT) ? TeleportLocation.X : FinalTeleportLocation.X
806     Записывает в FinalTeleportLocation.Y значение (TeleportLocation.Y != MAX_FLT) ? TeleportLocation.Y : FinalTeleportLocation.Y
807     Записывает в FinalTeleportLocation.Z значение (TeleportLocation.Z != MAX_FLT) ? TeleportLocation.Z : FinalTeleportLocation.Z
808     Объявляет — FRotator FinalTeleportRotation = DefaultSyncState->GetOrientation_WorldSpace();
809     Записывает в FinalTeleportRotation.Yaw значение (TeleportRotation.Yaw != MAX_FLT) ? TeleportRotation.Yaw : FinalTeleportRotation.Yaw
810     Записывает в FinalTeleportRotation.Pitch значение (TeleportRotation.Pitch != MAX_FLT) ? TeleportRotation.Pitch : FinalTeleportRotation.Pitch
811     Записывает в FinalTeleportRotation.Roll значение (TeleportRotation.Roll != MAX_FLT) ? TeleportRotation.Roll : FinalTeleportRotation.Roll
812     Вызывает ChaosMoverSimulation->AttemptTeleport(*ApplyEffectParams.TimeStep, FTransform(FinalTeleportRotation, FinalTeleportLocation), /* bUseActorRotation = */ false, OutputState)
813     Возвращает true
816 Возвращает false
```

<a id="sym-222743"></a>

## FDebugTeleportToInstantMovementEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 819 · function

```
FInstantMovementEffect * FDebugTeleportToInstantMovementEffect::Clone() const
```

AST · строки 819–822

```
821 Возвращает new FDebugTeleportToInstantMovementEffect(*this)
```

<a id="sym-222744"></a>

## FDebugTeleportToInstantMovementEffect::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 824 · function

```
void FDebugTeleportToInstantMovementEffect::NetSerialize(FArchive & Ar)
```

AST · строки 824–828

```
826 Операция — Ar << TeleportLocation
827 Операция — Ar << TeleportRotation
```

<a id="sym-222745"></a>

## FDebugTeleportToInstantMovementEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 830 · function

```
UScriptStruct * FDebugTeleportToInstantMovementEffect::GetScriptStruct() const
```

Возвращает результат FDebugTeleportToInstantMovementEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает FDebugTeleportToInstantMovementEffect::StaticStruct()
```

<a id="sym-222746"></a>

## FDebugTeleportToInstantMovementEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverSimulationTypes.cpp, строка 835 · function

```
FString FDebugTeleportToInstantMovementEffect::ToSimpleString() const
```

AST · строки 835–838

```
837 Возвращает FString::Printf(TEXT("FDebugTeleportToInstantMovementEffect. TeleportLocation: %s\nTeleportRotation: %s"), *TeleportLocation.ToString(), *TeleportRotation.ToString())
```

<a id="sym-222747"></a>

## UE::ChaosMover::FMoverStateMachine::FMoverStateMachine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 38 · function

```
UE::ChaosMover::FMoverStateMachine::FMoverStateMachine()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-222748"></a>

## UE::ChaosMover::FMoverStateMachine::~FMoverStateMachine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 42 · function

```
UE::ChaosMover::FMoverStateMachine::~FMoverStateMachine()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-222749"></a>

## UE::ChaosMover::FMoverStateMachine::Init

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 46 · function

```
void UE::ChaosMover::FMoverStateMachine::Init(const FInitParams & Params)
```

AST · строки 46–57

```
48 Вызывает Chaos::EnsureIsInGameThreadContext()
51 Записывает в ImmediateMovementModeTransitionWeakPtr значение Params.ImmediateMovementModeTransition
52 Записывает в NullMovementModeWeakPtr значение Params.NullMovementMode
53 Записывает в Simulation значение Params.Simulation
55 Вызывает ClearAllMovementModes()
56 Вызывает ClearAllGlobalTransitions()
```

<a id="sym-222750"></a>

## UE::ChaosMover::FMoverStateMachine::SetRegisteredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 59 · function

```
void UE::ChaosMover::FMoverStateMachine::SetRegisteredMoves(const TArray<TObjectPtr<ULayeredMoveLogic>> & Moves)
```

AST · строки 59–63

```
61 Вызывает Chaos::EnsureIsInGameThreadContext()
62 Записывает в CachedRegisteredMoves значение Moves
```

<a id="sym-222751"></a>

## UE::ChaosMover::FMoverStateMachine::RegisterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 65 · function

```
void UE::ChaosMover::FMoverStateMachine::RegisterMovementMode(FName ModeName,TWeakObjectPtr<UBaseMovementMode> Mode,bool bIsDefaultMode)
```

AST · строки 65–79

```
70 Вызывает Modes.Add(ModeName, Mode)
72 Если (bIsDefaultMode)
75   Записывает в DefaultModeName значение ModeName
78 Вызывает Mode->OnRegistered(ModeName, GetSimContext())
```

<a id="sym-222752"></a>

## UE::ChaosMover::FMoverStateMachine::UnregisterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 81 · function

```
void UE::ChaosMover::FMoverStateMachine::UnregisterMovementMode(FName ModeName)
```

AST · строки 81–90

```
83 Объявляет — TWeakObjectPtr<UBaseMovementMode> ModeToUnregisterWeakPtr = Modes.FindAndRemoveChecked(ModeName);
84 Объявляет — TStrongObjectPtr<UBaseMovementMode> ModeToUnregister = ModeToUnregisterWeakPtr.Pin();
86 Если (ModeToUnregister)
88   Вызывает ModeToUnregister->OnUnregistered(GetSimContext())
```

<a id="sym-222753"></a>

## UE::ChaosMover::FMoverStateMachine::ClearAllMovementModes

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 92 · function

```
void UE::ChaosMover::FMoverStateMachine::ClearAllMovementModes()
```

AST · строки 92–106

```
94 Перебор — for (TPair<FName,TWeakObjectPtr<UBaseMovementMode>>& Element : Modes)
96   Объявляет — TStrongObjectPtr<UBaseMovementMode> Mode = Element.Value.Pin();
98   Если (Mode)
100     Вызывает Mode->OnUnregistered(GetSimContext())
103 Вызывает Modes.Empty()
105 Вызывает ConstructDefaultModes()
```

<a id="sym-222754"></a>

## UE::ChaosMover::FMoverStateMachine::SetDefaultMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 108 · function

```
void UE::ChaosMover::FMoverStateMachine::SetDefaultMode(FName NewDefaultModeName)
```

AST · строки 108–113

```
110 Вызывает check(Modes.Contains(NewDefaultModeName))
112 Записывает в DefaultModeName значение NewDefaultModeName
```

<a id="sym-222755"></a>

## UE::ChaosMover::FMoverStateMachine::GetDefaultModeName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 115 · function

```
FName UE::ChaosMover::FMoverStateMachine::GetDefaultModeName() const
```

AST · строки 115–118

```
117 Возвращает DefaultModeName
```

<a id="sym-222756"></a>

## UE::ChaosMover::FMoverStateMachine::RegisterGlobalTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 120 · function

```
void UE::ChaosMover::FMoverStateMachine::RegisterGlobalTransition(TWeakObjectPtr<UBaseMovementModeTransition> Transition)
```

AST · строки 120–125

```
122 Вызывает GlobalTransitions.Add(Transition)
124 Вызывает Transition->OnRegistered()
```

<a id="sym-222757"></a>

## UE::ChaosMover::FMoverStateMachine::UnregisterGlobalTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 127 · function

```
void UE::ChaosMover::FMoverStateMachine::UnregisterGlobalTransition(TWeakObjectPtr<UBaseMovementModeTransition> Transition)
```

AST · строки 127–132

```
129 Вызывает Transition->OnUnregistered()
131 Вызывает GlobalTransitions.Remove(Transition)
```

<a id="sym-222758"></a>

## UE::ChaosMover::FMoverStateMachine::ClearAllGlobalTransitions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 134 · function

```
void UE::ChaosMover::FMoverStateMachine::ClearAllGlobalTransitions()
```

AST · строки 134–146

```
136 Перебор — for (TWeakObjectPtr<UBaseMovementModeTransition> TransitionWeakPtr : GlobalTransitions)
138   Объявляет — TStrongObjectPtr<UBaseMovementModeTransition> Transition = TransitionWeakPtr.Pin();
139   Если (Transition)
141     Вызывает Transition->OnUnregistered()
145 Вызывает GlobalTransitions.Empty()
```

<a id="sym-222759"></a>

## UE::ChaosMover::FMoverStateMachine::QueueNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 148 · function

```
void UE::ChaosMover::FMoverStateMachine::QueueNextMode(FName DesiredNextModeName,bool bShouldReenter)
```

Передаёт управление QueueNextModeInternal с аргументами DesiredNextModeName, bShouldReenter, /*bIsFromRollback*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает QueueNextModeInternal(DesiredNextModeName, bShouldReenter, /*bIsFromRollback*/ false)
```

<a id="sym-222760"></a>

## UE::ChaosMover::FMoverStateMachine::QueueNextModeInternal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 153 · function

```
void UE::ChaosMover::FMoverStateMachine::QueueNextModeInternal(FName DesiredNextModeName,bool bShouldReenter,bool bIsFromRollback)
```

AST · строки 153–179

```
155 Объявляет — TStrongObjectPtr<UImmediateMovementModeTransition> QueuedModeTransition = QueuedModeTransitionWeakPtr.Pin();
156 Если (QueuedModeTransition)
158   Если (DesiredNextModeName != NAME_None)
160     Объявляет — const FName NextModeName = QueuedModeTransition->GetNextModeName();
161     Объявляет — const bool bShouldNextModeReenter = QueuedModeTransition->ShouldReenter();
163     Если ((NextModeName != NAME_None) && (NextModeName != DesiredNextModeName || bShouldReenter != bShouldNextModeReenter))
166       Вызывает UE_LOGF(LogChaosMover, Log, "%ls (%ls) Overwriting of queued mode change (%ls, reenter: %i) with (%ls, reenter: %i)", *OwnerActorName, *UEnum::GetValueAsString(OwnerActorLocalNetRole), *NextModeName.ToString(), bShouldNextModeReenter, *DesiredNextModeName.ToString(), bShouldReenter)
169     Если (Modes.Contains(DesiredNextModeName))
171       Вызывает QueuedModeTransition->SetNextMode(DesiredNextModeName, bShouldReenter, bIsFromRollback)
173     Иначе
175       Вызывает UE_LOGF(LogChaosMover, Warning, "Attempted to queue an unregistered movement mode: %ls on owner %ls", *DesiredNextModeName.ToString(), *OwnerActorName)
```

<a id="sym-222761"></a>

## UE::ChaosMover::FMoverStateMachine::SetModeImmediately

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 181 · function

```
void UE::ChaosMover::FMoverStateMachine::SetModeImmediately(const FMoverTimeStep & TimeStep,FName DesiredModeName,bool bShouldReenter)
```

AST · строки 181–185

```
183 Вызывает QueueNextModeInternal(DesiredModeName, bShouldReenter, /*bIsFromRollback*/ false)
184 Вызывает AdvanceToNextMode(TimeStep)
```

<a id="sym-222762"></a>

## UE::ChaosMover::FMoverStateMachine::ClearQueuedMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 187 · function

```
void UE::ChaosMover::FMoverStateMachine::ClearQueuedMode()
```

AST · строки 187–194

```
189 Объявляет — TStrongObjectPtr<UImmediateMovementModeTransition> QueuedModeTransition = QueuedModeTransitionWeakPtr.Pin();
190 Если (QueuedModeTransition)
192   Вызывает QueuedModeTransition->Clear()
```

<a id="sym-222763"></a>

## UE::ChaosMover::FMoverStateMachine::QueueMovementModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 196 · function

```
FMovementModifierHandle UE::ChaosMover::FMoverStateMachine::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

AST · строки 196–207

```
198 Если (ensure(Modifier.IsValid()))
200   Вызывает QueuedMovementModifiers.Add(Modifier)
201   Вызывает Modifier->GenerateHandle()
203   Возвращает Modifier->GetHandle()
206 Возвращает 0
```

<a id="sym-222764"></a>

## UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 209 · function

```
void UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

AST · строки 209–229

```
211 Вызывает QueuedMovementModifiers.RemoveAll([ModifierHandle, this] (const TSharedPtr<FMovementModifierBase>& Modifier) { if (Modifier.IsValid()) { if (Modifier->GetHandle() == ModifierHandle) { return true; } } else { return true; } return false; })
228 Вызывает ModifiersToCancel.Add(ModifierHandle)
```

<a id="sym-222765"></a>

## UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle::__anon97fbce270102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 212 · function

```
UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle::__anon97fbce270102(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 212–226

```
211 Захват лямбды — [ModifierHandle, this]
213 Если (Modifier.IsValid())
215   Если (Modifier->GetHandle() == ModifierHandle)
217     Возвращает true
220 Иначе
222   Возвращает true
225 Возвращает false
```

<a id="sym-222766"></a>

## UE::ChaosMover::FMoverStateMachine::FindQueuedModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 231 · function

```
const FMovementModifierBase * UE::ChaosMover::FMoverStateMachine::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

AST · строки 231–242

```
233 Перебор — for (const TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
235   Если (QueuedModifier->GetHandle() == ModifierHandle)
237     Возвращает QueuedModifier.Get()
241 Возвращает nullptr
```

<a id="sym-222767"></a>

## UE::ChaosMover::FMoverStateMachine::FindQueuedModifierByType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 244 · function

```
const FMovementModifierBase * UE::ChaosMover::FMoverStateMachine::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

AST · строки 244–255

```
246 Перебор — for (const TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
248   Если (QueuedModifier->GetScriptStruct()->IsChildOf(ModifierType))
250     Возвращает QueuedModifier.Get()
254 Возвращает nullptr
```

<a id="sym-222768"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedModifiersToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 257 · function

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedModifiersToGroup(FMovementModifierGroup & ModifierGroup)
```

AST · строки 257–268

```
259 Если (!QueuedMovementModifiers.IsEmpty())
261   Перебор — for (TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
263     Вызывает ModifierGroup.QueueMovementModifier(QueuedModifier)
266   Вызывает QueuedMovementModifiers.Empty()
```

<a id="sym-222769"></a>

## UE::ChaosMover::FMoverStateMachine::FlushModifierCancellationsToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 270 · function

```
void UE::ChaosMover::FMoverStateMachine::FlushModifierCancellationsToGroup(FMovementModifierGroup & ActiveModifierGroup)
```

AST · строки 270–278

```
272 Перебор — for (FMovementModifierHandle HandleToCancel : ModifiersToCancel)
274   Вызывает ActiveModifierGroup.CancelModifierFromHandle(HandleToCancel)
277 Вызывает ModifiersToCancel.Empty()
```

<a id="sym-222770"></a>

## UE::ChaosMover::FMoverStateMachine::HasAnyInstantEffectsQueued

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 280 · function

```
bool UE::ChaosMover::FMoverStateMachine::HasAnyInstantEffectsQueued(const FMoverTimeStep & TimeStep) const
```

AST · строки 280–294

```
282 Если (!QueuedInstantEffects.IsEmpty())
284   Цикл — for (int EffectIndex = 0; EffectIndex < QueuedInstantEffects.Num(); EffectIndex++)
286     Объявляет — const FChaosScheduledInstantMovementEffect& QueuedEffect = QueuedInstantEffects[EffectIndex];
287     Если (QueuedEffect.ScheduledEffect.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame))
289       Возвращает true
293 Возвращает false
```

<a id="sym-222771"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveInstantMovementEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 296 · function

```
void UE::ChaosMover::FMoverStateMachine::ReceiveInstantMovementEffects(const FMoverTimeStep & TimeStep,const FChaosNetInstantMovementEffectsQueue * InstantMovementEffectsQueue)
```

AST · строки 296–345

```
298 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_ReceiveInstantMovementEffects)
300 Вызывает InstantMovementEffectsIDHistory.CullOldFrames(TimeStep.ServerFrame, CVars::InstantMovementEffectIDHistorySize)
304 Перебор — for (const FChaosNetInstantMovementEffect& NetInstantMovementEffect : InstantMovementEffectsQueue->Effects)
306   Если (ensure(NetInstantMovementEffect.Effect.IsValid()))
308     Если (!InstantMovementEffectsIDHistory.WasIDAlreadySeen(NetInstantMovementEffect.UniqueID))
310       Вызывает QueueInstantMovementEffect(FChaosScheduledInstantMovementEffect{ NetInstantMovementEffect.bShouldRollBack, NetInstantMovementEffect.AsScheduledInstantMovementEffect() })
314       Вызывает InstantMovementEffectsIDHistory.AddID(TimeStep.ServerFrame, NetInstantMovementEffect.UniqueID)
316       Ветка препроцессора — #if !UE_BUILD_SHIPPING
317         Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
319           Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveInstantMovementEffects: Received Instant Effect (ID=%d), issued at frame %d scheduled for frame %d: %ls", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetInstantMovementEffect.UniqueID, NetInstantMovementEffect.IssuanceServerFrame, NetInstantMovementEffect.ExecutionServerFrame, EFFECTINSTANCEDSTRUCT_TO_STR(NetInstantMovementEffect.Effect))
330     Иначе
332       Ветка препроцессора — #if !UE_BUILD_SHIPPING
333         Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
335           Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveInstantMovementEffects: Skipping Instant Effect (ID=%d), ID already seen!", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetInstantMovementEffect.UniqueID)
```

<a id="sym-222772"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 347 · function

```
void UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoves(const FMoverTimeStep & TimeStep,const FChaosNetLayeredMovesQueue * LayeredMovesQueue)
```

AST · строки 347–396

```
349 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_ReceiveLayeredMoves)
351 Вызывает LayeredMovesIDHistory.CullOldFrames(TimeStep.ServerFrame, CVars::LayeredMoveIDHistorySize)
355 Перебор — for (const FChaosNetLayeredMove& NetLayeredMove : LayeredMovesQueue->Moves)
357   Если (ensure(NetLayeredMove.Move.IsValid()))
359     Если (!LayeredMovesIDHistory.WasIDAlreadySeen(NetLayeredMove.UniqueID))
361       Вызывает QueueLayeredMove(FChaosScheduledLayeredMove{ NetLayeredMove.bShouldRollBack, NetLayeredMove.AsScheduledLayeredMove() })
365       Вызывает LayeredMovesIDHistory.AddID(TimeStep.ServerFrame, NetLayeredMove.UniqueID)
367       Ветка препроцессора — #if !UE_BUILD_SHIPPING
368         Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
370           Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveLayeredMoves: Received Layered Move (ID=%d), issued at frame %d scheduled for frame %d: %ls", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetLayeredMove.UniqueID, NetLayeredMove.IssuanceServerFrame, NetLayeredMove.ExecutionServerFrame, MOVEINSTANCEDSTRUCT_TO_STR(NetLayeredMove.Move))
381     Иначе
383       Ветка препроцессора — #if !UE_BUILD_SHIPPING
384         Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
386           Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveLayeredMoves: Skipping Layered Move (ID=%d), ID already seen!", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetLayeredMove.UniqueID)
```

<a id="sym-222773"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoveInstances

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 398 · function

```
void UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoveInstances(const FMoverTimeStep & TimeStep,const FChaosNetLayeredMoveInstancesQueue * Queue)
```

AST · строки 398–451

```
400 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_ReceiveLayeredMoveInstances)
402 Вызывает LayeredMoveInstancesIDHistory.CullOldFrames(TimeStep.ServerFrame, CVars::LayeredMoveIDHistorySize)
404 Перебор — for (const FChaosNetLayeredMoveInstance& NetMove : Queue->Moves)
406   Если (!ensure(NetMove.Move.IsValid()))
408     Переходит к следующей итерации — continue;
411   Если (!LayeredMoveInstancesIDHistory.WasIDAlreadySeen(NetMove.UniqueID))
413     Объявляет — FChaosScheduledLayeredMoveInstance Scheduled;
414     Записывает в Scheduled.bShouldRollBack значение NetMove.bShouldRollBack
415     Записывает в Scheduled.SchedulingInfo значение FMoverSchedulingInfo( FMoverTime(NetMove.IssuanceServerFrame, /* TimeMs = */ 0.0), FMoverTime(NetMove.ExecutionServerFrame, /* TimeMs = */ 0.0), /* bIsFixedDt = */ true)
419     Записывает в Scheduled.Move значение NetMove.Move
421     Вызывает QueueLayeredMoveInstance(Scheduled)
422     Вызывает LayeredMoveInstancesIDHistory.AddID(TimeStep.ServerFrame, NetMove.UniqueID)
424     Ветка препроцессора — #if !UE_BUILD_SHIPPING
425       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
427         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveLayeredMoveInstances: Received Move Instance (ID=%d), issued at frame %d scheduled for frame %d", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetMove.UniqueID, NetMove.IssuanceServerFrame, NetMove.ExecutionServerFrame)
437   Иначе
439     Ветка препроцессора — #if !UE_BUILD_SHIPPING
440       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
442         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls, %ls, Current Frame = %d) FMoverStateMachine::ReceiveLayeredMoveInstances: Skipping Move Instance (ID=%d), ID already seen!", NETMODE_TO_STR(SimInputs), SimInputs->bIsGeneratingInputsLocally ? TEXT("Input Source") : TEXT("Input Consumer"), TimeStep.ServerFrame, NetMove.UniqueID)
```

<a id="sym-222774"></a>

## UE::ChaosMover::FMoverStateMachine::CollectGameplayTags

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 453 · function

```
void UE::ChaosMover::FMoverStateMachine::CollectGameplayTags(const FMoverSyncState & SyncState,FGameplayTagContainer & OutTags) const
```

AST · строки 453–472

```
455 Если (const TWeakObjectPtr<UBaseMovementMode>* ModeWeakPtr = Modes.Find(SyncState.MovementMode))
457   Если (TStrongObjectPtr<UBaseMovementMode> Mode = ModeWeakPtr->Pin())
459     Вызывает Mode->GetGameplayTags(OutTags)
463 Цикл — for (auto ModifierIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierIt; ++ModifierIt)
465   Вызывает (*ModifierIt)->GetGameplayTags(OutTags)
468 Перебор — for (const TSharedPtr<FLayeredMoveBase>& Move : SyncState.LayeredMoves.GetActiveMoves())
470   Вызывает Move->GetGameplayTags(OutTags)
```

<a id="sym-222775"></a>

## UE::ChaosMover::FMoverStateMachine::DiffAndEmitGameplayTagEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 474 · function

```
void UE::ChaosMover::FMoverStateMachine::DiffAndEmitGameplayTagEvents(const FGameplayTagContainer & OldTags,const FGameplayTagContainer & NewTags,const FMoverTimeStep & TimeStep,bool bIsCausedByRollback)
```

AST · строки 474–516

```
476 Объявляет — TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin();
477 Если (!SimStrongObjPtr)
479   Завершает вызов без значения
482 Перебор — for (const FGameplayTag& Tag : NewTags)
484   Если (!OldTags.HasTagExact(Tag))
486     Объявляет — TSharedPtr<FMoverGameplayTagChangeEventData> Event = MakeShared<FMoverGameplayTagChangeEventData>(TimeStep, Tag, /*bWasAdded=*/true);
487     Записывает в Event->Context.bIsCausedByRollback значение bIsCausedByRollback
490     Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:TagDiff] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d Tag=%s Change=Added", *SimStrongObjPtr->DebugOwnerName, *SimStrongObjPtr->DebugOwnerRole, TimeStep.ServerFrame, (int32)TimeStep.bIsResimulating, (int32)bIsCausedByRollback, *Tag.ToString())
493     Вызывает SimStrongObjPtr->AddEvent(Event)
497 Перебор — for (const FGameplayTag& Tag : OldTags)
499   Если (!NewTags.HasTagExact(Tag))
501     Объявляет — TSharedPtr<FMoverGameplayTagChangeEventData> Event = MakeShared<FMoverGameplayTagChangeEventData>(TimeStep, Tag, /*bWasAdded=*/false);
502     Записывает в Event->Context.bIsCausedByRollback значение bIsCausedByRollback
505     Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:TagDiff] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d Tag=%s Change=Removed", *SimStrongObjPtr->DebugOwnerName, *SimStrongObjPtr->DebugOwnerRole, TimeStep.ServerFrame, (int32)TimeStep.bIsResimulating, (int32)bIsCausedByRollback, *Tag.ToString())
508     Вызывает SimStrongObjPtr->AddEvent(Event)
513 Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:TagDiffState] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d OldTags=[%s] NewTags=[%s]", *SimStrongObjPtr->DebugOwnerName, *SimStrongObjPtr->DebugOwnerRole, TimeStep.ServerFrame, (int32)TimeStep.bIsResimulating, (int32)bIsCausedByRollback, *OldTags.ToStringSimple(), *NewTags.ToStringSimple())
```

<a id="sym-222776"></a>

## UE::ChaosMover::FMoverStateMachine::OnSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 518 · function

```
void UE::ChaosMover::FMoverStateMachine::OnSimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartState,UMoverBlackboard * SimBlackboard,UMovementMixer * MovementMixer,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 518–936

```
520 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_OnSimulationTick)
522 Объявляет — FMoverTimeStep SubTimeStep = TimeStep;
523 Записывает в WorkingSubstepStartData значение StartState
524 Объявляет — bool bIsWorkingStartStateReady = true;
526 Записывает в WorkingSimTickEndData значение &OutputState
527 Операция — ON_SCOPE_EXIT{ WorkingSimTickEndData = nullptr; }
529 Если (!ensure(MovementMixer))
531   Завершает вызов без значения
534 Записывает в InternalSimTime значение TimeStep
541 Если (const FChaosNetInstantMovementEffectsQueue* InstantMovementEffectsQueue = StartState.InputCmd.InputCollection.FindDataByType<FChaosNetInstantMovementEffectsQueue>())
543   Вызывает ReceiveInstantMovementEffects(TimeStep, InstantMovementEffectsQueue)
546 Если (const FChaosNetInstantMovementEffectsQueue* LocalInstantMovementEffectsQueue = Simulation->GetLocalSimInput().FindDataByType<FChaosNetInstantMovementEffectsQueue>())
548   Вызывает ReceiveInstantMovementEffects(TimeStep, LocalInstantMovementEffectsQueue)
552 Если (const FChaosNetLayeredMovesQueue* LayeredMovesQueue = StartState.InputCmd.InputCollection.FindDataByType<FChaosNetLayeredMovesQueue>())
554   Вызывает ReceiveLayeredMoves(TimeStep, LayeredMovesQueue)
557 Если (const FChaosNetLayeredMovesQueue* LocalLayeredMovesQueue = Simulation->GetLocalSimInput().FindDataByType<FChaosNetLayeredMovesQueue>())
559   Вызывает ReceiveLayeredMoves(TimeStep, LocalLayeredMovesQueue)
562 Если (const FChaosNetLayeredMoveInstancesQueue* InstanceMovesQueue = StartState.InputCmd.InputCollection.FindDataByType<FChaosNetLayeredMoveInstancesQueue>())
564   Вызывает ReceiveLayeredMoveInstances(TimeStep, InstanceMovesQueue)
566 Если (const FChaosNetLayeredMoveInstancesQueue* LocalInstanceMovesQueue = Simulation->GetLocalSimInput().FindDataByType<FChaosNetLayeredMoveInstancesQueue>())
568   Вызывает ReceiveLayeredMoveInstances(TimeStep, LocalInstanceMovesQueue)
571 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
572   Вызывает CaptureUnprocessedSimCommandsForCVD()
575 Объявляет — TStrongObjectPtr<UImmediateMovementModeTransition> QueuedModeTransition = QueuedModeTransitionWeakPtr.Pin();
576 Если (QueuedModeTransition && !QueuedModeTransition->IsSet())
578   Вызывает QueueNextMode(WorkingSubstepStartData.SyncState.MovementMode)
581 Вызывает AdvanceToNextMode(TimeStep)
583 Объявляет — int SubStepCount = 0;
584 Объявляет — const int32 MaxConsecutiveFullRefundedSubsteps = GetDefault<UMoverDeveloperSettings>()->MaxTimesToRefundSubstep;
585 Объявляет — int32 NumConsecutiveFullRefundedSubsteps = 0;
587 Объявляет — float TotalUsedMs = 0.0f;
588 Цикл с условием — while (TotalUsedMs < TimeStep.StepMs)
590   Записывает в InternalSimTime.BaseSimTimeMs значение SubTimeStep.BaseSimTimeMs
592   Если (!bIsWorkingStartStateReady)
594     Записывает в WorkingSubstepStartData.SyncState значение OutputState.SyncState
595     Записывает в WorkingSubstepStartData.AuxState значение OutputState.AuxState
596     Записывает в bIsWorkingStartStateReady значение true
599   Записывает в WorkingSubstepStartData.SyncState.MovementMode значение CurrentModeName
601   Объявляет — FMoverDefaultSyncState* OutputSyncState = &OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
602   Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
604   Вызывает OutputState.MovementEndState.ResetToDefaults()
606   Записывает в SubTimeStep.StepMs значение TimeStep.StepMs - TotalUsedMs
609   Вызывает FlushQueuedMovesToGroup(TimeStep, WorkingSubstepStartData.SyncState.LayeredMoves)
610   Записывает в OutputState.SyncState.LayeredMoves значение WorkingSubstepStartData.SyncState.LayeredMoves
613   Вызывает FlushQueuedMoveInstancesToGroup(TimeStep, WorkingSubstepStartData.SyncState.LayeredMoveInstances)
617   Записывает в OutputState.SyncState.LayeredMoveInstances значение WorkingSubstepStartData.SyncState.LayeredMoveInstances
618   Вызывает OutputState.SyncState.LayeredMoveInstances.PopulateMissingActiveMoveLogic(CachedRegisteredMoves)
620   Вызывает FlushQueuedModifiersToGroup(WorkingSubstepStartData.SyncState.MovementModifiers)
621   Записывает в OutputState.SyncState.MovementModifiers значение WorkingSubstepStartData.SyncState.MovementModifiers
623   Объявляет — bool bModeSetFromInstantEffect = false;
625   Если (ApplyInstantEffects(WorkingSubstepStartData, SubTimeStep, OutputState.SyncState))
627     Записывает в bModeSetFromInstantEffect значение UpdateWorkingStateFromSyncState(SubTimeStep, OutputState.SyncState)
630   Объявляет — FMovementModifierParams_Async ModifierParams(Simulation.Get(), &WorkingSubstepStartData.SyncState, &SubTimeStep);
632   Объявляет — FMovementModifierGroup& CurrentModifiers = OutputState.SyncState.MovementModifiers;
633   Вызывает FlushModifierCancellationsToGroup(CurrentModifiers)
634   Объявляет — TArray<TSharedPtr<FMovementModifierBase>> ActiveModifiers = CurrentModifiers.GenerateActiveModifiers_Async(ModifierParams);
636   Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ActiveModifiers)
638     Вызывает Modifier->OnPreMovement_Async(ModifierParams)
649   Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
651     Вызывает SimBlackboard->Set(AnimRootMotionBlackboard::LastPrimaryVisualComponentRelativeTransform, SimInputs->PrimaryVisualComponentRelativeTransform)
653   Если (const FMoverMotionWarpingInputs* WarpInputs = StartState.InputCmd.InputCollection.FindDataByType<FMoverMotionWarpingInputs>())
655     Вызывает SimBlackboard->Set(AnimRootMotionBlackboard::LastResolvedMotionWarpTargets, WarpInputs->WarpTargets)
658   Объявляет — FLayeredMoveGroup& CurrentLayeredMoves = OutputState.SyncState.LayeredMoves;
661   Объявляет — FProposedMove CombinedLayeredMove;
662   Записывает в CombinedLayeredMove.MixMode значение EMoveMixMode::AdditiveVelocity
663   Объявляет — bool bHasLayeredMoveContributions = false;
664   Вызывает MovementMixer->ResetMixerState()
666   Объявляет — TArray<TSharedPtr<FLayeredMoveBase>> ActiveMoves = CurrentLayeredMoves.GenerateActiveMoves_Async(SubTimeStep, SimBlackboard);
671   Перебор — for (TSharedPtr<FLayeredMoveBase>& ActiveMove : ActiveMoves)
673     Объявляет — FProposedMove MoveStep;
674     Записывает в MoveStep.MixMode значение ActiveMove->MixMode
676     Если (ActiveMove->GenerateMove_Async(WorkingSubstepStartData, SubTimeStep, SimBlackboard, MoveStep))
679       Если (ActiveMove->StartSimTimeMs < SubTimeStep.BaseSimTimeMs)
681         Записывает в MoveStep.PreferredMode значение NAME_None
685       Если (MoveStep.MixMode == EMoveMixMode::OverrideAll && ActiveMove->HasGameplayTag(Mover_AnimRootMotion, /*exact?*/false) && GetLastKnownGameplayTags().HasTag(Mover_SkipVerticalAnimRootMotion))
689         Записывает в MoveStep.MixMode значение EMoveMixMode::OverrideAllExceptVerticalVelocity
692       Записывает в bHasLayeredMoveContributions значение true
693       Вызывает MovementMixer->MixLayeredMove(*ActiveMove, MoveStep, CombinedLayeredMove)
698   Объявляет — FLayeredMoveInstanceGroup& CurrentLayeredMoveInstances = OutputState.SyncState.LayeredMoveInstances;
699   Объявляет — TArray<TSharedPtr<FLayeredMoveInstance>> ActiveMoveInstances = CurrentLayeredMoveInstances.GenerateActiveMoves_Async(SubTimeStep, SimBlackboard);
700   Перебор — for (TSharedPtr<FLayeredMoveInstance>& ActiveMoveInstance : ActiveMoveInstances)
702     Объявляет — FProposedMove MoveStep;
703     Записывает в MoveStep.MixMode значение ActiveMoveInstance->GetMixMode()
705     Если (ActiveMoveInstance->GenerateMove_Async(WorkingSubstepStartData, SubTimeStep, SimBlackboard, MoveStep))
708       Если (ActiveMoveInstance->GetStartingTimeMs() < SubTimeStep.BaseSimTimeMs)
710         Записывает в MoveStep.PreferredMode значение NAME_None
713       Записывает в bHasLayeredMoveContributions значение true
714       Вызывает MovementMixer->MixLayeredMove(*ActiveMoveInstance, MoveStep, CombinedLayeredMove)
718   Если (const FChaosNetInstantMovementEffectsQueue* LocalInstantMovementEffectsQueue = Simulation->GetLocalSimInput().FindDataByType<FChaosNetInstantMovementEffectsQueue>())
720     Вызывает ReceiveInstantMovementEffects(TimeStep, LocalInstantMovementEffectsQueue)
725   Если (ApplyInstantEffects(WorkingSubstepStartData, SubTimeStep, OutputState.SyncState))
727     Записывает в bModeSetFromInstantEffect значение UpdateWorkingStateFromSyncState(SubTimeStep, OutputState.SyncState)
730   Если (bHasLayeredMoveContributions && !CombinedLayeredMove.PreferredMode.IsNone() && !bModeSetFromInstantEffect)
732     Вызывает SetModeImmediately(SubTimeStep, CombinedLayeredMove.PreferredMode)
733     Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
737   Если (!CurrentModeName.IsNone() && Modes.Contains(CurrentModeName))
739     Объявляет — TStrongObjectPtr<UBaseMovementMode> CurrentMode = Modes[CurrentModeName].Pin();
740     Если (CurrentMode)
742       Объявляет — FProposedMove CombinedMove;
743       Объявляет — bool bHasModeMoveContribution = false;
745       Если (!CVars::bSkipGenerateMoveIfOverridden || !(bHasLayeredMoveContributions && CombinedLayeredMove.MixMode == EMoveMixMode::OverrideAll))
748         Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_OnSimulationTick_GenerateMoveFromMode)
749         Вызывает CurrentMode->GenerateMove(SimContext, WorkingSubstepStartData, SubTimeStep, OUT CombinedMove)
751         Записывает в bHasModeMoveContribution значение true
754       Если (bHasModeMoveContribution && bHasLayeredMoveContributions)
756         Объявляет — FVector UpDir = FVector::UpVector;
757         Если (const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
759           Записывает в UpDir значение DefaultSimInputs->UpDir
762         Вызывает MovementMixer->MixProposedMoves(CombinedLayeredMove, UpDir, CombinedMove)
764       Иначе
764         Если (bHasLayeredMoveContributions && !bHasModeMoveContribution)
766           Записывает в CombinedMove значение CombinedLayeredMove
770       Если (CurrentLayeredMoves.bApplyResidualVelocity)
772         Записывает в CombinedMove.LinearVelocity значение CurrentLayeredMoves.ResidualVelocity
774       Если (CurrentLayeredMoves.ResidualClamping >= 0.0f)
776         Записывает в CombinedMove.LinearVelocity значение CombinedMove.LinearVelocity.GetClampedToMaxSize(CurrentLayeredMoves.ResidualClamping)
778       Вызывает CurrentLayeredMoves.ResetResidualVelocity()
786       Записывает в WorkingSimTickParams.SimContext значение SimContext
787       Записывает в WorkingSimTickParams.StartState значение WorkingSubstepStartData
788       Записывает в WorkingSimTickParams.SimBlackboard значение SimBlackboard
789       Записывает в WorkingSimTickParams.TimeStep значение SubTimeStep
790       Записывает в WorkingSimTickParams.ProposedMove значение CombinedMove
793       Объявляет — FTransitionEvalResult EvalResult = FTransitionEvalResult::NoTransition;
794       Объявляет — TStrongObjectPtr<UBaseMovementModeTransition> TransitionToTrigger;
796       Перебор — for (UBaseMovementModeTransition* Transition : CurrentMode->Transitions)
798         Если (IsValid(Transition) && ((SubStepCount == 0) || !Transition->bFirstSubStepOnly))
800           Записывает в EvalResult значение Transition->Evaluate(WorkingSimTickParams)
802           Если (!EvalResult.NextMode.IsNone())
804             Если (EvalResult.NextMode != CurrentModeName || Transition->bAllowModeReentry)
806               Записывает в TransitionToTrigger значение TStrongObjectPtr<UBaseMovementModeTransition>(Transition)
807               Выходит из ближайшего цикла или switch — break;
813       Если (TransitionToTrigger == nullptr)
815         Перебор — for (TWeakObjectPtr<UBaseMovementModeTransition> TransitionWeakPtr : GlobalTransitions)
817           Объявляет — TStrongObjectPtr<UBaseMovementModeTransition> Transition = TransitionWeakPtr.Pin();
818           Если (Transition && ((SubStepCount == 0) || !Transition->bFirstSubStepOnly))
820             Записывает в EvalResult значение Transition->Evaluate(WorkingSimTickParams)
822             Если (!EvalResult.NextMode.IsNone())
824               Если (EvalResult.NextMode != CurrentModeName || Transition->bAllowModeReentry)
826                 Записывает в TransitionToTrigger значение Transition
827                 Выходит из ближайшего цикла или switch — break;
834       Если (TransitionToTrigger && !EvalResult.NextMode.IsNone())
836         Записывает в OutputState.MovementEndState.NextModeName значение EvalResult.NextMode
837         Записывает в OutputState.MovementEndState.RemainingMs значение WorkingSimTickParams.TimeStep.StepMs
838         Вызывает TransitionToTrigger->Trigger(WorkingSimTickParams)
840       Иначе
842         Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_OnSimulationTick_CurrentModeSimulationTick)
843         Вызывает CurrentMode->SimulationTick(WorkingSimTickParams, OutputState)
846       Записывает в OutputState.MovementEndState.RemainingMs значение FMath::Clamp(OutputState.MovementEndState.RemainingMs, 0.0f, SubTimeStep.StepMs)
849       Вызывает QueueNextMode(OutputState.MovementEndState.NextModeName)
852       Если (FMath::IsNearlyEqual(SubTimeStep.StepMs, OutputState.MovementEndState.RemainingMs, UE_KINDA_SMALL_NUMBER))
854         Операция — NumConsecutiveFullRefundedSubsteps++
856         Если (NumConsecutiveFullRefundedSubsteps >= MaxConsecutiveFullRefundedSubsteps)
858           Вызывает UE_LOGF(LogChaosMover, Warning, "Movement mode %ls and %ls on %ls are stuck giving time back to each other. Overriding to advance to next substep.", *CurrentModeName.ToString(), *OutputState.MovementEndState.NextModeName.ToString(), *OwnerActorName)
862           Обновляет TotalUsedMs операцией += с SubTimeStep.StepMs
865       Иначе
867         Записывает в NumConsecutiveFullRefundedSubsteps значение 0
875   Вызывает AdvanceToNextMode(SubTimeStep)
876   Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
878   Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ActiveModifiers)
880     Вызывает Modifier->OnPostMovement_Async(ModifierParams)
885   Объявляет — FGameplayTagContainer NewSimTags;
886   Вызывает CollectGameplayTags(OutputState.SyncState, NewSimTags)
887   Вызывает DiffAndEmitGameplayTagEvents(LastKnownGameplayTags, NewSimTags, SubTimeStep, /*bIsCausedByRollback*/ false)
888   Записывает в LastKnownGameplayTags значение MoveTemp(NewSimTags)
891   Если (const FChaosNetInstantMovementEffectsQueue* LocalInstantMovementEffectsQueue = Simulation->GetLocalSimInput().FindDataByType<FChaosNetInstantMovementEffectsQueue>())
893     Вызывает ReceiveInstantMovementEffects(TimeStep, LocalInstantMovementEffectsQueue)
896   Если (HasAnyInstantEffectsQueued(TimeStep))
900     Если (ApplyInstantEffects(WorkingSubstepStartData, TimeStep, OutputState.SyncState))
902       Если (CurrentModeName != OutputState.SyncState.MovementMode)
904         Вызывает SetModeImmediately(TimeStep, OutputState.SyncState.MovementMode)
909   Объявляет — const float RemainingMs = FMath::Clamp(OutputState.MovementEndState.RemainingMs, 0.0f, SubTimeStep.StepMs);
910   Объявляет — const float SubstepUsedMs = (SubTimeStep.StepMs - RemainingMs);
911   Обновляет SubTimeStep.BaseSimTimeMs операцией += с SubstepUsedMs
912   Обновляет TotalUsedMs операцией += с SubstepUsedMs
913   Записывает в SubTimeStep.StepMs значение RemainingMs
915   Записывает в bIsWorkingStartStateReady значение false
916   Операция — ++SubStepCount
919 Записывает в InternalSimTime.BaseSimTimeMs значение TimeStep.BaseSimTimeMs + TotalUsedMs
922 Ветка препроцессора — #if !UE_BUILD_SHIPPING
923   Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
925     Перебор — for (const FChaosScheduledInstantMovementEffect& QueuedEffect : QueuedInstantEffects)
927       Вызывает ensureMsgf(!QueuedEffect.ScheduledEffect.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame), TEXT("(%s) An Instant Movement Effect that should have been applied at ServerFrame %d was still in the queue after the simulation was ticked at ServerFrame %d. Effect: %s"), NETMODE_TO_STR(SimInputs), QueuedEffect.ScheduledEffect.SchedulingInfo.ServerExecutionTime.FrameCount, TimeStep.ServerFrame, EFFECTSHAREDPTR_TO_STR(QueuedEffect.ScheduledEffect.Effect))
```

<a id="sym-222777"></a>

## UE::ChaosMover::LogPTRollbackTagDiff

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 938 · function

```
void UE::ChaosMover::LogPTRollbackTagDiff(const TWeakObjectPtr<UChaosMoverSimulation> & Simulation,const FMoverTimeStep & NewTimeStep,const FGameplayTagContainer & OldTags,const FGameplayTagContainer & NewSimTags)
```

AST · строки 938–952

```
944 Если (MoverCVars::bEnableGameplayTagLog)
946   Если (TStrongObjectPtr<UChaosMoverSimulation> DbgSim = Simulation.Pin())
948     Вызывает MOVER_TAG_LOG(LogChaosMover, "[WT:RollbackTagDiff] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d | OldTags=[%s] AuthTags=[%s]", *DbgSim->DebugOwnerName, *DbgSim->DebugOwnerRole, NewTimeStep.ServerFrame, (int32)NewTimeStep.bIsResimulating, (int32)true, *OldTags.ToStringSimple(), *NewSimTags.ToStringSimple())
```

<a id="sym-222778"></a>

## UE::ChaosMover::FMoverStateMachine::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 954 · function

```
void UE::ChaosMover::FMoverStateMachine::OnSimulationRollback(const FMoverTimeStep & NewTimeStep,const FMoverSyncState & InvalidSyncState,const FMoverSyncState & NewSyncState)
```

AST · строки 954–1033

```
956 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_OnSimulationRollback)
958 Записывает в InternalSimTime значение NewTimeStep
960 Вызывает ClearQueuedMode()
962 Если (CurrentModeName != NewSyncState.MovementMode)
964   Вызывает QueueNextModeInternal(NewSyncState.MovementMode, /*bShouldReenter*/ false, /*bIsFromRollback*/ true)
967 Вызывает RollBackQueuedLayeredMoves(NewTimeStep.ServerFrame)
968 Вызывает RollBackQueuedLayeredMoveInstances(NewTimeStep.ServerFrame)
969 Вызывает QueuedMovementModifiers.Empty()
970 Вызывает RollBackQueuedInstantMovementEffects(NewTimeStep.ServerFrame)
971 Вызывает InstantMovementEffectsIDHistory.Rollback(NewTimeStep.ServerFrame)
972 Вызывает LayeredMovesIDHistory.Rollback(NewTimeStep.ServerFrame)
973 Вызывает LayeredMoveInstancesIDHistory.Rollback(NewTimeStep.ServerFrame)
975 Объявляет — FMovementModifierParams_Async ModifierParams(Simulation.Get(), &NewSyncState, &NewTimeStep);
978 Цикл — for (auto ModifierFromRollbackIt = NewSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromRollbackIt; ++ModifierFromRollbackIt)
980   Объявляет — bool bContainsModifier = false;
981   Цикл — for (auto ModifierFromCacheIt = InvalidSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
983     Если (ModifierFromRollbackIt->Get()->Matches(ModifierFromCacheIt->Get()))
985       Записывает в bContainsModifier значение true
988       Вызывает ModifierFromRollbackIt->Get()->OverwriteHandleIfInvalid(ModifierFromCacheIt->Get()->GetHandle())
989       Выходит из ближайшего цикла или switch — break;
994   Если (!bContainsModifier)
996     Вызывает UE_LOGF(LogChaosMover, Verbose, "Modifier(%ls) was started after a rollback.", *ModifierFromRollbackIt->Get()->ToSimpleString())
997     Вызывает ModifierFromRollbackIt->Get()->OnStart_Async(ModifierParams)
1002 Цикл — for (auto ModifierFromCacheIt = InvalidSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
1004   Объявляет — bool bContainsModifier = false;
1005   Цикл — for (auto ModifierFromRollbackIt = NewSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromRollbackIt; ++ModifierFromRollbackIt)
1007     Если (ModifierFromRollbackIt->Get()->Matches(ModifierFromCacheIt->Get()))
1009       Записывает в bContainsModifier значение true
1010       Выходит из ближайшего цикла или switch — break;
1015   Если (!bContainsModifier)
1017     Вызывает UE_LOGF(LogChaosMover, Log, "Modifier(%ls) was ended after a rollback.", *ModifierFromCacheIt->Get()->ToSimpleString())
1018     Вызывает ModifierFromCacheIt->Get()->OnEnd_Async(ModifierParams)
1024 Объявляет — FGameplayTagContainer NewSimTags;
1025 Вызывает CollectGameplayTags(NewSyncState, NewSimTags)
1028 Вызывает LogPTRollbackTagDiff(Simulation, NewTimeStep, LastKnownGameplayTags, NewSimTags)
1030 Вызывает DiffAndEmitGameplayTagEvents(LastKnownGameplayTags, NewSimTags, NewTimeStep, /*bIsCausedByRollback*/ true)
1031 Записывает в LastKnownGameplayTags значение MoveTemp(NewSimTags)
```

<a id="sym-222779"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedInstantMovementEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1035 · function

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedInstantMovementEffects(int32 NewServerFrame)
```

AST · строки 1035–1062

```
1037 Цикл — for (int EffectIndex = 0; EffectIndex < QueuedInstantEffects.Num();)
1039   Объявляет — const FChaosScheduledInstantMovementEffect& QueuedEffect = QueuedInstantEffects[EffectIndex];
1042   Если (QueuedEffect.ScheduledEffect.SchedulingInfo.ShouldRollBackAtFrame(NewServerFrame) && QueuedEffect.bShouldRollBack)
1044     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1045       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
1047         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) Rolling back Instant Movement Effect scheduled [%ls] at frame %d: %ls", NETMODE_TO_STR(SimInputs), *QueuedEffect.ScheduledEffect.SchedulingInfo.ToString(), NewServerFrame, EFFECTSHAREDPTR_TO_STR(QueuedEffect.ScheduledEffect.Effect))
1055     Вызывает QueuedInstantEffects.RemoveAt(EffectIndex)
1057   Иначе
1059     Операция — EffectIndex++
```

<a id="sym-222780"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1064 · function

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoves(int32 NewServerFrame)
```

AST · строки 1064–1091

```
1066 Цикл — for (int MoveIndex = 0; MoveIndex < QueuedLayeredMoves.Num();)
1068   Объявляет — const FChaosScheduledLayeredMove& QueuedMove = QueuedLayeredMoves[MoveIndex];
1071   Если (QueuedMove.ScheduledLayeredMove.SchedulingInfo.ShouldRollBackAtFrame(NewServerFrame) && QueuedMove.bShouldRollBack)
1073     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1074       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
1076         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) Rolling back Layered Move scheduled [%ls] at frame %d: %ls", NETMODE_TO_STR(SimInputs), *QueuedMove.ScheduledLayeredMove.SchedulingInfo.ToString(), NewServerFrame, MOVESHAREDPTR_TO_STR(QueuedMove.ScheduledLayeredMove.Move))
1084     Вызывает QueuedLayeredMoves.RemoveAt(MoveIndex)
1086   Иначе
1088     Операция — MoveIndex++
```

<a id="sym-222781"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoveInstances

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1093 · function

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoveInstances(int32 NewServerFrame)
```

AST · строки 1093–1117

```
1095 Цикл — for (int32 MoveIndex = 0; MoveIndex < QueuedLayeredMoveInstances.Num(); )
1097   Объявляет — const FChaosScheduledLayeredMoveInstance& QueuedMove = QueuedLayeredMoveInstances[MoveIndex];
1098   Если (QueuedMove.SchedulingInfo.ShouldRollBackAtFrame(NewServerFrame) && QueuedMove.bShouldRollBack)
1100     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1101       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
1103         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) Rolling back Layered Move Instance scheduled [%ls] at frame %d", NETMODE_TO_STR(SimInputs), *QueuedMove.SchedulingInfo.ToString(), NewServerFrame)
1110     Вызывает QueuedLayeredMoveInstances.RemoveAt(MoveIndex)
1112   Иначе
1114     Операция — MoveIndex++
```

<a id="sym-222782"></a>

## UE::ChaosMover::FMoverStateMachine::GetSimContext

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1119 · function

```
FMoverSimContext UE::ChaosMover::FMoverStateMachine::GetSimContext() const
```

AST · строки 1119–1132

```
1121 Объявляет — FMoverSimContext SimContext;
1123 Записывает в SimContext.Simulation значение Simulation.Get()
1124 Если (SimContext.Simulation)
1126   Записывает в SimContext.Blackboard значение Simulation->GetRollbackBlackboardSimWrapper()
1129 Записывает в SimContext.SimulationOwner значение nullptr
1131 Возвращает SimContext
```

<a id="sym-222783"></a>

## UE::ChaosMover::FMoverStateMachine::GetCurrentMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1134 · function

```
const TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::GetCurrentMode() const
```

AST · строки 1134–1142

```
1136 Если (CurrentModeName != NAME_None && Modes.Contains(CurrentModeName))
1138   Возвращает Modes[CurrentModeName]
1141 Возвращает nullptr
```

<a id="sym-222784"></a>

## UE::ChaosMover::FMoverStateMachine::FindMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1144 · function

```
const TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::FindMovementMode(FName ModeName) const
```

AST · строки 1144–1152

```
1146 Если (ModeName != NAME_None && Modes.Contains(ModeName))
1148   Возвращает Modes[ModeName]
1151 Возвращает nullptr
```

<a id="sym-222785"></a>

## UE::ChaosMover::FMoverStateMachine::FindMovementMode_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1154 · function

```
TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::FindMovementMode_Mutable(FName ModeName)
```

AST · строки 1154–1162

```
1156 Если (ModeName != NAME_None && Modes.Contains(ModeName))
1158   Возвращает Modes[ModeName]
1161 Возвращает nullptr
```

<a id="sym-222786"></a>

## UE::ChaosMover::FMoverStateMachine::QueueLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1164 · function

```
void UE::ChaosMover::FMoverStateMachine::QueueLayeredMove(const FChaosScheduledLayeredMove & ScheduledMove)
```

AST · строки 1164–1173

```
1166 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1168 Вызывает QueuedLayeredMoves.Add(ScheduledMove)
1170 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1171   Вызывает TraceLayeredMove(ScheduledMove)
```

<a id="sym-222787"></a>

## UE::ChaosMover::FMoverStateMachine::QueueLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1175 · function

```
void UE::ChaosMover::FMoverStateMachine::QueueLayeredMoveInstance(const FChaosScheduledLayeredMoveInstance & ScheduledMove)
```

AST · строки 1175–1184

```
1177 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1179 Вызывает QueuedLayeredMoveInstances.Add(ScheduledMove)
1181 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1182   Вызывает TraceLayeredMoveInstance(ScheduledMove)
```

<a id="sym-222788"></a>

## UE::ChaosMover::FMoverStateMachine::QueueInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1186 · function

```
void UE::ChaosMover::FMoverStateMachine::QueueInstantMovementEffect(const FChaosScheduledInstantMovementEffect & ScheduledEffect)
```

AST · строки 1186–1195

```
1188 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1190 Вызывает QueuedInstantEffects.Add(ScheduledEffect)
1192 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1193   Вызывает TraceInstantMovementEffect(ScheduledEffect)
```

<a id="sym-222789"></a>

## UE::ChaosMover::FMoverStateMachine::ConstructDefaultModes

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1197 · function

```
void UE::ChaosMover::FMoverStateMachine::ConstructDefaultModes()
```

AST · строки 1197–1206

```
1199 Вызывает RegisterMovementMode(UNullMovementMode::NullModeName, TObjectPtr<UBaseMovementMode>(NullMovementModeWeakPtr.Get()), /*bIsDefaultMode =*/ true)
1200 Записывает в DefaultModeName значение NAME_None
1201 Записывает в CurrentModeName значение UNullMovementMode::NullModeName
1203 Записывает в QueuedModeTransitionWeakPtr значение ImmediateMovementModeTransitionWeakPtr
1205 Вызывает ClearQueuedMode()
```

<a id="sym-222790"></a>

## UE::ChaosMover::FMoverStateMachine::AdvanceToNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1208 · function

```
void UE::ChaosMover::FMoverStateMachine::AdvanceToNextMode(const FMoverTimeStep & TimeStep)
```

AST · строки 1208–1288

```
1210 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_AdvanceToNextMode)
1212 Объявляет — TStrongObjectPtr<UImmediateMovementModeTransition> QueuedModeTransition = QueuedModeTransitionWeakPtr.Pin();
1213 Если (QueuedModeTransition)
1215   Объявляет — TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin();
1216   Если (!ensure(SimStrongObjPtr))
1218     Завершает вызов без значения
1221   Объявляет — const FName NextModeName = QueuedModeTransition->GetNextModeName();
1223   Если (NextModeName != NAME_None)
1225     Объявляет — TWeakObjectPtr<UBaseMovementMode>* FoundNextMovementMode = Modes.Find(NextModeName);
1226     Если (FoundNextMovementMode)
1228       Объявляет — const bool bShouldNextModeReenter = QueuedModeTransition->ShouldReenter();
1229       Если ((CurrentModeName != NextModeName) || bShouldNextModeReenter)
1231         Вызывает UE_LOGF(LogChaosMover, Verbose, "AdvanceToNextMode: %ls (%ls) from %ls to %ls", *OwnerActorName, *UEnum::GetValueAsString(OwnerActorLocalNetRole), *CurrentModeName.ToString(), *NextModeName.ToString())
1234         Объявляет — const FName PreviousModeName = CurrentModeName;
1235         Записывает в CurrentModeName значение NextModeName
1237         Объявляет — FMoverEventContext MoverEventContext;
1238         Записывает в MoverEventContext.EventTimeMs значение TimeStep.BaseSimTimeMs
1239         Записывает в MoverEventContext.bIsDuringResimulation значение TimeStep.bIsResimulating
1240         Записывает в MoverEventContext.ServerFrame значение TimeStep.ServerFrame
1241         Записывает в MoverEventContext.bIsCausedByRollback значение QueuedModeTransition->IsCausedByRollback()
1243         Объявляет — FMoverSimContext SimContext = GetSimContext();
1245         Если (PreviousModeName != NAME_None && Modes.Contains(PreviousModeName))
1247           Если (TStrongObjectPtr<UBaseMovementMode> PreviousMode = Modes[PreviousModeName].Pin())
1249             Вызывает PreviousMode->Deactivate(MoverEventContext, NextModeName, SimContext)
1254         Объявляет — FRollbackBlackboardSimWrapper RollbackBlackboard = SimStrongObjPtr->GetRollbackBlackboardSimWrapper();
1255         Объявляет — FMovementModeChangeRecord ModeChangeRecord;
1256         Записывает в ModeChangeRecord.ModeName значение CurrentModeName
1257         Записывает в ModeChangeRecord.PrevModeName значение PreviousModeName
1258         Записывает в ModeChangeRecord.Frame значение InternalSimTime.ServerFrame
1259         Записывает в ModeChangeRecord.SimTimeMs значение InternalSimTime.BaseSimTimeMs
1261         Вызывает RollbackBlackboard.TrySet(CommonBlackboard::LastModeChangeRecord, ModeChangeRecord)
1263         Если (TStrongObjectPtr<UBaseMovementMode> CurrentMode = Modes[CurrentModeName].Pin())
1265           Объявляет — FMoverSyncState* InProgressSyncState = nullptr;
1266           Объявляет — FMoverAuxStateContext* InProgressAuxState = nullptr;
1268           Если (WorkingSimTickEndData)
1270             Записывает в InProgressSyncState значение &WorkingSimTickEndData->SyncState
1271             Записывает в InProgressAuxState значение &WorkingSimTickEndData->AuxState
1274           Вызывает CurrentMode->Activate(MoverEventContext, PreviousModeName, SimContext, WorkingSubstepStartData, InProgressSyncState, InProgressAuxState)
1278         Объявляет — TSharedPtr<FMovementModeChangedEventData> ModeChangedEventPtr = MakeShared<FMovementModeChangedEventData>(InternalSimTime, PreviousModeName, NextModeName);
1279         Записывает в ModeChangedEventPtr->Context.bIsCausedByRollback значение QueuedModeTransition->IsCausedByRollback()
1281         Вызывает SimStrongObjPtr->AddEvent(ModeChangedEventPtr)
1286   Вызывает ClearQueuedMode()
```

<a id="sym-222791"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedMovesToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1290 · function

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedMovesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveGroup & Group)
```

AST · строки 1290–1308

```
1292 Цикл — for (int MoveIndex = 0; MoveIndex < QueuedLayeredMoves.Num(); )
1294   Объявляет — const FScheduledLayeredMove& QueuedMove = QueuedLayeredMoves[MoveIndex].ScheduledLayeredMove;
1295   Объявляет — bool bShouldFlushMove = QueuedMove.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame);
1297   Если (bShouldFlushMove)
1300     Вызывает Group.QueueLayeredMove(QueuedMove.Move)
1301     Вызывает QueuedLayeredMoves.RemoveAt(MoveIndex)
1303   Иначе
1305     Операция — MoveIndex++
```

<a id="sym-222792"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedMoveInstancesToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1310 · function

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedMoveInstancesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveInstanceGroup & Group)
```

AST · строки 1310–1331

```
1312 Цикл — for (int32 MoveIndex = 0; MoveIndex < QueuedLayeredMoveInstances.Num(); )
1314   Объявляет — const FChaosScheduledLayeredMoveInstance& QueuedMove = QueuedLayeredMoveInstances[MoveIndex];
1315   Если (QueuedMove.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame))
1318     Если (QueuedMove.Move.IsValid() && !QueuedMove.Move->HasLogic())
1320       Вызывает QueuedMove.Move->PopulateMissingActiveMoveLogic(CachedRegisteredMoves)
1323     Вызывает Group.QueueLayeredMove(QueuedMove.Move)
1324     Вызывает QueuedLayeredMoveInstances.RemoveAt(MoveIndex)
1326   Иначе
1328     Операция — MoveIndex++
```

<a id="sym-222793"></a>

## UE::ChaosMover::FMoverStateMachine::ApplyInstantEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1333 · function

```
bool UE::ChaosMover::FMoverStateMachine::ApplyInstantEffects(const FMoverTickStartData & SubstepStartData,const FMoverTimeStep & TimeStep,FMoverSyncState & OutputState)
```

AST · строки 1333–1382

```
1335 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MoverStateMachine_ApplyInstantEffects)
1337 Объявляет — FApplyMovementEffectParams_Async EffectParams_Async;
1338 Записывает в EffectParams_Async.StartState значение &SubstepStartData
1339 Записывает в EffectParams_Async.TimeStep значение &TimeStep
1340 Записывает в EffectParams_Async.Simulation значение Simulation.Get()
1342 Объявляет — bool bInstantMovementEffectApplied = false;
1344 Цикл — for (int EffectIndex = 0; EffectIndex < QueuedInstantEffects.Num(); )
1346   Объявляет — const FScheduledInstantMovementEffect& ScheduledEffect = QueuedInstantEffects[EffectIndex].ScheduledEffect;
1347   Если (ScheduledEffect.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame))
1349     Обновляет bInstantMovementEffectApplied операцией |= с ScheduledEffect.Effect.IsValid() && ScheduledEffect.Effect->ApplyMovementEffect_Async(EffectParams_Async, OutputState)
1351     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1352       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
1354         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) Applying Instant Effect scheduled [%ls] at frame %d: %ls", NETMODE_TO_STR(SimInputs), *ScheduledEffect.SchedulingInfo.ToString(), TimeStep.ServerFrame, EFFECTSHAREDPTR_TO_STR(ScheduledEffect.Effect))
1363     Вызывает QueuedInstantEffects.RemoveAt(EffectIndex)
1365   Иначе
1367     Операция — EffectIndex++
1368     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1369       Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
1371         Вызывает UE_LOGF(LogChaosMover, Verbose, "(%ls) SKIPPING Instant Effect scheduled [%ls] at frame %d: %ls", NETMODE_TO_STR(SimInputs), *ScheduledEffect.SchedulingInfo.ToString(), TimeStep.ServerFrame, EFFECTSHAREDPTR_TO_STR(ScheduledEffect.Effect))
1381 Возвращает bInstantMovementEffectApplied
```

<a id="sym-222794"></a>

## UE::ChaosMover::FMoverStateMachine::UpdateWorkingStateFromSyncState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1384 · function

```
bool UE::ChaosMover::FMoverStateMachine::UpdateWorkingStateFromSyncState(const FMoverTimeStep & TimeStep,FMoverSyncState & OutputState)
```

AST · строки 1384–1405

```
1386 Объявляет — bool bModeSetFromInstantEffect = false;
1389 Цикл — for (auto SyncDataIt = OutputState.SyncStateCollection.GetCollectionDataIterator(); SyncDataIt; ++SyncDataIt)
1391   Если (SyncDataIt->Get())
1393     Вызывает WorkingSubstepStartData.SyncState.SyncStateCollection.AddDataByCopy(SyncDataIt->Get())
1397 Если (CurrentModeName != OutputState.MovementMode)
1399   Записывает в bModeSetFromInstantEffect значение true
1400   Вызывает SetModeImmediately(TimeStep, OutputState.MovementMode)
1401   Записывает в WorkingSubstepStartData.SyncState.MovementMode значение CurrentModeName
1404 Возвращает bModeSetFromInstantEffect
```

<a id="sym-222795"></a>

## UE::ChaosMover::FMoverStateMachine::SetOwnerActorName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1407 · function

```
void UE::ChaosMover::FMoverStateMachine::SetOwnerActorName(const FString & InOwnerActorName)
```

Выполняет присваивание OwnerActorName из InOwnerActorName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1407–1410

```
1409 Записывает в OwnerActorName значение InOwnerActorName
```

<a id="sym-222796"></a>

## UE::ChaosMover::FMoverStateMachine::SetOwnerActorLocalNetRole

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1412 · function

```
void UE::ChaosMover::FMoverStateMachine::SetOwnerActorLocalNetRole(ENetRole InOwnerActorLocalNetRole)
```

Выполняет присваивание OwnerActorLocalNetRole из InOwnerActorLocalNetRole. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1412–1415

```
1414 Записывает в OwnerActorLocalNetRole значение InOwnerActorLocalNetRole
```

<a id="sym-222797"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::AddID

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1417 · function

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::AddID(int32 Frame,uint8 ID)
```

Границы Ctags · строки 1417–1421

```
1419 Объявляет — TSet<uint8>& IDs = IDsByFrame.FindOrAdd(Frame);
1420 Вызывает IDs.Add(ID)
```

<a id="sym-222798"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::CullOldFrames

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1423 · function

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::CullOldFrames(int32 CurrentFrame,int32 MaxAge)
```

Границы Ctags · строки 1423–1440

```
1425 Объявляет — const int32 OldestFrameToKeep = CurrentFrame - MaxAge;
1427 Объявляет — TArray<int32, TInlineAllocator<8>> KeysToRemove;
1428 Цикл — for (TMap<int32, TSet<uint8>>::TIterator It = IDsByFrame.CreateIterator(); It; ++It)
1430   Если (It.Key() < OldestFrameToKeep)
1432     Вызывает KeysToRemove.Add(It.Key())
1436 Перебор — for (int32 KeyToRemove : KeysToRemove)
1438   Вызывает IDsByFrame.Remove(KeyToRemove)
```

<a id="sym-222799"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::Rollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1442 · function

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::Rollback(int32 RollbackToFrameInclusive)
```

Границы Ctags · строки 1442–1457

```
1444 Объявляет — TArray<int32, TInlineAllocator<8>> KeysToRemove;
1445 Цикл — for (TMap<int32, TSet<uint8>>::TIterator It = IDsByFrame.CreateIterator(); It; ++It)
1447   Если (It.Key() >= RollbackToFrameInclusive)
1449     Вызывает KeysToRemove.Add(It.Key())
1453 Перебор — for (int32 KeyToRemove : KeysToRemove)
1455   Вызывает IDsByFrame.Remove(KeyToRemove)
```

<a id="sym-222800"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::WasIDAlreadySeen

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1459 · function

```
bool UE::ChaosMover::FMoverStateMachine::FIDHistory::WasIDAlreadySeen(uint8 ID) const
```

Границы Ctags · строки 1459–1469

```
1461 Цикл — for (TMap<int32, TSet<uint8>>::TConstIterator It = IDsByFrame.CreateConstIterator(); It; ++It)
1463   Если (It.Value().Contains(ID))
1465     Возвращает true
1468 Возвращает false
```

<a id="sym-222801"></a>

## UE::ChaosMover::FMoverStateMachine::CaptureUnprocessedSimCommandsForCVD

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1472 · function

```
void UE::ChaosMover::FMoverStateMachine::CaptureUnprocessedSimCommandsForCVD()
```

AST · строки 1472–1498

```
1481 Если (FChaosVisualDebuggerTrace::IsTracing())
1483   Если (TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin())
1485     Объявляет — FMoverDataCollection& DebugSimData = SimStrongObjPtr->GetDebugSimData();
1488     Объявляет — FChaosNetInstantMovementEffectsQueue& DebugInstantMovementEffectsQueue = DebugSimData.FindOrAddMutableDataByType<FChaosNetInstantMovementEffectsQueue>();
1489     Записывает в DebugInstantMovementEffectsQueue значение QueuedInstantEffects
1492     Объявляет — FChaosNetLayeredMovesQueue& DebugLayeredMovesQueue = DebugSimData.FindOrAddMutableDataByType<FChaosNetLayeredMovesQueue>();
1493     Записывает в DebugLayeredMovesQueue значение QueuedLayeredMoves
1495     Записывает в bCaptureSimCommandsForCVD значение true
```

<a id="sym-222802"></a>

## UE::ChaosMover::FMoverStateMachine::TraceInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1500 · function

```
void UE::ChaosMover::FMoverStateMachine::TraceInstantMovementEffect(const FChaosScheduledInstantMovementEffect & InScheduledEffect)
```

AST · строки 1500–1510

```
1502 Если (bCaptureSimCommandsForCVD && FChaosVisualDebuggerTrace::IsTracing())
1504   Если (TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin())
1506     Объявляет — FChaosNetInstantMovementEffectsQueue& DebugInstantMovementEffectsQueue = SimStrongObjPtr->GetDebugSimData().FindOrAddMutableDataByType<FChaosNetInstantMovementEffectsQueue>();
1507     Вызывает DebugInstantMovementEffectsQueue.Add(InScheduledEffect.ScheduledEffect, InScheduledEffect.bShouldRollBack, 0xFF)
```

<a id="sym-222803"></a>

## UE::ChaosMover::FMoverStateMachine::TraceLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1512 · function

```
void UE::ChaosMover::FMoverStateMachine::TraceLayeredMove(const FChaosScheduledLayeredMove & InScheduledMove)
```

AST · строки 1512–1522

```
1514 Если (bCaptureSimCommandsForCVD && FChaosVisualDebuggerTrace::IsTracing())
1516   Если (TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin())
1518     Объявляет — FChaosNetLayeredMovesQueue& DebugLayeredMovesQueue = SimStrongObjPtr->GetDebugSimData().FindOrAddMutableDataByType<FChaosNetLayeredMovesQueue>();
1519     Вызывает DebugLayeredMovesQueue.Add(InScheduledMove.ScheduledLayeredMove, InScheduledMove.bShouldRollBack, 0xFF)
```

<a id="sym-222804"></a>

## UE::ChaosMover::FMoverStateMachine::TraceLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1524 · function

```
void UE::ChaosMover::FMoverStateMachine::TraceLayeredMoveInstance(const FChaosScheduledLayeredMoveInstance & InScheduledMove)
```

AST · строки 1524–1534

```
1526 Если (bCaptureSimCommandsForCVD && FChaosVisualDebuggerTrace::IsTracing())
1528   Если (TStrongObjectPtr<UChaosMoverSimulation> SimStrongObjPtr = Simulation.Pin())
1530     Объявляет — FChaosNetLayeredMoveInstancesQueue& DebugLayeredMoveInstancesQueue = SimStrongObjPtr->GetDebugSimData().FindOrAddMutableDataByType<FChaosNetLayeredMoveInstancesQueue>();
1531     Вызывает DebugLayeredMoveInstancesQueue.Add(InScheduledMove, InScheduledMove.bShouldRollBack, 0xFF)
```

<a id="sym-222805"></a>

## UE::ChaosMover::FMoverStateMachine::OnEndTraceMoverData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/ChaosMoverStateMachine.cpp, строка 1536 · function

```
void UE::ChaosMover::FMoverStateMachine::OnEndTraceMoverData()
```

Выполняет присваивание bCaptureSimCommandsForCVD из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1536–1539

```
1538 Записывает в bCaptureSimCommandsForCVD значение false
```

<a id="sym-222806"></a>

## FChaosMoverLaunchInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 7 · function

```
bool FChaosMoverLaunchInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 7–16

```
9 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
11 Операция — Ar << LaunchVelocityOrImpulse
12 Операция — Ar << Mode
14 Записывает в bOutSuccess значение true
15 Возвращает true
```

<a id="sym-222807"></a>

## FChaosMoverLaunchInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 18 · function

```
void FChaosMoverLaunchInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 18–24

```
20 Вызывает Super::ToString(Out)
22 Вызывает Out.Appendf("LaunchVelocityOrImpulse: X=%.2f Y=%.2f Z=%.2f |", LaunchVelocityOrImpulse.X, LaunchVelocityOrImpulse.Y, LaunchVelocityOrImpulse.Z)
23 Вызывает Out.Appendf("Mode: %u\n", uint32{EnumToUnderlyingType(Mode)})
```

<a id="sym-222808"></a>

## FChaosMoverLaunchInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 26 · function

```
bool FChaosMoverLaunchInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 26–30

```
28 Объявляет — const FChaosMoverLaunchInputs& TypedAuthority = static_cast<const FChaosMoverLaunchInputs&>(AuthorityState);
29 Возвращает Mode != TypedAuthority.Mode || LaunchVelocityOrImpulse != TypedAuthority.LaunchVelocityOrImpulse
```

<a id="sym-222809"></a>

## FChaosMoverLaunchInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 32 · function

```
void FChaosMoverLaunchInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 32–42

```
34 Если (Pct < .5f)
36   Записывает в *this значение static_cast<const FChaosMoverLaunchInputs&>(From)
38 Иначе
40   Записывает в *this значение static_cast<const FChaosMoverLaunchInputs&>(To)
```

<a id="sym-222810"></a>

## FChaosMoverLaunchInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 44 · function

```
void FChaosMoverLaunchInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-222811"></a>

## FChaosMoverCrouchInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 49 · function

```
bool FChaosMoverCrouchInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 49–57

```
51 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
53 Операция — Ar << bWantsToCrouch
55 Записывает в bOutSuccess значение true
56 Возвращает true
```

<a id="sym-222812"></a>

## FChaosMoverCrouchInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 59 · function

```
void FChaosMoverCrouchInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 59–64

```
61 Вызывает Super::ToString(Out)
63 Вызывает Out.Appendf("bWantsToCrouch: %hs \n", *LexToString(bWantsToCrouch))
```

<a id="sym-222813"></a>

## FChaosMoverCrouchInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 66 · function

```
bool FChaosMoverCrouchInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 66–70

```
68 Объявляет — const FChaosMoverCrouchInputs& TypedAuthority = static_cast<const FChaosMoverCrouchInputs&>(AuthorityState);
69 Возвращает bWantsToCrouch != TypedAuthority.bWantsToCrouch
```

<a id="sym-222814"></a>

## FChaosMoverCrouchInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 72 · function

```
void FChaosMoverCrouchInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 72–82

```
74 Если (Pct < .5f)
76   Записывает в *this значение static_cast<const FChaosMoverCrouchInputs&>(From)
78 Иначе
80   Записывает в *this значение static_cast<const FChaosMoverCrouchInputs&>(To)
```

<a id="sym-222815"></a>

## FChaosMoverCrouchInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 84 · function

```
void FChaosMoverCrouchInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 84–88

```
86 Объявляет — const FChaosMoverCrouchInputs& TypedFrom = static_cast<const FChaosMoverCrouchInputs&>(From);
87 Обновляет bWantsToCrouch операцией |= с TypedFrom.bWantsToCrouch
```

<a id="sym-222816"></a>

## FChaosMovementSettingsOverrides::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 90 · function

```
bool FChaosMovementSettingsOverrides::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 90–100

```
92 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
94 Операция — Ar << ModeName
95 Операция — Ar << MaxSpeedOverride
96 Операция — Ar << AccelerationOverride
98 Записывает в bOutSuccess значение true
99 Возвращает true
```

<a id="sym-222817"></a>

## FChaosMovementSettingsOverrides::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 102 · function

```
void FChaosMovementSettingsOverrides::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 102–109

```
104 Вызывает Super::ToString(Out)
106 Вызывает Out.Appendf("OverrideModeName: %s |", *ModeName.ToString())
107 Вызывает Out.Appendf("MaxSpeedOverride: %.2f |", MaxSpeedOverride)
108 Вызывает Out.Appendf("MaxSpeedOverride: %.2f \n", AccelerationOverride)
```

<a id="sym-222818"></a>

## FChaosMovementSettingsOverrides::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 111 · function

```
bool FChaosMovementSettingsOverrides::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 111–115

```
113 Объявляет — const FChaosMovementSettingsOverrides& TypedAuthority = static_cast<const FChaosMovementSettingsOverrides&>(AuthorityState);
114 Возвращает ModeName != TypedAuthority.ModeName || !FMath::IsNearlyEqual(MaxSpeedOverride, TypedAuthority.MaxSpeedOverride) || !FMath::IsNearlyEqual(AccelerationOverride, TypedAuthority.AccelerationOverride)
```

<a id="sym-222819"></a>

## FChaosMovementSettingsOverrides::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 117 · function

```
void FChaosMovementSettingsOverrides::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 117–134

```
119 Объявляет — const FChaosMovementSettingsOverrides& TypedFrom = static_cast<const FChaosMovementSettingsOverrides&>(From);
120 Объявляет — const FChaosMovementSettingsOverrides& TypedTo = static_cast<const FChaosMovementSettingsOverrides&>(To);
122 Записывает в ModeName значение TypedTo.ModeName
123 Если (TypedFrom.ModeName == TypedTo.ModeName)
125   Записывает в MaxSpeedOverride значение FMath::Lerp(TypedFrom.MaxSpeedOverride, TypedTo.MaxSpeedOverride, Pct)
126   Записывает в AccelerationOverride значение FMath::Lerp(TypedFrom.AccelerationOverride, TypedTo.AccelerationOverride, Pct)
128 Иначе
130   Записывает в MaxSpeedOverride значение TypedTo.MaxSpeedOverride
131   Записывает в AccelerationOverride значение TypedTo.AccelerationOverride
```

<a id="sym-222820"></a>

## FChaosMovementSettingsOverrides::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 136 · function

```
void FChaosMovementSettingsOverrides::Merge(const FMoverDataStructBase & From)
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-222821"></a>

## FChaosMovementSettingsOverridesRemover::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 140 · function

```
bool FChaosMovementSettingsOverridesRemover::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 140–148

```
142 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
144 Операция — Ar << ModeName
146 Записывает в bOutSuccess значение true
147 Возвращает true
```

<a id="sym-222822"></a>

## FChaosMovementSettingsOverridesRemover::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 150 · function

```
void FChaosMovementSettingsOverridesRemover::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 150–155

```
152 Вызывает Super::ToString(Out)
154 Вызывает Out.Appendf("eModeName: %s |", *ModeName.ToString())
```

<a id="sym-222823"></a>

## FChaosMovementSettingsOverridesRemover::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 157 · function

```
bool FChaosMovementSettingsOverridesRemover::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 157–161

```
159 Объявляет — const FChaosMovementSettingsOverridesRemover& TypedAuthority = static_cast<const FChaosMovementSettingsOverridesRemover&>(AuthorityState);
160 Возвращает ModeName != TypedAuthority.ModeName
```

<a id="sym-222824"></a>

## FChaosMovementSettingsOverridesRemover::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 163 · function

```
void FChaosMovementSettingsOverridesRemover::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 163–167

```
165 Объявляет — const FChaosMovementSettingsOverridesRemover& TypedTo = static_cast<const FChaosMovementSettingsOverridesRemover&>(To);
166 Записывает в ModeName значение TypedTo.ModeName
```

<a id="sym-222825"></a>

## FChaosMovementSettingsOverridesRemover::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 169 · function

```
void FChaosMovementSettingsOverridesRemover::Merge(const FMoverDataStructBase & From)
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-222826"></a>

## FChaosMoverRequestedMoveInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 173 · function

```
bool FChaosMoverRequestedMoveInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 173–183

```
175 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
177 Операция — Ar << RequestedVelocity
178 Операция — Ar << bForceMaxSpeed
179 Операция — Ar << bUseAcceleration
181 Записывает в bOutSuccess значение true
182 Возвращает true
```

<a id="sym-222827"></a>

## FChaosMoverRequestedMoveInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 185 · function

```
void FChaosMoverRequestedMoveInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 185–192

```
187 Вызывает Super::ToString(Out)
189 Вызывает Out.Appendf("RequestedVelocity: X=%.2f Y=%.2f Z=%.2f |", RequestedVelocity.X, RequestedVelocity.Y, RequestedVelocity.Z)
190 Вызывает Out.Appendf("bForceMaxSpeed: %u |", bForceMaxSpeed)
191 Вызывает Out.Appendf("bUseAcceleration: %u\n", bUseAcceleration)
```

<a id="sym-222828"></a>

## FChaosMoverRequestedMoveInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 194 · function

```
bool FChaosMoverRequestedMoveInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 194–198

```
196 Объявляет — const FChaosMoverRequestedMoveInputs& TypedAuthority = static_cast<const FChaosMoverRequestedMoveInputs&>(AuthorityState);
197 Возвращает RequestedVelocity != TypedAuthority.RequestedVelocity
```

<a id="sym-222829"></a>

## FChaosMoverRequestedMoveInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 200 · function

```
void FChaosMoverRequestedMoveInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 200–207

```
202 Объявляет — const FChaosMoverRequestedMoveInputs& TypedFrom = static_cast<const FChaosMoverRequestedMoveInputs&>(From);
203 Объявляет — const FChaosMoverRequestedMoveInputs& TypedTo = static_cast<const FChaosMoverRequestedMoveInputs&>(To);
204 Записывает в bForceMaxSpeed значение Pct < 0.5f ? TypedFrom.bForceMaxSpeed : TypedTo.bForceMaxSpeed
205 Записывает в bUseAcceleration значение Pct < 0.5f ? TypedFrom.bUseAcceleration : TypedTo.bUseAcceleration
206 Записывает в RequestedVelocity значение FMath::Lerp(TypedFrom.RequestedVelocity, TypedTo.RequestedVelocity, Pct)
```

<a id="sym-222830"></a>

## FChaosMoverRequestedMoveInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterInputs.cpp, строка 209 · function

```
void FChaosMoverRequestedMoveInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-222831"></a>

## UChaosCharacterMoverComponent::UChaosCharacterMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 17 · function

```
UChaosCharacterMoverComponent::UChaosCharacterMoverComponent()
```

AST · строки 17–30

```
20 Вызывает MovementModes.Add(DefaultModeNames::Walking, CreateDefaultSubobject<UChaosWalkingMode>(TEXT("DefaultChaosWalkingMode")))
21 Вызывает MovementModes.Add(DefaultModeNames::Falling, CreateDefaultSubobject<UChaosFallingMode>(TEXT("DefaultChaosFallingMode")))
22 Вызывает MovementModes.Add(DefaultModeNames::Flying, CreateDefaultSubobject<UChaosFlyingMode>(TEXT("DefaultChaosFlyingMode")))
24 Записывает в StartingMovementMode значение DefaultModeNames::Falling
26 Записывает в bHandleJump значение false
27 Записывает в bHandleStanceChanges значение false
29 Записывает в BackendClass значение UChaosMoverBackendComponent::StaticClass()
```

<a id="sym-222832"></a>

## UChaosCharacterMoverComponent::GetPredictedTrajectory

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 32 · function

```
TArray<FTrajectorySampleInfo> UChaosCharacterMoverComponent::GetPredictedTrajectory(FMoverPredictTrajectoryParams PredictionParams)
```

AST · строки 32–94

```
34 Объявляет — const int32 NumSamples = FMath::Max(1, PredictionParams.NumPredictionSamples);
35 Объявляет — const float DtSeconds = FMath::Max(0.001f, PredictionParams.SecondsPerSample);
36 Объявляет — const TArray<FTrajectorySampleInfo>& CachedDeltas = LatestPredictedTrajectoryData.Deltas;
38 Вызывает SetPredictedTrajectoryParams(NumSamples - 1, DtSeconds, /*bInEnableTrajectoryPrediction*/ true)
40 Объявляет — TArray<FTrajectorySampleInfo> Out;
42 Если (!LastMoverDefaultSyncState)
44   Вызывает Out.AddDefaulted(NumSamples)
46 Иначе
48   Объявляет — FTrajectorySampleInfo BaseSample;
49   Объявляет — const FVector AngVelDeg = LastMoverDefaultSyncState->GetAngularVelocityDegrees_WorldSpace();
50   Записывает в BaseSample.Transform значение LastMoverDefaultSyncState->GetTransform_WorldSpace()
51   Записывает в BaseSample.LinearVelocity значение LastMoverDefaultSyncState->GetVelocity_WorldSpace()
52   Записывает в BaseSample.AngularVelocity значение FRotator(AngVelDeg.X, AngVelDeg.Y, AngVelDeg.Z)
53   Записывает в BaseSample.InstantaneousAcceleration значение FVector::ZeroVector
54   Записывает в BaseSample.SimTimeMs значение GetLastTimeStep().BaseSimTimeMs
56   Если (CachedDeltas.Num() < 2)
58     Вызывает Out.SetNumUninitialized(NumSamples)
59     Цикл — for (int32 i = 0; i < NumSamples; ++i)
61       Записывает в Out[i] значение BaseSample
62       Записывает в Out[i].SimTimeMs значение BaseSample.SimTimeMs + static_cast<double>(i) * static_cast<double>(DtSeconds) * 1000.0
65   Иначе
67     Объявляет — const int32 NumDeltaSamples = CachedDeltas.Num();
68     Вызывает Out.SetNumUninitialized(NumDeltaSamples + 1)
69     Записывает в Out[0] значение BaseSample
71     Записывает в Out[1] значение CachedDeltas[0]
72     Записывает в Out[1].Transform значение LatestPredictedTrajectoryData.BaseTransform
73     Цикл — for (int32 i = 1; i < NumDeltaSamples; ++i)
75       Записывает в Out[i + 1] значение CachedDeltas[i]
76       Записывает в Out[i + 1].Transform значение CachedDeltas[i].Transform * Out[i].Transform
81 Если (PredictionParams.bUseVisualComponentRoot)
83   Если (const USceneComponent* VisualComp = GetPrimaryVisualComponent())
85     Объявляет — const FTransform VisualRelativeTransform = VisualComp->GetRelativeTransform();
86     Перебор — for (FTrajectorySampleInfo& Sample : Out)
88       Записывает в Sample.Transform значение VisualRelativeTransform * Sample.Transform
93 Возвращает Out
```

<a id="sym-222833"></a>

## UChaosCharacterMoverComponent::SetPredictedTrajectoryParams

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 96 · function

```
void UChaosCharacterMoverComponent::SetPredictedTrajectoryParams(int32 InSteps,float InStepSeconds,bool bInEnableTrajectoryPrediction)
```

AST · строки 96–101

```
98 Записывает в PredictedTrajectorySteps значение FMath::Max(1, InSteps)
99 Записывает в PredictedTrajectoryStepSeconds значение FMath::Max(0.001f, InStepSeconds)
100 Записывает в bEnableTrajectoryPrediction значение bInEnableTrajectoryPrediction
```

<a id="sym-222834"></a>

## UChaosCharacterMoverComponent::GetPredictedTrajectoryParams

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 103 · function

```
void UChaosCharacterMoverComponent::GetPredictedTrajectoryParams(int32 & OutSteps,float & OutStepSeconds,bool & bIsTrajectoryPredictionEnabled) const
```

AST · строки 103–108

```
105 Записывает в OutSteps значение PredictedTrajectorySteps
106 Записывает в OutStepSeconds значение PredictedTrajectoryStepSeconds
107 Записывает в bIsTrajectoryPredictionEnabled значение bEnableTrajectoryPrediction
```

<a id="sym-222835"></a>

## UChaosCharacterMoverComponent::ProduceLocalInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 110 · function

```
void UChaosCharacterMoverComponent::ProduceLocalInput(FMoverDataCollection & OutLocalSimInput) const
```

AST · строки 110–118

```
112 Если (bEnableTrajectoryPrediction)
114   Объявляет — FChaosMoverTrajectoryPredictionInputs& PredInputs = OutLocalSimInput.FindOrAddMutableDataByType<FChaosMoverTrajectoryPredictionInputs>();
115   Объявляет — bool bUnused;
116   Вызывает GetPredictedTrajectoryParams(PredInputs.NumPredictionSteps, PredInputs.SecondsPerStep, bUnused)
```

<a id="sym-222836"></a>

## UChaosCharacterMoverComponent::OnMoverPreSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 120 · function

```
void UChaosCharacterMoverComponent::OnMoverPreSimulationTick(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd)
```

AST · строки 120–124

```
121 Пустое тело функции.
```

<a id="sym-222837"></a>

## UChaosCharacterMoverComponent::DispatchSimulationEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 126 · function

```
void UChaosCharacterMoverComponent::DispatchSimulationEvents(const UE::Mover::FSimulationOutputData & OutputData)
```

AST · строки 126–143

```
128 Вызывает Super::DispatchSimulationEvents(OutputData)
133 Если (PendingBatchFinalStance.IsSet())
135   Объявляет — const EStanceMode FinalStance = PendingBatchFinalStance.GetValue();
136   Если (FinalStance != LastDispatchedStance)
138     Вызывает OnStanceChanged.Broadcast(LastDispatchedStance, FinalStance)
139     Записывает в LastDispatchedStance значение FinalStance
141   Вызывает PendingBatchFinalStance.Reset()
```

<a id="sym-222838"></a>

## UChaosCharacterMoverComponent::ProcessSimulationEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 145 · function

```
void UChaosCharacterMoverComponent::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

AST · строки 145–164

```
147 Вызывает Super::ProcessSimulationEvent(EventData)
149 Если (const FLandedEventData* LandedData = EventData.CastTo<FLandedEventData>())
151   Вызывает NotifyOnLanded(*LandedData)
153 Если (const FJumpedEventData* JumpedData = EventData.CastTo<FJumpedEventData>())
155   Вызывает OnJumped.Broadcast(JumpedData->JumpStartHeight)
157 Если (const FStanceModifiedEventData* StanceModifiedEvent = EventData.CastTo<FStanceModifiedEventData>())
162   Записывает в PendingBatchFinalStance значение StanceModifiedEvent->NewStance
```

<a id="sym-222839"></a>

## UChaosCharacterMoverComponent::DoQueueNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 166 · function

```
void UChaosCharacterMoverComponent::DoQueueNextMode(FName DesiredModeName,bool bShouldReenter)
```

AST · строки 166–180

```
168 Вызывает Super::DoQueueNextMode(DesiredModeName, bShouldReenter)
170 Если (QueuedModeTransitionName != NAME_None)
172   Объявляет — const FName NextModeName = QueuedModeTransitionName;
173   Если (NextModeName != NAME_None)
175     Вызывает UE_LOGF(LogChaosMover, Log, "%ls (%ls) Overwriting of queued mode change (%ls) with (%ls)", *GetNameSafe(GetOwner()), *UEnum::GetValueAsString(GetOwner()->GetLocalRole()), *NextModeName.ToString(), *DesiredModeName.ToString())
179 Записывает в QueuedModeTransitionName значение DesiredModeName
```

<a id="sym-222840"></a>

## UChaosCharacterMoverComponent::GetNextMovementModeName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 182 · function

```
FName UChaosCharacterMoverComponent::GetNextMovementModeName() const
```

AST · строки 182–190

```
184 Если (QueuedModeTransitionName != NAME_None)
186   Возвращает QueuedModeTransitionName
189 Возвращает GetMovementModeName()
```

<a id="sym-222841"></a>

## UChaosCharacterMoverComponent::ClearQueuedMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 192 · function

```
void UChaosCharacterMoverComponent::ClearQueuedMode()
```

Выполняет присваивание QueuedModeTransitionName из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в QueuedModeTransitionName значение NAME_None
```

<a id="sym-222842"></a>

## UChaosCharacterMoverComponent::SetAdditionalSimulationOutput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 197 · function

```
void UChaosCharacterMoverComponent::SetAdditionalSimulationOutput(const FMoverDataCollection & Data)
```

AST · строки 197–218

```
199 Вызывает Super::SetAdditionalSimulationOutput(Data)
201 Если (const FFloorResultData* FloorData = Data.FindDataByType<FFloorResultData>())
203   Записывает в bFloorResultSet значение true
204   Записывает в LatestFloorResult значение FloorData->FloorResult
207 Если (const FChaosWaterResultData* WaterData = Data.FindDataByType<FChaosWaterResultData>())
209   Записывает в bWaterResultSet значение true
210   Записывает в LatestWaterResult значение WaterData->WaterResult
213 Если (const FChaosMoverPredictedTrajectoryData* PredictedTraj = Data.FindDataByType<FChaosMoverPredictedTrajectoryData>())
215   Записывает в bPredictedTrajectorySet значение true
216   Записывает в LatestPredictedTrajectoryData значение *PredictedTraj
```

<a id="sym-222843"></a>

## UChaosCharacterMoverComponent::TryGetLastWaterResult

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 220 · function

```
bool UChaosCharacterMoverComponent::TryGetLastWaterResult(FWaterCheckResult & OutWaterResult) const
```

AST · строки 220–228

```
222 Если (bWaterResultSet)
224   Записывает в OutWaterResult значение LatestWaterResult
225   Возвращает true
227 Возвращает false
```

<a id="sym-222844"></a>

## UChaosCharacterMoverComponent::TryGetFloorCheckHitResult

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 230 · function

```
bool UChaosCharacterMoverComponent::TryGetFloorCheckHitResult(FHitResult & OutHitResult) const
```

AST · строки 230–241

```
232 Если (bFloorResultSet)
234   Записывает в OutHitResult значение LatestFloorResult.HitResult
235   Возвращает true
237 Иначе
239   Возвращает Super::TryGetFloorCheckHitResult(OutHitResult)
```

<a id="sym-222845"></a>

## UChaosCharacterMoverComponent::ProduceInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 243 · function

```
void UChaosCharacterMoverComponent::ProduceInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

Передаёт управление ProduceInputImpl с аргументами DeltaTimeMS, Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает ProduceInputImpl(DeltaTimeMS, Cmd)
```

<a id="sym-222846"></a>

## UChaosCharacterMoverComponent::ProduceServerInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 248 · function

```
void UChaosCharacterMoverComponent::ProduceServerInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

Передаёт управление ProduceInputImpl с аргументами DeltaTimeMS, Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает ProduceInputImpl(DeltaTimeMS, Cmd)
```

<a id="sym-222847"></a>

## UChaosCharacterMoverComponent::ProduceInputImpl

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 253 · function

```
void UChaosCharacterMoverComponent::ProduceInputImpl(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

AST · строки 253–303

```
255 Если (!ensure(Cmd))
257   Завершает вызов без значения
260 Вызывает Super::ProduceInput(DeltaTimeMS, Cmd)
263 Если (!LaunchVelocityOrImpulse.IsZero())
265   Объявляет — FChaosMoverLaunchInputs& LaunchInputs = Cmd->InputCollection.FindOrAddMutableDataByType<FChaosMoverLaunchInputs>();
266   Записывает в LaunchInputs.LaunchVelocityOrImpulse значение LaunchVelocityOrImpulse
267   Записывает в LaunchInputs.Mode значение LaunchMode
269   Записывает в LaunchVelocityOrImpulse значение FVector::ZeroVector
272 Если (QueuedModeTransitionName != NAME_None)
274   Объявляет — FCharacterDefaultInputs& CharacterDefaultInputs = Cmd->InputCollection.FindOrAddMutableDataByType<FCharacterDefaultInputs>();
275   Записывает в CharacterDefaultInputs.SuggestedMovementMode значение QueuedModeTransitionName
277   Вызывает ClearQueuedMode()
282 Объявляет — FChaosMoverCrouchInputs& CrouchInputs = Cmd->InputCollection.FindOrAddMutableDataByType<FChaosMoverCrouchInputs>();
283 Записывает в CrouchInputs.bWantsToCrouch значение bWantsToCrouch
286 Если (bCancelMovementOverrides)
288   Объявляет — FChaosMovementSettingsOverridesRemover& MovementSettingsRemover = Cmd->InputCollection.FindOrAddMutableDataByType<FChaosMovementSettingsOverridesRemover>();
289   Записывает в MovementSettingsRemover.ModeName значение ModeToOverrideSettings
291   Записывает в bCancelMovementOverrides значение false
294 Если (bOverrideMovementSettings)
296   Объявляет — FChaosMovementSettingsOverrides& MovementSettings = Cmd->InputCollection.FindOrAddMutableDataByType<FChaosMovementSettingsOverrides>();
297   Записывает в MovementSettings.MaxSpeedOverride значение MaxSpeedOverride
298   Записывает в MovementSettings.AccelerationOverride значение AccelerationOverride
299   Записывает в MovementSettings.ModeName значение ModeToOverrideSettings
301   Записывает в bOverrideMovementSettings значение false
```

<a id="sym-222848"></a>

## UChaosCharacterMoverComponent::Launch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 305 · function

```
void UChaosCharacterMoverComponent::Launch(const FVector & VelocityOrImpulse,EChaosMoverVelocityEffectMode Mode)
```

AST · строки 305–309

```
307 Записывает в LaunchVelocityOrImpulse значение VelocityOrImpulse
308 Записывает в LaunchMode значение Mode
```

<a id="sym-222849"></a>

## UChaosCharacterMoverComponent::NotifyOnLanded

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 312 · function

```
void UChaosCharacterMoverComponent::NotifyOnLanded(const FLandedEventData & LandedEvent)
```

AST · строки 312–316

```
314 Вызывает OnLanded(LandedEvent)
315 Вызывает OnLandedDelegate.Broadcast(this, LandedEvent)
```

<a id="sym-222850"></a>

## UChaosCharacterMoverComponent::OnLanded

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 318 · function

```
void UChaosCharacterMoverComponent::OnLanded(const FLandedEventData & LandedEvent)
```

AST · строки 318–321

```
319 Пустое тело функции.
```

<a id="sym-222851"></a>

## UChaosCharacterMoverComponent::OverrideMovementSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 323 · function

```
void UChaosCharacterMoverComponent::OverrideMovementSettings(const FChaosMovementSettingsOverrides Overrides)
```

AST · строки 323–329

```
325 Записывает в ModeToOverrideSettings значение Overrides.ModeName
326 Записывает в MaxSpeedOverride значение FMath::Max(Overrides.MaxSpeedOverride, 0.0f)
327 Записывает в AccelerationOverride значение FMath::Max(Overrides.AccelerationOverride, 0.0f)
328 Записывает в bOverrideMovementSettings значение true
```

<a id="sym-222852"></a>

## UChaosCharacterMoverComponent::CancelMovementSettingsOverrides

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterMoverComponent.cpp, строка 331 · function

```
void UChaosCharacterMoverComponent::CancelMovementSettingsOverrides(FName ModeName)
```

AST · строки 331–335

```
333 Записывает в ModeToOverrideSettings значение ModeName
334 Записывает в bCancelMovementOverrides значение true
```

<a id="sym-222853"></a>

## UE::ChaosMover::ProcessCharacterInputs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.cpp, строка 24 · function

```
void UE::ChaosMover::ProcessCharacterInputs(FChaosMoverPreSimContext & Context)
```

Границы Ctags · строки 24–75

```
26 Объявляет — UChaosMoverSimulation* ChaosMoverSim = Cast<UChaosMoverSimulation>(Context.Simulation);
27 Если (!ChaosMoverSim)
29   Завершает вызов без значения
33 Объявляет — FCharacterDefaultInputs& CharacterDefaultInputs = Context.InputData.InputCmd.InputCollection.FindOrAddMutableDataByType<FCharacterDefaultInputs>();
35 Если (CharacterDefaultInputs.GetMoveInputType() == EMoveInputType::Invalid)
37   Вызывает CharacterDefaultInputs.SetMoveInput(EMoveInputType::DirectionalIntent, FVector::ZeroVector)
41 Если (!CharacterDefaultInputs.SuggestedMovementMode.IsNone())
43   Вызывает ChaosMoverSim->QueueNextMovementMode(CharacterDefaultInputs.SuggestedMovementMode)
44   Записывает в CharacterDefaultInputs.SuggestedMovementMode значение NAME_None
48 Если (const FChaosMovementSettingsOverrides* MovementSettingsOverride = Context.InputData.InputCmd.InputCollection.FindDataByType<FChaosMovementSettingsOverrides>())
51   Объявляет — TWeakObjectPtr<UBaseMovementMode> ModePtr = !MovementSettingsOverride->ModeName.IsNone() ? ChaosMoverSim->FindMovementModeByName_Mutable(MovementSettingsOverride->ModeName) : ChaosMoverSim->GetCurrentMovementMode_Mutable();
55   Если (IChaosCharacterMovementModeInterface* ModeInterface = Cast<IChaosCharacterMovementModeInterface>(ModePtr.Get()))
57     Вызывает ModeInterface->OverrideMaxSpeed(MovementSettingsOverride->MaxSpeedOverride)
58     Вызывает ModeInterface->OverrideAcceleration(MovementSettingsOverride->AccelerationOverride)
62 Если (const FChaosMovementSettingsOverridesRemover* Remover = Context.InputData.InputCmd.InputCollection.FindDataByType<FChaosMovementSettingsOverridesRemover>())
65   Объявляет — TWeakObjectPtr<UBaseMovementMode> ModePtr = !Remover->ModeName.IsNone() ? ChaosMoverSim->FindMovementModeByName_Mutable(Remover->ModeName) : ChaosMoverSim->GetCurrentMovementMode_Mutable();
69   Если (IChaosCharacterMovementModeInterface* ModeInterface = Cast<IChaosCharacterMovementModeInterface>(ModePtr.Get()))
71     Вызывает ModeInterface->ClearMaxSpeedOverride()
72     Вызывает ModeInterface->ClearAccelerationOverride()
```

<a id="sym-222854"></a>

## UE::ChaosMover::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.cpp, строка 81 · function

```
void UE::ChaosMover::UpdateCurrentFloor(FChaosMoverPreSimContext & Context,IChaosCharacterMovementModeInterface & CharacterInterface)
```

Границы Ctags · строки 81–91

```
86 Если (UE::ChaosMover::CVars::bEnablePreSimGroundCheck || (Context.TimeStep.bIsResimulating && Context.TimeStep.bIsFirstResimFrame))
89   Вызывает CharacterInterface.UpdateCurrentFloor(Context.TimeStep)
```

<a id="sym-222855"></a>

## UE::ChaosMover::ReconcileParticleVelocity

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.cpp, строка 97 · function

```
void UE::ChaosMover::ReconcileParticleVelocity(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface)
```

Границы Ctags · строки 97–144

```
99 Объявляет — FMoverDefaultSyncState* PostSimDefaultSyncState = Context.OutputData.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>();
100 Вызывает check(PostSimDefaultSyncState)
102 Объявляет — UChaosMoverSimulation* ChaosMoverSim = Cast<UChaosMoverSimulation>(Context.Simulation);
103 Если (!ChaosMoverSim)
105   Завершает вызов без значения
108 Объявляет — Chaos::FPBDRigidParticleHandle* ParticleHandle = ChaosMoverSim->GetControlledParticle();
109 Если (!ParticleHandle)
111   Завершает вызов без значения
114 Если (!Context.TimeStep.bIsResimulating && ChaosMoverSim->IsNonResimSimProxy())
116   Объявляет — const float DeltaSeconds = Context.TimeStep.StepMs * 0.001f;
117   Объявляет — const FVector ExtrapolatedPos = ParticleHandle->GetX() + ParticleHandle->GetV() * DeltaSeconds;
118   Объявляет — const Chaos::FRotation3 IntegratedRot = Chaos::FRotation3::IntegrateRotationWithAngularVelocity( ParticleHandle->GetR(), ParticleHandle->GetW(), DeltaSeconds);
122   Объявляет — const FRotator ExtrapolatedRot(IntegratedRot);
123   Объявляет — const FVector ParticleV = ParticleHandle->GetV();
124   Объявляет — const FVector ParticleAngVelDeg = FMath::RadiansToDegrees(ParticleHandle->GetW());
125   Вызывает PostSimDefaultSyncState->SetTransforms_WorldSpace(ExtrapolatedPos, ExtrapolatedRot, ParticleV, ParticleAngVelDeg)
127 Иначе
129   Вызывает ParticleHandle->SetV(PostSimDefaultSyncState->GetVelocity_WorldSpace())
130   Если (CharacterInterface && CharacterInterface->ShouldCharacterRemainUpright())
132     Вызывает ParticleHandle->SetW(FMath::DegreesToRadians(PostSimDefaultSyncState->GetAngularVelocityDegrees_WorldSpace()))
134   Иначе
137     Вызывает PostSimDefaultSyncState->SetTransforms_WorldSpace( PostSimDefaultSyncState->GetLocation_WorldSpace(), PostSimDefaultSyncState->GetOrientation_WorldSpace(), PostSimDefaultSyncState->GetVelocity_WorldSpace(), FMath::RadiansToDegrees(ParticleHandle->GetW()))
```

<a id="sym-222856"></a>

## UE::ChaosMover::ApplyGroundAndWaterResults

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.cpp, строка 150 · function

```
void UE::ChaosMover::ApplyGroundAndWaterResults(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface)
```

Границы Ctags · строки 150–198

```
152 Если (!CharacterInterface)
154   Завершает вызов без значения
157 Объявляет — FMoverDefaultSyncState* PostSimDefaultSyncState = Context.OutputData.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>();
158 Вызывает check(PostSimDefaultSyncState)
160 Объявляет — UChaosMoverSimulation* ChaosMoverSim = Cast<UChaosMoverSimulation>(Context.Simulation);
161 Если (!ChaosMoverSim)
163   Завершает вызов без значения
166 Объявляет — UMoverBlackboard* Blackboard = ChaosMoverSim->GetBlackboard_Mutable();
167 Вызывает check(Blackboard)
169 Объявляет — FFloorCheckResult FloorResult;
170 Объявляет — const bool bFoundFloorResult = Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult);
172 Объявляет — bool bIsInGroundMode = false;
173 Если (const UBaseMovementMode* CurrentMode = ChaosMoverSim->GetCurrentMovementMode().Get())
175   Записывает в bIsInGroundMode значение CurrentMode->HasGameplayTag(Mover_IsOnGround, /* bExactMatch = */ true)
177 Если (bFoundFloorResult && FloorResult.bBlockingHit && bIsInGroundMode)
179   Вызывает PostSimDefaultSyncState->SetTransforms_WorldSpace( PostSimDefaultSyncState->GetLocation_WorldSpace(), PostSimDefaultSyncState->GetOrientation_WorldSpace(), PostSimDefaultSyncState->GetVelocity_WorldSpace(), PostSimDefaultSyncState->GetAngularVelocityDegrees_WorldSpace(), FloorResult.HitResult.GetComponent(), FloorResult.HitResult.BoneName)
186   Записывает в PostSimDefaultSyncState->MoveDirectionIntent значение PostSimDefaultSyncState->GetCapturedMovementBaseQuat().UnrotateVector(PostSimDefaultSyncState->MoveDirectionIntent)
190 Объявляет — FFloorResultData& FloorData = Context.OutputData.AdditionalOutputData.FindOrAddMutableDataByType<FFloorResultData>();
191 Записывает в FloorData.FloorResult значение FloorResult
193 Объявляет — FWaterCheckResult WaterResult;
194 Вызывает Blackboard->TryGet(CommonBlackboard::LastWaterResult, WaterResult)
196 Объявляет — FChaosWaterResultData& WaterData = Context.OutputData.AdditionalOutputData.FindOrAddMutableDataByType<FChaosWaterResultData>();
197 Записывает в WaterData.WaterResult значение WaterResult
```

<a id="sym-222857"></a>

## UE::ChaosMover::ConfigureCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.cpp, строка 204 · function

```
void UE::ChaosMover::ConfigureCharacterGroundConstraint(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface,IChaosCharacterConstraintMovementModeInterface * ConstraintInterface)
```

Границы Ctags · строки 204–327

```
209 Если (!CharacterInterface || !ConstraintInterface)
211   Завершает вызов без значения
214 Объявляет — UChaosMoverSimulation* ChaosMoverSim = Cast<UChaosMoverSimulation>(Context.Simulation);
215 Если (!ChaosMoverSim)
217   Завершает вызов без значения
220 Объявляет — Chaos::FCharacterGroundConstraintHandle* CharacterGroundConstraintHandle = ChaosMoverSim->GetCharacterGroundConstraintHandle();
221 Если (!CharacterGroundConstraintHandle)
223   Завершает вызов без значения
226 Если (!ConstraintInterface->ShouldEnableConstraint())
229   Завершает вызов без значения
232 Вызывает ChaosMoverSim->EnableCharacterGroundConstraint()
234 Объявляет — Chaos::FCharacterGroundConstraintSettings& Settings = CharacterGroundConstraintHandle->GetSettings_Mutable();
235 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = ChaosMoverSim->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
236 Если (SimInputs)
238   Вызывает ConstraintInterface->UpdateConstraintSettings(Settings)
239   Записывает в Settings.VerticalAxis значение SimInputs->UpDir
240   Записывает в Settings.TargetHeight значение CharacterInterface->GetTargetHeight()
242   Если (ChaosMoverSim->IsNonResimSimProxy())
244     Записывает в Settings.RadialForceLimit значение 0.0f
245     Записывает в Settings.FrictionForceLimit значение 0.0f
246     Записывает в Settings.TwistTorqueLimit значение 0.0f
247     Записывает в Settings.SwingTorqueLimit значение 0.0f
252 Объявляет — FVector TargetDeltaPosition = FVector::ZeroVector;
253 Объявляет — float TargetDeltaFacing = 0.0f;
254 Если (Chaos::FPBDRigidParticleHandle* ParticleHandle = ChaosMoverSim->GetControlledParticle())
256   Объявляет — FMoverDefaultSyncState* PostSimDefaultSyncState = Context.OutputData.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>();
257   Вызывает check(PostSimDefaultSyncState)
259   Записывает в TargetDeltaPosition значение PostSimDefaultSyncState->GetLocation_WorldSpace() - ParticleHandle->GetX()
261   Объявляет — FQuat TgtQuat = PostSimDefaultSyncState->GetOrientation_WorldSpace().Quaternion();
262   Вызывает TgtQuat.EnforceShortestArcWith(ParticleHandle->GetR())
263   Объявляет — const FQuat QuatRotation = TgtQuat * ParticleHandle->GetR().Inverse();
264   Объявляет — const FVector AngularDisplacement = QuatRotation.ToRotationVector();
266   Объявляет — FVector UpDir = FVector::UpVector;
267   Если (SimInputs)
269     Записывает в UpDir значение SimInputs->UpDir
271   Записывает в TargetDeltaFacing значение AngularDisplacement.Dot(UpDir)
274 Объявляет — UMoverBlackboard* Blackboard = ChaosMoverSim->GetBlackboard_Mutable();
275 Вызывает check(Blackboard)
276 Объявляет — FFloorCheckResult FloorResult;
277 Объявляет — const bool bFoundFloorResult = Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult);
279 Если (bFoundFloorResult && FloorResult.bBlockingHit)
281   Объявляет — Chaos::FGeometryParticleHandle* GroundParticle = nullptr;
282   Если (Chaos::FPhysicsObjectHandle GroundPhysicsObject = FloorResult.HitResult.PhysicsObject)
284     Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
285     Если (!ReadInterface.AreAllDisabled({ GroundPhysicsObject }))
287       Записывает в GroundParticle значение ReadInterface.GetParticle(GroundPhysicsObject)
288       Если (ReadInterface.AreAllSleeping({ GroundPhysicsObject }))
290         Объявляет — Chaos::FWritePhysicsObjectInterface_Internal WriteInterface = Chaos::FPhysicsObjectInternalInterface::GetWrite();
291         Вызывает WriteInterface.WakeUp({ GroundPhysicsObject })
295   Вызывает CharacterGroundConstraintHandle->SetGroundParticle(GroundParticle)
297   Объявляет — float WalkableSlopeCosine = CharacterGroundConstraintHandle->GetSettings().CosMaxWalkableSlopeAngle;
298   Если (const TStrongObjectPtr<UPrimitiveComponent> PrimComp = FloorResult.HitResult.Component.Pin())
300     Объявляет — const FWalkableSlopeOverride& SlopeOverride = PrimComp->GetWalkableSlopeOverride();
301     Записывает в WalkableSlopeCosine значение SlopeOverride.ModifyWalkableFloorZ(WalkableSlopeCosine)
303   Если (!FloorResult.bWalkableFloor)
305     Записывает в WalkableSlopeCosine значение 2.0f
308   Вызывает CharacterGroundConstraintHandle->SetData({ FloorResult.HitResult.ImpactNormal, TargetDeltaPosition, TargetDeltaFacing, FloorResult.FloorDist, WalkableSlopeCosine })
316 Иначе
318   Вызывает CharacterGroundConstraintHandle->SetGroundParticle(nullptr)
319   Вызывает CharacterGroundConstraintHandle->SetData({ CharacterGroundConstraintHandle->GetSettings().VerticalAxis, Chaos::FVec3::ZeroVector, 0.0, 1.0e10, 0.5f })
```

<a id="sym-222858"></a>

## UE::ChaosMover::ProcessCharacterInputs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.h, строка 18 · prototype

```
void UE::ChaosMover::ProcessCharacterInputs(FChaosMoverPreSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222853)

Комментарий исходника

```
Processes character movement inputs for the current tick: coerces invalid input to a
zero directional intent, consumes any pending mode-transition request by queuing it on
the simulation, and applies or removes per-mode speed/acceleration overrides.
No-ops if the Simulation pointer in Context cannot be cast to UChaosMoverSimulation.
```

<a id="sym-222859"></a>

## UE::ChaosMover::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.h, строка 25 · prototype

```
void UE::ChaosMover::UpdateCurrentFloor(FChaosMoverPreSimContext & Context,IChaosCharacterMovementModeInterface & CharacterInterface)
```

[Разбор связанной реализации](symbols-0223.md#sym-222854)

Комментарий исходника

```
Conditionally runs the character floor sweep and stores the result in the blackboard.
Runs unconditionally when bEnablePreSimGroundCheck is set, or on the first frame of
resimulation (the blackboard is invalidated on rollback so the result must be refreshed).
```

<a id="sym-222860"></a>

## UE::ChaosMover::ReconcileParticleVelocity

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.h, строка 33 · prototype

```
void UE::ChaosMover::ReconcileParticleVelocity(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface)
```

[Разбор связанной реализации](symbols-0223.md#sym-222855)

Комментарий исходника

```
Reconciles particle velocity with game-side sync state. Drives the particle from the
sync state in normal simulation; reads back from the particle for non-resim sim proxies.
CharacterInterface may be null -- null is treated as "no upright opinion": linear velocity
is still applied, angular velocity is left to physics and reflected back into sync state.
```

<a id="sym-222861"></a>

## UE::ChaosMover::ApplyGroundAndWaterResults

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.h, строка 40 · prototype

```
void UE::ChaosMover::ApplyGroundAndWaterResults(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface)
```

[Разбор связанной реализации](symbols-0223.md#sym-222856)

Комментарий исходника

```
Propagates floor and water sensing results into output data and assigns the movement
base on the sync state when in a ground mode with a blocking floor hit.
No-ops if CharacterInterface is null.
```

<a id="sym-222862"></a>

## UE::ChaosMover::ConfigureCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/ChaosCharacterSimUtils.h, строка 47 · prototype

```
void UE::ChaosMover::ConfigureCharacterGroundConstraint(FChaosMoverPostSimContext & Context,IChaosCharacterMovementModeInterface * CharacterInterface,IChaosCharacterConstraintMovementModeInterface * ConstraintInterface)
```

[Разбор связанной реализации](symbols-0223.md#sym-222857)

Комментарий исходника

```
Configures the character ground constraint for the next physics tick, using the sync
state and floor result to compute target position and facing deltas.
No-ops if either interface pointer is null or ShouldEnableConstraint returns false.
```

<a id="sym-222863"></a>

## FChaosCharacterApplyVelocityEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 11 · function

```
bool FChaosCharacterApplyVelocityEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 11–67

```
13 Вызывает check(ApplyEffectParams.StartState)
14 Объявляет — const FMoverDefaultSyncState* CurrentSyncState = ApplyEffectParams.StartState->SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
15 Если (!CurrentSyncState)
17   Возвращает false
20 Объявляет — const UChaosMoverSimulation* Simulation = Cast<UChaosMoverSimulation>(ApplyEffectParams.Simulation);
21 Если (!Simulation)
23   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on ChaosCharacterApplyVelocityEffect")
24   Возвращает false
27 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
28 Если (!SimInputs)
30   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosCharacterApplyVelocityEffect requires FChaosMoverSimulationDefaultInputs")
31   Возвращает false
36 Объявляет — FVector Position = CurrentSyncState->GetLocation_WorldSpace();
37 Объявляет — FRotator Orientation = CurrentSyncState->GetOrientation_WorldSpace();
39 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
41 Объявляет — FVector Velocity = CurrentSyncState->GetVelocity_WorldSpace();
42 Выбор ветви — switch (Mode)
44   Ветка EChaosMoverVelocityEffectMode::Impulse
46     Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
47     Объявляет — float Mass = ReadInterface.GetMass({ SimInputs->PhysicsObject });
48     Если (Mass > UE_SMALL_NUMBER)
50       Обновляет Velocity операцией += с (1.0f / Mass) * VelocityOrImpulseToApply
53     Выходит из ближайшего цикла или switch — break;
54   Ветка EChaosMoverVelocityEffectMode::AdditiveVelocity
55     Обновляет Velocity операцией += с VelocityOrImpulseToApply
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EChaosMoverVelocityEffectMode::OverrideVelocity
58     Записывает в Velocity значение VelocityOrImpulseToApply
59     Выходит из ближайшего цикла или switch — break;
60   Ветка default
61     Выходит из ближайшего цикла или switch — break;
64 Вызывает OutputSyncState.SetTransforms_WorldSpace(Position, Orientation, Velocity, CurrentSyncState->GetAngularVelocityDegrees_WorldSpace())
66 Возвращает true
```

<a id="sym-222864"></a>

## FChaosCharacterApplyVelocityEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 69 · function

```
FInstantMovementEffect * FChaosCharacterApplyVelocityEffect::Clone() const
```

AST · строки 69–73

```
71 Объявляет — FChaosCharacterApplyVelocityEffect* CopyPtr = new FChaosCharacterApplyVelocityEffect(*this);
72 Возвращает CopyPtr
```

<a id="sym-222865"></a>

## FChaosCharacterApplyVelocityEffect::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 75 · function

```
void FChaosCharacterApplyVelocityEffect::NetSerialize(FArchive & Ar)
```

AST · строки 75–81

```
77 Вызывает Super::NetSerialize(Ar)
79 Операция — Ar << VelocityOrImpulseToApply
80 Операция — Ar << Mode
```

<a id="sym-222866"></a>

## FChaosCharacterApplyVelocityEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 83 · function

```
UScriptStruct * FChaosCharacterApplyVelocityEffect::GetScriptStruct() const
```

Возвращает результат FChaosCharacterApplyVelocityEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FChaosCharacterApplyVelocityEffect::StaticStruct()
```

<a id="sym-222867"></a>

## FChaosCharacterApplyVelocityEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 88 · function

```
FString FChaosCharacterApplyVelocityEffect::ToSimpleString() const
```

AST · строки 88–91

```
90 Возвращает FString::Printf(TEXT("ChaosCharacterApplyVelocityEffect VelocityOrImpulseToApply = %s, Mode = %s"), *VelocityOrImpulseToApply.ToString(), *StaticEnum<EChaosMoverVelocityEffectMode>()->GetValueAsString(Mode))
```

<a id="sym-222868"></a>

## FChaosCharacterApplyVelocityEffect::AddReferencedObjects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Effects/ChaosCharacterApplyVelocityEffect.cpp, строка 93 · function

```
void FChaosCharacterApplyVelocityEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-222869"></a>

## UChaosCharacterAirExecutor::OnModeRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 34 · function

```
void UChaosCharacterAirExecutor::OnModeRegistered(const FName ModeName)
```

AST · строки 34–65

```
36 Если (TargetHeightOverride.IsSet())
38   Записывает в TargetHeight значение TargetHeightOverride.GetValue()
40 Иначе
40   Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
42     Записывает в TargetHeight значение -CharacterOwner->GetMesh()->GetRelativeLocation().Z
45 Если (QueryRadiusOverride.IsSet())
47   Записывает в QueryRadius значение QueryRadiusOverride.GetValue()
49 Иначе
49   Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
51     Если (const UCapsuleComponent* CapsuleComp = CharacterOwner->GetCapsuleComponent())
53       Записывает в QueryRadius значение FMath::Max(CapsuleComp->GetScaledCapsuleRadius() - 5.0f, 0.0f)
57 Если (UMoverComponent* MoverComp = GetTypedOuter<UMoverComponent>())
59   Объявляет — TObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsPtr = MoverComp->FindSharedSettings<USharedChaosCharacterMovementSettings>();
60   Если (ensureMsgf(SharedSettingsPtr, TEXT("%s: Failed to find USharedChaosCharacterMovementSettings. Movement may not function properly."), *GetPathNameSafe(this)))
62     Записывает в SharedSettingsWeakPtr значение TWeakObjectPtr<const USharedChaosCharacterMovementSettings>(SharedSettingsPtr)
```

<a id="sym-222870"></a>

## UChaosCharacterAirExecutor::OnModeUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 67 · function

```
void UChaosCharacterAirExecutor::OnModeUnregistered()
```

AST · строки 67–72

```
69 Вызывает SharedSettingsWeakPtr.Reset()
70 Вызывает MaxSpeedOverride.Reset()
71 Вызывает AccelerationOverride.Reset()
```

<a id="sym-222871"></a>

## UChaosCharacterAirExecutor::ExecuteMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 78 · function

```
void UChaosCharacterAirExecutor::ExecuteMove_Async(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 78–137

```
80 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosCharacterAirExecutor_ExecuteMove)
82 Если (!Simulation)
84   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("UChaosCharacterAirExecutor (%s): No Simulation set. Check you have a Chaos Backend."), *GetName())
85   Завершает вызов без значения
88 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
89 Если (!DefaultSimInputs)
91   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("UChaosCharacterAirExecutor (%s): Requires FChaosMoverSimulationDefaultInputs."), *GetName())
92   Завершает вызов без значения
95 Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
96 Если (!StartingSyncState)
98   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("UChaosCharacterAirExecutor (%s): Requires FMoverDefaultSyncState in the sync state collection."), *GetName())
99   Завершает вызов без значения
102 Объявляет — const FProposedMove& ProposedMove = Params.ProposedMove;
103 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
105 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
107 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator( StartingSyncState->GetOrientation_WorldSpace(), ProposedMove.AngularVelocityDegrees, DeltaSeconds);
111 Объявляет — const FVector TargetVel = ProposedMove.LinearVelocity - DefaultSimInputs->PhysicsObjectGravity * FVector::UpVector * DeltaSeconds;
112 Объявляет — const FVector TargetPos = StartingSyncState->GetLocation_WorldSpace() + TargetVel * DeltaSeconds;
114 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
115 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
120 Объявляет — FVector TargetAngularVelocity = StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
121 Если (DeltaSeconds > UE_SMALL_NUMBER)
123   Объявляет — const FQuat InitialQuat = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
124   Объявляет — FQuat TgtQuat = TargetOrient.Quaternion();
125   Вызывает TgtQuat.EnforceShortestArcWith(InitialQuat)
126   Объявляет — const FQuat QuatRotation = TgtQuat * InitialQuat.Inverse();
127   Объявляет — const FVector AngularDisplacement = QuatRotation.ToRotationVector();
128   Записывает в TargetAngularVelocity значение FMath::RadiansToDegrees(AngularDisplacement / DeltaSeconds)
131 Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
132 Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPos, TargetOrient, TargetVel, TargetAngularVelocity)
```

<a id="sym-222872"></a>

## UChaosCharacterAirExecutor::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 143 · function

```
float UChaosCharacterAirExecutor::GetMaxWalkSlopeCosine() const
```

AST · строки 143–151

```
145 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
147   Возвращает SharedSettingsStrongPtr->GetMaxWalkableSlopeCosine()
150 Возвращает 0.707f
```

<a id="sym-222873"></a>

## UChaosCharacterAirExecutor::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 153 · function

```
float UChaosCharacterAirExecutor::GetMaxSpeed() const
```

AST · строки 153–167

```
155 Если (MaxSpeedOverride.IsSet())
157   Возвращает MaxSpeedOverride.GetValue()
160 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
162   Возвращает SharedSettingsStrongPtr->MaxSpeed
165 Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterAirExecutor (%ls): Unable to read MaxSpeed from shared settings.", *GetName())
166 Возвращает 0.0f
```

<a id="sym-222874"></a>

## UChaosCharacterAirExecutor::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 169 · function

```
void UChaosCharacterAirExecutor::OverrideMaxSpeed(float Value)
```

Выполняет присваивание MaxSpeedOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в MaxSpeedOverride значение Value
```

<a id="sym-222875"></a>

## UChaosCharacterAirExecutor::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 174 · function

```
void UChaosCharacterAirExecutor::ClearMaxSpeedOverride()
```

Передаёт управление MaxSpeedOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает MaxSpeedOverride.Reset()
```

<a id="sym-222876"></a>

## UChaosCharacterAirExecutor::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 179 · function

```
float UChaosCharacterAirExecutor::GetAcceleration() const
```

AST · строки 179–193

```
181 Если (AccelerationOverride.IsSet())
183   Возвращает AccelerationOverride.GetValue()
186 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
188   Возвращает SharedSettingsStrongPtr->Acceleration
191 Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterAirExecutor (%ls): Unable to read Acceleration from shared settings.", *GetName())
192 Возвращает 0.0f
```

<a id="sym-222877"></a>

## UChaosCharacterAirExecutor::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 195 · function

```
void UChaosCharacterAirExecutor::OverrideAcceleration(float Value)
```

Выполняет присваивание AccelerationOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в AccelerationOverride значение Value
```

<a id="sym-222878"></a>

## UChaosCharacterAirExecutor::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 200 · function

```
void UChaosCharacterAirExecutor::ClearAccelerationOverride()
```

Передаёт управление AccelerationOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает AccelerationOverride.Reset()
```

<a id="sym-222879"></a>

## UChaosCharacterAirExecutor::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 205 · function

```
void UChaosCharacterAirExecutor::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

AST · строки 205–258

```
207 Вызывает check(Simulation)
209 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
210 Если (!SimBlackboard)
212   Завершает вызов без значения
215 Объявляет — bool bFloorCheckSucceeded = false;
217 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
219   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
220   Если (const Chaos::FPBDRigidParticleHandle* UpdatedParticle = ReadInterface.GetRigidParticle(SimInputs->PhysicsObject))
222     Объявляет — FFloorCheckResult FloorResult;
223     Объявляет — FWaterCheckResult WaterResult;
225     Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
226     Объявляет — const FVector VelocityWithGravity = UpdatedParticle->GetV() + UMovementUtils::ComputeVelocityFromGravity(SimInputs->Gravity, DeltaSeconds);
228     Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = SimInputs->CollisionResponseParams, .QueryParams = SimInputs->CollisionQueryParams, .Location = UpdatedParticle->GetX(), .DeltaPos = VelocityWithGravity * DeltaSeconds, .UpDir = SimInputs->UpDir, .World = SimInputs->World, .QueryDistance = 1.5f * GetTargetHeight(), .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(SimInputs->PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = SimInputs->CollisionChannel };
242     Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, FloorResult, WaterResult)
244     Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
245     Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
246     Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, UE::ChaosMover::FGroundDynamicsInfo(FloorResult))
248     Записывает в bFloorCheckSucceeded значение true
252 Если (!bFloorCheckSucceeded)
254   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
255   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
256   Вызывает SimBlackboard->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222880"></a>

## UChaosCharacterAirExecutor::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 264 · function

```
void UChaosCharacterAirExecutor::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

AST · строки 264–276

```
268 Записывает в ConstraintSettings.RadialForceLimit значение 0.0f
269 Записывает в ConstraintSettings.TwistTorqueLimit значение 0.0f
270 Записывает в ConstraintSettings.SwingTorqueLimit значение FUnitConversion::Convert(SwingTorqueLimit, EUnit::NewtonMeters, EUnit::KilogramCentimetersSquaredPerSecondSquared)
271 Записывает в ConstraintSettings.TargetHeight значение TargetHeight
272 Записывает в ConstraintSettings.FrictionForceLimit значение 0.0f
273 Записывает в ConstraintSettings.DampingFactor значение 0.0f
274 Записывает в ConstraintSettings.MotionTargetMassBias значение 0.0f
275 Записывает в ConstraintSettings.RadialForceMotionTargetScaling значение 0.0f
```

<a id="sym-222881"></a>

## UChaosCharacterAirExecutor::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 282 · function

```
void UChaosCharacterAirExecutor::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

AST · строки 282–286

```
284 Вызывает UE::ChaosMover::ProcessCharacterInputs(Context)
285 Вызывает UE::ChaosMover::UpdateCurrentFloor(Context, *this)
```

<a id="sym-222882"></a>

## UChaosCharacterAirExecutor::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterAirExecutor.cpp, строка 292 · function

```
void UChaosCharacterAirExecutor::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

AST · строки 292–298

```
294 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosCharacterAirExecutor_PostSimulationTick)
295 Вызывает UE::ChaosMover::ReconcileParticleVelocity(Context, this)
296 Вызывает UE::ChaosMover::ApplyGroundAndWaterResults(Context, this)
297 Вызывает UE::ChaosMover::ConfigureCharacterGroundConstraint(Context, this, this)
```

<a id="sym-222883"></a>

## UChaosCharacterWalkingExecutor::OnModeRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 28 · function

```
void UChaosCharacterWalkingExecutor::OnModeRegistered(const FName ModeName)
```

AST · строки 28–59

```
30 Если (TargetHeightOverride.IsSet())
32   Записывает в TargetHeight значение TargetHeightOverride.GetValue()
34 Иначе
34   Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
36     Записывает в TargetHeight значение -CharacterOwner->GetMesh()->GetRelativeLocation().Z
39 Если (QueryRadiusOverride.IsSet())
41   Записывает в QueryRadius значение QueryRadiusOverride.GetValue()
43 Иначе
43   Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
45     Если (const UCapsuleComponent* CapsuleComp = CharacterOwner->GetCapsuleComponent())
47       Записывает в QueryRadius значение FMath::Max(CapsuleComp->GetScaledCapsuleRadius() - 5.0f, 0.0f)
51 Если (UMoverComponent* MoverComp = GetTypedOuter<UMoverComponent>())
53   Объявляет — TObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsPtr = MoverComp->FindSharedSettings<USharedChaosCharacterMovementSettings>();
54   Если (ensureMsgf(SharedSettingsPtr, TEXT("%s: Failed to find USharedChaosCharacterMovementSettings. Movement may not function properly."), *GetPathNameSafe(this)))
56     Записывает в SharedSettingsWeakPtr значение TWeakObjectPtr<const USharedChaosCharacterMovementSettings>(SharedSettingsPtr)
```

<a id="sym-222884"></a>

## UChaosCharacterWalkingExecutor::OnModeUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 61 · function

```
void UChaosCharacterWalkingExecutor::OnModeUnregistered()
```

AST · строки 61–66

```
63 Вызывает SharedSettingsWeakPtr.Reset()
64 Вызывает MaxSpeedOverride.Reset()
65 Вызывает AccelerationOverride.Reset()
```

<a id="sym-222885"></a>

## UChaosCharacterWalkingExecutor::ExecuteMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 68 · function

```
void UChaosCharacterWalkingExecutor::ExecuteMove_Async(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 68–208

```
70 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosCharacterWalkingExecutor_ExecuteMove)
72 Если (!Simulation)
74   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): No Simulation set. Check you have a Chaos Backend.", *GetName())
75   Завершает вызов без значения
78 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
79 Объявляет — const FCharacterDefaultInputs* CharacterInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
80 Если (!DefaultSimInputs || !CharacterInputs)
82   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): Requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs.", *GetName())
83   Завершает вызов без значения
86 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
87 Если (!SharedSettingsStrongPtr)
89   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): Unable to read from shared settings (USharedChaosCharacterMovementSettings).", *GetName())
90   Завершает вызов без значения
92 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
93 Вызывает check(SharedSettings)
95 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
96 Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
97 Если (!StartingSyncState)
99   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): Requires FMoverDefaultSyncState in the sync state collection.", *GetName())
100   Завершает вызов без значения
103 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
104 Записывает в OutputSyncState значение *StartingSyncState
106 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
107 Объявляет — const FVector UpDirection = DefaultSimInputs->UpDir;
108 Объявляет — FVector GroundNormal = UpDirection;
110 Объявляет — FFloorCheckResult FloorResult;
111 Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
112 Если (const UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard())
114   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult)
115   Вызывает SimBlackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
118 Если (FloorResult.IsWalkableFloor())
120   Записывает в GroundNormal значение FloorResult.HitResult.ImpactNormal
122   Объявляет — FVector TargetPosition = StartingSyncState->GetLocation_WorldSpace();
125   Объявляет — const FVector PhysicsObjectGravityVelocity = DefaultSimInputs->PhysicsObjectGravity * FVector::UpVector * DeltaSeconds;
127   Объявляет — const FVector ProjectedVelocity = StartingSyncState->GetVelocity_WorldSpace() + DefaultSimInputs->Gravity * DeltaSeconds;
128   Объявляет — FVector TargetVelocity = ProjectedVelocity - PhysicsObjectGravityVelocity;
130   Объявляет — constexpr float ParallelCosThreshold = 0.999f;
131   Объявляет — const bool bNonVerticalVelocity = !FVector::Parallel(TargetVelocity.GetSafeNormal(), UpDirection, ParallelCosThreshold);
132   Объявляет — const bool bUseProposedMove = bNonVerticalVelocity || ProposedMove.bHasDirIntent;
133   Объявляет — bool bNormalVelocityIntent = false;
135   Если (bUseProposedMove)
137     Объявляет — const FVector ProposedMovePlaneVelocity = ProposedMove.LinearVelocity - ProposedMove.LinearVelocity.ProjectOnToNormal(GroundNormal);
139     Объявляет — FVector ProposedNormalVelocity = ProposedMove.LinearVelocity - ProposedMovePlaneVelocity;
140     Если (ProposedNormalVelocity.SizeSquared() > UE_KINDA_SMALL_NUMBER)
142       Обновляет TargetVelocity операцией += с ProposedNormalVelocity - TargetVelocity.ProjectOnToNormal(GroundNormal)
143       Записывает в bNormalVelocityIntent значение true
146     Обновляет TargetPosition операцией += с ProposedMovePlaneVelocity * DeltaSeconds
149   Объявляет — FVector ProjectedGroundVelocity = GroundDynamicsInfo.LinearVelocity;
150   Если (GroundDynamicsInfo.bIsGravityEnabled)
152     Обновляет ProjectedGroundVelocity операцией += с PhysicsObjectGravityVelocity
155   Объявляет — const FVector ProjectedRelativeVelocity = TargetVelocity - ProjectedGroundVelocity;
156   Объявляет — const float ProjectedRelativeNormalVelocity = FloorResult.HitResult.ImpactNormal.Dot(TargetVelocity - ProjectedGroundVelocity);
157   Объявляет — const float ProjectedRelativeVerticalVelocity = GroundNormal.Dot(TargetVelocity - ProjectedGroundVelocity);
158   Объявляет — const float VerticalVelocityLimit = bNormalVelocityIntent ? 2.0f / DeltaSeconds : FMath::Abs(GroundNormal.Dot(DefaultSimInputs->Gravity) * DeltaSeconds);
160   Объявляет — bool bIsLiftingOffSurface = false;
161   Если ((ProjectedRelativeNormalVelocity > VerticalVelocityLimit) && GroundDynamicsInfo.bIsMoving && (ProjectedRelativeVerticalVelocity > VerticalVelocityLimit))
163     Записывает в bIsLiftingOffSurface значение true
166   Объявляет — const float InitialHeightAboveFloor = FloorResult.FloorDist - GetTargetHeight();
167   Объявляет — const float EndHeightAboveFloor = InitialHeightAboveFloor + ProjectedRelativeVerticalVelocity * DeltaSeconds;
168   Объявляет — const bool bIsSteppingDown = InitialHeightAboveFloor > UE_KINDA_SMALL_NUMBER;
169   Объявляет — const bool bIsWithinReach = EndHeightAboveFloor <= SharedSettings->MaxStepHeight;
170   Объявляет — const bool bIsSupported = bIsWithinReach && !bIsLiftingOffSurface;
171   Объявляет — const bool bNeedsVerticalVelocityToTarget = bIsSupported && bIsSteppingDown && (EndHeightAboveFloor > 0.0f) && !bIsLiftingOffSurface;
172   Если (bNeedsVerticalVelocityToTarget)
174     Обновляет TargetVelocity операцией -= с FractionalDownwardVelocityToTarget * (EndHeightAboveFloor / DeltaSeconds) * UpDirection
177   Если (!GroundDynamicsInfo.bIsMoving)
179     Обновляет TargetPosition операцией -= с UpDirection * InitialHeightAboveFloor
182   Объявляет — const FRotator TargetOrientation = UMovementUtils::ApplyAngularVelocityToRotator(StartingSyncState->GetOrientation_WorldSpace(), ProposedMove.AngularVelocityDegrees, DeltaSeconds);
183   Объявляет — FVector TargetAngularVelocity = StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
185   Если (ShouldCharacterRemainUpright() && bShouldApplyAngularVelocityToTarget)
187     Если (DeltaSeconds > UE_SMALL_NUMBER)
189       Объявляет — const FQuat InitialQuat = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
190       Объявляет — FQuat TgtQuat = TargetOrientation.Quaternion();
191       Вызывает TgtQuat.EnforceShortestArcWith(InitialQuat)
192       Объявляет — const FQuat QuatRotation = TgtQuat * InitialQuat.Inverse();
193       Объявляет — const FVector AngularDisplacement = QuatRotation.ToRotationVector();
194       Записывает в TargetAngularVelocity значение FMath::RadiansToDegrees(AngularDisplacement / DeltaSeconds)
198   Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
199   Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPosition, TargetOrientation, TargetVelocity, TargetAngularVelocity)
206 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
207 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
```

<a id="sym-222886"></a>

## UChaosCharacterWalkingExecutor::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 214 · function

```
float UChaosCharacterWalkingExecutor::GetMaxWalkSlopeCosine() const
```

AST · строки 214–222

```
216 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
218   Возвращает SharedSettingsStrongPtr->GetMaxWalkableSlopeCosine()
221 Возвращает 0.707f
```

<a id="sym-222887"></a>

## UChaosCharacterWalkingExecutor::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 224 · function

```
float UChaosCharacterWalkingExecutor::GetMaxSpeed() const
```

AST · строки 224–238

```
226 Если (MaxSpeedOverride.IsSet())
228   Возвращает MaxSpeedOverride.GetValue()
231 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
233   Возвращает SharedSettingsStrongPtr->MaxSpeed
236 Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): Unable to read MaxSpeed from shared settings.", *GetName())
237 Возвращает 0.0f
```

<a id="sym-222888"></a>

## UChaosCharacterWalkingExecutor::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 240 · function

```
void UChaosCharacterWalkingExecutor::OverrideMaxSpeed(float Value)
```

Выполняет присваивание MaxSpeedOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в MaxSpeedOverride значение Value
```

<a id="sym-222889"></a>

## UChaosCharacterWalkingExecutor::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 245 · function

```
void UChaosCharacterWalkingExecutor::ClearMaxSpeedOverride()
```

Передаёт управление MaxSpeedOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает MaxSpeedOverride.Reset()
```

<a id="sym-222890"></a>

## UChaosCharacterWalkingExecutor::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 250 · function

```
float UChaosCharacterWalkingExecutor::GetAcceleration() const
```

AST · строки 250–264

```
252 Если (AccelerationOverride.IsSet())
254   Возвращает AccelerationOverride.GetValue()
257 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
259   Возвращает SharedSettingsStrongPtr->Acceleration
262 Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterWalkingExecutor (%ls): Unable to read Acceleration from shared settings.", *GetName())
263 Возвращает 0.0f
```

<a id="sym-222891"></a>

## UChaosCharacterWalkingExecutor::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 266 · function

```
void UChaosCharacterWalkingExecutor::OverrideAcceleration(float Value)
```

Выполняет присваивание AccelerationOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в AccelerationOverride значение Value
```

<a id="sym-222892"></a>

## UChaosCharacterWalkingExecutor::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 271 · function

```
void UChaosCharacterWalkingExecutor::ClearAccelerationOverride()
```

Передаёт управление AccelerationOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает AccelerationOverride.Reset()
```

<a id="sym-222893"></a>

## UChaosCharacterWalkingExecutor::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 276 · function

```
void UChaosCharacterWalkingExecutor::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

AST · строки 276–329

```
278 Вызывает check(Simulation)
280 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
281 Если (!SimBlackboard)
283   Завершает вызов без значения
286 Объявляет — bool bFloorCheckSucceeded = false;
288 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
290   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
291   Если (const Chaos::FPBDRigidParticleHandle* UpdatedParticle = ReadInterface.GetRigidParticle(SimInputs->PhysicsObject))
293     Объявляет — FFloorCheckResult FloorResult;
294     Объявляет — FWaterCheckResult WaterResult;
296     Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
297     Объявляет — const FVector VelocityWithGravity = UpdatedParticle->GetV() + UMovementUtils::ComputeVelocityFromGravity(SimInputs->Gravity, DeltaSeconds);
299     Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = SimInputs->CollisionResponseParams, .QueryParams = SimInputs->CollisionQueryParams, .Location = UpdatedParticle->GetX(), .DeltaPos = VelocityWithGravity * DeltaSeconds, .UpDir = SimInputs->UpDir, .World = SimInputs->World, .QueryDistance = 1.5f * GetTargetHeight(), .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(SimInputs->PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = SimInputs->CollisionChannel };
313     Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, FloorResult, WaterResult)
315     Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
316     Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
317     Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, UE::ChaosMover::FGroundDynamicsInfo(FloorResult))
319     Записывает в bFloorCheckSucceeded значение true
323 Если (!bFloorCheckSucceeded)
325   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
326   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
327   Вызывает SimBlackboard->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222894"></a>

## UChaosCharacterWalkingExecutor::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 335 · function

```
void UChaosCharacterWalkingExecutor::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

AST · строки 335–345

```
337 Записывает в ConstraintSettings.RadialForceLimit значение FUnitConversion::Convert(RadialForceLimit, EUnit::Newtons, EUnit::KilogramCentimetersPerSecondSquared)
338 Записывает в ConstraintSettings.TwistTorqueLimit значение FUnitConversion::Convert(TwistTorqueLimit, EUnit::NewtonMeters, EUnit::KilogramCentimetersSquaredPerSecondSquared)
339 Записывает в ConstraintSettings.SwingTorqueLimit значение FUnitConversion::Convert(SwingTorqueLimit, EUnit::NewtonMeters, EUnit::KilogramCentimetersSquaredPerSecondSquared)
340 Записывает в ConstraintSettings.TargetHeight значение TargetHeight
341 Записывает в ConstraintSettings.FrictionForceLimit значение FUnitConversion::Convert(FrictionForceLimit, EUnit::Newtons, EUnit::KilogramCentimetersPerSecondSquared)
342 Записывает в ConstraintSettings.DampingFactor значение GroundDamping
343 Записывает в ConstraintSettings.MotionTargetMassBias значение FractionalGroundReaction
344 Записывает в ConstraintSettings.RadialForceMotionTargetScaling значение FractionalRadialForceLimitScaling
```

<a id="sym-222895"></a>

## UChaosCharacterWalkingExecutor::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 351 · function

```
void UChaosCharacterWalkingExecutor::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

AST · строки 351–355

```
353 Вызывает UE::ChaosMover::ProcessCharacterInputs(Context)
354 Вызывает UE::ChaosMover::UpdateCurrentFloor(Context, *this)
```

<a id="sym-222896"></a>

## UChaosCharacterWalkingExecutor::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Executors/ChaosCharacterWalkingExecutor.cpp, строка 361 · function

```
void UChaosCharacterWalkingExecutor::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

AST · строки 361–367

```
363 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosCharacterWalkingExecutor_PostSimulationTick)
364 Вызывает UE::ChaosMover::ReconcileParticleVelocity(Context, this)
365 Вызывает UE::ChaosMover::ApplyGroundAndWaterResults(Context, this)
366 Вызывает UE::ChaosMover::ConfigureCharacterGroundConstraint(Context, this, this)
```

<a id="sym-222897"></a>

## UChaosCharacterMovementMode::UChaosCharacterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 24 · function

```
UChaosCharacterMovementMode::UChaosCharacterMovementMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–28

```
25 Инициализирует — : Super(ObjectInitializer)
27 Вызывает SharedSettingsClasses.Add(USharedChaosCharacterMovementSettings::StaticClass())
```

<a id="sym-222898"></a>

## UChaosCharacterMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 30 · function

```
void UChaosCharacterMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 30–53

```
32 Вызывает Super::OnRegistered(ModeName, SimContext)
34 Если (TargetHeightOverride.IsSet())
36   Записывает в TargetHeight значение TargetHeightOverride.GetValue()
38 Иначе
38   Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
40     Записывает в TargetHeight значение -CharacterOwner->GetMesh()->GetRelativeLocation().Z
43 Если (QueryRadiusOverride.IsSet())
45   Записывает в QueryRadius значение QueryRadiusOverride.GetValue()
48 Объявляет — TObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsPtr = GetMoverComponent()->FindSharedSettings<USharedChaosCharacterMovementSettings>();
49 Если (ensureMsgf(SharedSettingsPtr, TEXT("Failed to find instance of USharedChaosCharacterMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this)))
51   Записывает в SharedSettingsWeakPtr значение TWeakObjectPtr<const USharedChaosCharacterMovementSettings>(SharedSettingsPtr)
```

<a id="sym-222899"></a>

## UChaosCharacterMovementMode::SetTargetHeightOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 55 · function

```
void UChaosCharacterMovementMode::SetTargetHeightOverride(float InTargetHeight)
```

AST · строки 55–59

```
57 Записывает в TargetHeightOverride значение InTargetHeight
58 Записывает в TargetHeight значение InTargetHeight
```

<a id="sym-222900"></a>

## UChaosCharacterMovementMode::ClearTargetHeightOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 61 · function

```
void UChaosCharacterMovementMode::ClearTargetHeightOverride()
```

AST · строки 61–73

```
63 Вызывает TargetHeightOverride.Reset()
65 Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
67   Записывает в TargetHeight значение -CharacterOwner->GetMesh()->GetRelativeLocation().Z
69 Иначе
71   Записывает в TargetHeight значение GetDefault<UChaosCharacterMovementMode>(GetClass())->TargetHeight
```

<a id="sym-222901"></a>

## UChaosCharacterMovementMode::SetQueryRadiusOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 75 · function

```
void UChaosCharacterMovementMode::SetQueryRadiusOverride(float InQueryRadius)
```

AST · строки 75–79

```
77 Записывает в QueryRadiusOverride значение InQueryRadius
78 Записывает в QueryRadius значение InQueryRadius
```

<a id="sym-222902"></a>

## UChaosCharacterMovementMode::ClearQueryRadiusOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 81 · function

```
void UChaosCharacterMovementMode::ClearQueryRadiusOverride()
```

AST · строки 81–95

```
83 Вызывает QueryRadiusOverride.Reset()
85 Если (const ACharacter* CharacterOwner = GetTypedOuter<ACharacter>())
87   Если (UCapsuleComponent* CapsuleComp = CharacterOwner->GetCapsuleComponent())
89     Записывает в QueryRadius значение FMath::Max(CapsuleComp->GetScaledCapsuleRadius() - 5.0f, 0.0f)
90     Завершает вызов без значения
94 Записывает в QueryRadius значение GetDefault<UChaosCharacterMovementMode>(GetClass())->QueryRadius
```

<a id="sym-222903"></a>

## UChaosCharacterMovementMode::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 97 · function

```
void UChaosCharacterMovementMode::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

AST · строки 97–101

```
99 Вызывает UE::ChaosMover::ProcessCharacterInputs(Context)
100 Вызывает UE::ChaosMover::UpdateCurrentFloor(Context, *this)
```

<a id="sym-222904"></a>

## UChaosCharacterMovementMode::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 103 · function

```
void UChaosCharacterMovementMode::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

AST · строки 103–109

```
105 Вызывает check(Simulation)
106 Вызывает UE::ChaosMover::ReconcileParticleVelocity(Context, this)
107 Вызывает UE::ChaosMover::ApplyGroundAndWaterResults(Context, this)
108 Вызывает UE::ChaosMover::ConfigureCharacterGroundConstraint(Context, this, this)
```

<a id="sym-222905"></a>

## UChaosCharacterMovementMode::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 111 · function

```
void UChaosCharacterMovementMode::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

AST · строки 111–117

```
113 Записывает в ConstraintSettings.RadialForceLimit значение FUnitConversion::Convert(RadialForceLimit, EUnit::Newtons, EUnit::KilogramCentimetersPerSecondSquared)
114 Записывает в ConstraintSettings.TwistTorqueLimit значение FUnitConversion::Convert(TwistTorqueLimit, EUnit::NewtonMeters, EUnit::KilogramCentimetersSquaredPerSecondSquared)
115 Записывает в ConstraintSettings.SwingTorqueLimit значение FUnitConversion::Convert(SwingTorqueLimit, EUnit::NewtonMeters, EUnit::KilogramCentimetersSquaredPerSecondSquared)
116 Записывает в ConstraintSettings.TargetHeight значение TargetHeight
```

<a id="sym-222906"></a>

## UChaosCharacterMovementMode::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 119 · function

```
float UChaosCharacterMovementMode::GetMaxWalkSlopeCosine() const
```

AST · строки 119–127

```
121 Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
123   Возвращает SharedSettingsStrongPtr->GetMaxWalkableSlopeCosine()
126 Возвращает 0.707f
```

<a id="sym-222907"></a>

## UChaosCharacterMovementMode::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 129 · function

```
float UChaosCharacterMovementMode::GetMaxSpeed() const
```

AST · строки 129–142

```
131 Если (MaxSpeedOverride.IsSet())
133   Возвращает MaxSpeedOverride.GetValue()
135 Иначе
135   Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
137     Возвращает SharedSettingsStrongPtr->MaxSpeed
140 Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid max speed on ChaosCharacterMoverComponent")
141 Возвращает 0.0f
```

<a id="sym-222908"></a>

## UChaosCharacterMovementMode::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 144 · function

```
void UChaosCharacterMovementMode::OverrideMaxSpeed(float Value)
```

Выполняет присваивание MaxSpeedOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в MaxSpeedOverride значение Value
```

<a id="sym-222909"></a>

## UChaosCharacterMovementMode::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 149 · function

```
void UChaosCharacterMovementMode::ClearMaxSpeedOverride()
```

Передаёт управление MaxSpeedOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает MaxSpeedOverride.Reset()
```

<a id="sym-222910"></a>

## UChaosCharacterMovementMode::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 154 · function

```
float UChaosCharacterMovementMode::GetAcceleration() const
```

AST · строки 154–167

```
156 Если (AccelerationOverride.IsSet())
158   Возвращает AccelerationOverride.GetValue()
160 Иначе
160   Если (TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin())
162     Возвращает SharedSettingsStrongPtr->Acceleration
165 Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid acceleration on ChaosCharacterMoverComponent")
166 Возвращает 0.0f
```

<a id="sym-222911"></a>

## UChaosCharacterMovementMode::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 169 · function

```
void UChaosCharacterMovementMode::OverrideAcceleration(float Value)
```

Выполняет присваивание AccelerationOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в AccelerationOverride значение Value
```

<a id="sym-222912"></a>

## UChaosCharacterMovementMode::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 174 · function

```
void UChaosCharacterMovementMode::ClearAccelerationOverride()
```

Передаёт управление AccelerationOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает AccelerationOverride.Reset()
```

<a id="sym-222913"></a>

## UChaosCharacterMovementMode::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 179 · function

```
void UChaosCharacterMovementMode::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier) const
```

AST · строки 179–234

```
181 Вызывает Super::ModifyContacts(TimeStep, InputData, OutputData, Modifier)
183 Если (FrictionOverrideMode == ECharacterMoverFrictionOverrideMode::DoNotOverride)
185   Завершает вызов без значения
188 Вызывает check(Simulation)
191 Объявляет — Chaos::FGeometryParticleHandle* UpdatedParticle = nullptr;
192 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
193 Если (SimInputs)
195   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
196   Записывает в UpdatedParticle значение ReadInterface.GetParticle(SimInputs->PhysicsObject)
199 Если (!UpdatedParticle)
201   Завершает вызов без значения
204 Перебор — for (Chaos::FContactPairModifier& PairModifier : Modifier.GetContacts(UpdatedParticle))
206   Объявляет — bool bOverrideToZero = false;
208   Выбор ветви — switch (FrictionOverrideMode)
210     Ветка ECharacterMoverFrictionOverrideMode::AlwaysOverrideToZero
211       Записывает в bOverrideToZero значение true
212       Выходит из ближайшего цикла или switch — break;
213     Ветка ECharacterMoverFrictionOverrideMode::OverrideToZeroWhenMoving
215       Объявляет — const FCharacterDefaultInputs* CharacterInputs = InputData.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
216       Если (CharacterInputs)
218         Объявляет — constexpr float MinInput = 0.1f;
219         Записывает в bOverrideToZero значение CharacterInputs->GetMoveInput().SizeSquared() > MinInput* MinInput
221       Выходит из ближайшего цикла или switch — break;
224     Ветка default
225       Выходит из ближайшего цикла или switch — break;
228   Если (bOverrideToZero)
230     Вызывает PairModifier.ModifyStaticFriction(0.0f)
231     Вызывает PairModifier.ModifyDynamicFriction(0.0f)
```

<a id="sym-222914"></a>

## UChaosCharacterMovementMode::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosCharacterMovementMode.cpp, строка 236 · function

```
void UChaosCharacterMovementMode::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

AST · строки 236–289

```
238 Вызывает check(Simulation)
240 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
241 Если (!SimBlackboard)
243   Завершает вызов без значения
246 Объявляет — bool bFloorCheckSucceeded = false;
248 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
250   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
251   Если (const Chaos::FPBDRigidParticleHandle* UpdatedParticle = ReadInterface.GetRigidParticle(SimInputs->PhysicsObject))
253     Объявляет — FFloorCheckResult FloorResult;
254     Объявляет — FWaterCheckResult WaterResult;
256     Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
257     Объявляет — const FVector VelocityWithGravity = UpdatedParticle->GetV() + UMovementUtils::ComputeVelocityFromGravity(SimInputs->Gravity, DeltaSeconds);
259     Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = SimInputs->CollisionResponseParams, .QueryParams = SimInputs->CollisionQueryParams, .Location = UpdatedParticle->GetX(), .DeltaPos = VelocityWithGravity * DeltaSeconds, .UpDir = SimInputs->UpDir, .World = SimInputs->World, .QueryDistance = 1.5f * GetTargetHeight(), .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(SimInputs->PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = SimInputs->CollisionChannel };
273     Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, FloorResult, WaterResult)
275     Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
276     Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
277     Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, UE::ChaosMover::FGroundDynamicsInfo(FloorResult))
279     Записывает в bFloorCheckSucceeded значение true
283 Если (!bFloorCheckSucceeded)
285   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
286   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
287   Вызывает SimBlackboard->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222915"></a>

## UChaosFallingMode::UChaosFallingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFallingMode.cpp, строка 20 · function

```
UChaosFallingMode::UChaosFallingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–44

```
21 Инициализирует — : Super(ObjectInitializer) , bCancelVerticalSpeedOnLanding(true) , AirControlPercentage(0.4f) , FallingDeceleration(200.0f) , FallingLateralFriction(0.0f) , FallingAngularFriction(30.0f) , OverTerminalSpeedFallingDeceleration(800.0f) , TerminalMovementPlaneSpeed(1500.0f) , bShouldClampTerminalVerticalSpeed(true) , VerticalFallingDeceleration(4000.0f) , TerminalVerticalSpeed(2000.0f)
33 Записывает в bSupportsAsync значение true
35 Вызывает GameplayTags.AddTag(Mover_IsInAir)
36 Вызывает GameplayTags.AddTag(Mover_IsFalling)
37 Вызывает GameplayTags.AddTag(Mover_SkipVerticalAnimRootMotion)
39 Записывает в RadialForceLimit значение 0.0f
40 Записывает в SwingTorqueLimit значение 3000.0f
41 Записывает в TwistTorqueLimit значение 0.0f
43 Вызывает Transitions.Add(CreateDefaultSubobject<UChaosCharacterLandingCheck>(TEXT("DefaultLandingCheck")))
```

<a id="sym-222916"></a>

## UChaosFallingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFallingMode.cpp, строка 46 · function

```
void UChaosFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 46–216

```
48 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosFallingMode_GenerateMove)
50 Если (!Simulation)
52   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosFallingMode. Check you have a Chaos Backend")
53   Завершает вызов без значения
56 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
57 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
58 Если (!DefaultSimInputs || !CharacterInputs)
60   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFallingMode requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs")
61   Завершает вызов без значения
64 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
65 Если (!SharedSettingsStrongPtr)
67   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFallingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
68   Завершает вызов без значения
70 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
71 Вызывает check(SharedSettings)
73 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
74 Вызывает check(StartingSyncState)
76 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
80 Объявляет — const FVector StartVelocity = StartingSyncState->GetVelocity_WorldSpace();
81 Объявляет — const FVector StartHorizontalVelocity = FVector::VectorPlaneProject(StartVelocity, DefaultSimInputs->UpDir);
83 Объявляет — FFreeMoveParams Params;
85 Объявляет — const FChaosMoverRequestedMoveInputs* RequestedMove = StartState.InputCmd.InputCollection.FindDataByType<FChaosMoverRequestedMoveInputs>();
86 Если (RequestedMove)
88   Записывает в Params.MoveInputType значение EMoveInputType::DirectionalIntent
89   Объявляет — const float MaxSpeed = GetMaxSpeed();
90   Объявляет — const FVector DirInput = MaxSpeed > 0 ? (RequestedMove->RequestedVelocity / MaxSpeed).GetSafeNormal() : FVector::ZeroVector;
91   Объявляет — constexpr bool bMaintainInputMagnitude = true;
92   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(FPlanarConstraint(), DirInput, bMaintainInputMagnitude)
94 Иначе
96   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
97   Объявляет — constexpr bool bMaintainInputMagnitude = true;
98   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(FPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
101 Обновляет Params.MoveInput операцией *= с AirControlPercentage
103 Записывает в Params.MoveInput значение FVector::VectorPlaneProject(Params.MoveInput, DefaultSimInputs->UpDir)
105 Объявляет — FRotator IntendedOrientation_WorldSpace;
108 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero() || !bShouldApplyAngularVelocityToTarget)
110   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
112   Если (ShouldCharacterRemainUpright())
114     Записывает в IntendedOrientation_WorldSpace значение FRotator(FQuat::FindBetweenVectors(IntendedOrientation_WorldSpace.RotateVector(DefaultSimInputs->UpDir), DefaultSimInputs->UpDir) * IntendedOrientation_WorldSpace.Quaternion())
117   Объявляет — const float AngularFrictionFactor = FMath::Clamp(1.0f - FallingAngularFriction * DeltaSeconds, 0.0f, 1.0f);
118   Объявляет — FVector AngularVelocityToApply = AngularFrictionFactor * StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
119   Если (ShouldCharacterRemainUpright())
121     Записывает в AngularVelocityToApply значение AngularVelocityToApply.ProjectOnToNormal(DefaultSimInputs->UpDir)
123   Записывает в IntendedOrientation_WorldSpace значение FRotator(UMovementUtils::ApplyAngularVelocityToQuat(IntendedOrientation_WorldSpace.Quaternion(), AngularVelocityToApply, DeltaSeconds))
125 Иначе
127   Если (ShouldCharacterRemainUpright())
129     Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
130     Записывает в IntendedOrientation_WorldSpace значение FRotator(FQuat::FindBetweenVectors(IntendedOrientation_WorldSpace.RotateVector(DefaultSimInputs->UpDir), DefaultSimInputs->UpDir) * IntendedOrientation_WorldSpace.Quaternion())
132   Иначе
134     Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
138 Объявляет — FQuat WorldToGravityTransform = FQuat::FindBetweenNormals(FVector::UpVector, DefaultSimInputs->UpDir);
139 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, WorldToGravityTransform, bShouldCharacterRemainUpright)
141 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
142 Записывает в Params.PriorVelocity значение StartHorizontalVelocity
143 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
144 Записывает в Params.DeltaSeconds значение DeltaSeconds
145 Записывает в Params.TurningRate значение SharedSettings->TurningRate
146 Записывает в Params.TurningBoost значение SharedSettings->TurningBoost
147 Записывает в Params.MaxSpeed значение GetMaxSpeed()
148 Записывает в Params.Acceleration значение GetAcceleration()
149 Записывает в Params.Deceleration значение FallingDeceleration
150 Записывает в Params.WorldToGravityQuat значение WorldToGravityTransform
151 Записывает в Params.bUseAccelerationForVelocityMove значение SharedSettings->bUseAccelerationForVelocityMove
152 Записывает в Params.Friction значение FallingLateralFriction
155 Если (Params.MoveInput.Dot(StartVelocity) > 0 && StartHorizontalVelocity.Size() >= TerminalMovementPlaneSpeed)
157   Записывает в Params.Deceleration значение OverTerminalSpeedFallingDeceleration
160 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
161 Объявляет — const FVector VelocityWithGravity = bIgnoreGravity ? StartVelocity : StartVelocity + UMovementUtils::ComputeVelocityFromGravity(DefaultSimInputs->Gravity, DeltaSeconds);
164 Если (VelocityWithGravity.GetAbs().Dot(DefaultSimInputs->UpDir) > TerminalVerticalSpeed)
166   Если (bShouldClampTerminalVerticalSpeed)
168     Объявляет — const float ClampedVerticalSpeed = FMath::Sign(VelocityWithGravity.Dot(DefaultSimInputs->UpDir)) * TerminalVerticalSpeed;
169     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, ClampedVerticalSpeed, DefaultSimInputs->UpDir)
171   Иначе
173     Объявляет — float DesiredDeceleration = FMath::Abs(TerminalVerticalSpeed - VelocityWithGravity.GetAbs().Dot(DefaultSimInputs->UpDir)) / DeltaSeconds;
174     Объявляет — float DecelerationToApply = FMath::Min(DesiredDeceleration, VerticalFallingDeceleration);
175     Записывает в DecelerationToApply значение FMath::Sign(VelocityWithGravity.Dot(DefaultSimInputs->UpDir)) * DecelerationToApply * DeltaSeconds
176     Объявляет — FVector MaxUpDirVelocity = VelocityWithGravity * DefaultSimInputs->UpDir - (DefaultSimInputs->UpDir * DecelerationToApply);
178     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, MaxUpDirVelocity.Dot(DefaultSimInputs->UpDir), DefaultSimInputs->UpDir)
181 Иначе
183   Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, VelocityWithGravity.Dot(DefaultSimInputs->UpDir), DefaultSimInputs->UpDir)
187 Если (!UE::ChaosMover::CVars::bEnablePreSimGroundCheck)
189   Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
190   Если (SimBlackboard)
192     Объявляет — FFloorCheckResult FloorResult;
193     Объявляет — FWaterCheckResult WaterResult;
195     Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = DefaultSimInputs->CollisionResponseParams, .QueryParams = DefaultSimInputs->CollisionQueryParams, .Location = StartingSyncState->GetLocation_WorldSpace(), .DeltaPos = OutProposedMove.LinearVelocity * DeltaSeconds, .UpDir = DefaultSimInputs->UpDir, .World = DefaultSimInputs->World, .QueryDistance = 1.5f * GetTargetHeight(), .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(DefaultSimInputs->PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = DefaultSimInputs->CollisionChannel };
209     Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, FloorResult, WaterResult)
211     Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
212     Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
213     Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, UE::ChaosMover::FGroundDynamicsInfo(FloorResult))
```

<a id="sym-222917"></a>

## UChaosFallingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFallingMode.cpp, строка 218 · function

```
void UChaosFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 218–269

```
220 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosFallingMode_SimulationTick)
222 Если (!Simulation)
224   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosFallingMode. Check you have a Chaos Backend")
225   Завершает вызов без значения
228 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
229 Если (!DefaultSimInputs)
231   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFallingMode requires FChaosMoverSimulationDefaultInputs")
232   Завершает вызов без значения
235 Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
236 Вызывает check(StartingSyncState)
238 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
239 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
241 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
243 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingSyncState->GetOrientation_WorldSpace(), ProposedMove.AngularVelocityDegrees, DeltaSeconds);
246 Объявляет — FVector TargetVel = ProposedMove.LinearVelocity - DefaultSimInputs->PhysicsObjectGravity * FVector::UpVector * DeltaSeconds;
247 Объявляет — FVector TargetPos = StartingSyncState->GetLocation_WorldSpace() + TargetVel * DeltaSeconds;
249 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
250 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
252 Объявляет — FVector TargetAngularVelocity = StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
253 Если (DeltaSeconds > UE_SMALL_NUMBER)
255   Объявляет — const FQuat InitialQuat = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
256   Объявляет — FQuat TgtQuat = TargetOrient.Quaternion();
257   Вызывает TgtQuat.EnforceShortestArcWith(InitialQuat)
258   Объявляет — const FQuat QuatRotation = TgtQuat * InitialQuat.Inverse();
259   Объявляет — const FVector AngularDisplacement = QuatRotation.ToRotationVector();
260   Записывает в TargetAngularVelocity значение FMath::RadiansToDegrees(AngularDisplacement / DeltaSeconds)
263 Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
264 Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPos, TargetOrient, TargetVel, TargetAngularVelocity)
```

<a id="sym-222918"></a>

## UChaosFlyingMode::UChaosFlyingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFlyingMode.cpp, строка 14 · function

```
UChaosFlyingMode::UChaosFlyingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–25

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bSupportsAsync значение true
19 Вызывает GameplayTags.AddTag(Mover_IsInAir)
20 Вызывает GameplayTags.AddTag(Mover_IsFlying)
22 Записывает в RadialForceLimit значение 0.0f
23 Записывает в SwingTorqueLimit значение 3000.0f
24 Записывает в TwistTorqueLimit значение 0.0f
```

<a id="sym-222919"></a>

## UChaosFlyingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFlyingMode.cpp, строка 27 · function

```
void UChaosFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 27–109

```
29 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosFlyingMode_GenerateMove)
31 Если (!Simulation)
33   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosFlyingMode. Check you have a Chaos Backend")
34   Завершает вызов без значения
37 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
38 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
39 Если (!DefaultSimInputs || !CharacterInputs)
41   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFlyingMode requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs")
42   Завершает вызов без значения
45 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
46 Если (!SharedSettingsStrongPtr)
48   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFlyingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
49   Завершает вызов без значения
51 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
52 Вызывает check(SharedSettings)
54 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
55 Вызывает check(StartingSyncState)
57 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
59 Объявляет — FFreeMoveParams Params;
60 Если (CharacterInputs)
62   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
63   Записывает в Params.MoveInput значение CharacterInputs->GetMoveInput_WorldSpace()
67 Иначе
69   Записывает в Params.MoveInputType значение EMoveInputType::None
70   Записывает в Params.MoveInput значение FVector::ZeroVector
73 Объявляет — FRotator IntendedOrientation_WorldSpace;
75 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
77   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
79 Иначе
81   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
84 Объявляет — FQuat WorldToGravityTransform = FQuat::FindBetweenNormals(FVector::UpVector, DefaultSimInputs->UpDir);
86 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, WorldToGravityTransform, bShouldCharacterRemainUpright)
88 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
89 Записывает в Params.PriorVelocity значение StartingSyncState->GetVelocity_WorldSpace()
90 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
91 Записывает в Params.TurningRate значение SharedSettings->TurningRate
92 Записывает в Params.TurningBoost значение SharedSettings->TurningBoost
93 Записывает в Params.MaxSpeed значение GetMaxSpeed()
94 Записывает в Params.Acceleration значение GetAcceleration()
95 Записывает в Params.Deceleration значение SharedSettings->Deceleration
96 Записывает в Params.DeltaSeconds значение DeltaSeconds
97 Записывает в Params.WorldToGravityQuat значение WorldToGravityTransform
98 Записывает в Params.bUseAccelerationForVelocityMove значение SharedSettings->bUseAccelerationForVelocityMove
100 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
103 Если (UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable())
105   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
106   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
107   Вызывает SimBlackboard->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222920"></a>

## UChaosFlyingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFlyingMode.cpp, строка 111 · function

```
void UChaosFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 111–150

```
113 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosFlyingMode_SimulationTick)
115 Если (!Simulation)
117   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosFlyingMode. Check you have a Chaos Backend")
118   Завершает вызов без значения
121 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
122 Если (!DefaultSimInputs)
124   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosFlyingMode requires FChaosMoverSimulationDefaultInputs")
125   Завершает вызов без значения
128 Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
129 Вызывает check(StartingSyncState)
131 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
132 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
134 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
136 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingSyncState->GetOrientation_WorldSpace(), ProposedMove.AngularVelocityDegrees, DeltaSeconds);
139 Объявляет — FVector TargetVel = ProposedMove.LinearVelocity - DefaultSimInputs->PhysicsObjectGravity * FVector::UpVector * DeltaSeconds;
140 Объявляет — FVector TargetPos = StartingSyncState->GetLocation_WorldSpace() + TargetVel * DeltaSeconds;
142 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
143 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
144 Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
145 Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPos, TargetOrient, TargetVel, ProposedMove.AngularVelocityDegrees)
```

<a id="sym-222921"></a>

## UChaosFlyingMode::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosFlyingMode.cpp, строка 152 · function

```
void UChaosFlyingMode::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

AST · строки 152–160

```
154 Если (UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable())
156   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
157   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
158   Вызывает SimBlackboard->Invalidate(UE::ChaosMover::Blackboard::GroundDynamicsInfo)
```

<a id="sym-222922"></a>

## UChaosSimpleWalkingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSimpleWalkingMode.cpp, строка 16 · function

```
void UChaosSimpleWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 16–182

```
18 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosSimpleWalkingMode_GenerateMove)
20 Если (!Simulation)
22   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("No Simulation set on ChaosSimpleWalkingMode. Check you have a Chaos Backend"))
23   Завершает вызов без значения
26 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
27 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
28 Если (!DefaultSimInputs || !CharacterInputs)
30   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("ChaosSimpleWalkingMode requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs"))
31   Завершает вызов без значения
34 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
35 Если (!SharedSettingsStrongPtr)
37   Вызывает UE_LOG(LogChaosMover, Warning, TEXT("ChaosSimpleWalkingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)"))
38   Завершает вызов без значения
40 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
41 Вызывает check(SharedSettings)
43 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
44 Вызывает check(StartingSyncState)
46 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
47 Если (DeltaSeconds <= FLT_EPSILON)
49   Завершает вызов без значения
52 Объявляет — const FVector UpDirection = DefaultSimInputs->UpDir;
55 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
56 Объявляет — FFloorCheckResult LastFloorResult;
57 Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
58 Объявляет — FVector MovementNormal = UpDirection;
59 Объявляет — bool bWalkableFloor = false;
61 Если (SimBlackboard)
63   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult)
64   Вызывает SimBlackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
66   Записывает в bWalkableFloor значение LastFloorResult.IsWalkableFloor()
68   Если (!bMaintainHorizontalGroundVelocity && bWalkableFloor)
70     Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
74 Объявляет — FRotator IntendedOrientation_WorldSpace;
75 Если (CharacterInputs->OrientationIntent.IsNearlyZero())
77   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
79 Иначе
81   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
84 Объявляет — const FQuat WorldToGravityTransform = FQuat::FindBetweenNormals(FVector::UpVector, UpDirection);
85 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, WorldToGravityTransform, bShouldCharacterRemainUpright)
88 Объявляет — const FVector CurrentVelocity = StartingSyncState->GetVelocity_WorldSpace() - GroundDynamicsInfo.LinearVelocity;
89 Объявляет — const FVector CurrentVelocityInMovementPlane = FVector::VectorPlaneProject(CurrentVelocity, MovementNormal);
92 Объявляет — FVector DesiredVelocity = CharacterInputs->GetMoveInput_WorldSpace();
93 Объявляет — const EMoveInputType MoveInputType = CharacterInputs->GetMoveInputType();
96 Объявляет — const float DesiredVelMag = DesiredVelocity.Length();
97 Обновляет DesiredVelocity операцией -= с DesiredVelocity.ProjectOnTo(UpDirection)
98 Объявляет — const float DesiredVel2DSq = DesiredVelocity.SquaredLength();
99 Если (DesiredVel2DSq > UE_SMALL_NUMBER)
101   Обновляет DesiredVelocity операцией *= с DesiredVelMag / FMath::Sqrt(DesiredVel2DSq)
105 Объявляет — const float DesiredVelMagAfterUp = DesiredVelocity.Length();
106 Записывает в DesiredVelocity значение FVector::VectorPlaneProject(DesiredVelocity, MovementNormal)
107 Объявляет — const float DesiredVelPlaneSq = DesiredVelocity.SquaredLength();
108 Если (DesiredVelPlaneSq > UE_SMALL_NUMBER)
110   Обновляет DesiredVelocity операцией *= с DesiredVelMagAfterUp / FMath::Sqrt(DesiredVelPlaneSq)
114 Объявляет — const float MaxMoveSpeed = GetMaxSpeed();
115 Выбор ветви — switch (MoveInputType)
117   Ветка EMoveInputType::DirectionalIntent
118     Записывает в OutProposedMove.DirectionIntent значение DesiredVelocity
119     Обновляет DesiredVelocity операцией *= с MaxMoveSpeed
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EMoveInputType::Velocity
122     Записывает в DesiredVelocity значение DesiredVelocity.GetClampedToMaxSize(MaxMoveSpeed)
123     Записывает в OutProposedMove.DirectionIntent значение MaxMoveSpeed > UE_KINDA_SMALL_NUMBER ? (DesiredVelocity / MaxMoveSpeed) : FVector::ZeroVector
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EMoveInputType::None
126   Ветка EMoveInputType::Invalid
127   Ветка default
128     Записывает в OutProposedMove.DirectionIntent значение FVector::ZeroVector
129     Записывает в DesiredVelocity значение FVector::ZeroVector
130     Выходит из ближайшего цикла или switch — break;
133 Записывает в DesiredVelocity значение FVector::VectorPlaneProject(DesiredVelocity, MovementNormal)
134 Записывает в OutProposedMove.bHasDirIntent значение !OutProposedMove.DirectionIntent.IsNearlyZero()
136 Объявляет — const FQuat CurrentFacing = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
137 Объявляет — const FQuat DesiredFacing = IntendedOrientation_WorldSpace.Quaternion();
139 Записывает в OutProposedMove.LinearVelocity значение CurrentVelocityInMovementPlane
140 Записывает в OutProposedMove.AngularVelocityDegrees значение StartingSyncState->GetAngularVelocityDegrees_WorldSpace()
143 Объявляет — UChaosSimpleWalkingMode* MutableMode = const_cast<UChaosSimpleWalkingMode*>(this);
144 Объявляет — FMoverTickStartData& MutableStartState = const_cast<FMoverTickStartData&>(StartState);
145 Вызывает MutableMode->GenerateWalkMove(MutableStartState, DeltaSeconds, DesiredVelocity, DesiredFacing, CurrentFacing, OutProposedMove.AngularVelocityDegrees, OutProposedMove.LinearVelocity)
148 Если (bMaintainHorizontalGroundVelocity && bWalkableFloor)
150   Объявляет — const double CosAngleBetweenUpAndNormal = UpDirection.Dot(LastFloorResult.HitResult.ImpactNormal);
151   Если (CosAngleBetweenUpAndNormal > UE_SMALL_NUMBER)
153     Обновляет OutProposedMove.LinearVelocity операцией -= с UpDirection * OutProposedMove.LinearVelocity.Dot(LastFloorResult.HitResult.ImpactNormal) / CosAngleBetweenUpAndNormal
158 Если ((GroundDynamicsInfo.AngularVelocityDegrees.Dot(UpDirection) > 1.0f) && CharacterInputs->GetMoveInput_WorldSpace().IsNearlyZero())
160   Объявляет — const float ErrorLimit = MaxMoveSpeed * 0.1f;
161   Если (OutProposedMove.LinearVelocity.SizeSquared() < ErrorLimit * ErrorLimit)
163     Записывает в OutProposedMove.LinearVelocity значение FVector::ZeroVector
168 Если (SimBlackboard)
170   Объявляет — FVector OutDeltaPos = FVector::ZeroVector;
171   Объявляет — FFloorCheckResult FloorResult;
172   Объявляет — FWaterCheckResult WaterResult;
173   Вызывает GetFloorAndCheckMovement(*StartingSyncState, OutProposedMove, *DefaultSimInputs, DeltaSeconds, FloorResult, WaterResult, OutDeltaPos)
175   Записывает в OutProposedMove.LinearVelocity значение (DeltaSeconds > 0.0f) ? (OutDeltaPos / DeltaSeconds) : FVector::ZeroVector
177   Записывает в GroundDynamicsInfo значение UE::ChaosMover::FGroundDynamicsInfo(FloorResult)
178   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
179   Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
180   Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
```

<a id="sym-222923"></a>

## UChaosSimpleWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSimpleWalkingMode.cpp, строка 184 · function

```
void UChaosSimpleWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 184–191

```
187 Записывает в InOutVelocity значение DesiredVelocity
189 Объявляет — const FQuat ToFacing = CurrentFacing.Inverse() * DesiredFacing;
190 Записывает в InOutAngularVelocityDegrees значение DeltaSeconds > 0.0f ? FMath::RadiansToDegrees(ToFacing.ToRotationVector() / DeltaSeconds) : FVector::ZeroVector
```

<a id="sym-222924"></a>

## UChaosSmoothWalkingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingMode.cpp, строка 10 · function

```
void UChaosSmoothWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 10–20

```
12 Вызывает Super::SimulationTick_Implementation(Params, OutputState)
15 Если (const FChaosSmoothWalkingState* InState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FChaosSmoothWalkingState>())
17   Объявляет — FChaosSmoothWalkingState& OutState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FChaosSmoothWalkingState>();
18   Записывает в OutState значение *InState
```

<a id="sym-222925"></a>

## UChaosSmoothWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingMode.cpp, строка 22 · function

```
void UChaosSmoothWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 22–157

```
25 Если (DeltaSeconds <= FLT_EPSILON)
27   Завершает вызов без значения
30 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
31 Если (!ensure(StartingSyncState))
33   Завершает вызов без значения
37 Объявляет — bool bStateAdded = false;
38 Объявляет — FChaosSmoothWalkingState& SpringState = StartState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FChaosSmoothWalkingState>(bStateAdded);
40 Если (bStateAdded)
42   Записывает в SpringState.SpringVelocity значение InOutVelocity
43   Записывает в SpringState.SpringAcceleration значение FVector::ZeroVector
44   Записывает в SpringState.IntermediateVelocity значение InOutVelocity
45   Записывает в SpringState.IntermediateFacing значение CurrentFacing
46   Записывает в SpringState.IntermediateAngularVelocity значение FVector::ZeroVector
50 Объявляет — const float VelocityMatch = FMath::Clamp( SpringState.SpringVelocity.Dot(InOutVelocity) / FMath::Max(InOutVelocity.Length() * SpringState.SpringVelocity.Length(), UE_SMALL_NUMBER), 0.0f, 1.0f);
56 Вызывает FMath::ExponentialSmoothingApprox( SpringState.IntermediateVelocity, InOutVelocity, DeltaSeconds, (OutsideInfluenceSmoothingTime + UE_KINDA_SMALL_NUMBER) / FMath::Max(1.0f - VelocityMatch, UE_KINDA_SMALL_NUMBER))
63 Записывает в SpringState.SpringVelocity значение InOutVelocity
66 Если (TurningStrength > 0.0f && !DesiredVelocity.IsNearlyZero())
68   Вызывает FMath::ExponentialSmoothingApprox( SpringState.IntermediateVelocity, DesiredVelocity.GetSafeNormal() * SpringState.IntermediateVelocity.Length(), DeltaSeconds, SpringMath::StrengthToSmoothingTime(TurningStrength))
76 Объявляет — const bool bIsAccelerating = (1.01f * DesiredVelocity.SquaredLength()) > SpringState.SpringVelocity.SquaredLength();
77 Объявляет — const float LateralAccelerationMagnitude = bIsAccelerating ? (1.0f - DirectionalAccelerationFactor) * Acceleration : Deceleration;
78 Объявляет — const float DirectionalAccelerationMagnitude = bIsAccelerating ? DirectionalAccelerationFactor * Acceleration : 0.0f;
80 Объявляет — const float PreviousVelocityLength = SpringState.IntermediateVelocity.Length();
81 Объявляет — const FVector VelocityDifference = DesiredVelocity - SpringState.IntermediateVelocity;
83 Объявляет — const FVector LateralAccelerationVector = VelocityDifference.GetSafeNormal() * FMath::Min(LateralAccelerationMagnitude, VelocityDifference.Length() / FMath::Max(DeltaSeconds, UE_SMALL_NUMBER));
87 Объявляет — const FVector DirectionalAccelerationVector = DesiredVelocity.GetSafeNormal() * DirectionalAccelerationMagnitude;
88 Объявляет — const FVector DesiredAcceleration = LateralAccelerationVector + DirectionalAccelerationVector;
91 Объявляет — FVector NextVelocity = (VelocityDifference.Dot(DesiredAcceleration * DeltaSeconds) < VelocityDifference.SquaredLength()) ? (SpringState.IntermediateVelocity + DesiredAcceleration * DeltaSeconds) : DesiredVelocity;
95 Записывает в NextVelocity значение NextVelocity.GetClampedToMaxSize(FMath::Max(PreviousVelocityLength, DesiredVelocity.Length()))
97 Объявляет — const float VelocitySmoothingTime = bIsAccelerating ? AccelerationSmoothingTime : DecelerationSmoothingTime;
98 Объявляет — const float VelocitySmoothingCompensation = bIsAccelerating ? AccelerationSmoothingCompensation : DecelerationSmoothingCompensation;
100 Объявляет — const float LagSeconds = DeltaSeconds + (VelocitySmoothingCompensation * VelocitySmoothingTime);
102 Объявляет — FVector TrackVelocity = (VelocityDifference.Dot(DesiredAcceleration * LagSeconds) < VelocityDifference.SquaredLength()) ? (SpringState.IntermediateVelocity + DesiredAcceleration * LagSeconds) : DesiredVelocity;
106 Записывает в TrackVelocity значение TrackVelocity.GetClampedToMaxSize(FMath::Max(PreviousVelocityLength, DesiredVelocity.Length()))
109 Вызывает SpringMath::CriticalSpringDamper(SpringState.SpringVelocity, SpringState.SpringAcceleration, TrackVelocity, VelocitySmoothingTime, DeltaSeconds)
112 Если ((DesiredVelocity - SpringState.SpringVelocity).SquaredLength() < FMath::Square(VelocityDeadzoneThreshold))
114   Записывает в SpringState.SpringVelocity значение DesiredVelocity
116   Если (SpringState.SpringAcceleration.SquaredLength() < FMath::Square(AccelerationDeadzoneThreshold))
118     Записывает в SpringState.SpringAcceleration значение FVector::ZeroVector
122 Записывает в InOutVelocity значение SpringState.SpringVelocity
123 Записывает в SpringState.IntermediateVelocity значение NextVelocity
125 Объявляет — FVector CurrentAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocityDegrees);
126 Объявляет — FQuat UpdatedFacing = CurrentFacing;
129 Если (bSmoothFacingWithDoubleSpring)
131   Вызывает SpringMath::CriticalSpringDamperQuat(SpringState.IntermediateFacing, SpringState.IntermediateAngularVelocity, DesiredFacing, FacingSmoothingTime / 2.0f, DeltaSeconds)
132   Вызывает SpringMath::CriticalSpringDamperQuat(UpdatedFacing, CurrentAngularVelocityRadians, SpringState.IntermediateFacing, FacingSmoothingTime / 2.0f, DeltaSeconds)
134 Иначе
136   Записывает в SpringState.IntermediateFacing значение DesiredFacing
137   Записывает в SpringState.IntermediateAngularVelocity значение CurrentAngularVelocityRadians
138   Вызывает SpringMath::CriticalSpringDamperQuat(UpdatedFacing, CurrentAngularVelocityRadians, DesiredFacing, FacingSmoothingTime, DeltaSeconds)
142 Если (DesiredFacing.AngularDistance(UpdatedFacing) < FMath::DegreesToRadians(FacingDeadzoneThreshold))
144   Записывает в CurrentAngularVelocityRadians значение DeltaSeconds > 0.0f ? ((CurrentFacing.Inverse() * UpdatedFacing).GetShortestArcWith(FQuat::Identity)).ToRotationVector() / DeltaSeconds : FVector::ZeroVector
148   Записывает в SpringState.IntermediateFacing значение DesiredFacing
150   Если (CurrentAngularVelocityRadians.SquaredLength() < FMath::Square(FMath::DegreesToRadians(AngularVelocityDeadzoneThreshold)))
152     Записывает в SpringState.IntermediateAngularVelocity значение FVector::ZeroVector
156 Записывает в InOutAngularVelocityDegrees значение FMath::RadiansToDegrees(CurrentAngularVelocityRadians)
```

<a id="sym-222926"></a>

## FChaosSmoothWalkingState::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 15 · function

```
UScriptStruct * FChaosSmoothWalkingState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StaticStruct()
```

<a id="sym-222927"></a>

## FChaosSmoothWalkingState::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 20 · function

```
FMoverDataStructBase * FChaosSmoothWalkingState::Clone() const
```

AST · строки 20–23

```
22 Возвращает new FChaosSmoothWalkingState(*this)
```

<a id="sym-222928"></a>

## FChaosSmoothWalkingState::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 25 · function

```
bool FChaosSmoothWalkingState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 25–36

```
27 Объявляет — bool bSuccess = Super::NetSerialize(Ar, Map, bOutSuccess);
29 Операция — Ar << SpringVelocity
30 Операция — Ar << SpringAcceleration
31 Операция — Ar << IntermediateVelocity
32 Операция — Ar << IntermediateFacing
33 Операция — Ar << IntermediateAngularVelocity
35 Возвращает bSuccess
```

<a id="sym-222929"></a>

## FChaosSmoothWalkingState::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 38 · function

```
void FChaosSmoothWalkingState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 38–48

```
40 Вызывает Super::ToString(Out)
42 Вызывает Out.Appendf("SpringVelocity=%s SpringAcceleration=%s IntVel=%s IntFac=%s IntAng=%s\n", *SpringVelocity.ToCompactString(), *SpringAcceleration.ToCompactString(), *IntermediateVelocity.ToCompactString(), *IntermediateFacing.ToString(), *IntermediateAngularVelocity.ToString())
```

<a id="sym-222930"></a>

## FChaosSmoothWalkingState::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 50 · function

```
bool FChaosSmoothWalkingState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 50–59

```
52 Объявляет — const FChaosSmoothWalkingState* Authority = static_cast<const FChaosSmoothWalkingState*>(&AuthorityState);
54 Возвращает (!(SpringVelocity - Authority->SpringVelocity).IsNearlyZero(ChaosSmoothWalkingStateErrorTolerance::VelocityErrorTolerance) || !(SpringAcceleration - Authority->SpringAcceleration).IsNearlyZero(ChaosSmoothWalkingStateErrorTolerance::AccelerationErrorTolerance) || !(IntermediateVelocity - Authority->IntermediateVelocity).IsNearlyZero(ChaosSmoothWalkingStateErrorTolerance::VelocityErrorTolerance) || (FMath::RadiansToDegrees(IntermediateFacing.AngularDistance(Authority->IntermediateFacing)) > ChaosSmoothWalkingStateErrorTolerance::FacingDegreeErrorTolerance) || !(IntermediateAngularVelocity - Authority->IntermediateAngularVelocity).IsNearlyZero(ChaosSmoothWalkingStateErrorTolerance::AngularVelocityErrorTolerance))
```

<a id="sym-222931"></a>

## FChaosSmoothWalkingState::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.cpp, строка 61 · function

```
void FChaosSmoothWalkingState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 61–71

```
63 Объявляет — const FChaosSmoothWalkingState* FromState = static_cast<const FChaosSmoothWalkingState*>(&From);
64 Объявляет — const FChaosSmoothWalkingState* ToState = static_cast<const FChaosSmoothWalkingState*>(&To);
66 Записывает в SpringVelocity значение FMath::Lerp(FromState->SpringVelocity, ToState->SpringVelocity, Pct)
67 Записывает в SpringAcceleration значение FMath::Lerp(FromState->SpringAcceleration, ToState->SpringAcceleration, Pct)
68 Записывает в IntermediateVelocity значение FMath::Lerp(FromState->IntermediateVelocity, ToState->IntermediateVelocity, Pct)
69 Записывает в IntermediateFacing значение FQuat::Slerp(FromState->IntermediateFacing, ToState->IntermediateFacing, Pct)
70 Записывает в IntermediateAngularVelocity значение FMath::Lerp(FromState->IntermediateAngularVelocity, ToState->IntermediateAngularVelocity, Pct)
```

<a id="sym-222932"></a>

## FChaosSmoothWalkingState::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 22 · prototype

```
UScriptStruct * FChaosSmoothWalkingState::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222926)

<a id="sym-222933"></a>

## FChaosSmoothWalkingState::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 23 · prototype

```
FMoverDataStructBase * FChaosSmoothWalkingState::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222927)

<a id="sym-222934"></a>

## FChaosSmoothWalkingState::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 24 · prototype

```
bool FChaosSmoothWalkingState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222928)

<a id="sym-222935"></a>

## FChaosSmoothWalkingState::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 25 · prototype

```
void FChaosSmoothWalkingState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222929)

<a id="sym-222936"></a>

## FChaosSmoothWalkingState::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 26 · prototype

```
bool FChaosSmoothWalkingState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222930)

<a id="sym-222937"></a>

## FChaosSmoothWalkingState::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSmoothWalkingState.h, строка 27 · prototype

```
void FChaosSmoothWalkingState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222931)

<a id="sym-222938"></a>

## UChaosSwimmingMode::UChaosSwimmingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSwimmingMode.cpp, строка 18 · function

```
UChaosSwimmingMode::UChaosSwimmingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–29

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bSupportsAsync значение true
22 Вызывает GameplayTags.AddTag(Mover_IsSwimming)
24 Записывает в RadialForceLimit значение 0.0f
25 Записывает в SwingTorqueLimit значение 3000.0f
26 Записывает в TwistTorqueLimit значение 0.0f
28 Вызывает Transitions.Add(CreateDefaultSubobject<UChaosCharacterWaterCheck>(TEXT("DefaultWaterCheck")))
```

<a id="sym-222939"></a>

## UChaosSwimmingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSwimmingMode.cpp, строка 31 · function

```
void UChaosSwimmingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 31–241

```
33 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosSwimmingMode_GenerateMove)
35 Если (!Simulation)
37   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosSwimmingMode. Check you have a Chaos Backend")
38   Завершает вызов без значения
41 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
42 Если (!ensureMsgf(DefaultSimInputs, TEXT("ChaosSwimmingMode requires FChaosMoverSimulationDefaultInputs")))
44   Завершает вызов без значения
46 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
47 Если (!ensureMsgf(CharacterInputs, TEXT("ChaosSwimmingMode requires FCharacterDefaultInputs")))
49   Завершает вызов без значения
51 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
52 Если (!ensureMsgf(StartingSyncState, TEXT("ChaosSwimmingMode requires FMoverDefaultSyncState")))
54   Завершает вызов без значения
57 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
58 Если (!SharedSettingsStrongPtr)
60   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosSwimmingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
61   Завершает вызов без значения
63 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
64 Вызывает check(SharedSettings)
66 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
67 Объявляет — const float HalfHeight = DefaultSimInputs->PawnCollisionHalfHeight;
68 Объявляет — FVector Velocity = StartingSyncState->GetVelocity_WorldSpace();
70 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
71 Объявляет — FFloorCheckResult FloorResult;
72 Объявляет — FWaterCheckResult WaterResult;
74 Если (UE::ChaosMover::CVars::bEnablePreSimGroundCheck)
76   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult)
77   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastWaterResult, WaterResult)
79 Иначе
81   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
82   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastWaterResult)
84   Объявляет — const float QueryDistance = 2.0f * HalfHeight;
85   Объявляет — FVector DeltaPos = Velocity * DeltaSeconds;
86   Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = DefaultSimInputs->CollisionResponseParams, .QueryParams = DefaultSimInputs->CollisionQueryParams, .Location = StartingSyncState->GetLocation_WorldSpace(), .DeltaPos = DeltaPos, .UpDir = DefaultSimInputs->UpDir, .World = DefaultSimInputs->World, .QueryDistance = QueryDistance, .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(DefaultSimInputs->PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = DefaultSimInputs->CollisionChannel };
100   Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, FloorResult, WaterResult)
102   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
103   Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, UE::ChaosMover::FGroundDynamicsInfo(FloorResult))
106 Если (WaterResult.IsSwimmableVolume())
108   Объявляет — FUpdateWaterSplineDataParams SplineParams;
109   Записывает в SplineParams.TargetImmersionDepth значение SwimmingIdealImmersionDepth
110   Записывает в SplineParams.WaterVelocityDepthForMax значение SurfaceSwimmingWaterControlSettings.WaterVelocityDepthForMax
111   Записывает в SplineParams.WaterVelocityMinMultiplier значение SurfaceSwimmingWaterControlSettings.WaterVelocityMinMultiplier
112   Записывает в SplineParams.PlayerVelocity значение StartingSyncState->GetVelocity_WorldSpace()
113   Записывает в SplineParams.CapsuleHalfHeight значение HalfHeight
114   Записывает в SplineParams.PlayerLocation значение StartingSyncState->GetLocation_WorldSpace()
116   Вызывает UWaterMovementUtils::UpdateWaterSplineData(SplineParams, WaterResult)
119 Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
123 Объявляет — const FWaterFlowSplineData& WaterData = WaterResult.WaterSplineData;
125 Объявляет — const float ReciprocalHeight = 0.5f / HalfHeight;
126 Объявляет — const float ReciprocalOriginalHeight = 0.5f / OriginalHalfHeight;
127 Объявляет — const FVector Location = StartingSyncState->GetLocation_WorldSpace();
129 Объявляет — const float ImmersionDepth = WaterData.ImmersionDepth + HalfHeight;
130 Объявляет — const float ImmersionPercent = FMath::Clamp(ImmersionDepth * ReciprocalHeight, UE_KINDA_SMALL_NUMBER, 1.f);
131 Объявляет — const float IdealDepth = SwimmingIdealImmersionDepth + HalfHeight;
132 Объявляет — const float IdealImmersionPercent = FMath::Clamp(IdealDepth * ReciprocalOriginalHeight, UE_KINDA_SMALL_NUMBER, 1.f);
134 Объявляет — const float GravityForce = DefaultSimInputs->Gravity.Z;
137 Объявляет — const float BuoyancyForce = -GravityForce / IdealImmersionPercent;
140 Объявляет — float BobbingForce = (BuoyancyForce * ImmersionPercent) + GravityForce;
141 Объявляет — const float MaxForce = SurfaceSwimmingWaterControlSettings.BobbingMaxForce;
142 Записывает в BobbingForce значение FMath::Clamp(BobbingForce, -MaxForce, MaxForce)
144 Обновляет Velocity.Z операцией += с BobbingForce * DeltaSeconds
147 Если (!FMath::IsNearlyZero(Velocity.Z, (FVector::FReal)0.1f))
149   Объявляет — const float IdealDepthTolerance = SurfaceSwimmingWaterControlSettings.BobbingIdealDepthTolerance;
150   Если (FMath::Sign(Velocity.Z) != FMath::Sign(BobbingForce) || FMath::IsNearlyEqual(ImmersionDepth, IdealDepth, IdealDepthTolerance))
152     Объявляет — float FluidFriction = 0.f;
153     Объявляет — float ExpDrag = 0.f;
154     Объявляет — const bool bFullySubmerged = ImmersionPercent > 1.f;
155     Если (Velocity.Z > 0)
157       Записывает в FluidFriction значение SurfaceSwimmingWaterControlSettings.BobbingFrictionUp
158       Записывает в ExpDrag значение SurfaceSwimmingWaterControlSettings.BobbingExpDragUp
160     Иначе
163       Записывает в FluidFriction значение bFullySubmerged ? SurfaceSwimmingWaterControlSettings.BobbingFrictionDownSubmerged : SurfaceSwimmingWaterControlSettings.BobbingFrictionDown
164       Записывает в ExpDrag значение bFullySubmerged ? SurfaceSwimmingWaterControlSettings.BobbingExpDragDownSubmerged : SurfaceSwimmingWaterControlSettings.BobbingExpDragDown
167     Обновляет FluidFriction операцией *= с SurfaceSwimmingWaterControlSettings.BobbingFrictionMultiplier
168     Обновляет ExpDrag операцией *= с SurfaceSwimmingWaterControlSettings.BobbingExpDragMultiplier
170     Записывает в Velocity.Z значение Velocity.Z * (1.f - FMath::Min(FluidFriction * DeltaSeconds, 1.f))
171     Записывает в Velocity.Z значение Velocity.Z * (1.f - FMath::Min(FMath::Abs(Velocity.Z) * FMath::Square(ExpDrag) * DeltaSeconds, 1.f))
178 Объявляет — const float MaxVerticalWaterSpeedUp = SurfaceSwimmingWaterControlSettings.MaxSpeedUp;
179 Объявляет — const float MaxVerticalWaterSpeedDown = SurfaceSwimmingWaterControlSettings.MaxSpeedDown;
181 Записывает в Velocity.Z значение FMath::Clamp(Velocity.Z, -FMath::Abs(MaxVerticalWaterSpeedDown), FMath::Abs(MaxVerticalWaterSpeedUp))
187 Объявляет — const float MaxWaterForce = SurfaceSwimmingWaterControlSettings.MaxWaterForce;
188 Объявляет — const float WaterForceMultiplier = SurfaceSwimmingWaterControlSettings.WaterForceMultiplier * SurfaceSwimmingWaterControlSettings.WaterForceSecondMultiplier;
189 Объявляет — const FVector WaterVelocity = WaterResult.WaterSplineData.WaterVelocity;
190 Объявляет — const FVector WaterAcceleration = (WaterVelocity * WaterForceMultiplier).GetClampedToMaxSize(MaxWaterForce);
191 Объявляет — const float WaterSpeed = WaterVelocity.Size();
194 Объявляет — FRotator IntendedOrientation_WorldSpace;
195 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
197   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
199 Иначе
201   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
204 Объявляет — const FQuat WorldToGravityTransform = FQuat::FindBetweenNormals(FVector::UpVector, DefaultSimInputs->UpDir);
205 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, WorldToGravityTransform, bShouldCharacterRemainUpright)
207 Объявляет — FWaterMoveParams Params;
208 Если (CharacterInputs)
210   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
212   Объявляет — const bool bMaintainInputMagnitude = true;
213   Записывает в Params.MoveInput значение CharacterInputs->GetMoveInput_WorldSpace()
216 Иначе
218   Записывает в Params.MoveInputType значение EMoveInputType::None
219   Записывает в Params.MoveInput значение FVector::ZeroVector
222 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
223 Записывает в Params.PriorVelocity значение StartingSyncState->GetVelocity_WorldSpace()
224 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
225 Записывает в Params.TurningRate значение SharedSettings->TurningRate
226 Записывает в Params.TurningBoost значение SharedSettings->TurningBoost
227 Записывает в Params.MaxSpeed значение GetMaxSpeed()
228 Записывает в Params.Acceleration значение GetAcceleration()
229 Записывает в Params.Deceleration значение SharedSettings->Deceleration
230 Записывает в Params.DeltaSeconds значение DeltaSeconds
231 Записывает в Params.MoveSpeed значение WaterSpeed
232 Записывает в Params.MoveAcceleration значение WaterAcceleration
233 Записывает в Params.WorldToGravityQuat значение WorldToGravityTransform
236 Записывает в OutProposedMove значение UWaterMovementUtils::ComputeControlledWaterMove(Params)
239 Записывает в OutProposedMove.LinearVelocity.Z значение Velocity.Z
```

<a id="sym-222940"></a>

## UChaosSwimmingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosSwimmingMode.cpp, строка 243 · function

```
void UChaosSwimmingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 243–297

```
245 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosSwimmingMode_SimulationTick)
247 Если (!Simulation)
249   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosSwimmingMode. Check you have a Chaos Backend")
250   Завершает вызов без значения
253 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
254 Если (!ensureMsgf(DefaultSimInputs != nullptr, TEXT("No FChaosMoverSimulationDefaultInputs in UChaosSwimmingMode::SimulationTick_Implementation, skipping")))
256   Завершает вызов без значения
258 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
259 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
260 Если (!ensureMsgf(CharacterInputs, TEXT("ChaosSwimmingMode requires FCharacterDefaultInputs")))
262   Завершает вызов без значения
264 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
265 Если (!ensureMsgf(StartingSyncState, TEXT("ChaosSwimmingMode requires FMoverDefaultSyncState")))
267   Завершает вызов без значения
270 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
271 Объявляет — const FVector UpDir = DefaultSimInputs->UpDir;
273 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
274 Записывает в OutputSyncState значение *StartingSyncState
276 Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
278 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
280 Объявляет — FRotator TargetOrient = StartingSyncState->GetOrientation_WorldSpace();
281 Записывает в TargetOrient значение UMovementUtils::ApplyAngularVelocityToRotator(TargetOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds)
283 Объявляет — FVector TargetVel = ProposedMove.LinearVelocity;
284 Обновляет TargetVel операцией -= с DefaultSimInputs->PhysicsObjectGravity * DefaultSimInputs->UpDir * DeltaSeconds
284 Операция — ;
286 Объявляет — FVector TargetPos = StartingSyncState->GetLocation_WorldSpace();
287 Обновляет TargetPos операцией += с TargetVel * DeltaSeconds
289 Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPos, TargetOrient, TargetVel, ProposedMove.AngularVelocityDegrees)
295 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
296 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
```

<a id="sym-222941"></a>

## UChaosWalkingMode::UChaosWalkingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 32 · function

```
UChaosWalkingMode::UChaosWalkingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–43

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в bSupportsAsync значение true
36 Вызывает GameplayTags.AddTag(Mover_IsOnGround)
38 Записывает в RadialForceLimit значение 2000.0f
39 Записывает в SwingTorqueLimit значение 3000.0f
40 Записывает в TwistTorqueLimit значение 1500.0f
42 Вызывает Transitions.Add(CreateDefaultSubobject<UChaosCharacterFallingCheck>(TEXT("DefaultFallingCheck")))
```

<a id="sym-222942"></a>

## UChaosWalkingMode::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 45 · function

```
void UChaosWalkingMode::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

AST · строки 45–52

```
47 Вызывает Super::UpdateConstraintSettings(ConstraintSettings)
48 Записывает в ConstraintSettings.FrictionForceLimit значение FUnitConversion::Convert(FrictionForceLimit, EUnit::Newtons, EUnit::KilogramCentimetersPerSecondSquared)
49 Записывает в ConstraintSettings.DampingFactor значение GroundDamping
50 Записывает в ConstraintSettings.MotionTargetMassBias значение FractionalGroundReaction
51 Записывает в ConstraintSettings.RadialForceMotionTargetScaling значение FractionalRadialForceLimitScaling
```

<a id="sym-222943"></a>

## UChaosWalkingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 54 · function

```
void UChaosWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 54–221

```
56 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosWalkingMode_GenerateMove)
58 Если (!Simulation)
60   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on ChaosWalkingMode. Check you have a Chaos Backend")
61   Завершает вызов без значения
64 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
65 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
66 Если (!DefaultSimInputs || !CharacterInputs)
68   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosWalkingMode requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs")
69   Завершает вызов без значения
72 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
73 Если (!SharedSettingsStrongPtr)
75   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosWalkingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
76   Завершает вызов без значения
78 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
79 Вызывает check(SharedSettings)
81 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
82 Вызывает check(StartingSyncState)
84 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
85 Объявляет — const FVector UpDirection = DefaultSimInputs->UpDir;
88 Объявляет — UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard_Mutable();
89 Объявляет — FFloorCheckResult LastFloorResult;
90 Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
91 Объявляет — FVector MovementNormal = UpDirection;
92 Объявляет — bool bWalkableFloor = false;
94 Если (SimBlackboard)
96   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult)
97   Вызывает SimBlackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
99   Записывает в bWalkableFloor значение LastFloorResult.IsWalkableFloor()
101   Если (!bMaintainHorizontalGroundVelocity && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult) && bWalkableFloor)
103     Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
107 Объявляет — FRotator IntendedOrientation_WorldSpace;
109 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
111   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
113 Иначе
115   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
118 Объявляет — const FQuat WorldToGravityTransform = FQuat::FindBetweenNormals(FVector::UpVector, DefaultSimInputs->UpDir);
119 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, WorldToGravityTransform, bShouldCharacterRemainUpright)
120 Объявляет — const FVector CurrentVelocity = StartingSyncState->GetVelocity_WorldSpace() - GroundDynamicsInfo.LinearVelocity;
122 Объявляет — const FChaosMoverRequestedMoveInputs* RequestedMove = StartState.InputCmd.InputCollection.FindDataByType<FChaosMoverRequestedMoveInputs>();
123 Если (RequestedMove)
125   Объявляет — FRequestedMoveParams Params;
127   Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(CurrentVelocity, MovementNormal)
128   Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
129   Записывает в Params.GroundNormal значение MovementNormal
130   Записывает в Params.TurningRate значение SharedSettings->TurningRate
131   Записывает в Params.MaxSpeed значение GetMaxSpeed()
132   Записывает в Params.Acceleration значение GetAcceleration()
133   Записывает в Params.Deceleration значение SharedSettings->Deceleration
134   Записывает в Params.DeltaSeconds значение DeltaSeconds
135   Записывает в Params.WorldToGravityQuat значение WorldToGravityTransform
137   Записывает в Params.bRequestedMoveWithMaxSpeed значение RequestedMove->bForceMaxSpeed
138   Записывает в Params.bShouldComputeAcceleration значение RequestedMove->bUseAcceleration
139   Записывает в Params.RequestedVelocity значение RequestedMove->RequestedVelocity
141   Записывает в OutProposedMove значение UChaosGroundMovementUtils::ComputeRequestedMove(Params)
143 Иначе
145   Объявляет — FGroundMoveParams Params;
147   Если (CharacterInputs)
149     Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
150     Записывает в Params.MoveInput значение CharacterInputs->GetMoveInput_WorldSpace()
152   Иначе
154     Записывает в Params.MoveInputType значение EMoveInputType::None
155     Записывает в Params.MoveInput значение FVector::ZeroVector
158   Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
159   Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(CurrentVelocity, MovementNormal)
160   Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
161   Записывает в Params.GroundNormal значение MovementNormal
162   Записывает в Params.TurningRate значение SharedSettings->TurningRate
163   Записывает в Params.TurningBoost значение SharedSettings->TurningBoost
164   Записывает в Params.MaxSpeed значение GetMaxSpeed()
165   Записывает в Params.Acceleration значение GetAcceleration()
166   Записывает в Params.Deceleration значение SharedSettings->Deceleration
167   Записывает в Params.DeltaSeconds значение DeltaSeconds
168   Записывает в Params.WorldToGravityQuat значение WorldToGravityTransform
169   Записывает в Params.UpDirection значение UpDirection
170   Записывает в Params.bUseAccelerationForVelocityMove значение SharedSettings->bUseAccelerationForVelocityMove
172   Если (Params.MoveInput.SizeSquared() > 0.f && !UMovementUtils::IsExceedingMaxSpeed(Params.PriorVelocity, GetMaxSpeed()))
174     Записывает в Params.Friction значение SharedSettings->GroundFriction
176   Иначе
178     Записывает в Params.Friction значение SharedSettings->bUseSeparateBrakingFriction ? SharedSettings->BrakingFriction : SharedSettings->GroundFriction
179     Обновляет Params.Friction операцией *= с SharedSettings->BrakingFrictionFactor
182   Записывает в OutProposedMove значение UGroundMovementUtils::ComputeControlledGroundMove(Params)
185 Если (bMaintainHorizontalGroundVelocity && bWalkableFloor)
188   Объявляет — const double CosAngleBetweenUpAndNormal = UpDirection.Dot(LastFloorResult.HitResult.ImpactNormal);
189   Если (CosAngleBetweenUpAndNormal > UE_SMALL_NUMBER)
191     Обновляет OutProposedMove.LinearVelocity операцией -= с UpDirection * OutProposedMove.LinearVelocity.Dot(LastFloorResult.HitResult.ImpactNormal) / CosAngleBetweenUpAndNormal
197 Если ((GroundDynamicsInfo.AngularVelocityDegrees.Dot(DefaultSimInputs->UpDir) > 1.0f) && CharacterInputs->GetMoveInput_WorldSpace().IsNearlyZero())
199   Объявляет — const float ErrorLimit = GetMaxSpeed() * 0.1f;
200   Если (OutProposedMove.LinearVelocity.SizeSquared() < ErrorLimit * ErrorLimit)
202     Записывает в OutProposedMove.LinearVelocity значение FVector::ZeroVector
206 Если (SimBlackboard)
209   Объявляет — FVector OutDeltaPos = FVector::ZeroVector;
210   Объявляет — FFloorCheckResult FloorResult;
211   Объявляет — FWaterCheckResult WaterResult;
212   Вызывает GetFloorAndCheckMovement(*StartingSyncState, OutProposedMove, *DefaultSimInputs, DeltaSeconds, FloorResult, WaterResult, OutDeltaPos)
214   Записывает в OutProposedMove.LinearVelocity значение (DeltaSeconds > 0.0f) ? (OutDeltaPos / DeltaSeconds) : FVector::ZeroVector
216   Записывает в GroundDynamicsInfo значение UE::ChaosMover::FGroundDynamicsInfo(FloorResult)
217   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
218   Вызывает SimBlackboard->Set(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
219   Вызывает SimBlackboard->Set(CommonBlackboard::LastWaterResult, WaterResult)
220 Операция — ;
```

<a id="sym-222944"></a>

## UChaosWalkingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 223 · function

```
void UChaosWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 223–376

```
225 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosWalkingMode_SimulationTick)
227 Если (!Simulation)
229   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on ChaosWalkingMode. Check you have a Chaos Backend")
230   Завершает вызов без значения
233 Объявляет — const FChaosMoverSimulationDefaultInputs* DefaultSimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
234 Объявляет — const FCharacterDefaultInputs* CharacterInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
235 Если (!DefaultSimInputs || !CharacterInputs)
237   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosWalkingMode requires FChaosMoverSimulationDefaultInputs and FCharacterDefaultInputs")
238   Завершает вызов без значения
241 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
242 Если (!SharedSettingsStrongPtr)
244   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosWalkingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
245   Завершает вызов без значения
247 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
248 Вызывает check(SharedSettings)
250 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
251 Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
252 Вызывает check(StartingSyncState)
254 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
255 Записывает в OutputSyncState значение *StartingSyncState
258 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
259 Объявляет — const FVector UpDirection = DefaultSimInputs->UpDir;
260 Объявляет — FVector GroundNormal = UpDirection;
262 Объявляет — FFloorCheckResult FloorResult;
263 Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
264 Если (const UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard())
266   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult)
267   Вызывает SimBlackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)
270 Если (FloorResult.IsWalkableFloor())
272   Записывает в GroundNormal значение FloorResult.HitResult.ImpactNormal
274   Объявляет — FVector TargetPosition = StartingSyncState->GetLocation_WorldSpace();
281   Объявляет — const FVector PhysicsObjectGravityVelocity = DefaultSimInputs->PhysicsObjectGravity * FVector::UpVector * DeltaSeconds;
283   Объявляет — const FVector ProjectedVelocity = StartingSyncState->GetVelocity_WorldSpace() + DefaultSimInputs->Gravity * DeltaSeconds;
284   Объявляет — FVector TargetVelocity = ProjectedVelocity - PhysicsObjectGravityVelocity;
288   Объявляет — constexpr float ParallelCosThreshold = 0.999f;
289   Объявляет — const bool bNonVerticalVelocity = !FVector::Parallel(TargetVelocity.GetSafeNormal(), UpDirection, ParallelCosThreshold);
290   Объявляет — const bool bHasProposedHorizontalVelocity = !FVector::VectorPlaneProject(ProposedMove.LinearVelocity, UpDirection).IsNearlyZero();
291   Объявляет — const bool bUseProposedMove = bNonVerticalVelocity || ProposedMove.bHasDirIntent || bHasProposedHorizontalVelocity;
292   Объявляет — bool bNormalVelocityIntent = false;
294   Если (bUseProposedMove)
296     Объявляет — const FVector ProposedMovePlaneVelocity = ProposedMove.LinearVelocity - ProposedMove.LinearVelocity.ProjectOnToNormal(GroundNormal);
300     Объявляет — FVector ProposedNormalVelocity = ProposedMove.LinearVelocity - ProposedMovePlaneVelocity;
301     Если (ProposedNormalVelocity.SizeSquared() > UE_KINDA_SMALL_NUMBER)
303       Обновляет TargetVelocity операцией += с ProposedNormalVelocity - TargetVelocity.ProjectOnToNormal(GroundNormal)
304       Записывает в bNormalVelocityIntent значение true
307     Обновляет TargetPosition операцией += с ProposedMovePlaneVelocity * DeltaSeconds
310   Объявляет — FVector ProjectedGroundVelocity = GroundDynamicsInfo.LinearVelocity;
311   Если (GroundDynamicsInfo.bIsGravityEnabled)
313     Обновляет ProjectedGroundVelocity операцией += с PhysicsObjectGravityVelocity
316   Объявляет — const FVector ProjectedRelativeVelocity = TargetVelocity - ProjectedGroundVelocity;
317   Объявляет — const float ProjectedRelativeNormalVelocity = FloorResult.HitResult.ImpactNormal.Dot(TargetVelocity - ProjectedGroundVelocity);
318   Объявляет — const float ProjectedRelativeVerticalVelocity = GroundNormal.Dot(TargetVelocity - ProjectedGroundVelocity);
319   Объявляет — const float VerticalVelocityLimit = bNormalVelocityIntent ? 2.0f / DeltaSeconds : FMath::Abs(GroundNormal.Dot(DefaultSimInputs->Gravity) * DeltaSeconds);
321   Объявляет — bool bIsLiftingOffSurface = false;
322   Если ((ProjectedRelativeNormalVelocity > VerticalVelocityLimit) && GroundDynamicsInfo.bIsMoving && (ProjectedRelativeVerticalVelocity > VerticalVelocityLimit))
324     Записывает в bIsLiftingOffSurface значение true
331   Объявляет — const float InitialHeightAboveFloor = FloorResult.FloorDist - GetTargetHeight();
332   Объявляет — const float EndHeightAboveFloor = InitialHeightAboveFloor + ProjectedRelativeVerticalVelocity * DeltaSeconds;
333   Объявляет — const bool bIsSteppingDown = InitialHeightAboveFloor > UE_KINDA_SMALL_NUMBER;
334   Объявляет — const bool bIsWithinReach = EndHeightAboveFloor <= SharedSettings->MaxStepHeight;
335   Объявляет — const bool bIsSupported = bIsWithinReach && !bIsLiftingOffSurface;
336   Объявляет — const bool bNeedsVerticalVelocityToTarget = bIsSupported && bIsSteppingDown && (EndHeightAboveFloor > 0.0f) && !bIsLiftingOffSurface;
337   Если (bNeedsVerticalVelocityToTarget)
339     Обновляет TargetVelocity операцией -= с FractionalDownwardVelocityToTarget * (EndHeightAboveFloor / DeltaSeconds) * UpDirection
343   Если (!GroundDynamicsInfo.bIsMoving)
345     Обновляет TargetPosition операцией -= с UpDirection * InitialHeightAboveFloor
350   Объявляет — const FRotator TargetOrientation = UMovementUtils::ApplyAngularVelocityToRotator(StartingSyncState->GetOrientation_WorldSpace(), ProposedMove.AngularVelocityDegrees, DeltaSeconds);
351   Объявляет — FVector TargetAngularVelocity = StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
353   Если (ShouldCharacterRemainUpright() && bShouldApplyAngularVelocityToTarget)
355     Если (DeltaSeconds > UE_SMALL_NUMBER)
357       Объявляет — const FQuat InitialQuat = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
358       Объявляет — FQuat TgtQuat = TargetOrientation.Quaternion();
359       Вызывает TgtQuat.EnforceShortestArcWith(InitialQuat)
360       Объявляет — const FQuat QuatRotation = TgtQuat * InitialQuat.Inverse();
361       Объявляет — const FVector AngularDisplacement = QuatRotation.ToRotationVector();
362       Записывает в TargetAngularVelocity значение FMath::RadiansToDegrees(AngularDisplacement / DeltaSeconds)
366   Записывает в OutputSyncState.MoveDirectionIntent значение ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector
367   Вызывает OutputSyncState.SetTransforms_WorldSpace( TargetPosition, TargetOrientation, TargetVelocity, TargetAngularVelocity)
374 Записывает в OutputState.MovementEndState.RemainingMs значение 0.0f
375 Записывает в OutputState.MovementEndState.NextModeName значение Params.StartState.SyncState.MovementMode
```

<a id="sym-222945"></a>

## UChaosWalkingMode::CanStepUpOnHitSurface

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 378 · function

```
bool UChaosWalkingMode::CanStepUpOnHitSurface(const FFloorCheckResult & FloorResult,const FVector & CharacterVelocity) const
```

AST · строки 378–406

```
380 Объявляет — const float StepHeight = GetTargetHeight() - FloorResult.FloorDist;
382 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
383 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr ? SharedSettingsStrongPtr.Get() : GetDefault<USharedChaosCharacterMovementSettings>();
384 Вызывает check(SharedSettings)
386 Объявляет — bool bWalkable = StepHeight <= SharedSettings->MaxStepHeight;
387 Объявляет — constexpr float MinStepHeight = 2.0f;
388 Объявляет — const bool SteppingUp = StepHeight > MinStepHeight;
389 Если (bWalkable && SteppingUp)
391   Записывает в bWalkable значение UGroundMovementUtils::CanStepUpOnHitSurface(FloorResult.HitResult)
394   Если (const Chaos::FPBDRigidParticleHandle* GroundParticle = UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal(FloorResult))
396     Объявляет — const FVector Pos = GroundParticle->IsKinematic() ? FVector(GroundParticle->GetX()) : GroundParticle->GetTransformXRCom().GetLocation();
397     Объявляет — const FVector R = FloorResult.HitResult.ImpactPoint - Pos;
398     Объявляет — const FVector GroundV = GroundParticle->GetV() + GroundParticle->GetW().Cross(R);
399     Объявляет — const FVector Dir = CharacterVelocity.GetSafeNormal();
400     Объявляет — float SurfaceV = Chaos::FVec3::VectorPlaneProject(CharacterVelocity - GroundV, FloorResult.HitResult.ImpactNormal).Dot(Dir);
401     Записывает в bWalkable значение bWalkable && (SurfaceV > UE_KINDA_SMALL_NUMBER)
405 Возвращает bWalkable
```

<a id="sym-222946"></a>

## UChaosWalkingMode::GetFloorAndCheckMovement

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 408 · function

```
void UChaosWalkingMode::GetFloorAndCheckMovement(const FMoverDefaultSyncState & SyncState,const FProposedMove & ProposedMove,const FChaosMoverSimulationDefaultInputs & DefaultSimInputs,float DeltaSeconds,FFloorCheckResult & OutFloorResult,FWaterCheckResult & OutWaterResult,FVector & OutDeltaPos) const
```

AST · строки 408–537

```
410 Объявляет — FVector DeltaPos = ProposedMove.LinearVelocity * DeltaSeconds;
411 Записывает в OutDeltaPos значение DeltaPos
413 Объявляет — float VelocityPadding = 0.0f;
414 Если (bVelocityPaddingWalkingModeRollbackUseNewCode)
416   Объявляет — const FVector VelocityWithGravity = SyncState.GetVelocity_WorldSpace() + UMovementUtils::ComputeVelocityFromGravity(DefaultSimInputs.Gravity, DeltaSeconds);
417   Записывает в VelocityPadding значение FMath::Max(DefaultSimInputs.UpDir.Dot(-VelocityWithGravity) * DeltaSeconds, 0.0f)
419 Иначе
421   Записывает в VelocityPadding значение FMath::Max(DefaultSimInputs.UpDir.Dot(SyncState.GetVelocity_WorldSpace()) * DeltaSeconds, 0.0f)
424 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
425 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr ? SharedSettingsStrongPtr.Get() : GetDefault<USharedChaosCharacterMovementSettings>();
426 Вызывает check(SharedSettings)
428 Объявляет — UE::ChaosMover::Utils::FFloorSweepParams SweepParams{ .ResponseParams = DefaultSimInputs.CollisionResponseParams, .QueryParams = DefaultSimInputs.CollisionQueryParams, .Location = SyncState.GetLocation_WorldSpace(), .DeltaPos = DeltaPos, .UpDir = DefaultSimInputs.UpDir, .World = DefaultSimInputs.World, .QueryDistance = GetTargetHeight() + SharedSettings->MaxStepHeight + VelocityPadding, .QueryRadius = FMath::Min(GetGroundQueryRadius(), FMath::Max(DefaultSimInputs.PawnCollisionRadius - 5.0f, 0.0f)), .MaxWalkSlopeCosine = GetMaxWalkSlopeCosine(), .TargetHeight = GetTargetHeight(), .CollisionChannel = DefaultSimInputs.CollisionChannel };
443 Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, OutFloorResult, OutWaterResult)
445 Если (!OutFloorResult.bBlockingHit)
448   Завершает вызов без значения
451 Объявляет — bool bWalkableFloor = OutFloorResult.bWalkableFloor && CanStepUpOnHitSurface(OutFloorResult, ProposedMove.LinearVelocity);
452 Если (bWalkableFloor)
455   Завершает вызов без значения
459 Объявляет — const float StepBlockedHeight = GetTargetHeight() - DefaultSimInputs.PawnCollisionHalfHeight + DefaultSimInputs.PawnCollisionRadius;
460 Объявляет — const float StepHeight = GetTargetHeight() - OutFloorResult.FloorDist;
462 Объявляет — bool bIsDynamicSurface = false;
463 Если (const Chaos::FPBDRigidParticleHandle* GroundParticle = UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal(OutFloorResult))
465   Записывает в bIsDynamicSurface значение GroundParticle->IsDynamic()
468 Если ((StepHeight > StepBlockedHeight) || bIsDynamicSurface)
471   Записывает в SweepParams.QueryRadius значение 0.25f * GetGroundQueryRadius()
472   Записывает в SweepParams.DeltaPos значение FVector::ZeroVector
474   Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, OutFloorResult, OutWaterResult)
475   Записывает в OutFloorResult.bWalkableFloor значение OutFloorResult.bWalkableFloor && CanStepUpOnHitSurface(OutFloorResult, ProposedMove.LinearVelocity)
476   Завершает вызов без значения
479 Если (DeltaPos.SizeSquared() < UE_SMALL_NUMBER)
482   Записывает в OutDeltaPos значение FVector::ZeroVector
483   Завершает вызов без значения
487 Объявляет — FVector HorizSurfaceDir = FVector::VectorPlaneProject(OutFloorResult.HitResult.ImpactNormal, DefaultSimInputs.UpDir);
488 Объявляет — float HorizSurfaceDirSizeSq = HorizSurfaceDir.SizeSquared();
489 Объявляет — bool bFoundOutwardDir = false;
490 Если (HorizSurfaceDirSizeSq > UE_SMALL_NUMBER)
492   Обновляет HorizSurfaceDir операцией *= с FMath::InvSqrt(HorizSurfaceDirSizeSq)
493   Записывает в bFoundOutwardDir значение true
495 Иначе
498   Записывает в HorizSurfaceDir значение FVector::VectorPlaneProject(OutFloorResult.HitResult.Normal, DefaultSimInputs.UpDir)
499   Записывает в HorizSurfaceDirSizeSq значение HorizSurfaceDir.SizeSquared()
501   Если (HorizSurfaceDirSizeSq > UE_SMALL_NUMBER)
503     Обновляет HorizSurfaceDir операцией *= с FMath::InvSqrt(HorizSurfaceDirSizeSq)
504     Записывает в bFoundOutwardDir значение true
508 Если (bFoundOutwardDir)
510   Объявляет — const float DP = DeltaPos.Dot(HorizSurfaceDir);
511   Объявляет — FVector NewDeltaPos = DeltaPos;
512   Если (DP > 0.0f)
515     Записывает в SweepParams.QueryRadius значение 0.0f
517   Иначе
520     Записывает в SweepParams.QueryRadius значение 0.25f * GetGroundQueryRadius()
521     Записывает в NewDeltaPos значение DeltaPos - DP * HorizSurfaceDir
523   Записывает в SweepParams.DeltaPos значение NewDeltaPos
525   Вызывает UE::ChaosMover::Utils::FloorSweep_Internal(SweepParams, OutFloorResult, OutWaterResult)
526   Записывает в OutFloorResult.bWalkableFloor значение OutFloorResult.bWalkableFloor && CanStepUpOnHitSurface(OutFloorResult, ProposedMove.LinearVelocity)
528   Если (OutFloorResult.bWalkableFloor)
530     Записывает в OutDeltaPos значение NewDeltaPos
533 Иначе
535   Записывает в OutDeltaPos значение FVector::ZeroVector
```

<a id="sym-222947"></a>

## UChaosWalkingMode::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modes/ChaosWalkingMode.cpp, строка 539 · function

```
void UChaosWalkingMode::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier) const
```

AST · строки 539–620

```
541 Вызывает Super::ModifyContacts(TimeStep, InputData, OutputData, Modifier)
543 Вызывает check(Simulation)
546 Объявляет — Chaos::FGeometryParticleHandle* UpdatedParticle = nullptr;
547 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
548 Если (SimInputs)
550   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal ReadInterface = Chaos::FPhysicsObjectInternalInterface::GetRead();
551   Записывает в UpdatedParticle значение ReadInterface.GetParticle(SimInputs->PhysicsObject)
554 Если (!UpdatedParticle)
556   Завершает вызов без значения
559 Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
560 Если (!SharedSettingsStrongPtr)
562   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosWalkingMode unable to read from shared settings (USharedChaosCharacterMovementSettings)")
563   Завершает вызов без значения
565 Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
566 Вызывает check(SharedSettings)
569 Объявляет — Chaos::FGeometryParticleHandle* GroundParticle = nullptr;
570 Объявляет — FFloorCheckResult FloorResult;
571 Записывает в FloorResult.FloorDist значение 1.0e10
572 Если (const UMoverBlackboard* SimBlackboard = Simulation->GetBlackboard())
574   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult)
575   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
576   Записывает в GroundParticle значение Interface.GetParticle(FloorResult.HitResult.PhysicsObject)
579 Объявляет — const float CharacterHeight = UpdatedParticle->GetX().Dot(SimInputs->UpDir);
580 Объявляет — const float EndCapHeight = CharacterHeight - SimInputs->PawnCollisionHalfHeight + SimInputs->PawnCollisionRadius;
581 Объявляет — constexpr float CosThetaMax = 0.707f;
583 Объявляет — float MinContactHeightStepUps = CharacterHeight - 1.0e10f;
584 Объявляет — const float StepDistance = FMath::Abs(GetTargetHeight() - FloorResult.FloorDist);
585 Если (StepDistance >= UE_KINDA_SMALL_NUMBER)
587   Записывает в MinContactHeightStepUps значение CharacterHeight - GetTargetHeight() + (1.0f + GroundDamping) * SharedSettings->MaxStepHeight
590 Перебор — for (Chaos::FContactPairModifier& PairModifier : Modifier.GetContacts(UpdatedParticle))
592   Объявляет — const int32 CharacterIdx = UpdatedParticle == PairModifier.GetParticlePair()[0] ? 0 : 1;
593   Объявляет — Chaos::FGeometryParticleHandle* OtherParticle = PairModifier.GetOtherParticle(UpdatedParticle);
594   Если (!OtherParticle)
596     Переходит к следующей итерации — continue;
598   Объявляет — const bool bOtherParticleIsGround = OtherParticle == GroundParticle;
600   Цикл — for (int32 Idx = 0; Idx < PairModifier.GetNumContacts(); ++Idx)
602     Объявляет — Chaos::FVec3 Point0, Point1;
603     Вызывает PairModifier.GetWorldContactLocations(Idx, Point0, Point1)
604     Объявляет — Chaos::FVec3 CharacterPoint = CharacterIdx == 0 ? Point0 : Point1;
606     Объявляет — Chaos::FVec3 ContactNormal = PairModifier.GetWorldNormal(Idx);
607     Если ((ContactNormal.Z > CosThetaMax) && CharacterPoint.Z < EndCapHeight)
611       Вызывает PairModifier.SetContactPointDisabled(Idx)
613     Иначе
613       Если (bOtherParticleIsGround && CharacterPoint.Z < MinContactHeightStepUps)
616         Вызывает PairModifier.SetContactPointDisabled(Idx)
```

<a id="sym-222948"></a>

## FChaosStanceModifier::FChaosStanceModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 19 · function

```
FChaosStanceModifier::FChaosStanceModifier()
```

AST · строки 19–23

```
20 Инициализирует — : ActiveStance(EStanceMode::Invalid)
22 Записывает в DurationMs значение -1.0f
```

<a id="sym-222949"></a>

## FChaosStanceModifier::HasGameplayTag

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 25 · function

```
bool FChaosStanceModifier::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 25–34

```
28 Если (bExactMatch)
30   Возвращает TagToFind.MatchesTagExact(Mover_IsCrouching)
33 Возвращает TagToFind.MatchesTag(Mover_IsCrouching)
```

<a id="sym-222950"></a>

## FChaosStanceModifier::GetGameplayTags

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 36 · function

```
void FChaosStanceModifier::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

Передаёт управление InOutTags.AddTag с аргументами Mover_IsCrouching. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает InOutTags.AddTag(Mover_IsCrouching)
```

<a id="sym-222951"></a>

## FChaosStanceModifier::GetCapsule

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 41 · function

```
const Chaos::FCapsule * FChaosStanceModifier::GetCapsule(Chaos::FPBDRigidParticleHandle * ParticleHandle) const
```

AST · строки 41–66

```
43 Объявляет — const Chaos::FCapsule* FoundCapsule = nullptr;
45 Объявляет — const Chaos::FImplicitObjectRef Geometry = ParticleHandle->GetGeometry();
46 Если (Geometry && Geometry->IsValidGeometry())
48   Записывает в FoundCapsule значение ParticleHandle->GetGeometry()->GetObject<Chaos::FCapsule>()
49   Если (!FoundCapsule)
51     Если (const Chaos::FImplicitObjectUnion* ImplicitUnion = ParticleHandle->GetGeometry()->GetObject<Chaos::FImplicitObjectUnion>())
53       Перебор — for (const Chaos::FImplicitObjectRef ObjectRef : ImplicitUnion->GetObjects())
55         Записывает в FoundCapsule значение ObjectRef->GetObject<Chaos::FCapsule>()
56         Если (FoundCapsule)
58           Выходит из ближайшего цикла или switch — break;
65 Возвращает FoundCapsule
```

<a id="sym-222952"></a>

## FChaosStanceModifier::UpdateStance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 68 · function

```
void FChaosStanceModifier::UpdateStance(const FMovementModifierParams_Async & AsyncParams,EStanceMode NewStance)
```

AST · строки 68–184

```
70 Если (!AsyncParams.IsValid())
72   Завершает вызов без значения
75 Объявляет — UChaosMoverSimulation* Simulation = Cast<UChaosMoverSimulation>(AsyncParams.Simulation);
76 Если (!Simulation)
78   Завершает вызов без значения
81 Объявляет — FName ModeName = CurrentModeName.IsNone() ? AsyncParams.SyncState->MovementMode : CurrentModeName;
82 Объявляет — IChaosCharacterMovementModeInterface* CharacterMode = Cast<IChaosCharacterMovementModeInterface>(Simulation->FindMovementModeByName_Mutable(ModeName));
83 Если (!CharacterMode)
85   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosStanceModifier only works with character modes")
86   Завершает вызов без значения
89 Объявляет — const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>();
90 Если (!SimInputs)
92   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosStanceModifier requires FCharacterDefaultInputs")
93   Завершает вызов без значения
96 Объявляет — FPhysScene* Scene = SimInputs->World ? SimInputs->World->GetPhysicsScene() : nullptr;
97 Объявляет — Chaos::FPhysicsSolver* Solver = Scene ? Scene->GetSolver() : nullptr;
98 Если (!Solver)
100   Вызывает UE_LOGF(LogChaosMover, Warning, "ChaosStanceModifier requires FPhysicsSolver")
101   Завершает вызов без значения
104 Если (NewStance == ActiveStance)
112   Если (!AsyncParams.TimeStep->bIsResimulating || !AsyncParams.TimeStep->bIsFirstResimFrame)
114     Вызывает UE_LOGF(LogChaosMover, Verbose, "Skipping stance change - not required")
115     Завершает вызов без значения
119 Объявляет — Chaos::FWritePhysicsObjectInterface_Internal WriteInterface = Chaos::FPhysicsObjectInternalInterface::GetWrite();
120 Объявляет — Chaos::FPBDRigidParticleHandle* ParticleHandle = WriteInterface.GetRigidParticle(SimInputs->PhysicsObject);
121 Если (!ParticleHandle)
123   Завершает вызов без значения
126 Объявляет — const Chaos::FCapsule* Capsule = GetCapsule(ParticleHandle);
127 Если (!Capsule)
129   Вызывает UE_LOGF(LogChaosMover, Warning, "No capsule shape found in ChaosStanceModifier")
130   Завершает вызов без значения
134 Вызывает Solver->GetEvolution()->InvalidateParticle(ParticleHandle)
137 Объявляет — float NewHalfHeight, NewRadius, NewGroundClearance;
138 Если (NewStance == EStanceMode::Crouch)
140   Записывает в NewHalfHeight значение ModifiedCapsuleHalfHeight
141   Записывает в NewRadius значение ModifiedCapsuleRadius
142   Записывает в NewGroundClearance значение ModifiedCapsuleGroundClearance
144   Если (MaxSpeedOverride.IsSet())
146     Вызывает CharacterMode->OverrideMaxSpeed(MaxSpeedOverride.GetValue())
149   Если (AccelerationOverride.IsSet())
151     Вызывает CharacterMode->OverrideAcceleration(AccelerationOverride.GetValue())
154 Иначе
156   Записывает в NewHalfHeight значение DefaultCapsuleHalfHeight
157   Записывает в NewRadius значение DefaultCapsuleRadius
158   Записывает в NewGroundClearance значение DefaultCapsuleGroundClearance
160   Вызывает CharacterMode->ClearMaxSpeedOverride()
161   Вызывает CharacterMode->ClearAccelerationOverride()
164 Вызывает UpdateCapsule(ParticleHandle, NewRadius, NewHalfHeight, NewGroundClearance, CharacterMode->GetTargetHeight())
166 Объявляет — EStanceMode OldStance = ActiveStance;
167 Записывает в ActiveStance значение NewStance
171 Объявляет — Chaos::FImplicitObjectPtr NewCapsule = ParticleHandle->GetGeometry();
172 Объявляет — Chaos::FPhysicsObjectHandle PhysicsObject = SimInputs->PhysicsObject;
174 Объявляет — auto SetGeometryGTCallback = [NewCapsule, PhysicsObject](const FMoverSimulationEventData & Data, const FMoverSimEventGameThreadContext& GTContext) { Chaos::FPBDRigidParticle* Particle = FPhysicsObjectExternalInterface::LockRead(PhysicsObject)->GetRigidParticle(PhysicsObject); if (Particle && NewCapsule.IsValid()) { Particle->SetGeometry(NewCapsule); } };
183 Вызывает Simulation->AddEvent(MakeShared<FStanceModifiedEventData>(*AsyncParams.TimeStep, OldStance, ActiveStance, SetGeometryGTCallback))
```

<a id="sym-222953"></a>

## FChaosStanceModifier::UpdateStance::__anon844661220102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 174 · function

```
FChaosStanceModifier::UpdateStance::__anon844661220102(const FMoverSimulationEventData & Data, const FMoverSimEventGameThreadContext& GTContext)
```

Лямбда AST · строки 174–180

```
174 Захват лямбды — [NewCapsule, PhysicsObject]
175 Объявляет — Chaos::FPBDRigidParticle* Particle = FPhysicsObjectExternalInterface::LockRead(PhysicsObject)->GetRigidParticle(PhysicsObject);
176 Если (Particle && NewCapsule.IsValid())
178   Вызывает Particle->SetGeometry(NewCapsule)
```

<a id="sym-222954"></a>

## FChaosStanceModifier::OnStart_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 186 · function

```
void FChaosStanceModifier::OnStart_Async(const FMovementModifierParams_Async & AsyncParams)
```

AST · строки 186–192

```
188 Вызывает UpdateStance(AsyncParams, EStanceMode::Crouch)
191 Записывает в CurrentModeName значение AsyncParams.SyncState->MovementMode
```

<a id="sym-222955"></a>

## FChaosStanceModifier::OnEnd_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 194 · function

```
void FChaosStanceModifier::OnEnd_Async(const FMovementModifierParams_Async & AsyncParams)
```

AST · строки 194–199

```
196 Вызывает UpdateStance(AsyncParams, EStanceMode::Invalid)
198 Записывает в CurrentModeName значение NAME_None
```

<a id="sym-222956"></a>

## FChaosStanceModifier::UpdateCapsule

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 201 · function

```
void FChaosStanceModifier::UpdateCapsule(Chaos::FPBDRigidParticleHandle * ParticleHandle,float NewRadius,float NewHalfHeight,float NewGroundClearance,float TargetHeight)
```

AST · строки 201–213

```
203 Вызывает check(ParticleHandle)
205 Объявляет — const float NewHeight = FMath::Max(2.0f * (NewHalfHeight - NewRadius), 0.0f);
206 Объявляет — const Chaos::FVec3 Axis = Chaos::FVec3::UpVector;
207 Объявляет — const Chaos::FVec3 NewX1 = (NewGroundClearance + NewRadius - TargetHeight) * Axis;
208 Объявляет — const Chaos::FVec3 NewX2 = NewX1 + Axis * NewHeight;
209 Объявляет — const Chaos::FCapsule NewCapsule(NewX1, NewX2, NewRadius);
211 Вызывает ParticleHandle->SetGeometry(Chaos::FImplicitObjectPtr(new Chaos::FCapsule(NewX1, NewX2, NewRadius)))
212 Вызывает ParticleHandle->SetCenterOfMass(NewCapsule.GetCenterf())
```

<a id="sym-222957"></a>

## FChaosStanceModifier::OnPostMovement_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 215 · function

```
void FChaosStanceModifier::OnPostMovement_Async(const FMovementModifierParams_Async & AsyncParams)
```

AST · строки 215–221

```
217 Если (bCancelOnModeChange && CurrentModeName != AsyncParams.SyncState->MovementMode)
219   Записывает в DurationMs значение 0
```

<a id="sym-222958"></a>

## FChaosStanceModifier::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 223 · function

```
FMovementModifierBase * FChaosStanceModifier::Clone() const
```

AST · строки 223–226

```
225 Возвращает new FChaosStanceModifier(*this)
```

<a id="sym-222959"></a>

## FChaosStanceModifier::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 228 · function

```
void FChaosStanceModifier::NetSerialize(FArchive & Ar)
```

AST · строки 228–243

```
230 Вызывает Super::NetSerialize(Ar)
232 Операция — Ar << ActiveStance
233 Операция — Ar << bCancelOnModeChange
234 Операция — Ar << ModifiedCapsuleHalfHeight
235 Операция — Ar << ModifiedCapsuleRadius
236 Операция — Ar << ModifiedCapsuleGroundClearance
237 Операция — Ar << DefaultCapsuleHalfHeight
238 Операция — Ar << DefaultCapsuleRadius
239 Операция — Ar << DefaultCapsuleGroundClearance
240 Операция — Ar << AccelerationOverride
241 Операция — Ar << MaxSpeedOverride
242 Операция — Ar << CurrentModeName
```

<a id="sym-222960"></a>

## FChaosStanceModifier::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 245 · function

```
UScriptStruct * FChaosStanceModifier::GetScriptStruct() const
```

Возвращает результат FChaosStanceModifier::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FChaosStanceModifier::StaticStruct()
```

<a id="sym-222961"></a>

## FChaosStanceModifier::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 250 · function

```
FString FChaosStanceModifier::ToSimpleString() const
```

AST · строки 250–253

```
252 Возвращает FString::Printf(TEXT("Chaos Stance Modifier"))
```

<a id="sym-222962"></a>

## FChaosStanceModifier::AddReferencedObjects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Modifiers/ChaosStanceModifier.cpp, строка 255 · function

```
void FChaosStanceModifier::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-222963"></a>

## UChaosCharacterCrouchCheck::UChaosCharacterCrouchCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 19 · function

```
UChaosCharacterCrouchCheck::UChaosCharacterCrouchCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bSupportsAsync значение true
23 Записывает в bAllowModeReentry значение true
24 Записывает в bFirstSubStepOnly значение true
```

<a id="sym-222964"></a>

## UChaosCharacterCrouchCheck::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 27 · function

```
void UChaosCharacterCrouchCheck::OnRegistered()
```

AST · строки 27–35

```
29 Вызывает Super::OnRegistered()
31 Если (const UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(GetMoverComponent()->GetUpdatedComponent()))
33   Вызывает PrimComp->CalcBoundingCylinder(OriginalCapsuleRadius, OriginalCapsuleHalfHeight)
```

<a id="sym-222965"></a>

## UChaosCharacterCrouchCheck::OnUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 37 · function

```
void UChaosCharacterCrouchCheck::OnUnregistered()
```

Передаёт управление Super::OnUnregistered без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Super::OnUnregistered()
```

<a id="sym-222966"></a>

## UChaosCharacterCrouchCheck::CanCrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 42 · function

```
bool UChaosCharacterCrouchCheck::CanCrouch(const FSimulationTickParams & Params) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-222967"></a>

## UChaosCharacterCrouchCheck::CanUncrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 47 · function

```
bool UChaosCharacterCrouchCheck::CanUncrouch(const FSimulationTickParams & Params) const
```

AST · строки 47–69

```
49 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
51   Если (const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
53     Объявляет — UE::ChaosMover::Utils::FCapsuleOverlapTestParams OverlapTestParams{ .ResponseParams = SimInputs->CollisionResponseParams, .QueryParams = SimInputs->CollisionQueryParams, .Location = StartingSyncState->GetLocation_WorldSpace(), .UpDir = SimInputs->UpDir, .World = SimInputs->World, .CapsuleHalfHeight = OriginalCapsuleHalfHeight, .CapsuleRadius = OriginalCapsuleRadius, .CollisionChannel = SimInputs->CollisionChannel };
64     Возвращает !UE::ChaosMover::Utils::CapsuleOverlapTest_Internal(OverlapTestParams)
68 Возвращает false
```

<a id="sym-222968"></a>

## UChaosCharacterCrouchCheck::Crouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 71 · function

```
void UChaosCharacterCrouchCheck::Crouch(const FSimulationTickParams & TickParams)
```

AST · строки 71–93

```
73 Вызывает UE_LOGF(LogChaosMover, Verbose, "Crouch Activated")
75 Объявляет — float OriginalCapsuleGroundClearance = 10.0f;
76 Если (const IChaosCharacterMovementModeInterface* CharacterMode = Cast<IChaosCharacterMovementModeInterface>(Simulation->GetCurrentMovementMode()))
78   Записывает в OriginalCapsuleGroundClearance значение CharacterMode->GetTargetHeight() - OriginalCapsuleHalfHeight
81 Объявляет — TSharedPtr<FChaosStanceModifier> StanceModifier = MakeShared<FChaosStanceModifier>();
82 Записывает в StanceModifier->ModifiedCapsuleHalfHeight значение CapsuleHalfHeight.IsSet() ? CapsuleHalfHeight.GetValue() : OriginalCapsuleHalfHeight
83 Записывает в StanceModifier->ModifiedCapsuleRadius значение CapsuleRadius.IsSet() ? CapsuleRadius.GetValue() : OriginalCapsuleRadius
84 Записывает в StanceModifier->ModifiedCapsuleGroundClearance значение CapsuleGroundClearance.IsSet() ? CapsuleGroundClearance.GetValue() : OriginalCapsuleGroundClearance
85 Записывает в StanceModifier->DefaultCapsuleHalfHeight значение OriginalCapsuleHalfHeight
86 Записывает в StanceModifier->DefaultCapsuleRadius значение OriginalCapsuleRadius
87 Записывает в StanceModifier->DefaultCapsuleGroundClearance значение OriginalCapsuleGroundClearance
88 Записывает в StanceModifier->AccelerationOverride значение Acceleration
89 Записывает в StanceModifier->MaxSpeedOverride значение MaxSpeed
90 Записывает в StanceModifier->bCancelOnModeChange значение bCancelOnModeChange
92 Вызывает Simulation->QueueMovementModifier(MoveTemp(StanceModifier))
```

<a id="sym-222969"></a>

## UChaosCharacterCrouchCheck::Uncrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 95 · function

```
void UChaosCharacterCrouchCheck::Uncrouch(const FSimulationTickParams & TickParams)
```

AST · строки 95–105

```
97 Вызывает UE_LOGF(LogChaosMover, Verbose, "Uncrouch Activated")
99 Вызывает check(Simulation)
101 Если (const FChaosStanceModifier* Modifier = Simulation->FindMovementModifierByType<FChaosStanceModifier>())
103   Вызывает Simulation->CancelModifierFromHandle(Modifier->GetHandle())
```

<a id="sym-222970"></a>

## UChaosCharacterCrouchCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 107 · function

```
FTransitionEvalResult UChaosCharacterCrouchCheck::Evaluate_Implementation(const FSimulationTickParams & TickParams) const
```

AST · строки 107–158

```
109 Объявляет — FTransitionEvalResult EvalResult;
111 Если (!Simulation)
113   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterCrouchCheck. Check you have a Chaos Backend")
114   Возвращает EvalResult
117 Если (bTriggerCrouch || bTriggerUncrouch)
119   Вызывает UE_LOGF(LogChaosMover, Warning, "Trying to crouch/uncrouch in the same substep")
120   Возвращает EvalResult
123 Объявляет — const FChaosMoverCrouchInputs* CrouchInputs = TickParams.StartState.InputCmd.InputCollection.FindDataByType<FChaosMoverCrouchInputs>();
124 Если (CrouchInputs)
126   Если (Simulation->HasMovementMode(TickParams.StartState.SyncState.MovementMode))
128     Объявляет — bool bIsCrouching = Simulation->HasGameplayTag(Mover_IsCrouching, true);
130     Если (bIsCrouching && !CrouchInputs->bWantsToCrouch && CanUncrouch(TickParams))
132       Записывает в bTriggerUncrouch значение true
133       Если (TransitionToUncrouchedMode.IsSet())
135         Записывает в EvalResult.NextMode значение TransitionToUncrouchedMode.GetValue()
137       Иначе
139         Записывает в EvalResult.NextMode значение TickParams.StartState.SyncState.MovementMode
142     Иначе
142       Если (!bIsCrouching && CrouchInputs->bWantsToCrouch && CanCrouch(TickParams))
144         Записывает в bTriggerCrouch значение true
145         Если (TransitionToCrouchedMode.IsSet())
147           Записывает в EvalResult.NextMode значение TransitionToCrouchedMode.GetValue()
149         Иначе
151           Записывает в EvalResult.NextMode значение TickParams.StartState.SyncState.MovementMode
157 Возвращает EvalResult
```

<a id="sym-222971"></a>

## UChaosCharacterCrouchCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterCrouchCheck.cpp, строка 160 · function

```
void UChaosCharacterCrouchCheck::Trigger_Implementation(const FSimulationTickParams & TickParams)
```

AST · строки 160–178

```
162 Если (!Simulation)
164   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterCrouchCheck. Check you have a Chaos Backend")
165   Завершает вызов без значения
168 Если (bTriggerCrouch)
170   Вызывает Crouch(TickParams)
172 Иначе
172   Если (bTriggerUncrouch)
174     Вызывает Uncrouch(TickParams)
177 Записывает в bTriggerUncrouch значение bTriggerCrouch = false
```

<a id="sym-222972"></a>

## UChaosCharacterFallingCheck::UChaosCharacterFallingCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterFallingCheck.cpp, строка 18 · function

```
UChaosCharacterFallingCheck::UChaosCharacterFallingCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bSupportsAsync значение true
23 Записывает в TransitionToFallingMode значение DefaultModeNames::Falling
24 Вызывает SharedSettingsClasses.Add(USharedChaosCharacterMovementSettings::StaticClass())
```

<a id="sym-222973"></a>

## UChaosCharacterFallingCheck::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterFallingCheck.cpp, строка 27 · function

```
void UChaosCharacterFallingCheck::OnRegistered()
```

AST · строки 27–36

```
29 Вызывает Super::OnRegistered()
31 Объявляет — TObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsPtr = GetMoverComponent()->FindSharedSettings<USharedChaosCharacterMovementSettings>();
32 Если (ensureMsgf(SharedSettingsPtr, TEXT("Failed to find instance of USharedChaosCharacterMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this)))
34   Записывает в SharedSettingsWeakPtr значение TWeakObjectPtr<const USharedChaosCharacterMovementSettings>(SharedSettingsPtr)
```

<a id="sym-222974"></a>

## UChaosCharacterFallingCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterFallingCheck.cpp, строка 38 · function

```
FTransitionEvalResult UChaosCharacterFallingCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 38–138

```
40 Объявляет — FTransitionEvalResult EvalResult;
42 Если (TransitionToFallingMode.IsNone())
44   Вызывает UE_LOGF(LogChaosMover, Warning, "No TransitionToFallingMode set on UChaosCharacterFallingCheck.")
45   Возвращает EvalResult
48 Если (!Simulation)
50   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterFallingCheck. Check you have a Chaos Backend")
51   Возвращает EvalResult
54 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
56 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
58   Объявляет — UMoverBlackboard* Blackboard = Simulation->GetBlackboard_Mutable();
59   Вызывает check(Blackboard)
61   Объявляет — FFloorCheckResult FloorResult;
62   Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
63   Если (!(Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult) && Blackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo)))
65     Возвращает EvalResult
68   Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
69   Если (!StartingSyncState)
71     Возвращает EvalResult
74   Объявляет — TStrongObjectPtr<const USharedChaosCharacterMovementSettings> SharedSettingsStrongPtr = SharedSettingsWeakPtr.Pin();
75   Если (!SharedSettingsStrongPtr)
77     Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterFallingCheck unable to read from shared settings (USharedChaosCharacterMovementSettings)")
78     Возвращает EvalResult
80   Объявляет — const USharedChaosCharacterMovementSettings* SharedSettings = SharedSettingsStrongPtr.Get();
81   Вызывает check(SharedSettings)
83   Если (TStrongObjectPtr<const UBaseMovementMode> BaseMode = Simulation->FindMovementModeByName(Params.StartState.SyncState.MovementMode).Pin())
85     Если (const IChaosCharacterMovementModeInterface* Mode = Cast<IChaosCharacterMovementModeInterface>(BaseMode.Get()))
87       Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
88       Объявляет — const FVector ProjectedVelocity = StartingSyncState->GetVelocity_WorldSpace() + SimInputs->Gravity * DeltaSeconds;
89       Объявляет — FVector ProjectedGroundVelocity = GroundDynamicsInfo.LinearVelocity;
90       Если (GroundDynamicsInfo.bIsDynamic && GroundDynamicsInfo.bIsGravityEnabled)
94         Обновляет ProjectedGroundVelocity операцией += с SimInputs->PhysicsObjectGravity * SimInputs->UpDir * DeltaSeconds
96       Объявляет — const bool bIsGroundMoving = FMath::Abs(ProjectedGroundVelocity.Dot(SimInputs->UpDir)) > UE_KINDA_SMALL_NUMBER;
97       Объявляет — const FVector ProjectedRelativeVelocity = ProjectedVelocity - ProjectedGroundVelocity;
98       Объявляет — const float ProjectedRelativeNormalVelocity = FloorResult.HitResult.ImpactNormal.Dot(ProjectedVelocity - ProjectedGroundVelocity);
99       Объявляет — const float ProjectedRelativeVerticalVelocity = SimInputs->UpDir.Dot(ProjectedVelocity - ProjectedGroundVelocity);
100       Объявляет — const float VerticalVelocityLimit = UE::ChaosMover::CVars::FallingCheckRelativeSpeedLimit;
101       Объявляет — bool bIsLiftingOffSurface = false;
102       Если ((ProjectedRelativeNormalVelocity > VerticalVelocityLimit) && bIsGroundMoving && (ProjectedRelativeVerticalVelocity > VerticalVelocityLimit))
104         Записывает в bIsLiftingOffSurface значение true
107       Объявляет — const bool bIsWithinReach = FloorResult.FloorDist - Mode->GetTargetHeight() <= SharedSettings->MaxStepHeight;
108       Объявляет — bool bIsSupported = bIsWithinReach && !bIsLiftingOffSurface;
109       Объявляет — float TimeSinceSupported = MaxUnsupportedTimeBeforeFalling;
110       Вызывает Blackboard->TryGet(CommonBlackboard::TimeSinceSupported, TimeSinceSupported)
112       Если (bIsSupported)
114         Вызывает Blackboard->Set(CommonBlackboard::TimeSinceSupported, 0.0f)
116       Иначе
116         Если (!bIsLiftingOffSurface)
119           Обновляет TimeSinceSupported операцией += с DeltaSeconds
120           Вызывает Blackboard->Set(CommonBlackboard::TimeSinceSupported, TimeSinceSupported)
121           Записывает в bIsSupported значение TimeSinceSupported < MaxUnsupportedTimeBeforeFalling
123         Иначе
126           Вызывает Blackboard->Set(CommonBlackboard::TimeSinceSupported, MaxUnsupportedTimeBeforeFalling)
129       Если (!bIsSupported)
131         Записывает в EvalResult.NextMode значение TransitionToFallingMode
137 Возвращает EvalResult
```

<a id="sym-222975"></a>

## UChaosCharacterFallingCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterFallingCheck.cpp, строка 140 · function

```
void UChaosCharacterFallingCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-222976"></a>

## Private::ApplyImpulse

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterJumpCheck.cpp, строка 20 · function

```
void Private::ApplyImpulse(Chaos::FPBDRigidParticleHandle * Particle,const Chaos::FVec3 & Impulse,const Chaos::FVec3 & Location)
```

AST · строки 20–27

```
22 Объявляет — Chaos::FRigidTransform3 ComTransform = Particle->GetTransformXRCom();
23 Объявляет — const Chaos::FVec3 Offset = Location - ComTransform.GetLocation();
24 Объявляет — const Chaos::FMatrix33 WorldInvI = Chaos::Utilities::ComputeWorldSpaceInertia(ComTransform.GetRotation(), Particle->ConditionedInvI());
25 Вызывает Particle->SetW(Particle->GetW() + WorldInvI * Offset.Cross(Impulse))
26 Вызывает Particle->SetV(Particle->GetV() + Particle->InvM() * Impulse)
```

<a id="sym-222977"></a>

## UChaosCharacterJumpCheck::UChaosCharacterJumpCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterJumpCheck.cpp, строка 30 · function

```
UChaosCharacterJumpCheck::UChaosCharacterJumpCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–37

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в bSupportsAsync значение true
34 Записывает в bFirstSubStepOnly значение true
36 Записывает в TransitionToMode значение DefaultModeNames::Falling
```

<a id="sym-222978"></a>

## UChaosCharacterJumpCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterJumpCheck.cpp, строка 39 · function

```
FTransitionEvalResult UChaosCharacterJumpCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 39–50

```
41 Объявляет — FTransitionEvalResult EvalResult;
43 Объявляет — const FCharacterDefaultInputs* CharacterInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
44 Если (CharacterInputs && CharacterInputs->bIsJumpJustPressed)
46   Записывает в EvalResult.NextMode значение TransitionToMode
49 Возвращает EvalResult
```

<a id="sym-222979"></a>

## UChaosCharacterJumpCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterJumpCheck.cpp, строка 52 · function

```
void UChaosCharacterJumpCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 52–122

```
54 Если (!Simulation)
56   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterJumpCheck. Check you have a Chaos Backend")
57   Завершает вызов без значения
60 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
62   Объявляет — FVector JumpVelocity = JumpUpwardsSpeed * SimInputs->UpDir;
66   Объявляет — const FMoverDefaultSyncState* StartingSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
67   Если (StartingSyncState)
69     Обновляет JumpVelocity операцией -= с StartingSyncState->GetVelocity_WorldSpace().Dot(SimInputs->UpDir) * SimInputs->UpDir
73   Объявляет — FFloorCheckResult FloorResult;
74   Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
75   Объявляет — const UMoverBlackboard* Blackboard = Simulation->GetBlackboard();
76   Если (Blackboard && Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult) && Blackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo))
78     Если (Chaos::FPhysicsObjectHandle GroundObject = FloorResult.HitResult.PhysicsObject)
80       Если (StartingSyncState)
82         Обновляет JumpVelocity операцией += с GroundDynamicsInfo.LinearVelocity.Dot(SimInputs->UpDir) * SimInputs->UpDir
87   Объявляет — TSharedPtr<FChaosCharacterApplyVelocityEffect> JumpMove = MakeShared<FChaosCharacterApplyVelocityEffect>();
88   Записывает в JumpMove->VelocityOrImpulseToApply значение JumpVelocity
89   Записывает в JumpMove->Mode значение EChaosMoverVelocityEffectMode::AdditiveVelocity
91   Вызывает Simulation->QueueInstantMovementEffect_Internal(JumpMove)
93   Объявляет — float StartingHeight = 0.0f;
94   Если (StartingSyncState)
96     Записывает в StartingHeight значение StartingSyncState->GetLocation_WorldSpace().Z
98   Вызывает Simulation->AddEvent(MakeShared<FJumpedEventData>(Params.TimeStep, StartingHeight))
101   Если (FractionalGroundReactionImpulse > 0.0f)
103     Если (Chaos::FPhysicsObjectHandle GroundObject = FloorResult.HitResult.PhysicsObject)
105       Объявляет — Chaos::FWritePhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetWrite();
106       Объявляет — const float CharacterMass = Interface.GetMass({ SimInputs->PhysicsObject });
107       Объявляет — FVector ImpulseToApply = -FractionalGroundReactionImpulse * CharacterMass * JumpVelocity;
108       Если (Chaos::FPBDRigidParticleHandle* GroundParticle = Interface.GetRigidParticle(GroundObject))
110         Если (GroundParticle->IsDynamic())
112           Вызывает Private::ApplyImpulse(GroundParticle, ImpulseToApply, FloorResult.HitResult.ImpactPoint)
118 Иначе
120   Вызывает UE_LOGF(LogChaosMover, Warning, "UChaosCharacterJumpCheck requires FChaosMoverSimulationDefaultInputs")
```

<a id="sym-222980"></a>

## UChaosCharacterLandingCheck::UChaosCharacterLandingCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLandingCheck.cpp, строка 15 · function

```
UChaosCharacterLandingCheck::UChaosCharacterLandingCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–22

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bSupportsAsync значение true
19 Записывает в bFirstSubStepOnly значение true
21 Записывает в TransitionToGroundMode значение DefaultModeNames::Walking
```

<a id="sym-222981"></a>

## UChaosCharacterLandingCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLandingCheck.cpp, строка 24 · function

```
FTransitionEvalResult UChaosCharacterLandingCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 24–94

```
26 Объявляет — FTransitionEvalResult EvalResult;
28 Если (!Simulation)
30   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterLandingCheck. Check you have a Chaos Backend")
31   Возвращает EvalResult
34 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
36 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
38   Объявляет — const UMoverBlackboard* Blackboard = Simulation->GetBlackboard();
39   Вызывает check(Blackboard)
41   Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
42   Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
43   Если (!CharacterInputs || !StartingSyncState)
45     Возвращает EvalResult
48   Если (TStrongObjectPtr<const UBaseMovementMode> BaseMode = Simulation->FindMovementModeByName(Params.StartState.SyncState.MovementMode).Pin())
50     Если (const IChaosCharacterMovementModeInterface* Mode = Cast<IChaosCharacterMovementModeInterface>(BaseMode.Get()))
52       Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
53       Объявляет — const FVector LinearVelocity = StartingSyncState->GetVelocity_WorldSpace();
54       Объявляет — const float VerticalVelocity = SimInputs->UpDir.Dot(LinearVelocity);
55       Объявляет — const bool bJumping = CharacterInputs && CharacterInputs->bIsJumpJustPressed;
56       Объявляет — const bool bIsMovingUp = bJumping || (VerticalVelocity > 0.0f);
57       Объявляет — const bool bIsAllowedToLand = !Simulation->HasGameplayTag(Mover_DisableLanding, false);
60       Если (!TransitionToGroundMode.IsNone() && bIsAllowedToLand)
62         Объявляет — FFloorCheckResult FloorResult;
63         Объявляет — UE::ChaosMover::FGroundDynamicsInfo GroundDynamicsInfo;
64         Если (Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult) && FloorResult.IsWalkableFloor() && Blackboard->TryGet(UE::ChaosMover::Blackboard::GroundDynamicsInfo, GroundDynamicsInfo))
66           Объявляет — const float TargetHeight = Mode->GetTargetHeight();
67           Объявляет — const float FloorDistanceWithFloorNormal = FloorResult.HitResult.ImpactNormal.Dot(StartingSyncState->GetLocation_WorldSpace() - FloorResult.HitResult.ImpactPoint);
68           Объявляет — const FVector LocalGroundVelocity = GroundDynamicsInfo.LinearVelocity;
69           Объявляет — const float RelativeVerticalVelocity = FloorResult.HitResult.ImpactNormal.Dot(LinearVelocity - LocalGroundVelocity);
70           Объявляет — const float ProjectedFloorDistance = FloorDistanceWithFloorNormal + RelativeVerticalVelocity * DeltaSeconds;
71           Объявляет — const bool bIsFloorWithinReach = ProjectedFloorDistance < TargetHeight + FloorDistanceTolerance + UE_KINDA_SMALL_NUMBER;
72           Объявляет — const bool bIsMovingUpRelativeToFloor = (RelativeVerticalVelocity > UE_KINDA_SMALL_NUMBER) || bJumping;
74           Если (bIsFloorWithinReach && !bIsMovingUpRelativeToFloor)
76             Если (Simulation->HasMovementMode(TransitionToGroundMode))
78               Записывает в EvalResult.NextMode значение TransitionToGroundMode
80             Иначе
82               Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid ground mode name %ls in ChaosCharacterLandingCheck. Cannot make transition", *TransitionToGroundMode.ToString())
85             Возвращает EvalResult
93 Возвращает EvalResult
```

<a id="sym-222982"></a>

## UChaosCharacterLandingCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLandingCheck.cpp, строка 96 · function

```
void UChaosCharacterLandingCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 96–118

```
98 Если (!Simulation)
100   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterLandingCheck. Check you have a Chaos Backend")
101   Завершает вызов без значения
105 Если (const UMoverBlackboard* Blackboard = Simulation->GetBlackboard())
107   Объявляет — FFloorCheckResult FloorResult;
108   Если (Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult))
110     Объявляет — const TSharedPtr<FLandedEventData> LandedEventData = AllocLandedEventData();
111     Если (LandedEventData.IsValid())
113       Вызывает PopulateLandedEventData(Params, FloorResult, *LandedEventData)
114       Вызывает Simulation->AddEvent(LandedEventData)
```

<a id="sym-222983"></a>

## UChaosCharacterLandingCheck::AllocLandedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLandingCheck.cpp, строка 120 · function

```
TSharedPtr<FLandedEventData> UChaosCharacterLandingCheck::AllocLandedEventData()
```

AST · строки 120–123

```
122 Возвращает MakeShared<FLandedEventData>()
```

<a id="sym-222984"></a>

## UChaosCharacterLandingCheck::PopulateLandedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLandingCheck.cpp, строка 125 · function

```
void UChaosCharacterLandingCheck::PopulateLandedEventData(const FSimulationTickParams & Params,const FFloorCheckResult & FloorResult,FLandedEventData & OutLandedEvent)
```

AST · строки 125–130

```
127 Записывает в OutLandedEvent.Context значение FMoverEventContext(Params.TimeStep)
128 Записывает в OutLandedEvent.HitResult значение FloorResult.HitResult
129 Записывает в OutLandedEvent.NewModeName значение TransitionToGroundMode
```

<a id="sym-222985"></a>

## UChaosCharacterLaunchCheck::UChaosCharacterLaunchCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLaunchCheck.cpp, строка 17 · function

```
UChaosCharacterLaunchCheck::UChaosCharacterLaunchCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bSupportsAsync значение true
21 Записывает в bAllowModeReentry значение true
22 Записывает в bFirstSubStepOnly значение true
23 Записывает в TransitionToMode значение DefaultModeNames::Falling
```

<a id="sym-222986"></a>

## UChaosCharacterLaunchCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLaunchCheck.cpp, строка 26 · function

```
FTransitionEvalResult UChaosCharacterLaunchCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 26–43

```
28 Объявляет — FTransitionEvalResult EvalResult;
30 Если (const FChaosMoverLaunchInputs* LaunchInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FChaosMoverLaunchInputs>())
32   Если (TransitionToMode.IsNone())
34     Записывает в EvalResult.NextMode значение Params.StartState.SyncState.MovementMode
36   Иначе
38     Записывает в EvalResult.NextMode значение TransitionToMode
42 Возвращает EvalResult
```

<a id="sym-222987"></a>

## UChaosCharacterLaunchCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterLaunchCheck.cpp, строка 45 · function

```
void UChaosCharacterLaunchCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 45–61

```
47 Если (!Simulation)
49   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterLaunchCheck. Check you have a Chaos Backend")
50   Завершает вызов без значения
53 Если (const FChaosMoverLaunchInputs* LaunchInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FChaosMoverLaunchInputs>())
55   Объявляет — TSharedPtr<FChaosCharacterApplyVelocityEffect> LaunchMove = MakeShared<FChaosCharacterApplyVelocityEffect>();
56   Записывает в LaunchMove->VelocityOrImpulseToApply значение LaunchInputs->LaunchVelocityOrImpulse
57   Записывает в LaunchMove->Mode значение LaunchInputs->Mode
59   Вызывает Simulation->QueueInstantMovementEffect_Internal(LaunchMove)
```

<a id="sym-222988"></a>

## UChaosCharacterWaterCheck::UChaosCharacterWaterCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterWaterCheck.cpp, строка 14 · function

```
UChaosCharacterWaterCheck::UChaosCharacterWaterCheck(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bSupportsAsync значение true
19 Записывает в WaterModeName значение DefaultModeNames::Swimming
20 Записывает в GroundModeName значение DefaultModeNames::Walking
21 Записывает в AirModeName значение DefaultModeNames::Falling
```

<a id="sym-222989"></a>

## UChaosCharacterWaterCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterWaterCheck.cpp, строка 24 · function

```
FTransitionEvalResult UChaosCharacterWaterCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 24–125

```
26 Объявляет — FTransitionEvalResult EvalResult;
28 Если (!Simulation)
30   Вызывает UE_LOGF(LogChaosMover, Warning, "No Simulation set on UChaosCharacterWaterCheck. Check you have a Chaos Backend")
31   Возвращает EvalResult
34 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
36 Если (const FChaosMoverSimulationDefaultInputs* SimInputs = Simulation->GetLocalSimInput().FindDataByType<FChaosMoverSimulationDefaultInputs>())
38   Объявляет — const UMoverBlackboard* Blackboard = Simulation->GetBlackboard();
39   Вызывает check(Blackboard)
41   Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
42   Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
43   Если (!CharacterInputs || !StartingSyncState)
45     Возвращает EvalResult
48   Если (TStrongObjectPtr<const UBaseMovementMode> BaseMode = Simulation->FindMovementModeByName(Params.StartState.SyncState.MovementMode).Pin())
50     Если (const IChaosCharacterMovementModeInterface* Mode = Cast<IChaosCharacterMovementModeInterface>(BaseMode.Get()))
52       Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
53       Объявляет — const FVector LinearVelocity = StartingSyncState->GetVelocity_WorldSpace();
54       Объявляет — const float VerticalVelocity = SimInputs->UpDir.Dot(LinearVelocity);
55       Объявляет — const bool bJumping = CharacterInputs && CharacterInputs->bIsJumpJustPressed;
56       Объявляет — const bool bIsMovingUp = bJumping || (VerticalVelocity > UE_KINDA_SMALL_NUMBER);
58       Объявляет — FFindFloorResult FloorResult;
59       Объявляет — FWaterCheckResult WaterResult;
61       Вызывает Blackboard->TryGet(CommonBlackboard::LastFloorResult, FloorResult)
62       Вызывает Blackboard->TryGet(CommonBlackboard::LastWaterResult, WaterResult)
64       Объявляет — const float ProjectedImmersionDepth = WaterResult.WaterSplineData.ImmersionDepth - VerticalVelocity * DeltaSeconds;
65       Объявляет — const bool bStartSwimming = ProjectedImmersionDepth > WaterModeStartImmersionDepth;
66       Объявляет — const bool bInWater = StartState.SyncState.MovementMode == WaterModeName;
67       Объявляет — const bool bStopSwimming = bInWater && (ProjectedImmersionDepth < WaterModeStopImmersionDepth);
70       Если (WaterResult.IsSwimmableVolume() && bStartSwimming)
72         Если (!WaterModeName.IsNone())
74           Если (Simulation->HasMovementMode(WaterModeName))
76             Записывает в EvalResult.NextMode значение WaterModeName
78           Иначе
80             Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid water mode name %ls in ChaosCharacterWaterCheck. Cannot make transition", *WaterModeName.ToString())
82           Возвращает EvalResult
85       Иначе
85         Если (bStopSwimming)
87           Объявляет — const bool bIsWithinReach = FloorResult.FloorDist <= Mode->GetTargetHeight();
89           Если (FloorResult.IsWalkableFloor() && bIsWithinReach && !bIsMovingUp)
91             Если (!GroundModeName.IsNone())
93               Если (Simulation->HasMovementMode(GroundModeName))
95                 Записывает в EvalResult.NextMode значение GroundModeName
97               Иначе
99                 Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid ground mode name %ls in ChaosCharacterWaterCheck. Cannot make transition", *GroundModeName.ToString())
101               Возвращает EvalResult
104           Иначе
106             Если (!AirModeName.IsNone())
108               Если (Simulation->HasMovementMode(AirModeName))
110                 Записывает в EvalResult.NextMode значение AirModeName
112               Иначе
114                 Вызывает UE_LOGF(LogChaosMover, Warning, "Invalid air mode name %ls in ChaosCharacterWaterCheck. Cannot make transition", *AirModeName.ToString())
116               Возвращает EvalResult
124 Возвращает EvalResult
```

<a id="sym-222990"></a>

## UChaosCharacterWaterCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Character/Transitions/ChaosCharacterWaterCheck.cpp, строка 127 · function

```
void UChaosCharacterWaterCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-222991"></a>

## UChaosEllipticalMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosEllipticalMovementPathPattern.cpp, строка 7 · function

```
void UChaosEllipticalMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

Передаёт управление Super::InitializePattern с аргументами InSimulation. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает Super::InitializePattern(InSimulation)
```

<a id="sym-222992"></a>

## UChaosEllipticalMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosEllipticalMovementPathPattern.cpp, строка 12 · function

```
FTransform UChaosEllipticalMovementPathPattern::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

AST · строки 12–28

```
15 Объявляет — const float Angle = PatternProgress * FMath::DegreesToRadians(UsableArcAngle);
16 Объявляет — FVector2f TargetLocationXY(RadiusX * FMath::Cos(Angle), RadiusY * FMath::Sin(Angle));
19 Обновляет TargetLocationXY.X операцией -= с RadiusX
22 Записывает в TargetLocationXY значение TargetLocationXY.GetRotated(OriginAngle)
25 Объявляет — const FVector TargetLocation = EllipsePlaneRotation.RotateVector(FVector(TargetLocationXY.X, TargetLocationXY.Y, 0.f));
27 Возвращает FTransform(BasisTransform.GetRotation(), BasisTransform.TransformPositionNoScale(TargetLocation), BasisTransform.GetScale3D())
```

<a id="sym-222993"></a>

## UChaosPathedMovementControllerComponent::UChaosPathedMovementControllerComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 16 · function

```
UChaosPathedMovementControllerComponent::UChaosPathedMovementControllerComponent()
```

AST · строки 16–25

```
18 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
19   Записывает в DebugDrawComp значение CreateDefaultSubobject<UChaosPathedMovementDebugDrawComponent>(TEXT("ChaosPathedMovementDebugDraw"))
23   Записывает в DebugDrawComp->bAutoRegister значение false
```

<a id="sym-222994"></a>

## UChaosPathedMovementControllerComponent::OnRegister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 27 · function

```
void UChaosPathedMovementControllerComponent::OnRegister()
```

AST · строки 27–46

```
29 Вызывает Super::OnRegister()
31 Объявляет — AActor* Owner = GetOwner();
32 Если (UMoverComponent* OwnerMoverComponent = Owner ? Owner->FindComponentByClass<UMoverComponent>() : nullptr)
34   Перебор — for (TPair<FName, TObjectPtr<UBaseMovementMode>>& NameModePair : OwnerMoverComponent->MovementModes)
36     Если (UChaosPathedMovementMode* PathedMovementMode = Cast<UChaosPathedMovementMode>(NameModePair.Value))
38       Вызывает PathedMovementMode->InitializePath()
43 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
44   Вызывает DebugDrawComp->RegisterComponent()
```

<a id="sym-222995"></a>

## UChaosPathedMovementControllerComponent::OnUnregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 48 · function

```
void UChaosPathedMovementControllerComponent::OnUnregister()
```

AST · строки 48–55

```
50 Вызывает Super::OnUnregister()
52 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
53   Вызывает DebugDrawComp->UnregisterComponent()
```

<a id="sym-222996"></a>

## UChaosPathedMovementControllerComponent::BeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 57 · function

```
void UChaosPathedMovementControllerComponent::BeginPlay()
```

AST · строки 57–85

```
59 Вызывает Super::BeginPlay()
62 Если (AActor* Owner = GetOwner())
64   Если (UMoverComponent* OwnerMoverComponent = Owner->FindComponentByClass<UMoverComponent>())
66     Записывает в MoverComponent значение OwnerMoverComponent
67     Вызывает MoverComponent->OnPostFinalize.AddDynamic(this, &UChaosPathedMovementControllerComponent::OnPostFinalize)
68     Вызывает MoverComponent->OnPostSimEventReceived.AddUObject(this, &UChaosPathedMovementControllerComponent::OnPostSimEventReceived)
74 Записывает в EventSchedulingMinDelaySeconds значение UPhysicsSettings::Get()->PhysicsPrediction.MaxSupportedLatencyPrediction
75 Если (UNetworkPhysicsSettingsComponent* NetworkPhysicsSettingsComponent = GetOwner()->FindComponentByClass<UNetworkPhysicsSettingsComponent>())
77   Записывает в EventSchedulingMinDelaySeconds значение NetworkPhysicsSettingsComponent->GetSettings().GeneralSettings.EventSchedulingMinDelaySeconds
80 Объявляет — const UWorld* World = GetWorld();
81 Если (GetOwnerRole() == ROLE_Authority || (World && World->IsNetMode(ENetMode::NM_Standalone)))
83   Вызывает ExecuteOrScheduleChange(InitialProperties, /*bIsScheduled =*/ true)
```

<a id="sym-222997"></a>

## UChaosPathedMovementControllerComponent::ProduceInput_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 87 · function

```
void UChaosPathedMovementControllerComponent::ProduceInput_Implementation(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

AST · строки 87–93

```
89 Объявляет — FChaosPathedMovementInputs& PathedMovementInputs = InputCmdResult.InputCollection.FindOrAddMutableDataByType<FChaosPathedMovementInputs>();
90 Записывает в PathedMovementInputs.LastChangeFrame значение LastChangeFrame
91 Записывает в PathedMovementInputs.MovementStartFrame значение MovementStartFrame
92 Записывает в PathedMovementInputs.Props значение PathedMovementMutableProperties
```

<a id="sym-222998"></a>

## UChaosPathedMovementControllerComponent::OnPostFinalize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 95 · function

```
void UChaosPathedMovementControllerComponent::OnPostFinalize(const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 95–101

```
97 Если (const FChaosPathedMovementState* FoundPostSimState = SyncState.SyncStateCollection.FindDataByType<FChaosPathedMovementState>())
99   Записывает в PostSimState значение *FoundPostSimState
```

<a id="sym-222999"></a>

## UChaosPathedMovementControllerComponent::OnPostSimEventReceived

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 103 · function

```
void UChaosPathedMovementControllerComponent::OnPostSimEventReceived(const FMoverSimulationEventData & EventData)
```

AST · строки 103–129

```
105 Если (const FPathedMovementStartedEventData* PathedMovementStartedEventData = EventData.CastTo<FPathedMovementStartedEventData>())
107   Вызывает OnPathedMovementStarted.Broadcast()
109 Иначе
109   Если (const FPathedMovementStoppedEventData* PathedMovementStoppedEventData = EventData.CastTo<FPathedMovementStoppedEventData>())
111     Вызывает OnPathedMovementStopped.Broadcast(PathedMovementStoppedEventData->bReachedEndOfPlayback)
113   Иначе
113     Если (const FPathedMovementBouncedEventData* PathedMovementBouncedEventData = EventData.CastTo<FPathedMovementBouncedEventData>())
115       Вызывает OnPathedMovementBounced.Broadcast()
117     Иначе
117       Если (const FPathedMovementInReverseChangedEventData* PathedMovementInReverseChangedEventData = EventData.CastTo<FPathedMovementInReverseChangedEventData>())
119         Вызывает OnPathedMovementReversePlaybackChanged.Broadcast(PathedMovementInReverseChangedEventData->bNewInReverse)
121       Иначе
121         Если (const FPathedMovementLoopingChangedEventData* PathedMovementLoopingChangedEventData = EventData.CastTo<FPathedMovementLoopingChangedEventData>())
123           Вызывает OnPathedMovementLoopingPlaybackChanged.Broadcast(PathedMovementLoopingChangedEventData->bNewLooping)
125         Иначе
125           Если (const FPathedMovementOneWayChangedEventData* PathedMovementOneWayChangedEventData = EventData.CastTo<FPathedMovementOneWayChangedEventData>())
127             Вызывает OnPathedMovementOneWayPlaybackChanged.Broadcast(PathedMovementOneWayChangedEventData->bNewOneWay)
```

<a id="sym-223000"></a>

## ShouldExecute

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 131 · function

```
bool ShouldExecute(EChaosPathedMovementExecutionType ExecutionType,AActor * OwnerActor,ENetMode NetMode,const TCHAR * FunctionNameForDebugging)
```

AST · строки 131–181

```
133 Объявляет — bool bShouldExecute = false;
135 Если (ensure(OwnerActor))
138   Если (NetMode == NM_Standalone)
140     Записывает в bShouldExecute значение true
142   Иначе
144     Объявляет — ENetRole OwnerNetRole = OwnerActor->GetLocalRole();
145     Если (ExecutionType == EChaosPathedMovementExecutionType::AuthorityOnly)
148       Записывает в bShouldExecute значение (OwnerNetRole == ROLE_Authority)
150     Иначе
153       Если (NetMode == NM_DedicatedServer)
155         Записывает в bShouldExecute значение false
157       Иначе
157         Если (NetMode == NM_ListenServer)
160           Объявляет — ENetRole RemoteRole = OwnerActor->GetRemoteRole();
161           Записывает в bShouldExecute значение (RemoteRole == ROLE_AutonomousProxy)
163         Иначе
165           Записывает в bShouldExecute значение (OwnerNetRole != ROLE_SimulatedProxy)
170   Если (!bShouldExecute)
172     Вызывает UE_LOGF(LogChaosMover, Log, "%ls will be ignored, called with ExecutionType = %ls, OwnerLocalRole = %ls, OwnerRemoteRole = %ls, NetMode = %ls.", FunctionNameForDebugging, *StaticEnum<EChaosPathedMovementExecutionType>()->GetNameStringByValue((int64)ExecutionType), *StaticEnum<ENetRole>()->GetNameStringByValue((int64)OwnerActor->GetLocalRole()), *StaticEnum<ENetRole>()->GetNameStringByValue((int64)OwnerActor->GetRemoteRole()), *ToString(NetMode))
180 Возвращает bShouldExecute
```

