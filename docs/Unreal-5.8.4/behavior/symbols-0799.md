# Записи 798001–799000

[По модулям](README.md) · [Предыдущий том](symbols-0798.md) · [Следующий том](symbols-0800.md)

<a id="sym-798001"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 419 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 419–427

```
421 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
423   Возвращает Client->WaitUntilBarrierIsCreated(BarrierId, Result)
426 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798002"></a>

## FDisplayClusterClusterNodeCtrlMain::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 429 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 429–437

```
431 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
433   Возвращает Client->IsBarrierAvailable(BarrierId, Result)
436 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798003"></a>

## FDisplayClusterClusterNodeCtrlMain::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 439 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 439–447

```
441 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
443   Возвращает Client->ReleaseBarrier(BarrierId, Result)
446 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798004"></a>

## FDisplayClusterClusterNodeCtrlMain::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 449 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 449–457

```
451 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
453   Возвращает Client->SyncOnBarrier(BarrierId, CallerId, Result)
456 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798005"></a>

## FDisplayClusterClusterNodeCtrlMain::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 459 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 459–467

```
461 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
463   Возвращает Client->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, Result)
466 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798006"></a>

## FDisplayClusterClusterNodeCtrlMain::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 473 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 473–481

```
475 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
477   Возвращает ClientSet->InternalCommClient->GatherServicesHostingInfo(ThisNodeInfo, OutHostingInfo)
480 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798007"></a>

## FDisplayClusterClusterNodeCtrlMain::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 483 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 483–491

```
485 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
487   Возвращает ClientSet->InternalCommClient->PostFailureNegotiate(InOutRecoveryData)
490 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798008"></a>

## FDisplayClusterClusterNodeCtrlMain::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 493 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 493–501

```
495 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
497   Возвращает ClientSet->InternalCommClient->RequestNodeDrop(NodeId, DropReason)
500 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798009"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 507 · function

```
bool FDisplayClusterClusterNodeCtrlMain::InitializeServers()
```

AST · строки 507–574

```
509 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing local servers...", *GetControllerName())
513 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::ClusterSyncServerName;
514 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
515 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterClusterSyncService>(ServerName))
516 Вызывает check(InternalServiceNames.Contains(ServerName))
521 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::RenderSyncServerName;
522 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
523 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterRenderSyncService>(ServerName))
524 Вызывает check(InternalServiceNames.Contains(ServerName))
529 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::GenericBarrierServerName;
530 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
531 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterGenericBarrierService>(ServerName))
532 Вызывает check(InternalServiceNames.Contains(ServerName))
537 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::JsonEventsServerName;
538 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
539 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterClusterEventsJsonService>(ServerName))
540 Вызывает check(InternalServiceNames.Contains(ServerName))
545 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::BinaryEventsServerName;
546 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
547 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterClusterEventsBinaryService>(ServerName))
548 Вызывает check(InternalServiceNames.Contains(ServerName))
553 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::InternalCommServerName;
554 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
555 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterInternalCommService>(ServerName))
556 Вызывает check(InternalServiceNames.Contains(ServerName))
561 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::JsonEventsExternalServerName;
562 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
563 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterClusterEventsJsonService>(ServerName))
568 Объявляет — const FName& ServerName = UE::nDisplay::Network::Configuration::BinaryEventsExternalServerName;
569 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing %ls...", *GetControllerName(), *ServerName.ToString())
570 Вызывает RegisterLocalService(ServerName, MakeShared<FDisplayClusterClusterEventsBinaryService>(ServerName))
573 Возвращает true
```

<a id="sym-798010"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 576 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersInternal(const UDisplayClusterConfigurationData * const InConfigData,const UDisplayClusterConfigurationClusterNode * const InConfigNode)
```

AST · строки 576–630

```
578 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Starting internal servers...", *GetControllerName())
581 Объявляет — auto IsConnectionAllowedFunc = [](const FDisplayClusterSessionInfo& SessionInfo) { // Here we make sure the node belongs to the cluster TArray<FString> NodeIds; GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(NodeIds); return NodeIds.ContainsByPredicate([SessionInfo](const FString& Item) { return Item.Equals(SessionInfo.NodeId.Get(FString()), ESearchCase::IgnoreCase); }); };
592 Объявляет — bool bAllInternalServersStarted = true;
595 Перебор — for (const FName& ServiceName : InternalServiceNames)
597   Если (TSharedPtr<FDisplayClusterService> Service = GetService(ServiceName).Pin())
600     Вызывает Service->OnIsConnectionAllowed().BindLambda(IsConnectionAllowedFunc)
603     Вызывает Service->OnNodeFailed().AddRaw(this, &FDisplayClusterClusterNodeCtrlMain::HandleNodeFailed)
606     Обновляет bAllInternalServersStarted операцией &= с StartServerWithLogs(Service, TcpListener)
608   Иначе
610     Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - Couldn't find server '%ls'", *GetControllerName(), *ServiceName.ToString())
611     Записывает в bAllInternalServersStarted значение false
618 Объявляет — const bool bIsPrimaryNode = GDisplayCluster->GetPrivateClusterMgr()->IsPrimary();
619 Объявляет — const FDisplayClusterConfigurationPrimaryNodePorts& PrimaryPorts = InConfigData->Cluster->PrimaryNode.Ports;
620 Объявляет — const uint16 RequestedPortNum = (bIsPrimaryNode ? PrimaryPorts.ClusterSync : 0);
623 Объявляет — const bool bConnectionListenerStarted = TcpListener->StartListening(InConfigNode->Host, RequestedPortNum);
624 Если (!bConnectionListenerStarted)
626   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Internal TCP listener was not able to start at [%ls:%u]", *GetControllerName(), *InConfigNode->Host, RequestedPortNum)
629 Возвращает bConnectionListenerStarted
```

<a id="sym-798011"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersInternal::__anon790b43dc0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 582 · function

```
FDisplayClusterClusterNodeCtrlMain::StartServersInternal::__anon790b43dc0102(const FDisplayClusterSessionInfo& SessionInfo)
```

Лямбда AST · строки 582–590

```
581 Захват лямбды — []
584 Объявляет — TArray<FString> NodeIds;
585 Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(NodeIds)
586 Возвращает NodeIds.ContainsByPredicate([SessionInfo](const FString& Item) { return Item.Equals(SessionInfo.NodeId.Get(FString()), ESearchCase::IgnoreCase); })
```

<a id="sym-798012"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersInternal::__anon790b43dc0102::__anon790b43dc0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 587 · function

```
FDisplayClusterClusterNodeCtrlMain::StartServersInternal::__anon790b43dc0102::__anon790b43dc0202(const FString& Item)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [SessionInfo]
588 Возвращает Item.Equals(SessionInfo.NodeId.Get(FString()), ESearchCase::IgnoreCase)
```

<a id="sym-798013"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 632 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersExternal()
```

AST · строки 632–643

```
634 Если (const UDisplayClusterConfigurationData* const ConfigData = GDisplayCluster->GetPrivateConfigMgr()->GetConfig())
636   Если (const UDisplayClusterConfigurationClusterNode* const ConfigNode = ConfigData->GetNode(GetNodeId()))
638     Возвращает StartServersExternal(ConfigData, ConfigNode)
642 Возвращает false
```

<a id="sym-798014"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 645 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersExternal(const UDisplayClusterConfigurationData * const InConfigData,const UDisplayClusterConfigurationClusterNode * const InConfigNode)
```

AST · строки 645–668

```
647 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Starting external servers...", *GetControllerName())
649 Объявляет — bool bAllExternalServersStarted = true;
652 Если (TSharedPtr<FDisplayClusterService> Service = GetService(UE::nDisplay::Network::Configuration::JsonEventsExternalServerName).Pin())
654   Объявляет — const uint16 PortNum = InConfigData->Cluster->PrimaryNode.Ports.ClusterEventsJson;
655   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Public JSON events server starting at [%ls:%u]", *GetControllerName(), *InConfigNode->Host, PortNum)
656   Обновляет bAllExternalServersStarted операцией &= с StartServerWithLogs(Service, *InConfigNode->Host, PortNum)
660 Если (TSharedPtr<FDisplayClusterService> Service = GetService(UE::nDisplay::Network::Configuration::BinaryEventsExternalServerName).Pin())
662   Объявляет — const uint16 PortNum = InConfigData->Cluster->PrimaryNode.Ports.ClusterEventsBinary;
663   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Public binary events server starting at [%ls:%u]", *GetControllerName(), *InConfigNode->Host, PortNum)
664   Обновляет bAllExternalServersStarted операцией &= с StartServerWithLogs(Service, *InConfigNode->Host, PortNum)
667 Возвращает bAllExternalServersStarted
```

<a id="sym-798015"></a>

## FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 670 · function

```
void FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask()
```

AST · строки 670–707

```
673 Если (bExternalServersRunning)
675   Завершает вызов без значения
679 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, NodeCtrlWeakPtr = AsWeak()]() { while (NodeCtrlWeakPtr.IsValid() && !IsEngineExitRequested()) { if (TSharedPtr<FDisplayClusterClusterNodeCtrlMain> NodeCtrl = NodeCtrlWeakPtr.Pin()) { bExternalServersRunning = NodeCtrl->StartServersExternal(); if (!bExternalServersRunning) { // Stop servers, and retry later StopServersExternal(); // Delay before next attempt constexpr int32 RetryDelay = 5; UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - (Delayed re-start) Couldn't start external servers. Retry in %d seconds.", *GetControllerName(), RetryDelay); FPlatformProcess::SleepNoStats(RetryDelay); } else { // Leave the cycle, and stop finish this task UE_LOGF(LogDisplayClusterCluster, Log, "%ls - (Delayed re-start) External servers started.", *GetControllerName()); break; } } } })
```

<a id="sym-798016"></a>

## FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask::__anon790b43dc0302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 680 · function

```
FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask::__anon790b43dc0302()
```

Лямбда AST · строки 680–706

```
679 Захват лямбды — [this, NodeCtrlWeakPtr = AsWeak()]
681 Цикл с условием — while (NodeCtrlWeakPtr.IsValid() && !IsEngineExitRequested())
683   Если (TSharedPtr<FDisplayClusterClusterNodeCtrlMain> NodeCtrl = NodeCtrlWeakPtr.Pin())
685     Записывает в bExternalServersRunning значение NodeCtrl->StartServersExternal()
686     Если (!bExternalServersRunning)
690       Вызывает StopServersExternal()
693       Объявляет — constexpr int32 RetryDelay = 5;
694       Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - (Delayed re-start) Couldn't start external servers. Retry in %d seconds.", *GetControllerName(), RetryDelay)
696       Вызывает FPlatformProcess::SleepNoStats(RetryDelay)
698     Иначе
701       Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - (Delayed re-start) External servers started.", *GetControllerName())
702       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-798017"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 709 · function

```
void FDisplayClusterClusterNodeCtrlMain::StopServers()
```

AST · строки 709–713

```
711 Вызывает StopServersExternal()
712 Вызывает StopServersInternal()
```

<a id="sym-798018"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 715 · function

```
void FDisplayClusterClusterNodeCtrlMain::StopServersInternal()
```

AST · строки 715–723

```
717 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Stopping internal servers...", *GetControllerName())
720 Вызывает TcpListener->StopListening(true)
722 Вызывает StopServersImpl(InternalServiceNames)
```

<a id="sym-798019"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 725 · function

```
void FDisplayClusterClusterNodeCtrlMain::StopServersExternal()
```

AST · строки 725–730

```
727 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Stopping external servers...", *GetControllerName())
729 Вызывает StopServersImpl(ExternalServiceNames)
```

<a id="sym-798020"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 732 · function

```
void FDisplayClusterClusterNodeCtrlMain::StopServersImpl(const TSet<FName> & ServiceNames)
```

AST · строки 732–743

```
735 Объявляет — const TMap<FName, TSharedPtr<FDisplayClusterService>> Services = GetRegisteredServices();
736 Перебор — for (const TPair<FName, TSharedPtr<FDisplayClusterService>>& Service : Services)
738   Если (ServiceNames.Contains(Service.Key) && Service.Value)
740     Вызывает Service.Value->Shutdown()
```

<a id="sym-798021"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 745 · function

```
bool FDisplayClusterClusterNodeCtrlMain::InitializeClients()
```

AST · строки 745–804

```
747 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing internal clients...", *GetControllerName())
750 Объявляет — const IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
751 Если (!ClusterMgr)
753   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't access cluster manager", *GetControllerName())
754   Возвращает false
758 Объявляет — TSet<FString> NodeIds;
759 Вызывает ClusterMgr->GetNodeIds(NodeIds)
760 Если (NodeIds.IsEmpty())
762   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - No cluster nodes found", *GetControllerName())
763   Возвращает false
768 Объявляет — FScopeLock Lock(&ClientsCS);
771 Вызывает Clients.Empty(NodeIds.Num())
774 Перебор — for (const FString& NodeId : NodeIds)
777   Объявляет — TSharedRef<FNodeClientSet>& NodeClients = Clients.Emplace(*NodeId, MakeShared<FNodeClientSet>());
779   Объявляет — FName ClientName;
782   Записывает в ClientName значение *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::ClusterSyncClientName.ToString(), *NodeId)
783   Записывает в NodeClients->ClusterSyncClient значение MakeUnique<FDisplayClusterClusterSyncClient>(ClientName)
786   Записывает в ClientName значение *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::RenderSyncClientName.ToString(), *NodeId)
787   Записывает в NodeClients->RenderSyncClient значение MakeUnique<FDisplayClusterRenderSyncClient>(ClientName)
790   Записывает в ClientName значение *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::JsonEventsClientName.ToString(), *NodeId)
791   Записывает в NodeClients->ClusterEventsJsonClient значение MakeUnique<FDisplayClusterClusterEventsJsonClient>(ClientName)
794   Записывает в ClientName значение *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::BinaryEventsClientName.ToString(), *NodeId)
795   Записывает в NodeClients->ClusterEventsBinaryClient значение MakeUnique<FDisplayClusterClusterEventsBinaryClient>(ClientName)
798   Записывает в ClientName значение *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::InternalCommClientName.ToString(), *NodeId)
799   Записывает в NodeClients->InternalCommClient значение MakeUnique<FDisplayClusterInternalCommClient>(ClientName)
803 Возвращает true
```

<a id="sym-798022"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 806 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartClients()
```

AST · строки 806–842

```
808 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Starting internal clients...", *GetControllerName())
811 Объявляет — const IPDisplayClusterConfigManager* const ConfigMgr = GDisplayCluster->GetPrivateConfigMgr();
812 Если (!ConfigMgr)
814   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't get configuration manager", *GetControllerName())
815   Возвращает false
819 Объявляет — const UDisplayClusterConfigurationData* const ConfigData = ConfigMgr->GetConfig();
820 Если (!ConfigData || !ConfigData->Cluster)
822   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't get configuration data", *GetControllerName())
823   Возвращает false
828 Если (!StartClientsConnectPrimary(ConfigData))
830   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't connect to the primary node", *GetControllerName())
831   Возвращает false
835 Если (!StartClientsConnectRemaining(ConfigData))
837   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't connect to the remaining nodes", *GetControllerName())
838   Возвращает false
841 Возвращает true
```

<a id="sym-798023"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClientsConnectPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 844 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartClientsConnectPrimary(const UDisplayClusterConfigurationData * const InConfigData)
```

AST · строки 844–881

```
846 Вызывает check(InConfigData)
848 Объявляет — const FDisplayClusterConfigurationPrimaryNode& InfoPrimaryNode = InConfigData->Cluster->PrimaryNode;
850 Объявляет — FScopeLock Lock(&ClientsCS);
853 Объявляет — TSharedRef<FNodeClientSet>* PrimaryNodeClients = Clients.Find(*InfoPrimaryNode.Id);
854 Если (!PrimaryNodeClients)
856   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't find a set of '%ls' P-node clients", *GetControllerName(), *InfoPrimaryNode.Id)
857   Возвращает false
861 Объявляет — UDisplayClusterConfigurationClusterNode* CfgPrimaryNode = InConfigData->GetNode(InfoPrimaryNode.Id);
862 Если (!IsValid(CfgPrimaryNode))
864   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't find a configuration data of '%ls' P-node", *GetControllerName(), *InfoPrimaryNode.Id)
865   Возвращает false
869 Объявляет — const FDisplayClusterConfigurationNetworkSettings& NetCfg = InConfigData->Cluster->Network;
871 Объявляет — bool bAllClientsConnected = true;
874 Обновляет bAllClientsConnected операцией &= с StartClientWithLogs((**PrimaryNodeClients).ClusterSyncClient.Get(), CfgPrimaryNode->Host, InfoPrimaryNode.Ports.ClusterSync, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
875 Обновляет bAllClientsConnected операцией &= с StartClientWithLogs((**PrimaryNodeClients).RenderSyncClient.Get(), CfgPrimaryNode->Host, InfoPrimaryNode.Ports.ClusterSync, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
876 Обновляет bAllClientsConnected операцией &= с StartClientWithLogs((**PrimaryNodeClients).ClusterEventsJsonClient.Get(), CfgPrimaryNode->Host, InfoPrimaryNode.Ports.ClusterSync, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
877 Обновляет bAllClientsConnected операцией &= с StartClientWithLogs((**PrimaryNodeClients).ClusterEventsBinaryClient.Get(), CfgPrimaryNode->Host, InfoPrimaryNode.Ports.ClusterSync, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
878 Обновляет bAllClientsConnected операцией &= с StartClientWithLogs((**PrimaryNodeClients).InternalCommClient.Get(), CfgPrimaryNode->Host, InfoPrimaryNode.Ports.ClusterSync, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
880 Возвращает bAllClientsConnected
```

<a id="sym-798024"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClientsConnectRemaining

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 883 · function

```
bool FDisplayClusterClusterNodeCtrlMain::StartClientsConnectRemaining(const UDisplayClusterConfigurationData * const InConfigData)
```

AST · строки 883–975

```
885 Вызывает check(InConfigData)
888 Объявляет — const FName PrimaryNodeId = *InConfigData->Cluster->PrimaryNode.Id;
889 Вызывает check(Clients.Contains(PrimaryNodeId))
891 Объявляет — FScopeLock Lock(&ClientsCS);
894 Объявляет — TSharedRef<FNodeClientSet>* FoundPrimaryClnSet = Clients.Find(PrimaryNodeId);
895 Если (!FoundPrimaryClnSet)
897   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't obtain '%ls' P-node client set", *GetControllerName(), *InConfigData->Cluster->PrimaryNode.Id)
898   Возвращает false
902 Объявляет — IDisplayClusterProtocolInternalComm::FNodeServicesHostingInfo ThisNodeInfo;
903 Вызывает FillThisNodeHostingInfo(ThisNodeInfo)
909 Объявляет — const EDisplayClusterCommResult CommResult = (*FoundPrimaryClnSet)->InternalCommClient->GatherServicesHostingInfo(ThisNodeInfo, HostingInfo);
910 Если (CommResult != EDisplayClusterCommResult::Ok)
912   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't gather any service hosting info", *GetControllerName())
913   Возвращает false
918 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Exported connection info: port_cs=%u, port_eb=%u, port_ej=%u", *GetControllerName(), ThisNodeInfo.ClusterSyncPort, ThisNodeInfo.BinaryEventsPort, ThisNodeInfo.JsonEventsPort)
921 Перебор — for (const TPair<FName, IDisplayClusterProtocolInternalComm::FNodeServicesHostingInfo>& NodeInfo : HostingInfo.ClusterHostingInfo)
923   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Imported connection info: node=%ls port_cs=%u, port_eb=%u, port_ej=%u", *GetControllerName(), *NodeInfo.Key.ToString(), NodeInfo.Value.ClusterSyncPort, NodeInfo.Value.BinaryEventsPort, NodeInfo.Value.JsonEventsPort)
928 Вызывает check(Clients.Num() == HostingInfo.ClusterHostingInfo.Num())
930 Объявляет — bool bAllClientsConnected = true;
933 Перебор — for (const TPair<FName, TSharedRef<FNodeClientSet>>& NodeClients : Clients)
936   Если (NodeClients.Key == PrimaryNodeId)
938     Переходит к следующей итерации — continue;
942   Объявляет — IDisplayClusterProtocolInternalComm::FNodeServicesHostingInfo* NodeServices = HostingInfo.ClusterHostingInfo.Find(NodeClients.Key);
943   Если (!NodeServices)
945     Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - The cluster hosting information doesn't contain node '%ls'", *GetControllerName(), *NodeClients.Key.ToString())
946     Возвращает false
949   Объявляет — const TSharedRef<FNodeClientSet>& ConnectingToClnSet = NodeClients.Value;
950   Объявляет — const FString ConnectingToNodeId = NodeClients.Key.ToString();
953   Объявляет — const UDisplayClusterConfigurationClusterNode* const ConnectingToNodeConfig = InConfigData->GetNode(ConnectingToNodeId);
954   Если (!ConnectingToNodeConfig)
956     Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't obtain configuration data for node '%ls'", *GetControllerName(), *ConnectingToNodeId)
957     Возвращает false
960   Объявляет — const FDisplayClusterConfigurationNetworkSettings& NetCfg = InConfigData->Cluster->Network;
961   Объявляет — const FString& ConnectingToHost = ConnectingToNodeConfig->Host;
962   Объявляет — const uint16 ConnectingToPort = NodeServices->ClusterSyncPort;
964   Вызывает check(ConnectingToPort > 0)
967   Обновляет bAllClientsConnected операцией &= с StartClientWithLogs(ConnectingToClnSet->ClusterSyncClient.Get(), ConnectingToHost, ConnectingToPort, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
968   Обновляет bAllClientsConnected операцией &= с StartClientWithLogs(ConnectingToClnSet->RenderSyncClient.Get(), ConnectingToHost, ConnectingToPort, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
969   Обновляет bAllClientsConnected операцией &= с StartClientWithLogs(ConnectingToClnSet->ClusterEventsJsonClient.Get(), ConnectingToHost, ConnectingToPort, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
970   Обновляет bAllClientsConnected операцией &= с StartClientWithLogs(ConnectingToClnSet->ClusterEventsBinaryClient.Get(), ConnectingToHost, ConnectingToPort, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
971   Обновляет bAllClientsConnected операцией &= с StartClientWithLogs(ConnectingToClnSet->InternalCommClient.Get(), ConnectingToHost, ConnectingToPort, NetCfg.ConnectRetriesAmount, NetCfg.ConnectRetryDelay)
974 Возвращает bAllClientsConnected
```

<a id="sym-798025"></a>

## FDisplayClusterClusterNodeCtrlMain::StopClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 977 · function

```
void FDisplayClusterClusterNodeCtrlMain::StopClients()
```

AST · строки 977–1003

```
979 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Stopping internal clients...", *GetControllerName())
981 Объявляет — FScopeLock Lock(&ClientsCS);
984 Перебор — for (TPair<FName, TSharedRef<FNodeClientSet>>& NodeClient : Clients)
986   Объявляет — TSharedRef<FNodeClientSet>& ClnSet = NodeClient.Value;
988   Вызывает ClnSet->ClusterEventsJsonClient->Disconnect()
989   Вызывает ClnSet->ClusterEventsBinaryClient->Disconnect()
990   Вызывает ClnSet->ClusterSyncClient->Disconnect()
991   Вызывает ClnSet->RenderSyncClient->Disconnect()
992   Вызывает ClnSet->InternalCommClient->Disconnect()
996 Перебор — for (TPair<int32, TSharedRef<FNodeGeneralPurposeBarrierClientSet>>& ClientSet : GPBClients)
998   Перебор — for (TPair<FName, TSharedRef<FDisplayClusterGenericBarrierClient>>& NodeClient : ClientSet.Value->Clients)
1000     Вызывает NodeClient.Value->Disconnect()
```

<a id="sym-798026"></a>

## FDisplayClusterClusterNodeCtrlMain::SubscribeToEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1005 · function

```
void FDisplayClusterClusterNodeCtrlMain::SubscribeToEvents()
```

AST · строки 1005–1008

```
1007 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().AddRaw(this, &FDisplayClusterClusterNodeCtrlMain::HandlePrimaryNodeChanged)
```

<a id="sym-798027"></a>

## FDisplayClusterClusterNodeCtrlMain::UnsubscribeFromEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1010 · function

```
void FDisplayClusterClusterNodeCtrlMain::UnsubscribeFromEvents()
```

AST · строки 1010–1013

```
1012 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().RemoveAll(this)
```

<a id="sym-798028"></a>

## FDisplayClusterClusterNodeCtrlMain::FillThisNodeHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1015 · function

```
void FDisplayClusterClusterNodeCtrlMain::FillThisNodeHostingInfo(FNodeServicesHostingInfo & OutHostingInfo)
```

AST · строки 1015–1031

```
1018 Записывает в OutHostingInfo.ClusterSyncPort значение TcpListener->GetListeningPort()
1022 Объявляет — TSharedPtr<FDisplayClusterService> Service = GetService(UE::nDisplay::Network::Configuration::JsonEventsExternalServerName).Pin();
1023 Записывает в OutHostingInfo.JsonEventsPort значение (Service ? Service->GetPort() : 0)
1028 Объявляет — TSharedPtr<FDisplayClusterService> Service = GetService(UE::nDisplay::Network::Configuration::BinaryEventsExternalServerName).Pin();
1029 Записывает в OutHostingInfo.BinaryEventsPort значение (Service ? Service->GetPort() : 0)
```

<a id="sym-798029"></a>

## FDisplayClusterClusterNodeCtrlMain::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1033 · function

```
void FDisplayClusterClusterNodeCtrlMain::ShutdownImpl()
```

AST · строки 1033–1043

```
1035 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Shutting down...", *GetControllerName())
1037 Записывает в bIsTerminating значение true
1039 Вызывает UnsubscribeFromEvents()
1041 Вызывает StopClients()
1042 Вызывает StopServers()
```

<a id="sym-798030"></a>

## FDisplayClusterClusterNodeCtrlMain::HandleNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1045 · function

```
void FDisplayClusterClusterNodeCtrlMain::HandleNodeFailed(const FDisplayClusterServiceFailureEvent & FailureInfo)
```

AST · строки 1045–1052

```
1047 Если (FailureInfo.NodeFailed.IsSet() && !IsEngineExitRequested() && !bIsTerminating)
1049   Объявляет — const FString NodeFailed = FailureInfo.NodeFailed.Get(FString());
1050   Вызывает GDisplayCluster->GetPrivateClusterMgr()->DropNode(NodeFailed, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
```

<a id="sym-798031"></a>

## FDisplayClusterClusterNodeCtrlMain::HandlePrimaryNodeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1054 · function

```
void FDisplayClusterClusterNodeCtrlMain::HandlePrimaryNodeChanged(const FString & NewPrimaryId)
```

AST · строки 1054–1062

```
1057 Если (NewPrimaryId.Equals(GetNodeId(), ESearchCase::IgnoreCase))
1060   Вызывает RunBackgroundServersExternalStartTask()
```

<a id="sym-798032"></a>

## FDisplayClusterClusterNodeCtrlMain::GetActiveClientSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1064 · function

```
const TSharedPtr<FDisplayClusterClusterNodeCtrlMain::FNodeClientSet> FDisplayClusterClusterNodeCtrlMain::GetActiveClientSet()
```

AST · строки 1064–1079

```
1066 Объявляет — const FName TargetNodeId = FDisplayClusterCtrlContext::Get().TargetNodeId.Get(NAME_None);
1068 Если (TargetNodeId != NAME_None)
1070   Объявляет — FScopeLock Lock(&ClientsCS);
1072   Если (TSharedRef<FNodeClientSet>* FoundClientSet = Clients.Find(TargetNodeId))
1074     Возвращает *FoundClientSet
1078 Возвращает nullptr
```

<a id="sym-798033"></a>

## FDisplayClusterClusterNodeCtrlMain::GetBarrierClientFromContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1081 · function

```
const TSharedPtr<FDisplayClusterGenericBarrierClient> FDisplayClusterClusterNodeCtrlMain::GetBarrierClientFromContext()
```

AST · строки 1081–1111

```
1083 Объявляет — TSharedPtr<FDisplayClusterGenericBarrierClient> OutcomeClient;
1086 Объявляет — const FDisplayClusterCtrlContext& RequestContext = FDisplayClusterCtrlContext::Get();
1089 Объявляет — const int32 ClientSetId = RequestContext.GPBClientId.Get(INDEX_NONE);
1090 Если (ClientSetId != INDEX_NONE)
1093   Объявляет — const FName TargetNodeId = RequestContext.TargetNodeId.Get(NAME_None);
1094   Если (TargetNodeId != NAME_None)
1096     Объявляет — FScopeLock Lock(&GPBClientsCS);
1099     Если (TSharedRef<FNodeGeneralPurposeBarrierClientSet>* ClientSet = GPBClients.Find(ClientSetId))
1102       Если (TSharedRef<FDisplayClusterGenericBarrierClient>* Client = (*ClientSet)->Clients.Find(TargetNodeId))
1104         Записывает в OutcomeClient значение Client->ToSharedPtr()
1110 Возвращает OutcomeClient
```

<a id="sym-798034"></a>

## FDisplayClusterClusterNodeCtrlMain::FNodeGeneralPurposeBarrierClientSet::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 1113 · function

```
bool FDisplayClusterClusterNodeCtrlMain::FNodeGeneralPurposeBarrierClientSet::Initialize(const IDisplayClusterProtocolInternalComm::FClusterServicesHostingInfo & InHostingInfo)
```

Границы Ctags · строки 1113–1161

```
1116 Объявляет — TSet<FString> ActiveNodes;
1117 Если (IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr())
1119   Вызывает ClusterMgr->GetNodeIds(ActiveNodes)
1122   Если (const IPDisplayClusterConfigManager* const ConfigMgr = GDisplayCluster->GetPrivateConfigMgr())
1124     Если (const UDisplayClusterConfigurationData* const ConfigData = ConfigMgr->GetConfig())
1126       Перебор — for (const FString& NodeId : ActiveNodes)
1129         Объявляет — const UDisplayClusterConfigurationClusterNode* const NodeCfg = ConfigData->GetNode(NodeId);
1130         Если (!IsValid(NodeCfg))
1132           Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Couldn't initialize GPB client for node '%ls'. No corresponding config data found.", *NodeId)
1133           Возвращает false
1137         Объявляет — const FString ClientName = *FString::Printf(TEXT("%s[%s]"), *UE::nDisplay::Network::Configuration::GenericBarrierClientName.ToString(), *NodeId);
1138         Объявляет — TSharedRef<FDisplayClusterGenericBarrierClient>& NewClient = Clients.Emplace(*NodeId, MakeShared<FDisplayClusterGenericBarrierClient>(*ClientName));
1141         Объявляет — const IDisplayClusterProtocolInternalComm::FNodeServicesHostingInfo* NodeInfo = InHostingInfo.ClusterHostingInfo.Find(*NodeId);
1142         Если (!NodeInfo)
1144           Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Couldn't initialize GPB client for node '%ls'. No corresponding config data found.", *NodeId)
1145           Возвращает false
1149         Если (!NewClient->Connect(NodeCfg->Host, NodeInfo->ClusterSyncPort))
1151           Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Couldn't establish connection for GPB client '%ls'.", *NewClient->GetName())
1152           Вызывает ClusterMgr->DropNode(NodeId, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
1153           Переходит к следующей итерации — continue;
1160 Возвращает true
```

<a id="sym-798035"></a>

## FDisplayClusterClusterNodeCtrlMain::FDisplayClusterClusterNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 30 · prototype

```
FDisplayClusterClusterNodeCtrlMain::FDisplayClusterClusterNodeCtrlMain(const FString & InClusterNodeId)
```

[Разбор связанной реализации](symbols-0798.md#sym-797981)

<a id="sym-798036"></a>

## FDisplayClusterClusterNodeCtrlMain::~FDisplayClusterClusterNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 31 · prototype

```
FDisplayClusterClusterNodeCtrlMain::~FDisplayClusterClusterNodeCtrlMain()
```

[Разбор связанной реализации](symbols-0798.md#sym-797982)

<a id="sym-798037"></a>

## FDisplayClusterClusterNodeCtrlMain::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 36 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::Initialize()
```

[Разбор связанной реализации](symbols-0798.md#sym-797983)

Комментарий исходника

```
~ Begin IDisplayClusterClusterNodeController
```

<a id="sym-798038"></a>

## FDisplayClusterClusterNodeCtrlMain::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 37 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::Shutdown()
```

[Разбор связанной реализации](symbols-0798.md#sym-797984)

<a id="sym-798039"></a>

## FDisplayClusterClusterNodeCtrlMain::GetInternalServiceNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 38 · prototype

```
TSet<FName> FDisplayClusterClusterNodeCtrlMain::GetInternalServiceNames() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797985)

<a id="sym-798040"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 39 · prototype

```
int32 FDisplayClusterClusterNodeCtrlMain::InitializeGeneralPurposeBarrierClients()
```

[Разбор связанной реализации](symbols-0798.md#sym-797986)

<a id="sym-798041"></a>

## FDisplayClusterClusterNodeCtrlMain::ReleaseGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 40 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::ReleaseGeneralPurposeBarrierClients(int32 ClientSetId)
```

[Разбор связанной реализации](symbols-0798.md#sym-797987)

<a id="sym-798042"></a>

## FDisplayClusterClusterNodeCtrlMain::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 41 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::DropClusterNode(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0798.md#sym-797988)

<a id="sym-798043"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 47 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797989)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798044"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 48 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797990)

<a id="sym-798045"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 49 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0798.md#sym-797991)

<a id="sym-798046"></a>

## FDisplayClusterClusterNodeCtrlMain::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 50 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0798.md#sym-797992)

<a id="sym-798047"></a>

## FDisplayClusterClusterNodeCtrlMain::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 51 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797993)

<a id="sym-798048"></a>

## FDisplayClusterClusterNodeCtrlMain::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 52 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0798.md#sym-797994)

<a id="sym-798049"></a>

## FDisplayClusterClusterNodeCtrlMain::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 53 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797995)

<a id="sym-798050"></a>

## FDisplayClusterClusterNodeCtrlMain::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 54 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797996)

<a id="sym-798051"></a>

## FDisplayClusterClusterNodeCtrlMain::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 60 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0798.md#sym-797997)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-798052"></a>

## FDisplayClusterClusterNodeCtrlMain::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 66 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797998)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-798053"></a>

## FDisplayClusterClusterNodeCtrlMain::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 72 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797999)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-798054"></a>

## FDisplayClusterClusterNodeCtrlMain::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-798000)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-798055"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 79 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798001)

<a id="sym-798056"></a>

## FDisplayClusterClusterNodeCtrlMain::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 80 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798002)

<a id="sym-798057"></a>

## FDisplayClusterClusterNodeCtrlMain::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 81 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798003)

<a id="sym-798058"></a>

## FDisplayClusterClusterNodeCtrlMain::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 82 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798004)

<a id="sym-798059"></a>

## FDisplayClusterClusterNodeCtrlMain::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 83 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798005)

<a id="sym-798060"></a>

## FDisplayClusterClusterNodeCtrlMain::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 89 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798006)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-798061"></a>

## FDisplayClusterClusterNodeCtrlMain::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 90 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798007)

<a id="sym-798062"></a>

## FDisplayClusterClusterNodeCtrlMain::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 91 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0799.md#sym-798008)

<a id="sym-798063"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 97 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::InitializeServers()
```

[Разбор связанной реализации](symbols-0799.md#sym-798009)

Комментарий исходника

```
Initialize node servers
```

<a id="sym-798064"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 100 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersInternal(const UDisplayClusterConfigurationData * const InConfigData,const UDisplayClusterConfigurationClusterNode * const InConfigNode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798010)

Комментарий исходника

```
Start internal servers
```

<a id="sym-798065"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 103 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersExternal()
```

[Разбор связанной реализации](symbols-0799.md#sym-798013)

Комментарий исходника

```
Start external servers (no params)
```

<a id="sym-798066"></a>

## FDisplayClusterClusterNodeCtrlMain::StartServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 106 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartServersExternal(const UDisplayClusterConfigurationData * const InConfigData,const UDisplayClusterConfigurationClusterNode * const InConfigNode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798014)

Комментарий исходника

```
Start external servers
```

<a id="sym-798067"></a>

## FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 109 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::RunBackgroundServersExternalStartTask()
```

[Разбор связанной реализации](symbols-0799.md#sym-798015)

Комментарий исходника

```
Start background async task that periodically tries to start the external servers
```

<a id="sym-798068"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 112 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::StopServers()
```

[Разбор связанной реализации](symbols-0799.md#sym-798017)

Комментарий исходника

```
Stop internal servers
```

<a id="sym-798069"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 115 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::StopServersInternal()
```

[Разбор связанной реализации](symbols-0799.md#sym-798018)

Комментарий исходника

```
Stop internal servers
```

<a id="sym-798070"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersExternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 118 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::StopServersExternal()
```

[Разбор связанной реализации](symbols-0799.md#sym-798019)

Комментарий исходника

```
Stop external servers
```

<a id="sym-798071"></a>

## FDisplayClusterClusterNodeCtrlMain::StopServersImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 121 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::StopServersImpl(const TSet<FName> & ServiceNames)
```

[Разбор связанной реализации](symbols-0799.md#sym-798020)

Комментарий исходника

```
Stop servers
```

<a id="sym-798072"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 124 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::InitializeClients()
```

[Разбор связанной реализации](symbols-0799.md#sym-798021)

Комментарий исходника

```
Initialize internal clients
```

<a id="sym-798073"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 127 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartClients()
```

[Разбор связанной реализации](symbols-0799.md#sym-798022)

Комментарий исходника

```
Initialize and connect internal clients (enty point for the client start process)
```

<a id="sym-798074"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClientsConnectPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 130 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartClientsConnectPrimary(const UDisplayClusterConfigurationData * const ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798023)

Комментарий исходника

```
Connect internal clients to the primary node only
```

<a id="sym-798075"></a>

## FDisplayClusterClusterNodeCtrlMain::StartClientsConnectRemaining

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 133 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::StartClientsConnectRemaining(const UDisplayClusterConfigurationData * const ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798024)

Комментарий исходника

```
Connect internal clients to the remaining nodes
```

<a id="sym-798076"></a>

## FDisplayClusterClusterNodeCtrlMain::StopClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 136 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::StopClients()
```

[Разбор связанной реализации](symbols-0799.md#sym-798025)

Комментарий исходника

```
Stop internal clients
```

<a id="sym-798077"></a>

## FDisplayClusterClusterNodeCtrlMain::SubscribeToEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 144 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::SubscribeToEvents()
```

[Разбор связанной реализации](symbols-0799.md#sym-798026)

Комментарий исходника

```
Subscribe to external events
```

<a id="sym-798078"></a>

## FDisplayClusterClusterNodeCtrlMain::UnsubscribeFromEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 147 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::UnsubscribeFromEvents()
```

[Разбор связанной реализации](symbols-0799.md#sym-798027)

Комментарий исходника

```
Unsubscribe from external events
```

<a id="sym-798079"></a>

## FDisplayClusterClusterNodeCtrlMain::FillThisNodeHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 150 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::FillThisNodeHostingInfo(FNodeServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798028)

Комментарий исходника

```
Outputs services hosting info of this cluster node
```

<a id="sym-798080"></a>

## FDisplayClusterClusterNodeCtrlMain::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 153 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0799.md#sym-798029)

Комментарий исходника

```
Non-virtual implementation of 'shutdown' to prevent any potential issues when called from virtual destructor
```

<a id="sym-798081"></a>

## FDisplayClusterClusterNodeCtrlMain::HandleNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 156 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::HandleNodeFailed(const FDisplayClusterServiceFailureEvent & FailureInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798030)

Комментарий исходника

```
Handle node failure callbacks
```

<a id="sym-798082"></a>

## FDisplayClusterClusterNodeCtrlMain::HandlePrimaryNodeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 159 · prototype

```
void FDisplayClusterClusterNodeCtrlMain::HandlePrimaryNodeChanged(const FString & NewPrimaryId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798031)

Комментарий исходника

```
Handles primary node change events
```

<a id="sym-798083"></a>

## FDisplayClusterClusterNodeCtrlMain::GetActiveClientSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 162 · prototype

```
const TSharedPtr<FNodeClientSet> FDisplayClusterClusterNodeCtrlMain::GetActiveClientSet()
```

Комментарий исходника

```
Returns a set of clients that is currently active.
```

<a id="sym-798084"></a>

## FDisplayClusterClusterNodeCtrlMain::GetBarrierClientFromContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 165 · prototype

```
const TSharedPtr<FDisplayClusterGenericBarrierClient> FDisplayClusterClusterNodeCtrlMain::GetBarrierClientFromContext()
```

[Разбор связанной реализации](symbols-0799.md#sym-798033)

Комментарий исходника

```
Returns GPB client requested for a transaction.
```

<a id="sym-798085"></a>

## FDisplayClusterClusterNodeCtrlMain::FNodeGeneralPurposeBarrierClientSet::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.h, строка 204 · prototype

```
bool FDisplayClusterClusterNodeCtrlMain::FNodeGeneralPurposeBarrierClientSet::Initialize(const IDisplayClusterProtocolInternalComm::FClusterServicesHostingInfo & InHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798034)

Комментарий исходника

```
Instantiates the client set, and establishes all neccessary connections. Returns true if everything is Ok.
```

<a id="sym-798086"></a>

## IDisplayClusterClusterNodeController::~IDisplayClusterClusterNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 30 · prototype

```
IDisplayClusterClusterNodeController::~IDisplayClusterClusterNodeController()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798087"></a>

## IDisplayClusterClusterNodeController::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 34 · function

```
bool IDisplayClusterClusterNodeController::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-798088"></a>

## IDisplayClusterClusterNodeController::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 40 · function

```
void IDisplayClusterClusterNodeController::Shutdown()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-798089"></a>

## IDisplayClusterClusterNodeController::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 46 · prototype

```
FString IDisplayClusterClusterNodeController::GetNodeId() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798090"></a>

## IDisplayClusterClusterNodeController::GetControllerName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 49 · prototype

```
FString IDisplayClusterClusterNodeController::GetControllerName() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798091"></a>

## IDisplayClusterClusterNodeController::GetInternalServiceNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 52 · function

```
TSet<FName> IDisplayClusterClusterNodeController::GetInternalServiceNames() const
```

AST · строки 52–55

```
54 Возвращает { }
```

<a id="sym-798092"></a>

## IDisplayClusterClusterNodeController::GetService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 58 · function

```
TWeakPtr<FDisplayClusterService> IDisplayClusterClusterNodeController::GetService(const FName & ServiceName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–61

```
60 Возвращает nullptr
```

<a id="sym-798093"></a>

## IDisplayClusterClusterNodeController::InitializeGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 64 · function

```
int32 IDisplayClusterClusterNodeController::InitializeGeneralPurposeBarrierClients()
```

AST · строки 64–67

```
66 Возвращает INDEX_NONE
```

<a id="sym-798094"></a>

## IDisplayClusterClusterNodeController::ReleaseGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 70 · function

```
void IDisplayClusterClusterNodeController::ReleaseGeneralPurposeBarrierClients(int32 ClientSetId)
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-798095"></a>

## IDisplayClusterClusterNodeController::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 74 · function

```
bool IDisplayClusterClusterNodeController::DropClusterNode(const FString & NodeId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–77

```
76 Возвращает false
```

<a id="sym-798096"></a>

## IDisplayClusterClusterNodeController::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 80 · function

```
void IDisplayClusterClusterNodeController::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-798097"></a>

## IDisplayClusterClusterNodeController::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/IDisplayClusterClusterNodeController.h, строка 84 · function

```
void IDisplayClusterClusterNodeController::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-798098"></a>

## UE::nDisplay::Private::FCustomStateBase::FCustomStateBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 9 · function

```
UE::nDisplay::Private::FCustomStateBase::FCustomStateBase(const FName & InUniqueName,const FName & InClusterNodeId)
```

AST · строки 9–18

```
10 Инициализирует — : UniqueName(InUniqueName) , ClusterNodeId(InClusterNodeId) , StateCS(MakeShared<FCriticalSection>())
14 Если (IDisplayCluster::IsAvailable())
16   Записывает в ClusterMgr значение IDisplayCluster::Get().GetClusterMgr()
```

<a id="sym-798099"></a>

## UE::nDisplay::Private::FCustomStateBase::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 20 · function

```
FName UE::nDisplay::Private::FCustomStateBase::GetName() const
```

AST · строки 20–23

```
22 Возвращает UniqueName
```

<a id="sym-798100"></a>

## UE::nDisplay::Private::FCustomStateBase::Lock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 25 · function

```
void UE::nDisplay::Private::FCustomStateBase::Lock() const
```

Передаёт управление StateCS->Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает StateCS->Lock()
```

<a id="sym-798101"></a>

## UE::nDisplay::Private::FCustomStateBase::Unlock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 30 · function

```
void UE::nDisplay::Private::FCustomStateBase::Unlock() const
```

Передаёт управление StateCS->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает StateCS->Unlock()
```

<a id="sym-798102"></a>

## UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 35 · function

```
void UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread(TUniqueFunction<void ()> InFunc)
```

AST · строки 35–46

```
37 Если (InFunc.IsSet())
40   Вызывает ENQUEUE_RENDER_COMMAND(CustomState_ExecuteOnRenderThread)( [Func = MoveTemp(InFunc)](FRHICommandListImmediate& RHICmdList) { Func(); })
```

<a id="sym-798103"></a>

## UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread::__anon6f34251c0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateBase.cpp, строка 42 · function

```
UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread::__anon6f34251c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [Func = MoveTemp(InFunc)]
43 Вызывает Func()
```

<a id="sym-798104"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.cpp, строка 12 · function

```
UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob(const TSharedPtr<IDisplayClusterCustomState> & InState)
```

AST · строки 12–24

```
13 Инициализирует — : StateName(InState->GetName()) , bCustomUpstream(InState->HasCustomUpstreamConfiguration()) , UpstreamNodes(bCustomUpstream ? InState->GetUpstreams() : TSet<FName>{}) , bExposesData(InState->ShouldPropagate()) , StateType(InState->GetType())
19 Если (bExposesData)
21   Объявляет — FMemoryWriter DataWriter(StateData);
22   Вызывает InState->Serialize(DataWriter)
```

<a id="sym-798105"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.cpp, строка 26 · function

```
void UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::Serialize(FArchive & Ar)
```

AST · строки 26–44

```
28 Операция — Ar << StateName
29 Операция — Ar << StateType
32 Операция — Ar << bCustomUpstream
33 Если (bCustomUpstream)
35   Операция — Ar << UpstreamNodes
39 Операция — Ar << bExposesData
40 Если (bExposesData)
42   Операция — Ar << StateData
```

<a id="sym-798106"></a>

## UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.cpp, строка 46 · function

```
void UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::Serialize(FArchive & Ar)
```

AST · строки 46–90

```
48 Операция — Ar << StateName
50 Если (Ar.IsSaving())
53   Объявляет — int32 NodesNum = NodeStates.Num();
54   Операция — Ar << NodesNum
56   Перебор — for (TPair<FName, TPair<FName, TArray<uint8>>>& NodeState : NodeStates)
59     Операция — Ar << NodeState.Key
61     Операция — Ar << NodeState.Value.Key
63     Операция — Ar << NodeState.Value.Value
66 Иначе
69   Объявляет — int32 NodesNum = 0;
70   Операция — Ar << NodesNum
72   Цикл — for (int32 NodeIdx = 0; NodeIdx < NodesNum; ++NodeIdx)
75     Объявляет — FName NodeId;
76     Операция — Ar << NodeId
79     Объявляет — FName TypeId;
80     Операция — Ar << TypeId
83     Объявляет — TArray<uint8> StateData;
84     Операция — Ar << StateData
87     Вызывает NodeStates.Emplace(NodeId, MakeTuple(TypeId, MoveTemp(StateData)))
```

<a id="sym-798107"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 20 · prototype

```
UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798108"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 21 · prototype

```
UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::FCustomStateRequestBlob(const TSharedPtr<IDisplayClusterCustomState> & InState)
```

[Разбор связанной реализации](symbols-0799.md#sym-798104)

<a id="sym-798109"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::~FCustomStateRequestBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 22 · prototype

```
UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::~FCustomStateRequestBlob()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798110"></a>

## UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 27 · prototype

```
void UE::nDisplay::Cluster::Private::FCustomStateRequestBlob::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798105)

Комментарий исходника

```
Serialization implementation
```

<a id="sym-798111"></a>

## UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::FCustomStateResponseBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 61 · prototype

```
UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::FCustomStateResponseBlob()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798112"></a>

## UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::FCustomStateResponseBlob

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 63 · function

```
UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::FCustomStateResponseBlob(const FName & InStateName)
```

AST · строки 63–65

```
64 Инициализирует — : StateName(InStateName)
65 Пустое тело функции.
```

<a id="sym-798113"></a>

## UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/CustomStates/DisplayClusterCustomStateHelpers.h, строка 70 · prototype

```
void UE::nDisplay::Cluster::Private::FCustomStateResponseBlob::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798106)

Комментарий исходника

```
Serialization implementation
```

<a id="sym-798114"></a>

## FDisplayClusterClusterEventBase::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 15 · function

```
void FDisplayClusterClusterEventBase::Serialize(FArchive & Ar)
```

AST · строки 15–19

```
17 Операция — Ar << bIsSystemEvent
18 Операция — Ar << bShouldDiscardOnRepeat
```

<a id="sym-798115"></a>

## FDisplayClusterClusterEventJson::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 25 · function

```
void FDisplayClusterClusterEventJson::Serialize(FArchive & Ar)
```

AST · строки 25–33

```
27 Вызывает FDisplayClusterClusterEventBase::Serialize(Ar)
29 Операция — Ar << Category
30 Операция — Ar << Type
31 Операция — Ar << Name
32 Операция — Ar << Parameters
```

<a id="sym-798116"></a>

## FDisplayClusterClusterEventJson::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 35 · function

```
FString FDisplayClusterClusterEventJson::ToString(bool bWithParams) const
```

AST · строки 35–62

```
37 Если (bWithParams)
39   Объявляет — FString ParamText;
40   Перебор — for (const TPair<FString, FString>& Parameter : Parameters)
42     Обновляет ParamText операцией += с FString::Printf(TEXT("%s%s%s;"), *Parameter.Key, DisplayClusterStrings::common::KeyValSeparator, *Parameter.Value)
45   Возвращает FString::Printf(TEXT("%s:%s:%s:%d:%d:%s"), *Category, *Type, *Name, bIsSystemEvent ? 1 : 0, bShouldDiscardOnRepeat ? 1 : 0, *ParamText)
53 Иначе
55   Возвращает FString::Printf(TEXT("%s:%s:%s:%d:%d"), *Category, *Type, *Name, bIsSystemEvent ? 1 : 0, bShouldDiscardOnRepeat ? 1 : 0)
```

<a id="sym-798117"></a>

## FDisplayClusterClusterEventBinary::SerializeToByteArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 68 · function

```
void FDisplayClusterClusterEventBinary::SerializeToByteArray(TArray<uint8> & Arch) const
```

AST · строки 68–90

```
71 Объявляет — const uint32 BufferSize = sizeof(EventId) + sizeof(bIsSystemEvent) + sizeof(bShouldDiscardOnRepeat) + EventData.Num();
72 Вызывает Arch.SetNumUninitialized(BufferSize)
74 Объявляет — uint32 WriteOffset = 0;
77 Вызывает FMemory::Memcpy(Arch.GetData() + WriteOffset, &EventId, sizeof(EventId))
78 Обновляет WriteOffset операцией += с sizeof(EventId)
81 Вызывает FMemory::Memcpy(Arch.GetData() + WriteOffset, &bIsSystemEvent, sizeof(bIsSystemEvent))
82 Обновляет WriteOffset операцией += с sizeof(bIsSystemEvent)
85 Вызывает FMemory::Memcpy(Arch.GetData() + WriteOffset, &bShouldDiscardOnRepeat, sizeof(bShouldDiscardOnRepeat))
86 Обновляет WriteOffset операцией += с sizeof(bShouldDiscardOnRepeat)
89 Вызывает FMemory::Memcpy(Arch.GetData() + WriteOffset, EventData.GetData(), EventData.Num())
```

<a id="sym-798118"></a>

## FDisplayClusterClusterEventBinary::DeserializeFromByteArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 92 · function

```
bool FDisplayClusterClusterEventBinary::DeserializeFromByteArray(const TArray<uint8> & Arch)
```

AST · строки 92–121

```
94 Объявляет — static const int32 MinBufferSize = sizeof(EventId) + sizeof(bIsSystemEvent) + sizeof(bShouldDiscardOnRepeat);
96 Если (Arch.Num() < MinBufferSize)
98   Возвращает false
101 Объявляет — uint32 ReadOffset = 0;
104 Вызывает FMemory::Memcpy(&EventId, Arch.GetData() + ReadOffset, sizeof(EventId))
105 Обновляет ReadOffset операцией += с sizeof(EventId)
108 Вызывает FMemory::Memcpy(&bIsSystemEvent, Arch.GetData() + ReadOffset, sizeof(bIsSystemEvent))
109 Обновляет ReadOffset операцией += с sizeof(bIsSystemEvent)
112 Вызывает FMemory::Memcpy(&bShouldDiscardOnRepeat, Arch.GetData() + ReadOffset, sizeof(bShouldDiscardOnRepeat))
113 Обновляет ReadOffset операцией += с sizeof(bShouldDiscardOnRepeat)
116 Объявляет — const uint32 BinaryDataLength = Arch.Num() - ReadOffset;
117 Вызывает EventData.AddUninitialized(BinaryDataLength)
118 Вызывает FMemory::Memcpy(EventData.GetData(), Arch.GetData() + ReadOffset, BinaryDataLength)
120 Возвращает true
```

<a id="sym-798119"></a>

## FDisplayClusterClusterEventBinary::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEvent.cpp, строка 123 · function

```
void FDisplayClusterClusterEventBinary::Serialize(FArchive & Ar)
```

AST · строки 123–129

```
125 Вызывает FDisplayClusterClusterEventBase::Serialize(Ar)
127 Операция — Ar << EventId
128 Операция — Ar << EventData
```

<a id="sym-798120"></a>

## FDisplayClusterClusterEventHandler::FDisplayClusterClusterEventHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.cpp, строка 17 · function

```
FDisplayClusterClusterEventHandler::FDisplayClusterClusterEventHandler()
```

AST · строки 17–20

```
19 Записывает в ListenerDelegate значение FOnClusterEventJsonListener::CreateRaw(this, &FDisplayClusterClusterEventHandler::HandleClusterEvent)
```

<a id="sym-798121"></a>

## FDisplayClusterClusterEventHandler::HandleClusterEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.cpp, строка 22 · function

```
void FDisplayClusterClusterEventHandler::HandleClusterEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 22–43

```
25 Если (InEvent.bIsSystemEvent)
28   Если (InEvent.Category.Equals(DisplayClusterStrings::cluster_events::EventCategory, ESearchCase::IgnoreCase) && InEvent.Type.Equals(DisplayClusterStrings::cluster_events::EventType, ESearchCase::IgnoreCase))
31     Если (InEvent.Name.Equals(DisplayClusterStrings::cluster_events::EvtQuitName, ESearchCase::IgnoreCase))
34       Вызывает FDisplayClusterAppExit::ExitApplication(FString("QUIT requested on a system cluster event"))
36     Иначе
36       Если (InEvent.Name.Equals(DisplayClusterStrings::cluster_events::EvtConsoleExecName, ESearchCase::IgnoreCase))
39         Вызывает FDisplayClusterConsoleExec::Exec(InEvent)
```

<a id="sym-798122"></a>

## FDisplayClusterClusterEventHandler::FDisplayClusterClusterEventHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.h, строка 17 · prototype

```
FDisplayClusterClusterEventHandler::FDisplayClusterClusterEventHandler()
```

[Разбор связанной реализации](symbols-0799.md#sym-798120)

<a id="sym-798123"></a>

## FDisplayClusterClusterEventHandler::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.h, строка 22 · function

```
FDisplayClusterClusterEventHandler & FDisplayClusterClusterEventHandler::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FDisplayClusterClusterEventHandler Instance;
25 Возвращает Instance
```

<a id="sym-798124"></a>

## FDisplayClusterClusterEventHandler::GetJsonListenerDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.h, строка 29 · function

```
FOnClusterEventJsonListener & FDisplayClusterClusterEventHandler::GetJsonListenerDelegate()
```

Границы Ctags · строки 29–32

```
31 Возвращает ListenerDelegate
```

<a id="sym-798125"></a>

## FDisplayClusterClusterEventHandler::HandleClusterEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterEventHandler.h, строка 37 · prototype

```
void FDisplayClusterClusterEventHandler::HandleClusterEvent(const FDisplayClusterClusterEventJson & InEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798121)

Комментарий исходника

```
Cluster event processing function
```

<a id="sym-798126"></a>

## FDisplayClusterClusterManager::FDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 57 · function

```
FDisplayClusterClusterManager::FDisplayClusterClusterManager()
```

AST · строки 57–82

```
58 Инициализирует — : NodeCtrl(MakeShared<FDisplayClusterClusterNodeCtrlDisabled>()) , FailoverCtrl(MakeShared<FDisplayClusterFailoverNodeCtrlDisabled>(NodeCtrl)) , NetApi(new FDisplayClusterNetApiFacade(FailoverCtrl))
63 Вызывает ObjectsToSync.Emplace(EDisplayClusterSyncGroup::PreTick).Reserve(64)
64 Вызывает ObjectsToSync.Emplace(EDisplayClusterSyncGroup::Tick).Reserve(64)
65 Вызывает ObjectsToSync.Emplace(EDisplayClusterSyncGroup::PostTick).Reserve(64)
68 Вызывает ObjectsToSyncCache.Emplace(EDisplayClusterSyncGroup::PreTick)
69 Вызывает ObjectsToSyncCache.Emplace(EDisplayClusterSyncGroup::Tick)
70 Вызывает ObjectsToSyncCache.Emplace(EDisplayClusterSyncGroup::PostTick)
72 Вызывает ObjectsToSyncCacheReadySignals.Emplace(EDisplayClusterSyncGroup::PreTick, FPlatformProcess::GetSynchEventFromPool(true))
73 Вызывает ObjectsToSyncCacheReadySignals.Emplace(EDisplayClusterSyncGroup::Tick, FPlatformProcess::GetSynchEventFromPool(true))
74 Вызывает ObjectsToSyncCacheReadySignals.Emplace(EDisplayClusterSyncGroup::PostTick, FPlatformProcess::GetSynchEventFromPool(true))
77 Вызывает OnClusterEventJson.AddRaw(this, &FDisplayClusterClusterManager::OnClusterEventJsonHandler)
78 Вызывает OnClusterEventBinary.AddRaw(this, &FDisplayClusterClusterManager::OnClusterEventBinaryHandler)
81 Вызывает OnClusterEventJson.Add(FDisplayClusterClusterEventHandler::Get().GetJsonListenerDelegate())
```

<a id="sym-798127"></a>

## FDisplayClusterClusterManager::~FDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 84 · function

```
FDisplayClusterClusterManager::~FDisplayClusterClusterManager()
```

AST · строки 84–99

```
86 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Releasing cluster manager...")
89 Вызывает SetInternalSyncObjectsReleaseState(true)
92 Вызывает ReleaseNetworking()
95 Перебор — for (TPair<EDisplayClusterSyncGroup, FEvent*>& GroupEventIt : ObjectsToSyncCacheReadySignals)
97   Вызывает FPlatformProcess::ReturnSynchEventToPool(GroupEventIt.Value)
```

<a id="sym-798128"></a>

## FDisplayClusterClusterManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 105 · function

```
bool FDisplayClusterClusterManager::Init(EDisplayClusterOperationMode OperationMode)
```

AST · строки 105–109

```
107 Записывает в CurrentOperationMode значение OperationMode
108 Возвращает true
```

<a id="sym-798129"></a>

## FDisplayClusterClusterManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 111 · function

```
void FDisplayClusterClusterManager::Release()
```

Выполняет присваивание CurrentOperationMode из EDisplayClusterOperationMode::Disabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в CurrentOperationMode значение EDisplayClusterOperationMode::Disabled
```

<a id="sym-798130"></a>

## FDisplayClusterClusterManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 116 · function

```
bool FDisplayClusterClusterManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

AST · строки 116–175

```
118 Записывает в ClusterNodeId значение InNodeId
120 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Node ID: %ls", *ClusterNodeId)
123 Если (ClusterNodeId.IsEmpty())
125   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Node ID was not specified")
126   Возвращает false
130 Объявляет — const UDisplayClusterConfigurationData* const ConfigData = GDisplayCluster->GetPrivateConfigMgr()->GetConfig();
131 Если (!ConfigData)
133   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Couldn't get configuration data")
134   Возвращает false
138 Если (!ConfigData->Cluster->Nodes.Contains(ClusterNodeId))
140   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Node '%ls' not found in the configuration data", *ClusterNodeId)
141   Возвращает false
145 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().AddRaw(this, &FDisplayClusterClusterManager::OnPrimaryNodeChangedHandler)
146 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverNodeDown().AddRaw(this, &FDisplayClusterClusterManager::OnClusterNodeFailed)
149 Вызывает SetInternalSyncObjectsReleaseState(false)
152 Вызывает ConfigData->Cluster->Nodes.GetKeys(InitialClusterNodeIds)
156 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
157 Записывает в ActiveClusterNodeIds значение InitialClusterNodeIds
161 Вызывает InitializeClusterRole(InNodeId, ConfigData)
164 Вызывает SetPrimaryNode(ConfigData->Cluster->PrimaryNode.Id)
167 Объявляет — const bool bNetworkingInternalsInitialized = InitializeNetworking(ConfigData);
168 Если (!bNetworkingInternalsInitialized)
170   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Node '%ls' could not initialize networking subsystems", *ClusterNodeId)
171   Возвращает false
174 Возвращает true
```

<a id="sym-798131"></a>

## FDisplayClusterClusterManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 177 · function

```
void FDisplayClusterClusterManager::EndSession()
```

AST · строки 177–197

```
180 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().RemoveAll(this)
181 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverNodeDown().RemoveAll(this)
185 Вызывает SetInternalSyncObjectsReleaseState(true)
188 Вызывает ReleaseNetworking()
191 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
192 Вызывает ActiveClusterNodeIds.Reset()
195 Вызывает InitialClusterNodeIds.Reset()
196 Вызывает ClusterNodeId.Empty()
```

<a id="sym-798132"></a>

## FDisplayClusterClusterManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 199 · function

```
void FDisplayClusterClusterManager::EndScene()
```

AST · строки 199–215

```
202 Объявляет — FScopeLock Lock(&ObjectsToSyncCS);
203 Перебор — for (auto& SyncGroupPair : ObjectsToSync)
205   Вызывает SyncGroupPair.Value.Reset()
210 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
211 Вызывает ClusterEventListeners.Reset()
214 Вызывает NativeInputCache.Reset()
```

<a id="sym-798133"></a>

## FDisplayClusterClusterManager::StartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 217 · function

```
void FDisplayClusterClusterManager::StartFrame(uint64 FrameNum)
```

AST · строки 217–238

```
228 Вызывает TimeDataCacheReadySignal->Reset()
237 Вызывает GetDataCache()->TempWorkaround_ResetTimeDataCache()
```

<a id="sym-798134"></a>

## FDisplayClusterClusterManager::EndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 240 · function

```
void FDisplayClusterClusterManager::EndFrame(uint64 FrameNum)
```

AST · строки 240–255

```
243 Вызывает SetInternalSyncObjectsReleaseState(false)
246 Вызывает JsonEventsCache.Reset()
247 Вызывает BinaryEventsCache.Reset()
248 Вызывает NativeInputCache.Reset()
251 Перебор — for (TPair<EDisplayClusterSyncGroup, TMap<FString, TArray<uint8>>>& It : ObjectsToSyncCache)
253   Вызывает It.Value.Reset()
```

<a id="sym-798135"></a>

## FDisplayClusterClusterManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 257 · function

```
void FDisplayClusterClusterManager::PreTick(float DeltaSeconds)
```

AST · строки 257–267

```
260 Вызывает SyncStates()
263 Вызывает SyncObjects(EDisplayClusterSyncGroup::PreTick)
266 Вызывает SyncEvents()
```

<a id="sym-798136"></a>

## FDisplayClusterClusterManager::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 269 · function

```
void FDisplayClusterClusterManager::Tick(float DeltaSeconds)
```

Передаёт управление SyncObjects с аргументами EDisplayClusterSyncGroup::Tick. Сам вызов записан как отдельная инструкция.

AST · строки 269–273

```
272 Вызывает SyncObjects(EDisplayClusterSyncGroup::Tick)
```

<a id="sym-798137"></a>

## FDisplayClusterClusterManager::PostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 275 · function

```
void FDisplayClusterClusterManager::PostTick(float DeltaSeconds)
```

Передаёт управление SyncObjects с аргументами EDisplayClusterSyncGroup::PostTick. Сам вызов записан как отдельная инструкция.

AST · строки 275–279

```
278 Вызывает SyncObjects(EDisplayClusterSyncGroup::PostTick)
```

<a id="sym-798138"></a>

## FDisplayClusterClusterManager::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 285 · function

```
bool FDisplayClusterClusterManager::IsPrimary() const
```

Возвращает результат HasClusterRole с аргументами EDisplayClusterNodeRole::Primary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает HasClusterRole(EDisplayClusterNodeRole::Primary)
```

<a id="sym-798139"></a>

## FDisplayClusterClusterManager::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 290 · function

```
bool FDisplayClusterClusterManager::IsSecondary() const
```

Возвращает результат HasClusterRole с аргументами EDisplayClusterNodeRole::Secondary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает HasClusterRole(EDisplayClusterNodeRole::Secondary)
```

<a id="sym-798140"></a>

## FDisplayClusterClusterManager::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 295 · function

```
bool FDisplayClusterClusterManager::IsBackup() const
```

Возвращает результат HasClusterRole с аргументами EDisplayClusterNodeRole::Backup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает HasClusterRole(EDisplayClusterNodeRole::Backup)
```

<a id="sym-798141"></a>

## FDisplayClusterClusterManager::HasClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 300 · function

```
bool FDisplayClusterClusterManager::HasClusterRole(EDisplayClusterNodeRole Role) const
```

AST · строки 300–303

```
302 Возвращает GetClusterRole() == Role
```

<a id="sym-798142"></a>

## FDisplayClusterClusterManager::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 305 · function

```
EDisplayClusterNodeRole FDisplayClusterClusterManager::GetClusterRole() const
```

AST · строки 305–309

```
307 Объявляет — FScopeLock Lock(&CurrentNodeRoleCS);
308 Возвращает CurrentNodeRole
```

<a id="sym-798143"></a>

## FDisplayClusterClusterManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 311 · function

```
FString FDisplayClusterClusterManager::GetPrimaryNodeId() const
```

AST · строки 311–315

```
313 Объявляет — FScopeLock Lock(&PrimaryNodeIdCS);
314 Возвращает PrimaryNodeId
```

<a id="sym-798144"></a>

## FDisplayClusterClusterManager::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 317 · function

```
FString FDisplayClusterClusterManager::GetNodeId() const
```

AST · строки 317–320

```
319 Возвращает ClusterNodeId
```

<a id="sym-798145"></a>

## FDisplayClusterClusterManager::GetNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 322 · function

```
uint32 FDisplayClusterClusterManager::GetNodesAmount() const
```

AST · строки 322–327

```
324 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
325 Объявляет — const int32 NodesNum = ActiveClusterNodeIds.Num();
326 Возвращает static_cast<uint32>(NodesNum <= 0 ? 0 : NodesNum)
```

<a id="sym-798146"></a>

## FDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 329 · function

```
void FDisplayClusterClusterManager::GetNodeIds(TArray<FString> & OutNodeIds) const
```

AST · строки 329–333

```
331 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
332 Записывает в OutNodeIds значение ActiveClusterNodeIds.Array()
```

<a id="sym-798147"></a>

## FDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 335 · function

```
void FDisplayClusterClusterManager::GetNodeIds(TSet<FString> & OutNodeIds) const
```

AST · строки 335–339

```
337 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
338 Записывает в OutNodeIds значение ActiveClusterNodeIds
```

<a id="sym-798148"></a>

## FDisplayClusterClusterManager::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 341 · function

```
bool FDisplayClusterClusterManager::DropClusterNode(const FString & NodeId)
```

AST · строки 341–350

```
343 Если (!IsPrimary())
345   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Node drop is allowed on P-nodes only")
346   Возвращает false
349 Возвращает DropNode(NodeId, IPDisplayClusterClusterManager::ENodeDropReason::UserRequest)
```

<a id="sym-798149"></a>

## FDisplayClusterClusterManager::RegisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 352 · function

```
void FDisplayClusterClusterManager::RegisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj,EDisplayClusterSyncGroup SyncGroup)
```

AST · строки 352–360

```
354 Если (SyncObj)
356   Объявляет — FScopeLock Lock(&ObjectsToSyncCS);
357   Вызывает ObjectsToSync[SyncGroup].Add(SyncObj)
358   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Registered sync object: %ls", *SyncObj->GetSyncId())
```

<a id="sym-798150"></a>

## FDisplayClusterClusterManager::UnregisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 362 · function

```
void FDisplayClusterClusterManager::UnregisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj)
```

AST · строки 362–375

```
364 Если (SyncObj)
366   Объявляет — FScopeLock Lock(&ObjectsToSyncCS);
368   Перебор — for (auto& GroupPair : ObjectsToSync)
370     Вызывает GroupPair.Value.Remove(SyncObj)
373   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Unregistered sync object: %ls", *SyncObj->GetSyncId())
```

<a id="sym-798151"></a>

## FDisplayClusterClusterManager::RegisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 377 · function

```
bool FDisplayClusterClusterManager::RegisterCustomState(const FName & UniqueStateName,TSharedPtr<IDisplayClusterCustomState> & StateVariable)
```

AST · строки 377–397

```
379 Если (!StateVariable.IsValid())
381   Возвращает false
385 Если (IsCustomStateRegistered(UniqueStateName))
387   Возвращает false
392 Объявляет — FScopeLock Lock(&CustomStatesCS);
393 Вызывает CustomStates.Emplace(UniqueStateName, StateVariable)
396 Возвращает true
```

<a id="sym-798152"></a>

## FDisplayClusterClusterManager::UnregisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 399 · function

```
bool FDisplayClusterClusterManager::UnregisterCustomState(const FName & UniqueStateName)
```

AST · строки 399–404

```
401 Объявляет — FScopeLock Lock(&CustomStatesCS);
402 Объявляет — const int32 NumRemovedPairs = CustomStates.Remove(UniqueStateName);
403 Возвращает NumRemovedPairs > 0
```

<a id="sym-798153"></a>

## FDisplayClusterClusterManager::GetRegisteredCustomStateNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 406 · function

```
TSet<FName> FDisplayClusterClusterManager::GetRegisteredCustomStateNames() const
```

AST · строки 406–412

```
408 Объявляет — FScopeLock Lock(&CustomStatesCS);
409 Объявляет — TSet<FName> Output;
410 Вызывает CustomStates.GetKeys(Output)
411 Возвращает Output
```

<a id="sym-798154"></a>

## FDisplayClusterClusterManager::IsCustomStateRegistered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 414 · function

```
bool FDisplayClusterClusterManager::IsCustomStateRegistered(const FName & UniqueStateName) const
```

AST · строки 414–418

```
416 Объявляет — FScopeLock Lock(&CustomStatesCS);
417 Возвращает CustomStates.Contains(UniqueStateName)
```

<a id="sym-798155"></a>

## FDisplayClusterClusterManager::CreateGenericBarriersClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 420 · function

```
TSharedRef<IDisplayClusterGenericBarriersClient> FDisplayClusterClusterManager::CreateGenericBarriersClient()
```

AST · строки 420–423

```
422 Возвращает MakeShared<FDisplayClusterGenericBarrierAPI>()
```

<a id="sym-798156"></a>

## FDisplayClusterClusterManager::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 425 · function

```
void FDisplayClusterClusterManager::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

AST · строки 425–432

```
427 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
428 Если (Listener.GetObject() && IsValidChecked(Listener.GetObject()) && !Listener.GetObject()->IsUnreachable())
430   Вызывает ClusterEventListeners.Add(Listener)
```

<a id="sym-798157"></a>

## FDisplayClusterClusterManager::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 434 · function

```
void FDisplayClusterClusterManager::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

AST · строки 434–442

```
436 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
437 Если (ClusterEventListeners.Contains(Listener))
439   Вызывает ClusterEventListeners.Remove(Listener)
440   Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Cluster event listeners left: %d", ClusterEventListeners.Num())
```

<a id="sym-798158"></a>

## FDisplayClusterClusterManager::AddClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 444 · function

```
void FDisplayClusterClusterManager::AddClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

AST · строки 444–448

```
446 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
447 Вызывает OnClusterEventJson.Add(Listener)
```

<a id="sym-798159"></a>

## FDisplayClusterClusterManager::RemoveClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 450 · function

```
void FDisplayClusterClusterManager::RemoveClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

AST · строки 450–454

```
452 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
453 Вызывает OnClusterEventJson.Remove(Listener.GetHandle())
```

<a id="sym-798160"></a>

## FDisplayClusterClusterManager::AddClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 456 · function

```
void FDisplayClusterClusterManager::AddClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

AST · строки 456–460

```
458 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
459 Вызывает OnClusterEventBinary.Add(Listener)
```

<a id="sym-798161"></a>

## FDisplayClusterClusterManager::RemoveClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 462 · function

```
void FDisplayClusterClusterManager::RemoveClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

AST · строки 462–466

```
464 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
465 Вызывает OnClusterEventBinary.Remove(Listener.GetHandle())
```

<a id="sym-798162"></a>

## FDisplayClusterClusterManager::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 468 · function

```
void FDisplayClusterClusterManager::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 468–503

```
470 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "JSON event emission request: %ls", *Event.ToString())
472 Объявляет — FScopeLock Lock(&ClusterEventsJsonCS);
474 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster || CurrentOperationMode == EDisplayClusterOperationMode::Editor)
477   Если (IsPrimary())
480     Объявляет — const FString EventId = FString::Printf(TEXT("%s-%s-%s"), *Event.Category, *Event.Type, *Event.Name);
482     Объявляет — TSharedPtr<FDisplayClusterClusterEventJson> EventPtr = MakeShared<FDisplayClusterClusterEventJson>(Event);
484     Если (EventPtr->bShouldDiscardOnRepeat)
486       Вызывает ClusterEventsJson.FindOrAdd(EventPtr->bIsSystemEvent).Emplace(EventId, EventPtr)
488     Иначе
490       Вызывает ClusterEventsJsonNonDiscarded.Add(EventPtr)
494   Иначе
497     Если (!bPrimaryOnly)
499       Вызывает FailoverCtrl->EmitClusterEventJson(Event)
```

<a id="sym-798163"></a>

## FDisplayClusterClusterManager::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 505 · function

```
void FDisplayClusterClusterManager::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 505–538

```
507 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "BIN event emission request: %d", Event.EventId)
509 Объявляет — FScopeLock Lock(&ClusterEventsBinaryCS);
511 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster || CurrentOperationMode == EDisplayClusterOperationMode::Editor)
514   Если (IsPrimary())
517     Объявляет — TSharedPtr<FDisplayClusterClusterEventBinary> EventPtr = MakeShared<FDisplayClusterClusterEventBinary>(Event);
519     Если (EventPtr->bShouldDiscardOnRepeat)
521       Вызывает ClusterEventsBinary.FindOrAdd(EventPtr->bIsSystemEvent).Emplace(EventPtr->EventId, EventPtr)
523     Иначе
525       Вызывает ClusterEventsBinaryNonDiscarded.Add(EventPtr)
529   Иначе
532     Если (!bPrimaryOnly)
534       Вызывает FailoverCtrl->EmitClusterEventBinary(Event)
```

<a id="sym-798164"></a>

## FDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 540 · function

```
void FDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 540–550

```
542 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster || CurrentOperationMode == EDisplayClusterOperationMode::Editor)
544   Если (IsPrimary() || !bPrimaryOnly)
546     Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "JSON event emission request: recipient=%ls:%u, event=%ls:%ls:%ls", *Address, Port, *Event.Category, *Event.Type, *Event.Name)
547     Вызывает NodeCtrl->SendClusterEventTo(Address, Port, Event, bPrimaryOnly)
```

<a id="sym-798165"></a>

## FDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 552 · function

```
void FDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 552–562

```
554 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster || CurrentOperationMode == EDisplayClusterOperationMode::Editor)
556   Если (IsPrimary() || !bPrimaryOnly)
558     Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "BIN event emission request: recipient=%ls:%u, event=%d", *Address, Port, Event.EventId)
559     Вызывает NodeCtrl->SendClusterEventTo(Address, Port, Event, bPrimaryOnly)
```

<a id="sym-798166"></a>

## FDisplayClusterClusterManager::GetNetApi

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 568 · function

```
FDisplayClusterNetApiFacade & FDisplayClusterClusterManager::GetNetApi()
```

Границы Ctags · строки 568–571

```
570 Возвращает *NetApi.Get()
```

<a id="sym-798167"></a>

## FDisplayClusterClusterManager::GetNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 573 · function

```
TSharedRef<IDisplayClusterClusterNodeController> FDisplayClusterClusterManager::GetNodeController()
```

AST · строки 573–576

```
575 Возвращает NodeCtrl
```

<a id="sym-798168"></a>

## FDisplayClusterClusterManager::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 578 · function

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterClusterManager::GetDataCache()
```

Возвращает результат FailoverCtrl->GetDataCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает FailoverCtrl->GetDataCache()
```

<a id="sym-798169"></a>

## FDisplayClusterClusterManager::GetNodeService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 583 · function

```
TWeakPtr<FDisplayClusterService> FDisplayClusterClusterManager::GetNodeService(const FName & ServiceName)
```

Возвращает результат NodeCtrl->GetService с аргументами ServiceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает NodeCtrl->GetService(ServiceName)
```

<a id="sym-798170"></a>

## FDisplayClusterClusterManager::DropNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 588 · function

```
bool FDisplayClusterClusterManager::DropNode(const FString & NodeId,IPDisplayClusterClusterManager::ENodeDropReason DropReason)
```

AST · строки 588–614

```
592 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
594 Если (!ActiveClusterNodeIds.Contains(NodeId))
596   Возвращает false
600 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Requested node '%ls' drop, reason=%u", *NodeId, EnumToUnderlyingType(DropReason))
603 Если (DropReason == IPDisplayClusterClusterManager::ENodeDropReason::UserRequest)
605   Вызывает FailoverCtrl->RequestNodeDrop(NodeId, static_cast<uint8>(DropReason))
608 Иначе
608   Если (DropReason == IPDisplayClusterClusterManager::ENodeDropReason::Failed)
610     Вызывает HandleNodeDrop(NodeId)
613 Возвращает true
```

<a id="sym-798171"></a>

## FDisplayClusterClusterManager::CacheTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 616 · function

```
void FDisplayClusterClusterManager::CacheTimeData()
```

AST · строки 616–627

```
619 Записывает в DeltaTimeCache значение FApp::GetDeltaTime()
620 Записывает в GameTimeCache значение FApp::GetGameTime()
621 Записывает в FrameTimeCache значение FApp::GetCurrentFrameTime()
623 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Time data cache: Delta=%lf, Game=%lf, Frame=%lf", DeltaTimeCache, GameTimeCache, FrameTimeCache.IsSet() ? FrameTimeCache.GetValue().AsSeconds() : 0.f)
626 Вызывает TimeDataCacheReadySignal->Trigger()
```

<a id="sym-798172"></a>

## FDisplayClusterClusterManager::SyncTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 629 · function

```
void FDisplayClusterClusterManager::SyncTimeData()
```

AST · строки 629–644

```
631 Объявляет — double DeltaTime = 0.0f;
632 Объявляет — double GameTime = 0.0f;
633 Объявляет — TOptional<FQualifiedFrameTime> FrameTime;
635 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading synchronization data (time)...")
637 Вызывает GetNetApi().GetClusterSyncAPI()->GetTimeData(DeltaTime, GameTime, FrameTime)
639 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading finished. Delta=%lf, Game=%lf, Frame=%lf", DeltaTime, GameTime, FrameTime.IsSet() ? FrameTime.GetValue().AsSeconds() : 0.f)
643 Вызывает ImportTimeData(DeltaTime, GameTime, FrameTime)
```

<a id="sym-798173"></a>

## FDisplayClusterClusterManager::ExportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 646 · function

```
void FDisplayClusterClusterManager::ExportTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 646–655

```
649 Вызывает TimeDataCacheReadySignal->Wait()
652 Записывает в OutDeltaTime значение DeltaTimeCache
653 Записывает в OutGameTime значение GameTimeCache
654 Записывает в OutFrameTime значение FrameTimeCache
```

<a id="sym-798174"></a>

## FDisplayClusterClusterManager::ImportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 657 · function

```
void FDisplayClusterClusterManager::ImportTimeData(const double & InDeltaTime,const double & InGameTime,const TOptional<FQualifiedFrameTime> & InFrameTime)
```

AST · строки 657–682

```
660 Объявляет — const double NewCurrentTime = FPlatformTime::Seconds();
661 Объявляет — const double NewLastTime = NewCurrentTime - InDeltaTime;
664 Вызывает FApp::SetCurrentTime(NewLastTime)
665 Вызывает FApp::UpdateLastTime()
666 Вызывает FApp::SetCurrentTime(NewCurrentTime)
667 Вызывает FApp::SetDeltaTime(InDeltaTime)
668 Вызывает FApp::SetGameTime(InGameTime)
669 Вызывает FApp::SetIdleTime(0)
670 Вызывает FApp::SetIdleTimeOvershoot(0)
672 Если (InFrameTime.IsSet())
674   Вызывает FApp::SetCurrentFrameTime(InFrameTime.GetValue())
675   Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "DisplayCluster timecode: %ls | %ls", *FTimecode::FromFrameNumber(InFrameTime->Time.GetFrame(), InFrameTime->Rate).ToString(), *InFrameTime->Rate.ToPrettyText().ToString())
677 Иначе
679   Вызывает FApp::InvalidateCurrentFrameTime()
680   Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "DisplayCluster timecode: Invalid")
```

<a id="sym-798175"></a>

## FDisplayClusterClusterManager::SyncStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 684 · function

```
void FDisplayClusterClusterManager::SyncStates()
```

AST · строки 684–709

```
687 Если (!UE::nDisplay::DisplayCluster::Private::GIsCustomStatesPropagationEnabled)
689   Завершает вызов без значения
692 Объявляет — FScopeLock Lock(&CustomStatesCS);
695 Вызывает AdvanceFrameOnCustomStates()
698 Объявляет — TArray<uint8> StatesRequestData;
699 Вызывает GenerateLocalStatesPropagationData(StatesRequestData)
702 Объявляет — TArray<uint8> StatesResponse;
703 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading cluster states data (custom states)...")
704 Вызывает GetNetApi().GetClusterSyncAPI()->PropagateStatesData(StatesRequestData, StatesResponse)
705 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading finished. %d bytes received (custom states).", StatesResponse.Num())
708 Вызывает ProcessClusterStatesData(StatesResponse)
```

<a id="sym-798176"></a>

## FDisplayClusterClusterManager::SyncObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 711 · function

```
void FDisplayClusterClusterManager::SyncObjects(EDisplayClusterSyncGroup InSyncGroup)
```

AST · строки 711–721

```
713 Объявляет — TMap<FString, TArray<uint8>> ObjectsData;
715 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading synchronization data (objects)...")
716 Вызывает GetNetApi().GetClusterSyncAPI()->GetObjectsData(InSyncGroup, ObjectsData)
717 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading finished. Available %d records (objects).", ObjectsData.Num())
720 Вызывает ImportObjectsData(InSyncGroup, ObjectsData)
```

<a id="sym-798177"></a>

## FDisplayClusterClusterManager::CacheObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 723 · function

```
void FDisplayClusterClusterManager::CacheObjects(EDisplayClusterSyncGroup SyncGroup)
```

AST · строки 723–763

```
725 Объявляет — FScopeLock Lock(&ObjectsToSyncCS);
728 Если (TMap<FString, TArray<uint8>>* GroupCache = ObjectsToSyncCache.Find(SyncGroup))
730   Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Exporting sync data for sync group: %u, items to sync: %d", (uint8)SyncGroup, GroupCache->Num())
732   Перебор — for (IDisplayClusterClusterSyncObject* SyncObj : ObjectsToSync[SyncGroup])
734     Если (SyncObj && SyncObj->IsActive() && SyncObj->IsDirty())
737       Объявляет — FString SyncId = SyncObj->GetSyncId();
738       Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Adding object to sync: %ls", *SyncId)
741       Объявляет — TArray<uint8> SyncData;
742       Объявляет — constexpr int32 SyncDataReservedBufferSize = 256;
743       Вызывает SyncData.Reserve(SyncDataReservedBufferSize)
746       Объявляет — FMemoryWriter Writer(SyncData);
747       Вызывает SyncObj->SerializeDC(Writer)
749       Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "Sync object: %ls serialized into %d bytes", *SyncId, SyncData.Num())
752       Вызывает GroupCache->Emplace(MoveTemp(SyncId), MoveTemp(SyncData))
754       Вызывает SyncObj->ClearDirty()
759 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Objects data cache contains %d records", ObjectsToSyncCache[SyncGroup].Num())
762 Вызывает ObjectsToSyncCacheReadySignals[SyncGroup]->Trigger()
```

<a id="sym-798178"></a>

## FDisplayClusterClusterManager::ExportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 765 · function

```
void FDisplayClusterClusterManager::ExportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 765–771

```
768 Вызывает ObjectsToSyncCacheReadySignals[InSyncGroup]->Wait()
770 Записывает в OutObjectsData значение ObjectsToSyncCache[InSyncGroup]
```

<a id="sym-798179"></a>

## FDisplayClusterClusterManager::ImportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 773 · function

```
void FDisplayClusterClusterManager::ImportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,const TMap<FString,TArray<uint8>> & InObjectsData)
```

AST · строки 773–803

```
775 Если (InObjectsData.Num() > 0)
777   Цикл — for (auto It = InObjectsData.CreateConstIterator(); It; ++It)
779     Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "sync-data: %ls has %d bytes", *It->Key, It->Value.Num())
782   Объявляет — FScopeLock Lock(&ObjectsToSyncCS);
784   Перебор — for (IDisplayClusterClusterSyncObject* SyncObj : ObjectsToSync[InSyncGroup])
786     Если (SyncObj && SyncObj->IsActive())
788       Объявляет — const FString SyncId = SyncObj->GetSyncId();
789       Объявляет — const TArray<uint8>* const FoundSerializedData = InObjectsData.Find(SyncId);
792       Если (!FoundSerializedData)
794         Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "%ls has nothing to update", *SyncId)
795         Переходит к следующей итерации — continue;
798       Объявляет — FMemoryReader Reader(*FoundSerializedData);
799       Вызывает SyncObj->SerializeDC(Reader)
```

<a id="sym-798180"></a>

## FDisplayClusterClusterManager::SyncEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 805 · function

```
void FDisplayClusterClusterManager::SyncEvents()
```

AST · строки 805–817

```
807 Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventJson>> JsonEvents;
808 Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> BinaryEvents;
811 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading synchronization data (events)...")
812 Вызывает GetNetApi().GetClusterSyncAPI()->GetEventsData(JsonEvents, BinaryEvents)
813 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Downloading finished. Available events: json=%d binary=%d", JsonEvents.Num(), BinaryEvents.Num())
816 Вызывает ImportEventsData(JsonEvents, BinaryEvents)
```

<a id="sym-798181"></a>

## FDisplayClusterClusterManager::CacheEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 819 · function

```
void FDisplayClusterClusterManager::CacheEvents()
```

AST · строки 819–863

```
823 Объявляет — FScopeLock Lock(&ClusterEventsJsonCS);
826 Перебор — for (const TPair<bool, TMap<FString, TSharedPtr<FDisplayClusterClusterEventJson>>>& It : ClusterEventsJson)
828   Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventJson>> JsonEventsToExport;
829   Вызывает It.Value.GenerateValueArray(JsonEventsToExport)
830   Вызывает JsonEventsCache.Append(MoveTemp(JsonEventsToExport))
834 Вызывает ClusterEventsJson.Reset()
837 Вызывает JsonEventsCache.Append(MoveTemp(ClusterEventsJsonNonDiscarded))
842 Объявляет — FScopeLock Lock(&ClusterEventsBinaryCS);
845 Перебор — for (const TPair<bool, TMap<int32, TSharedPtr<FDisplayClusterClusterEventBinary>>>& It : ClusterEventsBinary)
847   Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> BinaryEventsToExport;
848   Вызывает It.Value.GenerateValueArray(BinaryEventsToExport)
849   Вызывает BinaryEventsCache.Append(MoveTemp(BinaryEventsToExport))
853 Вызывает ClusterEventsBinary.Reset()
856 Вызывает BinaryEventsCache.Append(MoveTemp(ClusterEventsBinaryNonDiscarded))
859 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Cluster events data cache contains: json=%d, binary=%d", JsonEventsCache.Num(), BinaryEventsCache.Num())
862 Вызывает CachedEventsDataSignal->Trigger()
```

<a id="sym-798182"></a>

## FDisplayClusterClusterManager::ExportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 865 · function

```
void FDisplayClusterClusterManager::ExportEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 865–873

```
868 Вызывает CachedEventsDataSignal->Wait()
871 Записывает в OutJsonEvents значение JsonEventsCache
872 Записывает в OutBinaryEvents значение BinaryEventsCache
```

<a id="sym-798183"></a>

## FDisplayClusterClusterManager::ImportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 875 · function

```
void FDisplayClusterClusterManager::ImportEventsData(const TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & InJsonEvents,const TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & InBinaryEvents)
```

AST · строки 875–902

```
878 Если (InJsonEvents.Num() > 0)
880   Объявляет — FScopeLock LockListeners(&ClusterEventListenersCS);
882   Перебор — for (const TSharedPtr<FDisplayClusterClusterEventJson>& Event : InJsonEvents)
884     Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Processing json event %ls|%ls|%ls|s%d|d%d...", *Event->Category, *Event->Type, *Event->Name, Event->bIsSystemEvent ? 1 : 0, Event->bShouldDiscardOnRepeat ? 1 : 0)
886     Вызывает OnClusterEventJson.Broadcast(*Event)
891 Если (InBinaryEvents.Num() > 0)
893   Объявляет — FScopeLock LockListeners(&ClusterEventListenersCS);
895   Перебор — for (const TSharedPtr<FDisplayClusterClusterEventBinary>& Event : InBinaryEvents)
897     Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Processing binary event %d...", Event->EventId)
899     Вызывает OnClusterEventBinary.Broadcast(*Event)
```

<a id="sym-798184"></a>

## FDisplayClusterClusterManager::ImportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 904 · function

```
void FDisplayClusterClusterManager::ImportNativeInputData(TMap<FString,TArray<uint8>> & InNativeInputData)
```

AST · строки 904–913

```
907 Записывает в NativeInputCache значение MoveTemp(InNativeInputData)
909 Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "Native input data cache: %d items", NativeInputCache.Num())
912 Вызывает NativeInputCacheReadySignal->Trigger()
```

<a id="sym-798185"></a>

## FDisplayClusterClusterManager::ExportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 915 · function

```
void FDisplayClusterClusterManager::ExportNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 915–921

```
918 Вызывает NativeInputCacheReadySignal->Wait()
920 Записывает в OutNativeInputData значение NativeInputCache
```

<a id="sym-798186"></a>

## FDisplayClusterClusterManager::InitializeNetworking

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 927 · function

```
bool FDisplayClusterClusterManager::InitializeNetworking(const UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 927–955

```
930 Записывает в NodeCtrl значение CreateClusterNodeController()
933 Если (!NodeCtrl->Initialize())
935   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Couldn't initialize the networking controller.")
936   Возвращает false
940 Записывает в FailoverCtrl значение CreateFailoverController(NodeCtrl)
943 Если (!FailoverCtrl->Initialize(ConfigData))
945   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Couldn't initialize the failover controller.")
946   Возвращает false
950 Записывает в NetApi значение MakeUnique<FDisplayClusterNetApiFacade>(FailoverCtrl)
952 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Networking internals have been successfully initialized.")
954 Возвращает true
```

<a id="sym-798187"></a>

## FDisplayClusterClusterManager::ReleaseNetworking

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 957 · function

```
void FDisplayClusterClusterManager::ReleaseNetworking()
```

AST · строки 957–966

```
960 Вызывает NodeCtrl->Shutdown()
963 Записывает в NodeCtrl значение MakeShared<FDisplayClusterClusterNodeCtrlDisabled>()
964 Записывает в FailoverCtrl значение MakeShared<FDisplayClusterFailoverNodeCtrlDisabled>(NodeCtrl)
965 Записывает в NetApi значение MakeUnique<FDisplayClusterNetApiFacade>(FailoverCtrl)
```

<a id="sym-798188"></a>

## FDisplayClusterClusterManager::CreateClusterNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 968 · function

```
TSharedRef<IDisplayClusterClusterNodeController> FDisplayClusterClusterManager::CreateClusterNodeController() const
```

AST · строки 968–985

```
971 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster)
973   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Main' node controller...")
974   Возвращает MakeShared<FDisplayClusterClusterNodeCtrlMain>(ClusterNodeId)
976 Иначе
976   Если (CurrentOperationMode == EDisplayClusterOperationMode::Editor)
978     Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Editor' node controller...")
979     Возвращает MakeShared<FDisplayClusterClusterNodeCtrlEditor>()
983 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Disabled' node controller...")
984 Возвращает MakeShared<FDisplayClusterClusterNodeCtrlDisabled>()
```

<a id="sym-798189"></a>

## FDisplayClusterClusterManager::CreateFailoverController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 987 · function

```
TSharedRef<IDisplayClusterFailoverNodeController> FDisplayClusterClusterManager::CreateFailoverController(TSharedRef<IDisplayClusterClusterNodeController> & ClusterCtrl) const
```

AST · строки 987–1004

```
990 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster)
992   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Main' failover controller...")
993   Возвращает MakeShared<FDisplayClusterFailoverNodeCtrlMain>(ClusterCtrl)
995 Иначе
995   Если (CurrentOperationMode == EDisplayClusterOperationMode::Editor)
997     Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Editor' failover controller...")
998     Возвращает MakeShared<FDisplayClusterFailoverNodeCtrlEditor>(ClusterCtrl)
1002 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Instantiating 'Disabled' failover controller...")
1003 Возвращает MakeShared<FDisplayClusterFailoverNodeCtrlDisabled>(ClusterCtrl)
```

<a id="sym-798190"></a>

## FDisplayClusterClusterManager::InitializeClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1006 · function

```
void FDisplayClusterClusterManager::InitializeClusterRole(const FString & NodeId,const UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 1006–1021

```
1008 Вызывает checkSlow(ConfigData)
1010 Объявляет — const bool bIsPrimary = NodeId.Equals(ConfigData->Cluster->PrimaryNode.Id, ESearchCase::IgnoreCase);
1011 Если (bIsPrimary)
1013   Вызывает SetClusterRole(EDisplayClusterNodeRole::Primary)
1014   Завершает вызов без значения
1020 Вызывает SetClusterRole(EDisplayClusterNodeRole::Secondary)
```

<a id="sym-798191"></a>

## FDisplayClusterClusterManager::SetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1023 · function

```
void FDisplayClusterClusterManager::SetPrimaryNode(const FString & NewPrimaryNodeId)
```

AST · строки 1023–1059

```
1025 Вызывает UE_LOGF(LogDisplayClusterCluster, Verbose, "Requested new primary node: '%ls'", *NewPrimaryNodeId)
1028 Объявляет — FScopeLock LockPrimary(&PrimaryNodeIdCS);
1031 Если (PrimaryNodeId.Equals(NewPrimaryNodeId, ESearchCase::IgnoreCase))
1033   Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "'%ls' is primary already", *NewPrimaryNodeId)
1034   Завершает вызов без значения
1039 Объявляет — FScopeLock LockActive(&ActiveClusterNodeIdsCS);
1040 Если (!ActiveClusterNodeIds.Contains(NewPrimaryNodeId))
1042   Вызывает UE_LOGF(LogDisplayClusterCluster, VeryVerbose, "'%ls' was not found in the list of active nodes", *NewPrimaryNodeId)
1043   Завершает вызов без значения
1048 Записывает в PrimaryNodeId значение NewPrimaryNodeId
1050 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "New primary node (P-node): '%ls'", *NewPrimaryNodeId)
1053 Объявляет — const bool bThisNodeIsNowPrimary = NewPrimaryNodeId.Equals(ClusterNodeId, ESearchCase::IgnoreCase);
1054 Если (bThisNodeIsNowPrimary)
1056   Вызывает SetClusterRole(EDisplayClusterNodeRole::Primary)
```

<a id="sym-798192"></a>

## FDisplayClusterClusterManager::SetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1061 · function

```
void FDisplayClusterClusterManager::SetClusterRole(EDisplayClusterNodeRole NewRole)
```

AST · строки 1061–1066

```
1063 Объявляет — FScopeLock Lock(&CurrentNodeRoleCS);
1064 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "New cluster role: '%u'", static_cast<uint8>(NewRole))
1065 Записывает в CurrentNodeRole значение NewRole
```

<a id="sym-798193"></a>

## FDisplayClusterClusterManager::HandleNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1068 · function

```
void FDisplayClusterClusterManager::HandleNodeDrop(const FString & NodeId)
```

AST · строки 1068–1098

```
1072 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
1073 Если (ActiveClusterNodeIds.Remove(NodeId) <= 0)
1076   Завершает вызов без значения
1081 Если (NodeId.Equals(GetNodeId(), ESearchCase::IgnoreCase))
1083   Вызывает FDisplayClusterAppExit::ExitApplication(TEXT("This node has failed. Requesting exit."))
1084   Завершает вызов без значения
1088 Вызывает NodeCtrl->DropClusterNode(NodeId)
1091 Если (!FailoverCtrl->HandleFailure(NodeId))
1093   Вызывает FDisplayClusterAppExit::ExitApplication(TEXT("Failover controller was unable to handle a failure. Requesting exit."))
1097 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverNodeDown().Broadcast(NodeId)
```

<a id="sym-798194"></a>

## FDisplayClusterClusterManager::OnClusterEventJsonHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1100 · function

```
void FDisplayClusterClusterManager::OnClusterEventJsonHandler(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 1100–1121

```
1102 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
1104 Объявляет — decltype(ClusterEventListeners) InvalidListeners;
1106 Перебор — for (auto Listener : ClusterEventListeners)
1108   Если (!Listener.GetObject() || !IsValidChecked(Listener.GetObject()) || Listener.GetObject()->IsUnreachable())
1110     Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Will remove invalid cluster event listener")
1111     Вызывает InvalidListeners.Add(Listener)
1112     Переходит к следующей итерации — continue;
1114   Вызывает Listener->Execute_OnClusterEventJson(Listener.GetObject(), Event)
1117 Перебор — for (auto& InvalidListener : InvalidListeners)
1119   Вызывает ClusterEventListeners.Remove(InvalidListener)
```

<a id="sym-798195"></a>

## FDisplayClusterClusterManager::OnClusterEventBinaryHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1123 · function

```
void FDisplayClusterClusterManager::OnClusterEventBinaryHandler(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 1123–1145

```
1125 Объявляет — FScopeLock Lock(&ClusterEventListenersCS);
1127 Объявляет — decltype(ClusterEventListeners) InvalidListeners;
1129 Перебор — for (auto Listener : ClusterEventListeners)
1131   Если (!Listener.GetObject() || !IsValidChecked(Listener.GetObject()) || Listener.GetObject()->IsUnreachable())
1133     Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "Will remove invalid cluster event listener")
1134     Вызывает InvalidListeners.Add(Listener)
1135     Переходит к следующей итерации — continue;
1138   Вызывает Listener->Execute_OnClusterEventBinary(Listener.GetObject(), Event)
1141 Перебор — for (auto& InvalidListener : InvalidListeners)
1143   Вызывает ClusterEventListeners.Remove(InvalidListener)
```

<a id="sym-798196"></a>

## FDisplayClusterClusterManager::SetInternalSyncObjectsReleaseState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1147 · function

```
void FDisplayClusterClusterManager::SetInternalSyncObjectsReleaseState(bool bRelease)
```

AST · строки 1147–1174

```
1149 Если (bRelease)
1152   Вызывает TimeDataCacheReadySignal->Trigger()
1153   Вызывает CachedEventsDataSignal->Trigger()
1154   Вызывает NativeInputCacheReadySignal->Trigger()
1156   Перебор — for (TPair<EDisplayClusterSyncGroup, FEvent*>& It : ObjectsToSyncCacheReadySignals)
1158     Вызывает It.Value->Trigger()
1161 Иначе
1164   Вызывает TimeDataCacheReadySignal->Reset()
1165   Вызывает CachedEventsDataSignal->Reset()
1166   Вызывает NativeInputCacheReadySignal->Reset()
1169   Перебор — for (TPair<EDisplayClusterSyncGroup, FEvent*>& It : ObjectsToSyncCacheReadySignals)
1171     Вызывает It.Value->Reset()
```

<a id="sym-798197"></a>

## FDisplayClusterClusterManager::OnPrimaryNodeChangedHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1176 · function

```
void FDisplayClusterClusterManager::OnPrimaryNodeChangedHandler(const FString & NewPrimaryId)
```

Передаёт управление SetPrimaryNode с аргументами NewPrimaryId. Сам вызов записан как отдельная инструкция.

AST · строки 1176–1179

```
1178 Вызывает SetPrimaryNode(NewPrimaryId)
```

<a id="sym-798198"></a>

## FDisplayClusterClusterManager::OnClusterNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1181 · function

```
void FDisplayClusterClusterManager::OnClusterNodeFailed(const FString & FailedNodeId)
```

AST · строки 1181–1188

```
1185 Объявляет — FScopeLock Lock(&ActiveClusterNodeIdsCS);
1186 Вызывает ActiveClusterNodeIds.Remove(FailedNodeId)
```

<a id="sym-798199"></a>

## FDisplayClusterClusterManager::AdvanceFrameOnCustomStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1190 · function

```
void FDisplayClusterClusterManager::AdvanceFrameOnCustomStates()
```

AST · строки 1190–1198

```
1192 Объявляет — FScopeLock Lock(&CustomStatesCS);
1194 Перебор — for (const TPair<FName, TSharedPtr<IDisplayClusterCustomState>>& CustomState : CustomStates)
1196   Вызывает CustomState.Value->AdvanceFrame()
```

<a id="sym-798200"></a>

## FDisplayClusterClusterManager::GenerateLocalStatesPropagationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1200 · function

```
void FDisplayClusterClusterManager::GenerateLocalStatesPropagationData(TArray<uint8> & OutLocalStatesData)
```

AST · строки 1200–1226

```
1202 Объявляет — FScopeLock Lock(&CustomStatesCS);
1204 Вызывает OutLocalStatesData.Reset()
1205 Объявляет — FMemoryWriter DataWriter(OutLocalStatesData);
1209 Объявляет — int32 StatesNum = CustomStates.Num();
1210 Операция — DataWriter << StatesNum
1215 Перебор — for (TPair<FName, TSharedPtr<IDisplayClusterCustomState>>& CustomState : CustomStates)
1218   Вызывает CustomState.Value->Lock()
1219   Объявляет — UE::nDisplay::Cluster::Private::FCustomStateRequestBlob StateBlob(CustomState.Value);
1220   Вызывает CustomState.Value->Unlock()
1223   Вызывает StateBlob.Serialize(DataWriter)
```

<a id="sym-798201"></a>

## FDisplayClusterClusterManager::ProcessClusterStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.cpp, строка 1228 · function

```
void FDisplayClusterClusterManager::ProcessClusterStatesData(const TArray<uint8> & ClusterStatesData)
```

AST · строки 1228–1290

```
1231 Если (ClusterStatesData.Num() <= 0)
1233   Завершает вызов без значения
1236 Объявляет — FMemoryReader DataReader(ClusterStatesData);
1239 Объявляет — int32 StatesNum = 0;
1240 Операция — DataReader << StatesNum
1241 Если (StatesNum <= 0)
1243   Вызывает checkSlow(StatesNum == 0)
1244   Завершает вызов без значения
1248 Объявляет — TArray<FClusterStateBlob> ClusterStatesDataMap;
1249 Вызывает ClusterStatesDataMap.Reserve(StatesNum)
1252 Цикл — for (int32 StateIdx = 0; StateIdx < StatesNum; ++StateIdx)
1254   Объявляет — FClusterStateBlob StateBlob;
1255   Вызывает StateBlob.Serialize(DataReader)
1256   Вызывает ClusterStatesDataMap.Add(MoveTemp(StateBlob))
1261 Объявляет — FScopeLock Lock(&CustomStatesCS);
1264 Перебор — for (FClusterStateBlob& ClusterState : ClusterStatesDataMap)
1267   Если (TSharedPtr<IDisplayClusterCustomState>* FoundState = CustomStates.Find(ClusterState.StateName))
1270     Объявляет — TMap<FName, TArray<uint8>> CompatibleStates;
1273     Объявляет — const FName LocalStateType = (*FoundState)->GetType();
1276     Перебор — for (TPair<FName, TPair<FName, TArray<uint8>>>& NodeState : ClusterState.NodeStates)
1279       Если (LocalStateType == NodeState.Value.Key)
1281         Вызывает CompatibleStates.Emplace(NodeState.Key, MoveTemp(NodeState.Value.Value))
1286     Вызывает (*FoundState)->Update(CompatibleStates)
```

<a id="sym-798202"></a>

## FDisplayClusterClusterManager::FDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 27 · prototype

```
FDisplayClusterClusterManager::FDisplayClusterClusterManager()
```

[Разбор связанной реализации](symbols-0799.md#sym-798126)

<a id="sym-798203"></a>

## FDisplayClusterClusterManager::~FDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 28 · prototype

```
FDisplayClusterClusterManager::~FDisplayClusterClusterManager()
```

[Разбор связанной реализации](symbols-0799.md#sym-798127)

<a id="sym-798204"></a>

## FDisplayClusterClusterManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 33 · prototype

```
bool FDisplayClusterClusterManager::Init(EDisplayClusterOperationMode OperationMode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798128)

Комментарий исходника

```
~ Begin IPDisplayClusterManager
```

<a id="sym-798205"></a>

## FDisplayClusterClusterManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 34 · prototype

```
void FDisplayClusterClusterManager::Release()
```

[Разбор связанной реализации](symbols-0799.md#sym-798129)

<a id="sym-798206"></a>

## FDisplayClusterClusterManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 35 · prototype

```
bool FDisplayClusterClusterManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & NodeID)
```

[Разбор связанной реализации](symbols-0799.md#sym-798130)

<a id="sym-798207"></a>

## FDisplayClusterClusterManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 36 · prototype

```
void FDisplayClusterClusterManager::EndSession()
```

[Разбор связанной реализации](symbols-0799.md#sym-798131)

<a id="sym-798208"></a>

## FDisplayClusterClusterManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 37 · prototype

```
void FDisplayClusterClusterManager::EndScene()
```

[Разбор связанной реализации](symbols-0799.md#sym-798132)

<a id="sym-798209"></a>

## FDisplayClusterClusterManager::StartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 38 · prototype

```
void FDisplayClusterClusterManager::StartFrame(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798133)

<a id="sym-798210"></a>

## FDisplayClusterClusterManager::EndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 39 · prototype

```
void FDisplayClusterClusterManager::EndFrame(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798134)

<a id="sym-798211"></a>

## FDisplayClusterClusterManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 40 · prototype

```
void FDisplayClusterClusterManager::PreTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798135)

<a id="sym-798212"></a>

## FDisplayClusterClusterManager::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 41 · prototype

```
void FDisplayClusterClusterManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798136)

<a id="sym-798213"></a>

## FDisplayClusterClusterManager::PostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 42 · prototype

```
void FDisplayClusterClusterManager::PostTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798137)

<a id="sym-798214"></a>

## FDisplayClusterClusterManager::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 48 · prototype

```
bool FDisplayClusterClusterManager::IsPrimary() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798138)

Комментарий исходника

```
~ Begin IDisplayClusterClusterManager
```

<a id="sym-798215"></a>

## FDisplayClusterClusterManager::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 49 · prototype

```
bool FDisplayClusterClusterManager::IsSecondary() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798139)

<a id="sym-798216"></a>

## FDisplayClusterClusterManager::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 50 · prototype

```
bool FDisplayClusterClusterManager::IsBackup() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798140)

<a id="sym-798217"></a>

## FDisplayClusterClusterManager::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 51 · prototype

```
EDisplayClusterNodeRole FDisplayClusterClusterManager::GetClusterRole() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798142)

<a id="sym-798218"></a>

## FDisplayClusterClusterManager::HasClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 52 · prototype

```
bool FDisplayClusterClusterManager::HasClusterRole(EDisplayClusterNodeRole Role) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798141)

<a id="sym-798219"></a>

## FDisplayClusterClusterManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 54 · prototype

```
FString FDisplayClusterClusterManager::GetPrimaryNodeId() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798143)

<a id="sym-798220"></a>

## FDisplayClusterClusterManager::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 56 · prototype

```
FString FDisplayClusterClusterManager::GetNodeId() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798144)

<a id="sym-798221"></a>

## FDisplayClusterClusterManager::GetNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 57 · prototype

```
uint32 FDisplayClusterClusterManager::GetNodesAmount() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798145)

<a id="sym-798222"></a>

## FDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 58 · prototype

```
void FDisplayClusterClusterManager::GetNodeIds(TArray<FString> & OutNodeIds) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798146)

<a id="sym-798223"></a>

## FDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 59 · prototype

```
void FDisplayClusterClusterManager::GetNodeIds(TSet<FString> & OutNodeIds) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798147)

<a id="sym-798224"></a>

## FDisplayClusterClusterManager::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 61 · prototype

```
bool FDisplayClusterClusterManager::DropClusterNode(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798148)

<a id="sym-798225"></a>

## FDisplayClusterClusterManager::RegisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 63 · prototype

```
void FDisplayClusterClusterManager::RegisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj,EDisplayClusterSyncGroup SyncGroup)
```

[Разбор связанной реализации](symbols-0799.md#sym-798149)

<a id="sym-798226"></a>

## FDisplayClusterClusterManager::UnregisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 64 · prototype

```
void FDisplayClusterClusterManager::UnregisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj)
```

[Разбор связанной реализации](symbols-0799.md#sym-798150)

<a id="sym-798227"></a>

## FDisplayClusterClusterManager::RegisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 66 · prototype

```
bool FDisplayClusterClusterManager::RegisterCustomState(const FName & UniqueStateName,TSharedPtr<IDisplayClusterCustomState> & StateVariable)
```

[Разбор связанной реализации](symbols-0799.md#sym-798151)

<a id="sym-798228"></a>

## FDisplayClusterClusterManager::UnregisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 67 · prototype

```
bool FDisplayClusterClusterManager::UnregisterCustomState(const FName & UniqueStateName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798152)

<a id="sym-798229"></a>

## FDisplayClusterClusterManager::GetRegisteredCustomStateNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 68 · prototype

```
TSet<FName> FDisplayClusterClusterManager::GetRegisteredCustomStateNames() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798153)

<a id="sym-798230"></a>

## FDisplayClusterClusterManager::IsCustomStateRegistered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 69 · prototype

```
bool FDisplayClusterClusterManager::IsCustomStateRegistered(const FName & UniqueStateName) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798154)

<a id="sym-798231"></a>

## FDisplayClusterClusterManager::CreateGenericBarriersClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 71 · prototype

```
TSharedRef<IDisplayClusterGenericBarriersClient> FDisplayClusterClusterManager::CreateGenericBarriersClient()
```

[Разбор связанной реализации](symbols-0799.md#sym-798155)

<a id="sym-798232"></a>

## FDisplayClusterClusterManager::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 73 · prototype

```
void FDisplayClusterClusterManager::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener>)
```

[Разбор связанной реализации](symbols-0799.md#sym-798156)

<a id="sym-798233"></a>

## FDisplayClusterClusterManager::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 74 · prototype

```
void FDisplayClusterClusterManager::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener>)
```

[Разбор связанной реализации](symbols-0799.md#sym-798157)

<a id="sym-798234"></a>

## FDisplayClusterClusterManager::AddClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 76 · prototype

```
void FDisplayClusterClusterManager::AddClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

[Разбор связанной реализации](symbols-0799.md#sym-798158)

<a id="sym-798235"></a>

## FDisplayClusterClusterManager::RemoveClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 77 · prototype

```
void FDisplayClusterClusterManager::RemoveClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

[Разбор связанной реализации](symbols-0799.md#sym-798159)

<a id="sym-798236"></a>

## FDisplayClusterClusterManager::AddClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 79 · prototype

```
void FDisplayClusterClusterManager::AddClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

[Разбор связанной реализации](symbols-0799.md#sym-798160)

<a id="sym-798237"></a>

## FDisplayClusterClusterManager::RemoveClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 80 · prototype

```
void FDisplayClusterClusterManager::RemoveClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

[Разбор связанной реализации](symbols-0799.md#sym-798161)

<a id="sym-798238"></a>

## FDisplayClusterClusterManager::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 82 · prototype

```
void FDisplayClusterClusterManager::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0799.md#sym-798162)

<a id="sym-798239"></a>

## FDisplayClusterClusterManager::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 83 · prototype

```
void FDisplayClusterClusterManager::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0799.md#sym-798163)

<a id="sym-798240"></a>

## FDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 85 · prototype

```
void FDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0799.md#sym-798164)

<a id="sym-798241"></a>

## FDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 86 · prototype

```
void FDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0799.md#sym-798165)

<a id="sym-798242"></a>

## FDisplayClusterClusterManager::GetNetApi

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 93 · prototype

```
FDisplayClusterNetApiFacade & FDisplayClusterClusterManager::GetNetApi()
```

[Разбор связанной реализации](symbols-0799.md#sym-798166)

<a id="sym-798243"></a>

## FDisplayClusterClusterManager::GetNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 94 · prototype

```
TSharedRef<IDisplayClusterClusterNodeController> FDisplayClusterClusterManager::GetNodeController()
```

[Разбор связанной реализации](symbols-0799.md#sym-798167)

<a id="sym-798244"></a>

## FDisplayClusterClusterManager::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 95 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterClusterManager::GetDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798168)

<a id="sym-798245"></a>

## FDisplayClusterClusterManager::GetNodeService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 96 · prototype

```
TWeakPtr<FDisplayClusterService> FDisplayClusterClusterManager::GetNodeService(const FName & ServiceName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798169)

<a id="sym-798246"></a>

## FDisplayClusterClusterManager::DropNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 98 · prototype

```
bool FDisplayClusterClusterManager::DropNode(const FString & NodeId,ENodeDropReason DropReason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 349](symbols-0799.md#sym-798148)

<a id="sym-798247"></a>

## FDisplayClusterClusterManager::SyncTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 101 · prototype

```
void FDisplayClusterClusterManager::SyncTimeData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798172)

Комментарий исходника

```
Sync time data
```

<a id="sym-798248"></a>

## FDisplayClusterClusterManager::CacheTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 102 · prototype

```
void FDisplayClusterClusterManager::CacheTimeData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798171)

<a id="sym-798249"></a>

## FDisplayClusterClusterManager::ExportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 103 · prototype

```
void FDisplayClusterClusterManager::ExportTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798173)

<a id="sym-798250"></a>

## FDisplayClusterClusterManager::ImportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 104 · prototype

```
void FDisplayClusterClusterManager::ImportTimeData(const double & InDeltaTime,const double & InGameTime,const TOptional<FQualifiedFrameTime> & InFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798174)

<a id="sym-798251"></a>

## FDisplayClusterClusterManager::SyncStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 107 · prototype

```
void FDisplayClusterClusterManager::SyncStates()
```

[Разбор связанной реализации](symbols-0799.md#sym-798175)

Комментарий исходника

```
Sync states
```

<a id="sym-798252"></a>

## FDisplayClusterClusterManager::SyncObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 110 · prototype

```
void FDisplayClusterClusterManager::SyncObjects(EDisplayClusterSyncGroup SyncGroup)
```

[Разбор связанной реализации](symbols-0799.md#sym-798176)

Комментарий исходника

```
Sync objects
```

<a id="sym-798253"></a>

## FDisplayClusterClusterManager::CacheObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 111 · prototype

```
void FDisplayClusterClusterManager::CacheObjects(EDisplayClusterSyncGroup SyncGroup)
```

[Разбор связанной реализации](symbols-0799.md#sym-798177)

<a id="sym-798254"></a>

## FDisplayClusterClusterManager::ExportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 112 · prototype

```
void FDisplayClusterClusterManager::ExportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798178)

<a id="sym-798255"></a>

## FDisplayClusterClusterManager::ImportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 113 · prototype

```
void FDisplayClusterClusterManager::ImportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,const TMap<FString,TArray<uint8>> & InObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798179)

<a id="sym-798256"></a>

## FDisplayClusterClusterManager::SyncEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 116 · prototype

```
void FDisplayClusterClusterManager::SyncEvents()
```

[Разбор связанной реализации](symbols-0799.md#sym-798180)

Комментарий исходника

```
Sync cluster events
```

<a id="sym-798257"></a>

## FDisplayClusterClusterManager::CacheEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 117 · prototype

```
void FDisplayClusterClusterManager::CacheEvents()
```

[Разбор связанной реализации](symbols-0799.md#sym-798181)

<a id="sym-798258"></a>

## FDisplayClusterClusterManager::ExportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 118 · prototype

```
void FDisplayClusterClusterManager::ExportEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798182)

<a id="sym-798259"></a>

## FDisplayClusterClusterManager::ImportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 119 · prototype

```
void FDisplayClusterClusterManager::ImportEventsData(const TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & InJsonEvents,const TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & InBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798183)

<a id="sym-798260"></a>

## FDisplayClusterClusterManager::ExportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 122 · prototype

```
void FDisplayClusterClusterManager::ExportNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798185)

Комментарий исходника

```
Sync native input
```

<a id="sym-798261"></a>

## FDisplayClusterClusterManager::ImportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 123 · prototype

```
void FDisplayClusterClusterManager::ImportNativeInputData(TMap<FString,TArray<uint8>> & InNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798184)

<a id="sym-798262"></a>

## FDisplayClusterClusterManager::InitializeNetworking

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 130 · prototype

```
bool FDisplayClusterClusterManager::InitializeNetworking(const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798186)

Комментарий исходника

```
Performs initialization of networking subsystems
```

<a id="sym-798263"></a>

## FDisplayClusterClusterManager::ReleaseNetworking

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 133 · prototype

```
void FDisplayClusterClusterManager::ReleaseNetworking()
```

[Разбор связанной реализации](symbols-0799.md#sym-798187)

Комментарий исходника

```
Release networking subsystems
```

<a id="sym-798264"></a>

## FDisplayClusterClusterManager::CreateClusterNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 136 · prototype

```
TSharedRef<IDisplayClusterClusterNodeController> FDisplayClusterClusterManager::CreateClusterNodeController() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798188)

Комментарий исходника

```
Factory method to instantiate a networking controller
```

<a id="sym-798265"></a>

## FDisplayClusterClusterManager::CreateFailoverController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 139 · prototype

```
TSharedRef<IDisplayClusterFailoverNodeController> FDisplayClusterClusterManager::CreateFailoverController(TSharedRef<IDisplayClusterClusterNodeController> & ClusterCtrl) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798189)

Комментарий исходника

```
Factory method to instantiate a failover controller
```

<a id="sym-798266"></a>

## FDisplayClusterClusterManager::SetInternalSyncObjectsReleaseState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 142 · prototype

```
void FDisplayClusterClusterManager::SetInternalSyncObjectsReleaseState(bool bRelease)
```

[Разбор связанной реализации](symbols-0799.md#sym-798196)

Комментарий исходника

```
Auxiliary method for group set/reset of internal signals
```

<a id="sym-798267"></a>

## FDisplayClusterClusterManager::InitializeClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 145 · prototype

```
void FDisplayClusterClusterManager::InitializeClusterRole(const FString & NodeId,const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798190)

Комментарий исходника

```
Determines cluster role on session start.
```

<a id="sym-798268"></a>

## FDisplayClusterClusterManager::SetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 148 · prototype

```
void FDisplayClusterClusterManager::SetPrimaryNode(const FString & NewPrimaryNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798191)

Комментарий исходника

```
Changes current primary node ID. It doesn't do any actual role transition, just the ID variable.
```

<a id="sym-798269"></a>

## FDisplayClusterClusterManager::SetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 151 · prototype

```
void FDisplayClusterClusterManager::SetClusterRole(EDisplayClusterNodeRole NewRole)
```

[Разбор связанной реализации](symbols-0799.md#sym-798192)

Комментарий исходника

```
Changes current node role.
```

<a id="sym-798270"></a>

## FDisplayClusterClusterManager::HandleNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 154 · prototype

```
void FDisplayClusterClusterManager::HandleNodeDrop(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798193)

Комментарий исходника

```
Performs node drop internal cleaning.
```

<a id="sym-798271"></a>

## FDisplayClusterClusterManager::OnClusterEventJsonHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 159 · prototype

```
void FDisplayClusterClusterManager::OnClusterEventJsonHandler(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798194)

Комментарий исходника

```
JSON cluster event handler
```

<a id="sym-798272"></a>

## FDisplayClusterClusterManager::OnClusterEventBinaryHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 162 · prototype

```
void FDisplayClusterClusterManager::OnClusterEventBinaryHandler(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798195)

Комментарий исходника

```
Binary cluster event handler
```

<a id="sym-798273"></a>

## FDisplayClusterClusterManager::OnPrimaryNodeChangedHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 165 · prototype

```
void FDisplayClusterClusterManager::OnPrimaryNodeChangedHandler(const FString & NewPrimaryId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798197)

Комментарий исходника

```
Handles primary node change events
```

<a id="sym-798274"></a>

## FDisplayClusterClusterManager::OnClusterNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 168 · prototype

```
void FDisplayClusterClusterManager::OnClusterNodeFailed(const FString & FailedNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798198)

Комментарий исходника

```
Handles node failure events
```

<a id="sym-798275"></a>

## FDisplayClusterClusterManager::AdvanceFrameOnCustomStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 175 · prototype

```
void FDisplayClusterClusterManager::AdvanceFrameOnCustomStates()
```

[Разбор связанной реализации](symbols-0799.md#sym-798199)

Комментарий исходника

```
Updates frame bound data on the state instances
```

<a id="sym-798276"></a>

## FDisplayClusterClusterManager::GenerateLocalStatesPropagationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 182 · prototype

```
void FDisplayClusterClusterManager::GenerateLocalStatesPropagationData(TArray<uint8> & OutLocalStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798200)

Комментарий исходника

```
Serializes local cluster states before propagation

@param OutLocalStatesData - [out] Serialized state of all local state instanfces
```

<a id="sym-798277"></a>

## FDisplayClusterClusterManager::ProcessClusterStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterClusterManager.h, строка 189 · prototype

```
void FDisplayClusterClusterManager::ProcessClusterStatesData(const TArray<uint8> & ClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798201)

Комментарий исходника

```
Deserializes response data, and propagate the updates among local state instances

@param ClusterStatesData - Serialized state of all states from every node
```

<a id="sym-798278"></a>

## FDisplayClusterGenericBarrierAPI::FDisplayClusterGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 20 · function

```
FDisplayClusterGenericBarrierAPI::FDisplayClusterGenericBarrierAPI()
```

AST с фрагментами · строки 20–24

```
22 Записывает в ClientSetId значение GDisplayCluster->GetPrivateClusterMgr()->GetNodeController()->InitializeGeneralPurposeBarrierClients()
23 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Log, "GP barrier client '%d' instantiated", ClientSetId)
```

<a id="sym-798279"></a>

## FDisplayClusterGenericBarrierAPI::~FDisplayClusterGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 26 · function

```
FDisplayClusterGenericBarrierAPI::~FDisplayClusterGenericBarrierAPI()
```

AST с фрагментами · строки 26–33

```
28 Если (IDisplayCluster::IsAvailable())
30   Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeController()->ReleaseGeneralPurposeBarrierClients(ClientSetId)
31   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Log, "GP barrier client '%d' released", ClientSetId)
```

<a id="sym-798280"></a>

## FDisplayClusterGenericBarrierAPI::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 35 · function

```
bool FDisplayClusterGenericBarrierAPI::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout)
```

AST · строки 35–57

```
37 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
40 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
43 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
44 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, CtrlResult);
46 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::CreatedSuccessfully || CtrlResult == EBarrierCtrlResult::AlreadyExists);
47 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
48 Объявляет — const bool bSucceeded = bCtrlOk && bCommOk;
50 Если (bSucceeded)
53   Вызывает ConfigureBarrierSyncDelegate(BarrierId, true)
56 Возвращает bSucceeded
```

<a id="sym-798281"></a>

## FDisplayClusterGenericBarrierAPI::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 59 · function

```
bool FDisplayClusterGenericBarrierAPI::WaitUntilBarrierIsCreated(const FString & BarrierId)
```

AST · строки 59–75

```
61 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
64 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
67 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
68 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->WaitUntilBarrierIsCreated(BarrierId, CtrlResult);
70 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::AlreadyExists);
71 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
72 Объявляет — const bool bSucceeded = bCtrlOk && bCommOk;
74 Возвращает bSucceeded
```

<a id="sym-798282"></a>

## FDisplayClusterGenericBarrierAPI::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 77 · function

```
bool FDisplayClusterGenericBarrierAPI::IsBarrierAvailable(const FString & BarrierId)
```

AST · строки 77–93

```
79 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
82 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
85 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
86 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->IsBarrierAvailable(BarrierId, CtrlResult);
88 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::AlreadyExists);
89 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
90 Объявляет — const bool bBarrierAvailable = bCtrlOk && bCommOk;
92 Возвращает bBarrierAvailable
```

<a id="sym-798283"></a>

## FDisplayClusterGenericBarrierAPI::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 95 · function

```
bool FDisplayClusterGenericBarrierAPI::ReleaseBarrier(const FString & BarrierId)
```

AST · строки 95–114

```
97 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
100 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
103 Вызывает ConfigureBarrierSyncDelegate(BarrierId, false)
106 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
107 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->ReleaseBarrier(BarrierId, CtrlResult);
109 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::ReleasedSuccessfully);
110 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
111 Объявляет — const bool bBarrierReleased = bCtrlOk && bCommOk;
113 Возвращает bBarrierReleased
```

<a id="sym-798284"></a>

## FDisplayClusterGenericBarrierAPI::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 116 · function

```
bool FDisplayClusterGenericBarrierAPI::Synchronize(const FString & BarrierId,const FString & CallerId)
```

AST · строки 116–132

```
118 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
121 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
124 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
125 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->SyncOnBarrier(BarrierId, CallerId, CtrlResult);
127 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::SynchronizedSuccessfully);
128 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
129 Объявляет — const bool bSynchronized = bCtrlOk && bCommOk;
131 Возвращает bSynchronized
```

<a id="sym-798285"></a>

## FDisplayClusterGenericBarrierAPI::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 134 · function

```
bool FDisplayClusterGenericBarrierAPI::Synchronize(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData)
```

AST · строки 134–150

```
136 Операция — using EBarrierCtrlResult = IDisplayClusterProtocolGenericBarrier::EBarrierControlResult;
139 Записывает в FDisplayClusterCtrlContext::Get().GPBClientId значение ClientSetId
142 Объявляет — EBarrierCtrlResult CtrlResult = EBarrierCtrlResult::UnknownError;
143 Объявляет — const EDisplayClusterCommResult CommResult = GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetGenericBarrierAPI()->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, CtrlResult);
145 Объявляет — const bool bCtrlOk = (CtrlResult == EBarrierCtrlResult::SynchronizedSuccessfully);
146 Объявляет — const bool bCommOk = (CommResult == EDisplayClusterCommResult::Ok);
147 Объявляет — const bool bSynchronized = bCtrlOk && bCommOk;
149 Возвращает bSynchronized
```

<a id="sym-798286"></a>

## FDisplayClusterGenericBarrierAPI::GetBarrierSyncDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 152 · function

```
IDisplayClusterGenericBarriersClient::FOnGenericBarrierSynchronizationDelegate * FDisplayClusterGenericBarrierAPI::GetBarrierSyncDelegate(const FString & BarrierId)
```

AST · строки 152–156

```
154 Объявляет — FBarrierCallbacksHolder* BarrierCallbacksHolder = BarrierCallbacksMap.Find(BarrierId);
155 Возвращает BarrierCallbacksHolder ? &BarrierCallbacksHolder->OnGenericBarrierSynchronizationDelegate : nullptr
```

<a id="sym-798287"></a>

## FDisplayClusterGenericBarrierAPI::GetBarrierTimeoutDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 158 · function

```
IDisplayClusterGenericBarriersClient::FOnGenericBarrierTimeoutDelegate * FDisplayClusterGenericBarrierAPI::GetBarrierTimeoutDelegate(const FString & BarrierId)
```

AST · строки 158–162

```
160 Объявляет — FBarrierCallbacksHolder* BarrierCallbacksHolder = BarrierCallbacksMap.Find(BarrierId);
161 Возвращает BarrierCallbacksHolder ? &BarrierCallbacksHolder->OnGenericBarrierTimeoutDelegate : nullptr
```

<a id="sym-798288"></a>

## FDisplayClusterGenericBarrierAPI::GetGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 164 · function

```
TSharedPtr<FDisplayClusterGenericBarrierService> FDisplayClusterGenericBarrierAPI::GetGenericBarrierService() const
```

AST · строки 164–168

```
166 Объявляет — TSharedPtr<FDisplayClusterService> Service = GDisplayCluster->GetPrivateClusterMgr()->GetNodeService(UE::nDisplay::Network::Configuration::GenericBarrierServerName).Pin();
167 Возвращает StaticCastSharedPtr<FDisplayClusterGenericBarrierService>(Service)
```

<a id="sym-798289"></a>

## FDisplayClusterGenericBarrierAPI::ConfigureBarrierSyncDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 170 · function

```
bool FDisplayClusterGenericBarrierAPI::ConfigureBarrierSyncDelegate(const FString & BarrierId,bool bSetup)
```

AST · строки 170–208

```
175 Если (GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster)
177   Если (TSharedPtr<FDisplayClusterGenericBarrierService> GBService = GetGenericBarrierService())
179     Если (TSharedPtr<IDisplayClusterBarrier> Barrier = GBService->GetBarrier(BarrierId))
182       Если (bSetup)
184         Если (!BarrierCallbacksMap.Contains(BarrierId))
186           Вызывает BarrierCallbacksMap.Emplace(BarrierId)
187           Вызывает Barrier->GetPreSyncEndDelegate().BindRaw(this, &FDisplayClusterGenericBarrierAPI::OnBarrierSync)
188           Вызывает Barrier->OnBarrierTimeout().AddRaw(this, &FDisplayClusterGenericBarrierAPI::OnBarrierTimeout)
192       Иначе
195         Вызывает Barrier->GetPreSyncEndDelegate().Unbind()
196         Вызывает Barrier->OnBarrierTimeout().RemoveAll(this)
199         Вызывает BarrierCallbacksMap.Remove(BarrierId)
202       Возвращает true
207 Возвращает false
```

<a id="sym-798290"></a>

## FDisplayClusterGenericBarrierAPI::OnBarrierSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 210 · function

```
void FDisplayClusterGenericBarrierAPI::OnBarrierSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

AST · строки 210–245

```
213 Объявляет — const bool bIsPrimary = GDisplayCluster->GetPrivateClusterMgr()->IsPrimary();
214 Если (!bIsPrimary)
216   Завершает вызов без значения
220 Объявляет — FBarrierCallbacksHolder* const BarrierCallbacks = BarrierCallbacksMap.Find(SyncData.BarrierId);
221 Если (!BarrierCallbacks || !BarrierCallbacks->OnGenericBarrierSynchronizationDelegate.IsBound())
223   Завершает вызов без значения
227 Объявляет — TSharedPtr<FDisplayClusterGenericBarrierService> GBService = GetGenericBarrierService();
228 Вызывает checkSlow(GBService)
229 Если (!GBService)
231   Завершает вызов без значения
235 Объявляет — const TSharedPtr<const FDisplayClusterGenericBarrierService::FBarrierInfo> BarrierInfo = GBService->GetBarrierInfo(SyncData.BarrierId);
236 Вызывает checkSlow(BarrierInfo.IsValid())
237 Если (!BarrierInfo.IsValid())
239   Завершает вызов без значения
243 Объявляет — FGenericBarrierSynchronizationDelegateData CallbackData{ SyncData.BarrierId, BarrierInfo->ThreadToNodeMapping, SyncData.RequestData, SyncData.ResponseData };
244 Вызывает BarrierCallbacks->OnGenericBarrierSynchronizationDelegate.Execute(CallbackData)
```

<a id="sym-798291"></a>

## FDisplayClusterGenericBarrierAPI::OnBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.cpp, строка 247 · function

```
void FDisplayClusterGenericBarrierAPI::OnBarrierTimeout(const FString & BarrierId,const TSet<FString> & NodesTimedOut)
```

AST · строки 247–265

```
250 Объявляет — const bool bIsPrimary = GDisplayCluster->GetPrivateClusterMgr()->IsPrimary();
251 Если (!bIsPrimary)
253   Завершает вызов без значения
257 Объявляет — FBarrierCallbacksHolder* const BarrierCallbacks = BarrierCallbacksMap.Find(BarrierId);
258 Если (!BarrierCallbacks)
260   Завершает вызов без значения
264 Вызывает BarrierCallbacks->OnGenericBarrierTimeoutDelegate.ExecuteIfBound(NodesTimedOut)
```

<a id="sym-798292"></a>

## FDisplayClusterGenericBarrierAPI::FDisplayClusterGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 19 · prototype

```
FDisplayClusterGenericBarrierAPI::FDisplayClusterGenericBarrierAPI()
```

[Разбор связанной реализации](symbols-0799.md#sym-798278)

<a id="sym-798293"></a>

## FDisplayClusterGenericBarrierAPI::~FDisplayClusterGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 20 · prototype

```
FDisplayClusterGenericBarrierAPI::~FDisplayClusterGenericBarrierAPI()
```

[Разбор связанной реализации](symbols-0799.md#sym-798279)

<a id="sym-798294"></a>

## FDisplayClusterGenericBarrierAPI::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 25 · prototype

```
bool FDisplayClusterGenericBarrierAPI::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout)
```

[Разбор связанной реализации](symbols-0799.md#sym-798280)

Комментарий исходника

```
~ Begin IDisplayClusterGenericBarriersClient
```

<a id="sym-798295"></a>

## FDisplayClusterGenericBarrierAPI::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 26 · prototype

```
bool FDisplayClusterGenericBarrierAPI::WaitUntilBarrierIsCreated(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798281)

<a id="sym-798296"></a>

## FDisplayClusterGenericBarrierAPI::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 27 · prototype

```
bool FDisplayClusterGenericBarrierAPI::IsBarrierAvailable(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798282)

<a id="sym-798297"></a>

## FDisplayClusterGenericBarrierAPI::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 28 · prototype

```
bool FDisplayClusterGenericBarrierAPI::ReleaseBarrier(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798283)

<a id="sym-798298"></a>

## FDisplayClusterGenericBarrierAPI::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 29 · prototype

```
bool FDisplayClusterGenericBarrierAPI::Synchronize(const FString & BarrierId,const FString & CallerId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798284)

<a id="sym-798299"></a>

## FDisplayClusterGenericBarrierAPI::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 30 · prototype

```
bool FDisplayClusterGenericBarrierAPI::Synchronize(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798285)

<a id="sym-798300"></a>

## FDisplayClusterGenericBarrierAPI::GetBarrierSyncDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 31 · prototype

```
FOnGenericBarrierSynchronizationDelegate * FDisplayClusterGenericBarrierAPI::GetBarrierSyncDelegate(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798286)

<a id="sym-798301"></a>

## FDisplayClusterGenericBarrierAPI::GetBarrierTimeoutDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 32 · prototype

```
FOnGenericBarrierTimeoutDelegate * FDisplayClusterGenericBarrierAPI::GetBarrierTimeoutDelegate(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798287)

<a id="sym-798302"></a>

## FDisplayClusterGenericBarrierAPI::GetGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 38 · prototype

```
TSharedPtr<FDisplayClusterGenericBarrierService> FDisplayClusterGenericBarrierAPI::GetGenericBarrierService() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798288)

Комментарий исходника

```
Provides access to the GB service
```

<a id="sym-798303"></a>

## FDisplayClusterGenericBarrierAPI::ConfigureBarrierSyncDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 41 · prototype

```
bool FDisplayClusterGenericBarrierAPI::ConfigureBarrierSyncDelegate(const FString & BarrierId,bool bSetup)
```

[Разбор связанной реализации](symbols-0799.md#sym-798289)

Комментарий исходника

```
Setup/release sync delegate for a specific barrier
```

<a id="sym-798304"></a>

## FDisplayClusterGenericBarrierAPI::OnBarrierSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 44 · prototype

```
void FDisplayClusterGenericBarrierAPI::OnBarrierSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798290)

Комментарий исходника

```
Callback on barrier sync phase end
```

<a id="sym-798305"></a>

## FDisplayClusterGenericBarrierAPI::OnBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterGenericBarrierAPI.h, строка 47 · prototype

```
void FDisplayClusterGenericBarrierAPI::OnBarrierTimeout(const FString & BarrierId,const TSet<FString> & NodesTimedOut)
```

[Разбор связанной реализации](symbols-0799.md#sym-798291)

Комментарий исходника

```
Callback on barrier timeout
```

<a id="sym-798306"></a>

## FDisplayClusterNetDriverHelper::GetNumberOfClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 12 · function

```
int32 FDisplayClusterNetDriverHelper::GetNumberOfClusterNodes() const
```

AST · строки 12–37

```
14 Если (GDisplayCluster == nullptr)
16   Возвращает 0
19 Объявляет — IDisplayClusterConfigManager* DisplayClusterConfigManager = GDisplayCluster->GetConfigMgr();
20 Если (DisplayClusterConfigManager == nullptr)
22   Возвращает 0
25 Объявляет — UDisplayClusterConfigurationData* DisplayClusterConfigurationData = DisplayClusterConfigManager->GetConfig();
26 Если (DisplayClusterConfigurationData == nullptr)
28   Возвращает 0
31 Если (!IsValid(DisplayClusterConfigurationData->Cluster))
33   Возвращает 0
36 Возвращает DisplayClusterConfigurationData->Cluster->Nodes.Num()
```

<a id="sym-798307"></a>

## FDisplayClusterNetDriverHelper::GetPrimaryNodeAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 39 · function

```
FString FDisplayClusterNetDriverHelper::GetPrimaryNodeAddress()
```

AST · строки 39–70

```
41 Объявляет — FString NoAddress;
43 Если (GDisplayCluster == nullptr)
45   Возвращает NoAddress
48 Объявляет — IDisplayClusterConfigManager* DisplayClusterConfigManager = GDisplayCluster->GetConfigMgr();
50 Если (DisplayClusterConfigManager == nullptr)
52   Возвращает NoAddress
55 Объявляет — UDisplayClusterConfigurationData* DisplayClusterConfigurationData = DisplayClusterConfigManager->GetConfig();
57 Если (DisplayClusterConfigurationData == nullptr)
59   Возвращает NoAddress
62 Если (!IsValid(DisplayClusterConfigurationData->Cluster))
64   Возвращает NoAddress
67 Объявляет — FString PrimaryNodeId = DisplayClusterConfigurationData->Cluster->PrimaryNode.Id;
69 Возвращает DisplayClusterConfigurationData->Cluster->GetNode(PrimaryNodeId)->Host
```

<a id="sym-798308"></a>

## FDisplayClusterNetDriverHelper::RegisterClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 72 · function

```
bool FDisplayClusterNetDriverHelper::RegisterClusterEventsBinaryClient(uint32 ClusterId,const FString & ClientAddress,uint16 ClientPort)
```

AST · строки 72–94

```
74 Объявляет — TSharedPtr<FDisplayClusterClusterEventsBinaryClient>* FoundClient = ClusterEventsBinaryClients.Find(ClusterId);
76 Если (FoundClient != nullptr)
78   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't not register event binary client for %ls:%d. It already exists.", *ClientAddress, ClientPort)
79   Возвращает false
82 Объявляет — TSharedPtr<FDisplayClusterClusterEventsBinaryClient> Client = MakeShared<FDisplayClusterClusterEventsBinaryClient>(TEXT("CLN_CEB_NetDrv"));
84 Если (!Client->Connect(ClientAddress, ClientPort, 1, 0.f))
86   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't not connect to %ls:%d", *ClientAddress, ClientPort)
88   Возвращает false
91 Вызывает ClusterEventsBinaryClients.Add(ClusterId, Client)
93 Возвращает true
```

<a id="sym-798309"></a>

## FDisplayClusterNetDriverHelper::RemoveClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 96 · function

```
bool FDisplayClusterNetDriverHelper::RemoveClusterEventsBinaryClient(uint32СlusterId)
```

AST · строки 96–108

```
98 Объявляет — TSharedPtr<FDisplayClusterClusterEventsBinaryClient>* FoundClient = ClusterEventsBinaryClients.Find(СlusterId);
100 Если (FoundClient == nullptr)
102   Возвращает false
105 Объявляет — const int32 RemovedEntries = ClusterEventsBinaryClients.Remove(СlusterId);
107 Возвращает RemovedEntries > 0
```

<a id="sym-798310"></a>

## FDisplayClusterNetDriverHelper::HasClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 110 · function

```
bool FDisplayClusterNetDriverHelper::HasClient(uint32 ClusterId)
```

Возвращает результат ClusterEventsBinaryClients.Contains с аргументами ClusterId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает ClusterEventsBinaryClients.Contains(ClusterId)
```

<a id="sym-798311"></a>

## FDisplayClusterNetDriverHelper::GetRequiredArguments

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 115 · function

```
bool FDisplayClusterNetDriverHelper::GetRequiredArguments(const FURL & URL,const TCHAR * & OutClusterId,const TCHAR * & OutPrimaryNodeId,const TCHAR * & OutPrimaryNodePort,const TCHAR * & OutClusterNodesNum)
```

AST · строки 115–131

```
117 Если (!URL.HasOption(DisplayClusterStrings::uri_args::ClusterId) || !URL.HasOption(DisplayClusterStrings::uri_args::PrimaryNodeId) || !URL.HasOption(DisplayClusterStrings::uri_args::PrimaryNodePort) || !URL.HasOption(DisplayClusterStrings::uri_args::ClusterNodesNum))
122   Возвращает false
125 Записывает в OutClusterId значение URL.GetOption(DisplayClusterStrings::uri_args::ClusterId, nullptr)
126 Записывает в OutPrimaryNodeId значение URL.GetOption(DisplayClusterStrings::uri_args::PrimaryNodeId, nullptr)
127 Записывает в OutPrimaryNodePort значение URL.GetOption(DisplayClusterStrings::uri_args::PrimaryNodePort, nullptr)
128 Записывает в OutClusterNodesNum значение URL.GetOption(DisplayClusterStrings::uri_args::ClusterNodesNum, nullptr)
130 Возвращает true
```

<a id="sym-798312"></a>

## FDisplayClusterNetDriverHelper::SendCommandToCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 133 · function

```
bool FDisplayClusterNetDriverHelper::SendCommandToCluster(uint32 ClusterId,const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 133–148

```
135 Объявляет — TSharedPtr<FDisplayClusterClusterEventsBinaryClient>* ClientFound = ClusterEventsBinaryClients.Find(ClusterId);
137 Если (ClientFound == nullptr)
139   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Event binary client not found for ClusterId %d", ClusterId)
140   Возвращает false
143 Объявляет — TSharedPtr<FDisplayClusterClusterEventsBinaryClient> Client = *ClientFound;
145 Объявляет — const EDisplayClusterCommResult CommResult = Client->EmitClusterEventBinary(Event);
147 Возвращает (CommResult == EDisplayClusterCommResult::Ok)
```

<a id="sym-798313"></a>

## FDisplayClusterNetDriverHelper::SendCommandToAllClusters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/DisplayClusterNetDriverHelper.cpp, строка 150 · function

```
void FDisplayClusterNetDriverHelper::SendCommandToAllClusters(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 150–156

```
152 Перебор — for (const TPair<uint32, TSharedPtr<FDisplayClusterClusterEventsBinaryClient>>& Client : ClusterEventsBinaryClients)
154   Вызывает Client.Value->EmitClusterEventBinary(Event)
```

<a id="sym-798314"></a>

## FDisplayClusterCommDataCache::FDisplayClusterCommDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 33 · function

```
FDisplayClusterCommDataCache::FDisplayClusterCommDataCache()
```

AST · строки 33–44

```
36 Вызывает Initialize_Barriers()
37 Вызывает Initialize_GetTimeData()
38 Вызывает Initialize_GetObjectsData()
39 Вызывает Initialize_GetEventsData()
40 Вызывает Initialize_GetNativeInputData()
43 Вызывает SubscribeToCallbacks()
```

<a id="sym-798315"></a>

## FDisplayClusterCommDataCache::~FDisplayClusterCommDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 46 · function

```
FDisplayClusterCommDataCache::~FDisplayClusterCommDataCache()
```

Передаёт управление UnsubscribeFromCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–50

```
49 Вызывает UnsubscribeFromCallbacks()
```

<a id="sym-798316"></a>

## FDisplayClusterCommDataCache::Initialize_Barriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 52 · function

```
void FDisplayClusterCommDataCache::Initialize_Barriers()
```

AST · строки 52–78

```
54 Записывает в OpGetBarrierOpen значение [this](const FName& BarrierName, const FName& SyncCallerName) -> bool { // Local counter uint64 LocalSyncCount = 0; { FScopeLock LockNode(&LocalDataCache.BarrierSyncStatesCS); LocalSyncCount = LocalDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0); } // Cluster counter uint64 ClusterSyncCount = 0; { FScopeLock LockNode(&ClusterDataCache.BarrierSyncStatesCS); ClusterSyncCount = ClusterDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0); } return ClusterSyncCount > LocalSyncCount; }
73 Записывает в OpAdvanceBarrierCounter значение [this](const FName& BarrierName, const FName& SyncCallerName) { FScopeLock LockNode(&LocalDataCache.BarrierSyncStatesCS); LocalDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0)++; }
```

<a id="sym-798317"></a>

## FDisplayClusterCommDataCache::Initialize_Barriers::__anon303972680102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 55 · function

```
bool FDisplayClusterCommDataCache::Initialize_Barriers::__anon303972680102(const FName& BarrierName, const FName& SyncCallerName)
```

Лямбда AST · строки 55–71

```
54 Захват лямбды — [this]
57 Объявляет — uint64 LocalSyncCount = 0;
59 Объявляет — FScopeLock LockNode(&LocalDataCache.BarrierSyncStatesCS);
60 Записывает в LocalSyncCount значение LocalDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0)
64 Объявляет — uint64 ClusterSyncCount = 0;
66 Объявляет — FScopeLock LockNode(&ClusterDataCache.BarrierSyncStatesCS);
67 Записывает в ClusterSyncCount значение ClusterDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0)
70 Возвращает ClusterSyncCount > LocalSyncCount
```

<a id="sym-798318"></a>

## FDisplayClusterCommDataCache::Initialize_Barriers::__anon303972680202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 74 · function

```
FDisplayClusterCommDataCache::Initialize_Barriers::__anon303972680202(const FName& BarrierName, const FName& SyncCallerName)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
75 Объявляет — FScopeLock LockNode(&LocalDataCache.BarrierSyncStatesCS);
76 Операция — LocalDataCache.BarrierSyncStates.FindOrAdd(BarrierName).FindOrAdd(SyncCallerName, 0)++
```

<a id="sym-798319"></a>

## FDisplayClusterCommDataCache::Initialize_GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 80 · function

```
void FDisplayClusterCommDataCache::Initialize_GetTimeData()
```

AST · строки 80–99

```
82 Записывает в GetTimeData_OpLoad значение [this](double& OutDeltaTime, double& OutGameTime, TOptional<FQualifiedFrameTime>& OutFrameTime) { OpLoadImpl<FCache_GetTimeData>(UE::nDisplay::Failover::Private::Name_SlotTime, OutDeltaTime, OutGameTime, OutFrameTime); }
87 Записывает в GetTimeData_OpSave значение [this](double& InDeltaTime, double& InGameTime, TOptional<FQualifiedFrameTime>& InFrameTime) { OpSaveImpl<FCache_GetTimeData>(UE::nDisplay::Failover::Private::Name_SlotTime, InDeltaTime, InGameTime, InFrameTime); }
92 Записывает в GetTimeData_OpIsCached значение [this]() -> bool { return OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotTime); }
98 Вызывает LocalDataCache.GameThreadDataCache.Emplace(UE::nDisplay::Failover::Private::Name_SlotTime, MakeUnique<FCache_GetTimeData>())
```

<a id="sym-798320"></a>

## FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 83 · function

```
FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680302(double& OutDeltaTime, double& OutGameTime, TOptional<FQualifiedFrameTime>& OutFrameTime)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает OpLoadImpl<FCache_GetTimeData>(UE::nDisplay::Failover::Private::Name_SlotTime, OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798321"></a>

## FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 88 · function

```
FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680402(double& InDeltaTime, double& InGameTime, TOptional<FQualifiedFrameTime>& InFrameTime)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [this]
89 Вызывает OpSaveImpl<FCache_GetTimeData>(UE::nDisplay::Failover::Private::Name_SlotTime, InDeltaTime, InGameTime, InFrameTime)
```

<a id="sym-798322"></a>

## FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 93 · function

```
bool FDisplayClusterCommDataCache::Initialize_GetTimeData::__anon303972680502()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Возвращает OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotTime)
```

<a id="sym-798323"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 101 · function

```
void FDisplayClusterCommDataCache::Initialize_GetObjectsData()
```

AST · строки 101–122

```
103 Записывает в GetObjectsData_OpLoad значение [this](const EDisplayClusterSyncGroup InSyncGroup, TMap<FString, TArray<uint8>>& OutObjectsData) { OpLoadImpl<FCache_GetObjectsData>(GetObjectsDataSlotName(InSyncGroup), OutObjectsData); }
108 Записывает в GetObjectsData_OpSave значение [this](const EDisplayClusterSyncGroup InSyncGroup, TMap<FString, TArray<uint8>>& InObjectsData) { OpSaveImpl<FCache_GetObjectsData>(GetObjectsDataSlotName(InSyncGroup), InObjectsData); }
113 Записывает в GetObjectsData_OpIsCached значение [this](const EDisplayClusterSyncGroup InSyncGroup) -> FOpIsCached { return [this, SyncGroup = InSyncGroup]() -> bool { return OpIsCachedImpl(GetObjectsDataSlotName(SyncGroup)); }; }
119 Вызывает LocalDataCache.GameThreadDataCache.Emplace(GetObjectsDataSlotName(EDisplayClusterSyncGroup::PreTick), MakeUnique<FCache_GetObjectsData>())
120 Вызывает LocalDataCache.GameThreadDataCache.Emplace(GetObjectsDataSlotName(EDisplayClusterSyncGroup::Tick), MakeUnique<FCache_GetObjectsData>())
121 Вызывает LocalDataCache.GameThreadDataCache.Emplace(GetObjectsDataSlotName(EDisplayClusterSyncGroup::PostTick), MakeUnique<FCache_GetObjectsData>())
```

<a id="sym-798324"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 104 · function

```
FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680602(const EDisplayClusterSyncGroup InSyncGroup, TMap<FString, TArray<uint8>>& OutObjectsData)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Вызывает OpLoadImpl<FCache_GetObjectsData>(GetObjectsDataSlotName(InSyncGroup), OutObjectsData)
```

<a id="sym-798325"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680702

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 109 · function

```
FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680702(const EDisplayClusterSyncGroup InSyncGroup, TMap<FString, TArray<uint8>>& InObjectsData)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [this]
110 Вызывает OpSaveImpl<FCache_GetObjectsData>(GetObjectsDataSlotName(InSyncGroup), InObjectsData)
```

<a id="sym-798326"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680802

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 114 · function

```
FOpIsCached FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680802(const EDisplayClusterSyncGroup InSyncGroup)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [this]
115 Возвращает [this, SyncGroup = InSyncGroup]() -> bool { return OpIsCachedImpl(GetObjectsDataSlotName(SyncGroup)); }
```

<a id="sym-798327"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680802::__anon303972680902

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 115 · function

```
bool FDisplayClusterCommDataCache::Initialize_GetObjectsData::__anon303972680802::__anon303972680902()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this, SyncGroup = InSyncGroup]
115 Возвращает OpIsCachedImpl(GetObjectsDataSlotName(SyncGroup))
```

<a id="sym-798328"></a>

## FDisplayClusterCommDataCache::Initialize_GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 124 · function

```
void FDisplayClusterCommDataCache::Initialize_GetEventsData()
```

AST · строки 124–143

```
126 Записывает в GetEventsData_OpLoad значение [this](TArray<TSharedPtr<FDisplayClusterClusterEventJson>>& OutJsonEvents, TArray<TSharedPtr<FDisplayClusterClusterEventBinary>>& OutBinaryEvents) { OpLoadImpl<FCache_GetEventsData>(UE::nDisplay::Failover::Private::Name_SlotEvents, OutJsonEvents, OutBinaryEvents); }
131 Записывает в GetEventsData_OpSave значение [this](TArray<TSharedPtr<FDisplayClusterClusterEventJson>>& InJsonEvents, TArray<TSharedPtr<FDisplayClusterClusterEventBinary>>& InBinaryEvents) { OpSaveImpl<FCache_GetEventsData>(UE::nDisplay::Failover::Private::Name_SlotEvents, InJsonEvents, InBinaryEvents); }
136 Записывает в GetEventsData_OpIsCached значение [this]() -> bool { return OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotEvents); }
142 Вызывает LocalDataCache.GameThreadDataCache.Emplace(UE::nDisplay::Failover::Private::Name_SlotEvents, MakeUnique<FCache_GetEventsData>())
```

<a id="sym-798329"></a>

## FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680a02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 127 · function

```
FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680a02(TArray<TSharedPtr<FDisplayClusterClusterEventJson>>& OutJsonEvents, TArray<TSharedPtr<FDisplayClusterClusterEventBinary>>& OutBinaryEvents)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [this]
128 Вызывает OpLoadImpl<FCache_GetEventsData>(UE::nDisplay::Failover::Private::Name_SlotEvents, OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798330"></a>

## FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680b02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 132 · function

```
FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680b02(TArray<TSharedPtr<FDisplayClusterClusterEventJson>>& InJsonEvents, TArray<TSharedPtr<FDisplayClusterClusterEventBinary>>& InBinaryEvents)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Вызывает OpSaveImpl<FCache_GetEventsData>(UE::nDisplay::Failover::Private::Name_SlotEvents, InJsonEvents, InBinaryEvents)
```

<a id="sym-798331"></a>

## FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680c02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 137 · function

```
bool FDisplayClusterCommDataCache::Initialize_GetEventsData::__anon303972680c02()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Возвращает OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotEvents)
```

<a id="sym-798332"></a>

## FDisplayClusterCommDataCache::Initialize_GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 145 · function

```
void FDisplayClusterCommDataCache::Initialize_GetNativeInputData()
```

AST · строки 145–164

```
147 Записывает в GetNativeInputData_OpLoad значение [this](TMap<FString, TArray<uint8>>& OutNativeInputData) { OpLoadImpl<FCache_GetNativeInputData>(UE::nDisplay::Failover::Private::Name_SlotNativeInput, OutNativeInputData); }
152 Записывает в GetNativeInputData_OpSave значение [this](TMap<FString, TArray<uint8>>& InNativeInputData) { OpSaveImpl<FCache_GetNativeInputData>(UE::nDisplay::Failover::Private::Name_SlotNativeInput, InNativeInputData); }
157 Записывает в GetNativeInputData_OpIsCached значение [this]() -> bool { return OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotNativeInput); }
163 Вызывает LocalDataCache.GameThreadDataCache.Emplace(UE::nDisplay::Failover::Private::Name_SlotNativeInput, MakeUnique<FCache_GetNativeInputData>())
```

<a id="sym-798333"></a>

## FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680d02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 148 · function

```
FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680d02(TMap<FString, TArray<uint8>>& OutNativeInputData)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Вызывает OpLoadImpl<FCache_GetNativeInputData>(UE::nDisplay::Failover::Private::Name_SlotNativeInput, OutNativeInputData)
```

<a id="sym-798334"></a>

## FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680e02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 153 · function

```
FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680e02(TMap<FString, TArray<uint8>>& InNativeInputData)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this]
154 Вызывает OpSaveImpl<FCache_GetNativeInputData>(UE::nDisplay::Failover::Private::Name_SlotNativeInput, InNativeInputData)
```

<a id="sym-798335"></a>

## FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680f02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 158 · function

```
bool FDisplayClusterCommDataCache::Initialize_GetNativeInputData::__anon303972680f02()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this]
159 Возвращает OpIsCachedImpl(UE::nDisplay::Failover::Private::Name_SlotNativeInput)
```

<a id="sym-798336"></a>

## FDisplayClusterCommDataCache::GetObjectsDataSlotName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 166 · function

```
FName FDisplayClusterCommDataCache::GetObjectsDataSlotName(const EDisplayClusterSyncGroup InSyncGroup) const
```

AST · строки 166–184

```
168 Выбор ветви — switch (InSyncGroup)
170   Ветка EDisplayClusterSyncGroup::PreTick
171     Возвращает UE::nDisplay::Failover::Private::Name_SlotObjects_PreTick
173   Ветка EDisplayClusterSyncGroup::Tick
174     Возвращает UE::nDisplay::Failover::Private::Name_SlotObjects_Tick
176   Ветка EDisplayClusterSyncGroup::PostTick
177     Возвращает UE::nDisplay::Failover::Private::Name_SlotObjects_PostTick
179   Ветка default
180     Вызывает unimplemented()
183 Возвращает NAME_None
```

<a id="sym-798337"></a>

## FDisplayClusterCommDataCache::OpIsCachedImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 186 · function

```
bool FDisplayClusterCommDataCache::OpIsCachedImpl(const FName & SlotName) const
```

AST · строки 186–220

```
190 Объявляет — FScopeLock Lock(&LocalDataCache.GameThreadDataCacheCS);
192 Если (const FCyclicDataCacheBase* const LocalData = LocalDataCache.GetGTSlotData(SlotName))
194   Если (LocalData->bCached)
196     Возвращает true
199 Иначе
201   Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "Local cache doesn't have a '%ls' slot", *SlotName.ToString())
202   Вызывает checkNoEntry()
208 Объявляет — FScopeLock Lock(&ClusterDataCache.GameThreadDataCacheCS);
210 Если (const FCyclicDataCacheBase* const ClusterData = ClusterDataCache.GetGTSlotData(SlotName))
212   Если (ClusterData->bCached)
214     Возвращает true
219 Возвращает false
```

<a id="sym-798338"></a>

## FDisplayClusterCommDataCache::OpLoadImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 223 · function

```
void FDisplayClusterCommDataCache::OpLoadImpl(const FName & SlotName,Args &...SlotData)
```

AST · строки 223–255

```
227 Объявляет — FScopeLock Lock(&ClusterDataCache.GameThreadDataCacheCS);
229 Если (FCyclicDataCacheBase* const ClusterData = ClusterDataCache.GetGTSlotData(SlotName))
231   Если (ClusterData->bCached)
233     Вызывает static_cast<TSlotDataType*>(ClusterData)->CopyData(true, SlotData...)
234     Завершает вызов без значения
241 Объявляет — FScopeLock Lock(&LocalDataCache.GameThreadDataCacheCS);
243 Если (FCyclicDataCacheBase* const LocalData = LocalDataCache.GetGTSlotData(SlotName))
245   Если (LocalData->bCached)
247     Вызывает static_cast<TSlotDataType*>(LocalData)->CopyData(true, SlotData...)
248     Завершает вызов без значения
253 Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "No cached data found for '%ls'", *SlotName.ToString())
254 Вызывает checkNoEntry()
```

<a id="sym-798339"></a>

## FDisplayClusterCommDataCache::OpSaveImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 258 · function

```
void FDisplayClusterCommDataCache::OpSaveImpl(const FName & SlotName,Args &...SlotData)
```

AST · строки 258–274

```
262 Объявляет — FScopeLock Lock(&LocalDataCache.GameThreadDataCacheCS);
264 Если (FCyclicDataCacheBase* const LocalData = LocalDataCache.GetGTSlotData(SlotName))
266   Объявляет — TSlotDataType* const LocalDataCasted = static_cast<TSlotDataType*>(LocalData);
267   Вызывает LocalDataCasted->CopyData(false, SlotData...)
268   Записывает в LocalDataCasted->bCached значение true
269   Завершает вызов без значения
272 Вызывает ensureMsgf(false, TEXT("Local cache doesn't have a '%s' slot"), *SlotName.ToString())
```

<a id="sym-798340"></a>

## FDisplayClusterCommDataCache::SubscribeToCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 276 · function

```
void FDisplayClusterCommDataCache::SubscribeToCallbacks()
```

AST · строки 276–311

```
278 Если (!GDisplayCluster)
280   Завершает вызов без значения
283 Если (IDisplayCluster::IsAvailable())
286   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndFrame().AddRaw(this, &FDisplayClusterCommDataCache::ProcessDCEndFrame)
291 Объявляет — bool bSubscribedToNegotiationSync = false;
294 Объявляет — TSharedPtr<FDisplayClusterService> Service = GDisplayCluster->GetPrivateClusterMgr()->GetNodeService(UE::nDisplay::Network::Configuration::InternalCommServerName).Pin();
295 Если (TSharedPtr<FDisplayClusterInternalCommService> ICService = StaticCastSharedPtr<FDisplayClusterInternalCommService>(Service))
298   Если (TSharedPtr<IDisplayClusterBarrier> Barrier = ICService->GetPostFailureNegotiationBarrier())
301     Вызывает Barrier->GetPreSyncEndDelegate().BindRaw(this, &FDisplayClusterCommDataCache::OnPostFailureBarrierSync)
302     Записывает в bSubscribedToNegotiationSync значение true
306 Если (!bSubscribedToNegotiationSync)
308   Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "Couldn't set up a post-failure negotiation delegate")
```

<a id="sym-798341"></a>

## FDisplayClusterCommDataCache::UnsubscribeFromCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 313 · function

```
void FDisplayClusterCommDataCache::UnsubscribeFromCallbacks()
```

AST · строки 313–336

```
315 Если (!GDisplayCluster)
317   Завершает вызов без значения
320 Если (IDisplayCluster::IsAvailable())
323   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndFrame().RemoveAll(this)
327 Объявляет — bool bSubscribedToNegotiationSync = false;
328 Объявляет — TSharedPtr<FDisplayClusterService> Service = GDisplayCluster->GetPrivateClusterMgr()->GetNodeService(UE::nDisplay::Network::Configuration::InternalCommServerName).Pin();
329 Если (TSharedPtr<FDisplayClusterInternalCommService> ICService = StaticCastSharedPtr<FDisplayClusterInternalCommService>(Service))
331   Если (TSharedPtr<IDisplayClusterBarrier> Barrier = ICService->GetPostFailureNegotiationBarrier())
333     Вызывает Barrier->GetPreSyncEndDelegate().Unbind()
```

<a id="sym-798342"></a>

## FDisplayClusterCommDataCache::ProcessDCEndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 338 · function

```
void FDisplayClusterCommDataCache::ProcessDCEndFrame(uint64 FrameNum)
```

AST · строки 338–345

```
341 Вызывает LocalDataCache.InvalidateGameThreadData()
344 Вызывает ClusterDataCache.InvalidateGameThreadData(true)
```

<a id="sym-798343"></a>

## FDisplayClusterCommDataCache::OnPostFailureBarrierSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 347 · function

```
void FDisplayClusterCommDataCache::OnPostFailureBarrierSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

AST · строки 347–353

```
349 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Post-failure recovery. Building actual sync state...")
352 Вызывает BuildClusterSyncState(SyncData.RequestData, SyncData.ResponseData)
```

<a id="sym-798344"></a>

## FDisplayClusterCommDataCache::TempWorkaround_ResetTimeDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 355 · function

```
void FDisplayClusterCommDataCache::TempWorkaround_ResetTimeDataCache()
```

AST · строки 355–363

```
358 Объявляет — FScopeLock Lock(&LocalDataCache.GameThreadDataCacheCS);
359 Если (FDisplayClusterCommDataCache::FCyclicDataCacheBase* const TimeDataCache = LocalDataCache.GetGTSlotData(UE::nDisplay::Failover::Private::Name_SlotTime))
361   Вызывает TimeDataCache->Reset()
```

<a id="sym-798345"></a>

## FDisplayClusterCommDataCache::GenerateNodeSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 365 · function

```
void FDisplayClusterCommDataCache::GenerateNodeSyncState(TArray<uint8> & OutNodeSyncState)
```

AST · строки 365–376

```
367 Вызывает OutNodeSyncState.Empty(4096)
369 Объявляет — FScopeLock Lock(&LocalDataCache.GameThreadDataCacheCS);
371 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Post-failure recovery. Local sync state:\n%ls", *LocalDataCache.ToLogString())
374 Объявляет — FMemoryWriter MemoryWriter(OutNodeSyncState);
375 Вызывает LocalDataCache.Serialize(MemoryWriter)
```

<a id="sym-798346"></a>

## FDisplayClusterCommDataCache::UpdateClusterSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 378 · function

```
void FDisplayClusterCommDataCache::UpdateClusterSyncState(const TArray<uint8> & InClusterSyncState)
```

AST · строки 378–385

```
381 Объявляет — FMemoryReader MemoryReader(InClusterSyncState);
382 Вызывает ClusterDataCache.Serialize(MemoryReader)
384 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Post-failure recovery. Got cluster sync state:\n%ls", *ClusterDataCache.ToLogString())
```

<a id="sym-798347"></a>

## FDisplayClusterCommDataCache::BuildClusterSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 387 · function

```
void FDisplayClusterCommDataCache::BuildClusterSyncState(const TMap<FString,TArray<uint8>> & RequestData,TMap<FString,TArray<uint8>> & ResponseData)
```

AST · строки 387–473

```
390 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "\n Post-failure synchronization \n\nInput states: \n")
391 Объявляет — TMap<FString, FDataCacheHolder> NodeSyncStates;
392 Перебор — for (const TPair<FString, TArray<uint8>>& NodeRequest : RequestData)
394   Объявляет — FMemoryReader MemoryReader(NodeRequest.Value);
395   Объявляет — FDataCacheHolder& NodeSyncState = NodeSyncStates.Emplace(NodeRequest.Key, 0);
396   Вызывает NodeSyncState.Serialize(MemoryReader)
397   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, " * %ls: %ls\n", *NodeRequest.Key, *NodeSyncState.ToLogString())
401 Объявляет — FDataCacheHolder ClusterSyncData;
404 Объявляет — TMap<FName, uint64> MaxBarrierSyncCount;
407 Перебор — for (TPair<FString, FDataCacheHolder>& NodeSyncState : NodeSyncStates)
414   Перебор — for (TPair<FName, TUniquePtr<FCyclicDataCacheBase>>& DataSlot : NodeSyncState.Value.GameThreadDataCache)
416     Объявляет — TUniquePtr<FCyclicDataCacheBase>* const FoundData = ClusterSyncData.GameThreadDataCache.Find(DataSlot.Key);
421     Если (!FoundData || (!FoundData->Get()->bCached && DataSlot.Value->bCached))
424       Вызывает ClusterSyncData.GameThreadDataCache.Emplace(DataSlot.Key, MoveTemp(DataSlot.Value))
433   Перебор — for (const TPair<FName, TMap<FName, uint64>>& BarrierSyncState : NodeSyncState.Value.BarrierSyncStates)
436     Объявляет — TMap<FName, uint64>& OutputBarrierSyncState = ClusterSyncData.BarrierSyncStates.FindOrAdd(BarrierSyncState.Key);
437     Объявляет — uint64& MaxSyncCount = MaxBarrierSyncCount.FindOrAdd(BarrierSyncState.Key, 0);
440     Перебор — for (const TPair<FName, uint64>& CallerSyncState : BarrierSyncState.Value)
443       Записывает в MaxSyncCount значение FMath::Max(MaxSyncCount, CallerSyncState.Value)
444       Вызывает OutputBarrierSyncState.FindOrAdd(CallerSyncState.Key, 0)
450 Перебор — for (TPair<FName, TMap<FName, uint64>>& OutputBarrierSyncState: ClusterSyncData.BarrierSyncStates)
452   Объявляет — const uint64& MaxCount = MaxBarrierSyncCount.FindOrAdd(OutputBarrierSyncState.Key, 0);
453   Перебор — for (TPair<FName, uint64>& CallerSyncState : OutputBarrierSyncState.Value)
455     Записывает в CallerSyncState.Value значение MaxCount
460 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "\nOutput state: \n [%ls]", *ClusterSyncData.ToLogString())
463 Объявляет — TArray<uint8> GeneratedResponseData;
464 Объявляет — FMemoryWriter MemoryWriter(GeneratedResponseData);
465 Вызывает ClusterSyncData.Serialize(MemoryWriter)
468 Вызывает ResponseData.Empty(RequestData.Num())
469 Перебор — for (const TPair<FString, TArray<uint8>>& NodeRequest : RequestData)
471   Вызывает ResponseData.Emplace(NodeRequest.Key, CopyTemp(GeneratedResponseData))
```

<a id="sym-798348"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 475 · function

```
void FDisplayClusterCommDataCache::FCyclicDataCacheBase::Serialize(FArchive & Ar)
```

Границы Ctags · строки 475–478

```
477 Операция — Ar << bCached
```

<a id="sym-798349"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 480 · function

```
void FDisplayClusterCommDataCache::FCyclicDataCacheBase::Reset()
```

Выполняет присваивание bCached из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 480–483

```
482 Записывает в bCached значение false
```

<a id="sym-798350"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 485 · function

```
FString FDisplayClusterCommDataCache::FCache_GetTimeData::ToLogString() const
```

Границы Ctags · строки 485–493

```
487 Объявляет — const FQualifiedFrameTime QFT = FrameTime.Get({});
488 Возвращает FString::Printf(TEXT("TD[%s]: DeltaTime=%f, GameTime=%f, FrameTime=[Rate=%d/%d, Time=%d@%f}"), bCached ? TEXT("+") : TEXT("-"), DeltaTime, GameTime, QFT.Rate.Numerator, QFT.Rate.Denominator, QFT.Time.FrameNumber.Value, QFT.Time.MaxSubframe)
```

<a id="sym-798351"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 495 · function

```
void FDisplayClusterCommDataCache::FCache_GetTimeData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 495–530

```
497 Вызывает FCyclicDataCacheBase::Serialize(Ar)
499 Операция — Ar << DeltaTime
500 Операция — Ar << GameTime
502 Объявляет — bool bFrameTimeSet = false;
504 Если (Ar.IsSaving())
506   Записывает в bFrameTimeSet значение FrameTime.IsSet()
507   Операция — Ar << bFrameTimeSet
509   Если (bFrameTimeSet)
511     Операция — Ar << FrameTime.GetValue().Time
512     Операция — Ar << FrameTime.GetValue().Rate
515 Иначе
517   Операция — Ar << bFrameTimeSet
519   Если (bFrameTimeSet)
521     Объявляет — FFrameTime Time;
522     Операция — Ar << Time
524     Объявляет — FFrameRate Rate;
525     Операция — Ar << Rate
527     Записывает в FrameTime значение FQualifiedFrameTime(Time, Rate)
```

<a id="sym-798352"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 532 · function

```
void FDisplayClusterCommDataCache::FCache_GetTimeData::Reset()
```

Границы Ctags · строки 532–539

```
534 Вызывает FCyclicDataCacheBase::Reset()
536 Записывает в DeltaTime значение 0
537 Записывает в GameTime значение 0
538 Вызывает FrameTime.Reset()
```

<a id="sym-798353"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 541 · function

```
FString FDisplayClusterCommDataCache::FCache_GetObjectsData::ToLogString() const
```

Границы Ctags · строки 541–554

```
543 Объявляет — FString Output;
544 Вызывает Output.Reserve(1024)
546 Записывает в Output значение FString::Printf(TEXT("OD[%s]: "), bCached ? TEXT("+") : TEXT("-"))
547 Объявляет — int32 Idx = 0;
548 Перебор — for (const TPair<FString, TArray<uint8>>& DataIt : ObjData)
550   Обновляет Output операцией += с FString::Printf(TEXT("<%d : %s=[%d bytes]> "), Idx++, *DataIt.Key, DataIt.Value.Num())
553 Возвращает Output
```

<a id="sym-798354"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 556 · function

```
void FDisplayClusterCommDataCache::FCache_GetObjectsData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 556–561

```
558 Вызывает FCyclicDataCacheBase::Serialize(Ar)
560 Операция — Ar << ObjData
```

<a id="sym-798355"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 563 · function

```
void FDisplayClusterCommDataCache::FCache_GetObjectsData::Reset()
```

Границы Ctags · строки 563–567

```
565 Вызывает FCyclicDataCacheBase::Reset()
566 Вызывает ObjData.Reset()
```

<a id="sym-798356"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 569 · function

```
FString FDisplayClusterCommDataCache::FCache_GetEventsData::ToLogString() const
```

Границы Ctags · строки 569–572

```
571 Возвращает FString::Printf(TEXT("ED[%s]: json_num=%d, bin_num=%d"), bCached ? TEXT("+") : TEXT("-"), JsonEvents.Num(), BinaryEvents.Num())
```

<a id="sym-798357"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 574 · function

```
void FDisplayClusterCommDataCache::FCache_GetEventsData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 574–615

```
576 Вызывает FCyclicDataCacheBase::Serialize(Ar)
578 Объявляет — int32 JsonEventsNum = JsonEvents.Num();
579 Операция — Ar << JsonEventsNum
581 Вызывает JsonEvents.Reserve(JsonEventsNum)
583 Цикл — for (int32 Idx = 0; Idx < JsonEventsNum; ++Idx)
585   Если (Ar.IsSaving())
587     Вызывает JsonEvents[Idx]->Serialize(Ar)
589   Иначе
591     Объявляет — TSharedPtr<FDisplayClusterClusterEventJson> JsonEvent = MakeShared<FDisplayClusterClusterEventJson>();
592     Вызывает JsonEvent->Serialize(Ar)
593     Вызывает JsonEvents.Add(JsonEvent)
597 Объявляет — int32 BinaryEventsNum = BinaryEvents.Num();
598 Операция — Ar << BinaryEventsNum
600 Вызывает BinaryEvents.Reserve(BinaryEventsNum)
602 Цикл — for (int32 Idx = 0; Idx < BinaryEventsNum; ++Idx)
604   Если (Ar.IsSaving())
606     Вызывает BinaryEvents[Idx]->Serialize(Ar)
608   Иначе
610     Объявляет — TSharedPtr<FDisplayClusterClusterEventBinary> BinaryEvent = MakeShared<FDisplayClusterClusterEventBinary>();
611     Вызывает BinaryEvent->Serialize(Ar)
612     Вызывает BinaryEvents.Add(BinaryEvent)
```

<a id="sym-798358"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 617 · function

```
void FDisplayClusterCommDataCache::FCache_GetEventsData::Reset()
```

Границы Ctags · строки 617–622

```
619 Вызывает FCyclicDataCacheBase::Reset()
620 Вызывает JsonEvents.Reset()
621 Вызывает BinaryEvents.Reset()
```

<a id="sym-798359"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 624 · function

```
FString FDisplayClusterCommDataCache::FCache_GetNativeInputData::ToLogString() const
```

Границы Ctags · строки 624–637

```
626 Объявляет — FString Output;
627 Вызывает Output.Reserve(1024)
629 Записывает в Output значение FString::Printf(TEXT("ID[%s]: "), bCached ? TEXT("+") : TEXT("-"))
630 Объявляет — int32 Idx = 0;
631 Перебор — for (const TPair<FString, TArray<uint8>>& DataIt : NativeInputData)
633   Обновляет Output операцией += с FString::Printf(TEXT("<%d : %s -> %d bytes> "), Idx++, *DataIt.Key, DataIt.Value.Num())
636 Возвращает Output
```

<a id="sym-798360"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 639 · function

```
void FDisplayClusterCommDataCache::FCache_GetNativeInputData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 639–644

```
641 Вызывает FCyclicDataCacheBase::Serialize(Ar)
643 Операция — Ar << NativeInputData
```

<a id="sym-798361"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 646 · function

```
void FDisplayClusterCommDataCache::FCache_GetNativeInputData::Reset()
```

Границы Ctags · строки 646–650

```
648 Вызывает FCyclicDataCacheBase::Reset()
649 Вызывает NativeInputData.Reset()
```

<a id="sym-798362"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::InvalidateGameThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 652 · function

```
void FDisplayClusterCommDataCache::FDataCacheHolder::InvalidateGameThreadData(bool bReset)
```

Границы Ctags · строки 652–672

```
654 Объявляет — FScopeLock Lock(&GameThreadDataCacheCS);
657 Если (bReset)
659   Вызывает GameThreadDataCache.Reset()
662 Иначе
664   Перебор — for (TPair<FName, TUniquePtr<FCyclicDataCacheBase>>& CacheSlot : GameThreadDataCache)
666     Если (CacheSlot.Value)
668       Вызывает CacheSlot.Value->Reset()
```

<a id="sym-798363"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 674 · function

```
FDisplayClusterCommDataCache::FCyclicDataCacheBase * FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData(const FName & SlotName)
```

Границы Ctags · строки 674–678

```
676 Объявляет — const TUniquePtr<FDisplayClusterCommDataCache::FCyclicDataCacheBase>* const SlotDataPtr = GameThreadDataCache.Find(SlotName);
677 Возвращает SlotDataPtr ? SlotDataPtr->Get() : nullptr
```

<a id="sym-798364"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 680 · function

```
const FDisplayClusterCommDataCache::FCyclicDataCacheBase * FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData(const FName & SlotName) const
```

Границы Ctags · строки 680–684

```
682 Объявляет — const TUniquePtr<FDisplayClusterCommDataCache::FCyclicDataCacheBase>* const SlotDataPtr = GameThreadDataCache.Find(SlotName);
683 Возвращает SlotDataPtr ? SlotDataPtr->Get() : nullptr
```

<a id="sym-798365"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 686 · function

```
FString FDisplayClusterCommDataCache::FDataCacheHolder::ToLogString() const
```

Границы Ctags · строки 686–736

```
688 Объявляет — FString LogStr;
689 Вызывает LogStr.Reserve(1024)
692 Записывает в LogStr значение TEXT("\n\tGameThread data:\n")
694 Объявляет — const FName NamesInCallOrder[] = { UE::nDisplay::Failover::Private::Name_SlotTime, UE::nDisplay::Failover::Private::Name_SlotObjects_PreTick, UE::nDisplay::Failover::Private::Name_SlotEvents, UE::nDisplay::Failover::Private::Name_SlotNativeInput, UE::nDisplay::Failover::Private::Name_SlotObjects_Tick, UE::nDisplay::Failover::Private::Name_SlotObjects_PostTick };
704 Объявляет — FScopeLock Lock(&GameThreadDataCacheCS);
706 Перебор — for (const FName& SlotName : NamesInCallOrder)
708   Объявляет — const TUniquePtr<FCyclicDataCacheBase>* SlotData = GameThreadDataCache.Find(SlotName);
710   Если (SlotData && SlotData->IsValid())
712     Обновляет LogStr операцией += с FString::Printf(TEXT("\t\t%s\n"), *SlotData->Get()->ToLogString())
714   Иначе
716     Вызывает checkfSlow(false, TEXT("Found an uninitialized slot '%s'"), *SlotName.ToString())
721 Обновляет LogStr операцией += с TEXT("\n\tBarrier sync states:\n")
723 Объявляет — FScopeLock Lock(&BarrierSyncStatesCS);
725 Перебор — for (const TPair<FName, TMap<FName, uint64>>& BarrierSlot : BarrierSyncStates)
727   Обновляет LogStr операцией += с FString::Printf(TEXT("\t\t> %s - %d callers\n"), *BarrierSlot.Key.ToString(), BarrierSlot.Value.Num())
728   Перебор — for (const TPair<FName, uint64>& BarrierCaller : BarrierSlot.Value)
730     Обновляет LogStr операцией += с FString::Printf(TEXT("\t\t\t%s=%llu\n"), *BarrierCaller.Key.ToString(), BarrierCaller.Value)
735 Возвращает LogStr
```

<a id="sym-798366"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.cpp, строка 738 · function

```
void FDisplayClusterCommDataCache::FDataCacheHolder::Serialize(FArchive & Ar)
```

Границы Ctags · строки 738–795

```
740 Объявляет — FScopeLock Lock1(&GameThreadDataCacheCS);
741 Объявляет — FScopeLock Lock2(&BarrierSyncStatesCS);
745 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotTime, MakeUnique<FCache_GetTimeData>()).Get();
746 Объявляет — FCache_GetTimeData* const Data = static_cast<FCache_GetTimeData*>(BaseData);
747 Вызывает checkSlow(Data)
748 Вызывает Data->Serialize(Ar)
753 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotObjects_PreTick, MakeUnique<FCache_GetObjectsData>()).Get();
754 Объявляет — FCache_GetObjectsData* const Data = static_cast<FCache_GetObjectsData*>(BaseData);
755 Вызывает checkSlow(Data)
756 Вызывает Data->Serialize(Ar)
761 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotObjects_Tick, MakeUnique<FCache_GetObjectsData>()).Get();
762 Объявляет — FCache_GetObjectsData* const Data = static_cast<FCache_GetObjectsData*>(BaseData);
763 Вызывает checkSlow(Data)
764 Вызывает Data->Serialize(Ar)
769 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotObjects_PostTick, MakeUnique<FCache_GetObjectsData>()).Get();
770 Объявляет — FCache_GetObjectsData* const Data = static_cast<FCache_GetObjectsData*>(BaseData);
771 Вызывает checkSlow(Data)
772 Вызывает Data->Serialize(Ar)
777 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotEvents, MakeUnique<FCache_GetEventsData>()).Get();
778 Объявляет — FCache_GetEventsData* const Data = static_cast<FCache_GetEventsData*>(BaseData);
779 Вызывает checkSlow(Data)
780 Вызывает Data->Serialize(Ar)
785 Объявляет — FCyclicDataCacheBase* const BaseData = GameThreadDataCache.FindOrAdd(UE::nDisplay::Failover::Private::Name_SlotNativeInput, MakeUnique<FCache_GetNativeInputData>()).Get();
786 Объявляет — FCache_GetNativeInputData* const Data = static_cast<FCache_GetNativeInputData*>(BaseData);
787 Вызывает checkSlow(Data)
788 Вызывает Data->Serialize(Ar)
793 Операция — Ar << BarrierSyncStates
```

<a id="sym-798367"></a>

## FDisplayClusterCommDataCache::FDisplayClusterCommDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 30 · prototype

```
FDisplayClusterCommDataCache::FDisplayClusterCommDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798314)

<a id="sym-798368"></a>

## FDisplayClusterCommDataCache::~FDisplayClusterCommDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 31 · prototype

```
FDisplayClusterCommDataCache::~FDisplayClusterCommDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798315)

<a id="sym-798369"></a>

## FDisplayClusterCommDataCache::TempWorkaround_ResetTimeDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 97 · prototype

```
void FDisplayClusterCommDataCache::TempWorkaround_ResetTimeDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798344)

Комментарий исходника

```
[Temporary Workaround]

Reset time data cache manually
```

<a id="sym-798370"></a>

## FDisplayClusterCommDataCache::GenerateNodeSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 102 · prototype

```
void FDisplayClusterCommDataCache::GenerateNodeSyncState(TArray<uint8> & OutNodeSyncState)
```

[Разбор связанной реализации](symbols-0799.md#sym-798345)

Комментарий исходника

```
Generates and exports the state of synchronization of this node
```

<a id="sym-798371"></a>

## FDisplayClusterCommDataCache::UpdateClusterSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 105 · prototype

```
void FDisplayClusterCommDataCache::UpdateClusterSyncState(const TArray<uint8> & ClusterSyncState)
```

[Разбор связанной реализации](symbols-0799.md#sym-798346)

Комментарий исходника

```
Update cluster synchronization state after post-failure negotiation
```

<a id="sym-798372"></a>

## FDisplayClusterCommDataCache::BuildClusterSyncState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 108 · prototype

```
void FDisplayClusterCommDataCache::BuildClusterSyncState(const TMap<FString,TArray<uint8>> & RequestData,TMap<FString,TArray<uint8>> & ResponseData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798347)

Комментарий исходника

```
Summarizes abstract synchrnization state of the cluster based on the sync states of every node
```

<a id="sym-798373"></a>

## FDisplayClusterCommDataCache::Initialize_Barriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 113 · prototype

```
void FDisplayClusterCommDataCache::Initialize_Barriers()
```

[Разбор связанной реализации](symbols-0799.md#sym-798316)

Комментарий исходника

```
Initializes internal barrier cache
```

<a id="sym-798374"></a>

## FDisplayClusterCommDataCache::Initialize_GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 116 · prototype

```
void FDisplayClusterCommDataCache::Initialize_GetTimeData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798319)

Комментарий исходника

```
Initializes internal GetTimeData function cache
```

<a id="sym-798375"></a>

## FDisplayClusterCommDataCache::Initialize_GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 119 · prototype

```
void FDisplayClusterCommDataCache::Initialize_GetObjectsData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798323)

Комментарий исходника

```
Initializes internal GetObjectsData function cache
```

<a id="sym-798376"></a>

## FDisplayClusterCommDataCache::Initialize_GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 122 · prototype

```
void FDisplayClusterCommDataCache::Initialize_GetEventsData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798328)

Комментарий исходника

```
Initializes internal GetEventsData function cache
```

<a id="sym-798377"></a>

## FDisplayClusterCommDataCache::Initialize_GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 125 · prototype

```
void FDisplayClusterCommDataCache::Initialize_GetNativeInputData()
```

[Разбор связанной реализации](symbols-0799.md#sym-798332)

Комментарий исходника

```
Initializes internal GetNativeInputData function cache
```

<a id="sym-798378"></a>

## FDisplayClusterCommDataCache::GetObjectsDataSlotName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 130 · prototype

```
FName FDisplayClusterCommDataCache::GetObjectsDataSlotName(const EDisplayClusterSyncGroup InSyncGroup) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798336)

Комментарий исходника

```
Returns GetObjectsData slot name based on sync group (each group is stored separately)
```

<a id="sym-798379"></a>

## FDisplayClusterCommDataCache::OpIsCachedImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 135 · prototype

```
bool FDisplayClusterCommDataCache::OpIsCachedImpl(const FName & SlotName) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798337)

Комментарий исходника

```
This is a generic implementation of "Is slot cached" algorithm
```

<a id="sym-798380"></a>

## FDisplayClusterCommDataCache::OpLoadImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 139 · prototype

```
void FDisplayClusterCommDataCache::OpLoadImpl(const FName & SlotName,Args &...)
```

[Разбор связанной реализации](symbols-0799.md#sym-798338)

Комментарий исходника

```
This is a generic implementation of "Load data from a slot" algorithm
```

<a id="sym-798381"></a>

## FDisplayClusterCommDataCache::OpSaveImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 143 · prototype

```
void FDisplayClusterCommDataCache::OpSaveImpl(const FName & SlotName,Args &...)
```

[Разбор связанной реализации](symbols-0799.md#sym-798339)

Комментарий исходника

```
This is a generic implementation of "Save data to a slot" algorithm
```

<a id="sym-798382"></a>

## FDisplayClusterCommDataCache::SubscribeToCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 148 · prototype

```
void FDisplayClusterCommDataCache::SubscribeToCallbacks()
```

[Разбор связанной реализации](symbols-0799.md#sym-798340)

Комментарий исходника

```
Subscribes to external callbacks
```

<a id="sym-798383"></a>

## FDisplayClusterCommDataCache::UnsubscribeFromCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 151 · prototype

```
void FDisplayClusterCommDataCache::UnsubscribeFromCallbacks()
```

[Разбор связанной реализации](symbols-0799.md#sym-798341)

Комментарий исходника

```
Unsubscribes from external callbacks
```

<a id="sym-798384"></a>

## FDisplayClusterCommDataCache::ProcessDCEndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 154 · prototype

```
void FDisplayClusterCommDataCache::ProcessDCEndFrame(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798342)

Комментарий исходника

```
EndFrame callback handler to invalidate game thread bound cache
```

<a id="sym-798385"></a>

## FDisplayClusterCommDataCache::OnPostFailureBarrierSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 157 · prototype

```
void FDisplayClusterCommDataCache::OnPostFailureBarrierSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798343)

Комментарий исходника

```
PostFailure negotiation sync callback. Called from the corresponding barrier on P-nodes only.
```

<a id="sym-798386"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::~FCyclicDataCacheBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 169 · prototype

```
FDisplayClusterCommDataCache::FCyclicDataCacheBase::~FCyclicDataCacheBase()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798387"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 174 · prototype

```
FString FDisplayClusterCommDataCache::FCyclicDataCacheBase::ToLogString() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798388"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 177 · prototype

```
void FDisplayClusterCommDataCache::FCyclicDataCacheBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798348)

Комментарий исходника

```
Serialization
```

<a id="sym-798389"></a>

## FDisplayClusterCommDataCache::FCyclicDataCacheBase::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 180 · prototype

```
void FDisplayClusterCommDataCache::FCyclicDataCacheBase::Reset()
```

[Разбор связанной реализации](symbols-0799.md#sym-798349)

Комментарий исходника

```
Release internals and/or reset to default
```

<a id="sym-798390"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::CopyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 211 · function

```
void FDisplayClusterCommDataCache::FCache_GetTimeData::CopyData(bool bCopyOutside,double & DeltaTimeRef,double & GameTimeRef,TOptional<FQualifiedFrameTime> & FrameTimeRef)
```

AST · строки 211–225

```
213 Если (bCopyOutside)
215   Записывает в DeltaTimeRef значение DeltaTime
216   Записывает в GameTimeRef значение GameTime
217   Записывает в FrameTimeRef значение FrameTime
219 Иначе
221   Записывает в DeltaTime значение DeltaTimeRef
222   Записывает в GameTime значение GameTimeRef
223   Записывает в FrameTime значение FrameTimeRef
```

<a id="sym-798391"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 228 · prototype

```
FString FDisplayClusterCommDataCache::FCache_GetTimeData::ToLogString() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798350)

Комментарий исходника

```
~ Begin FCyclicDataCacheBase
```

<a id="sym-798392"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 229 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetTimeData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798351)

<a id="sym-798393"></a>

## FDisplayClusterCommDataCache::FCache_GetTimeData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 230 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetTimeData::Reset()
```

[Разбор связанной реализации](symbols-0799.md#sym-798352)

<a id="sym-798394"></a>

## FDisplayClusterCommDataCache::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 234 · function

```
FArchive & FDisplayClusterCommDataCache::operator <<(FArchive & Ar,FCache_GetTimeData & Instance)
```

Границы Ctags · строки 234–238

```
236 Вызывает Instance.Serialize(Ar)
237 Возвращает Ar
```

<a id="sym-798395"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::CopyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 258 · function

```
void FDisplayClusterCommDataCache::FCache_GetObjectsData::CopyData(bool bCopyOutside,TMap<FString,TArray<uint8>> & ObjDataRef)
```

AST · строки 258–268

```
260 Если (bCopyOutside)
262   Записывает в ObjDataRef значение ObjData
264 Иначе
266   Записывает в ObjData значение ObjDataRef
```

<a id="sym-798396"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 271 · prototype

```
FString FDisplayClusterCommDataCache::FCache_GetObjectsData::ToLogString() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798353)

Комментарий исходника

```
~ Begin FCyclicDataCacheBase
```

<a id="sym-798397"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 272 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetObjectsData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798354)

<a id="sym-798398"></a>

## FDisplayClusterCommDataCache::FCache_GetObjectsData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 273 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetObjectsData::Reset()
```

[Разбор связанной реализации](symbols-0799.md#sym-798355)

<a id="sym-798399"></a>

## FDisplayClusterCommDataCache::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 277 · function

```
FArchive & FDisplayClusterCommDataCache::operator <<(FArchive & Ar,FCache_GetObjectsData & Instance)
```

Границы Ctags · строки 277–281

```
279 Вызывает Instance.Serialize(Ar)
280 Возвращает Ar
```

<a id="sym-798400"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::CopyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 304 · function

```
void FDisplayClusterCommDataCache::FCache_GetEventsData::CopyData(bool bCopyOutside,TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & JsonEventsRef,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & BinaryEventsRef)
```

AST · строки 304–316

```
306 Если (bCopyOutside)
308   Записывает в JsonEventsRef значение JsonEvents
309   Записывает в BinaryEventsRef значение BinaryEvents
311 Иначе
313   Записывает в JsonEvents значение JsonEventsRef
314   Записывает в BinaryEvents значение BinaryEventsRef
```

<a id="sym-798401"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 319 · prototype

```
FString FDisplayClusterCommDataCache::FCache_GetEventsData::ToLogString() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798356)

Комментарий исходника

```
~ Begin FCyclicDataCacheBase
```

<a id="sym-798402"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 320 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetEventsData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798357)

<a id="sym-798403"></a>

## FDisplayClusterCommDataCache::FCache_GetEventsData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 321 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetEventsData::Reset()
```

[Разбор связанной реализации](symbols-0799.md#sym-798358)

<a id="sym-798404"></a>

## FDisplayClusterCommDataCache::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 325 · function

```
FArchive & FDisplayClusterCommDataCache::operator <<(FArchive & Ar,FCache_GetEventsData & Instance)
```

Границы Ctags · строки 325–329

```
327 Вызывает Instance.Serialize(Ar)
328 Возвращает Ar
```

<a id="sym-798405"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::CopyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 349 · function

```
void FDisplayClusterCommDataCache::FCache_GetNativeInputData::CopyData(bool bCopyOutside,TMap<FString,TArray<uint8>> & NativeInputDataRef)
```

AST · строки 349–359

```
351 Если (bCopyOutside)
353   Записывает в NativeInputDataRef значение NativeInputData
355 Иначе
357   Записывает в NativeInputData значение NativeInputDataRef
```

<a id="sym-798406"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 362 · prototype

```
FString FDisplayClusterCommDataCache::FCache_GetNativeInputData::ToLogString() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798359)

Комментарий исходника

```
~ Begin FCyclicDataCacheBase
```

<a id="sym-798407"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 363 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetNativeInputData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798360)

<a id="sym-798408"></a>

## FDisplayClusterCommDataCache::FCache_GetNativeInputData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 364 · prototype

```
void FDisplayClusterCommDataCache::FCache_GetNativeInputData::Reset()
```

[Разбор связанной реализации](symbols-0799.md#sym-798361)

<a id="sym-798409"></a>

## FDisplayClusterCommDataCache::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 368 · function

```
FArchive & FDisplayClusterCommDataCache::operator <<(FArchive & Ar,FCache_GetNativeInputData & Instance)
```

Границы Ctags · строки 368–372

```
370 Вызывает Instance.Serialize(Ar)
371 Возвращает Ar
```

<a id="sym-798410"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::FDataCacheHolder

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 386 · prototype

```
FDisplayClusterCommDataCache::FDataCacheHolder::FDataCacheHolder()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798411"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::FDataCacheHolder

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 389 · function

```
FDisplayClusterCommDataCache::FDataCacheHolder::FDataCacheHolder(int)
```

AST · строки 389–390

```
390 Пустое тело функции.
```

<a id="sym-798412"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::InvalidateGameThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 421 · prototype

```
void FDisplayClusterCommDataCache::FDataCacheHolder::InvalidateGameThreadData(bool bReset=false)
```

[Разбор связанной реализации](symbols-0799.md#sym-798362)

Комментарий исходника

```
Invalidate game thread data
```

<a id="sym-798413"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 424 · prototype

```
FCyclicDataCacheBase * FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData(const FName & SlotName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798363)

Комментарий исходника

```
Access to the game thread data slots
```

<a id="sym-798414"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 427 · prototype

```
const FCyclicDataCacheBase * FDisplayClusterCommDataCache::FDataCacheHolder::GetGTSlotData(const FName & SlotName) const
```

Комментарий исходника

```
Access to the game thread data slots (const version)
```

<a id="sym-798415"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 432 · prototype

```
FString FDisplayClusterCommDataCache::FDataCacheHolder::ToLogString() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798365)

Комментарий исходника

```
Generates log string
```

<a id="sym-798416"></a>

## FDisplayClusterCommDataCache::FDataCacheHolder::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 435 · prototype

```
void FDisplayClusterCommDataCache::FDataCacheHolder::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798366)

Комментарий исходника

```
Serialization
```

<a id="sym-798417"></a>

## FDisplayClusterCommDataCache::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterCommDataCache.h, строка 438 · function

```
FArchive & FDisplayClusterCommDataCache::operator <<(FArchive & Ar,FDataCacheHolder & Instance)
```

Границы Ctags · строки 438–442

```
440 Вызывает Instance.Serialize(Ar)
441 Возвращает Ar
```

<a id="sym-798418"></a>

## FDisplayClusterFailoverNodeCtrlBase::FDisplayClusterFailoverNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlBase.cpp, строка 6 · function

```
FDisplayClusterFailoverNodeCtrlBase::FDisplayClusterFailoverNodeCtrlBase(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

AST · строки 6–9

```
7 Инициализирует — : NodeController(InNodeController)
8 Пустое тело функции.
```

<a id="sym-798419"></a>

## FDisplayClusterFailoverNodeCtrlBase::FDisplayClusterFailoverNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlBase.h, строка 20 · prototype

```
FDisplayClusterFailoverNodeCtrlBase::FDisplayClusterFailoverNodeCtrlBase(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

[Разбор связанной реализации](symbols-0799.md#sym-798418)

<a id="sym-798420"></a>

## FDisplayClusterFailoverNodeCtrlBase::GetNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlBase.h, строка 25 · function

```
const TSharedRef<IDisplayClusterClusterNodeController> & FDisplayClusterFailoverNodeCtrlBase::GetNodeController() const
```

Границы Ctags · строки 25–28

```
27 Возвращает NodeController
```

<a id="sym-798421"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 10 · function

```
bool FDisplayClusterFailoverNodeCtrlDisabled::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 10–14

```
13 Возвращает true
```

<a id="sym-798422"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 16 · function

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlDisabled::GetDataCache()
```

AST · строки 16–20

```
18 Объявляет — static TSharedRef<FDisplayClusterCommDataCache> DataBroker = MakeShared<FDisplayClusterCommDataCache>();
19 Возвращает DataBroker
```

<a id="sym-798423"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 22 · function

```
bool FDisplayClusterFailoverNodeCtrlDisabled::HandleFailure(const FString & FailedNodeId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-798424"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 31 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForGameStart()
```

AST · строки 31–34

```
33 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798425"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 36 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameStart()
```

AST · строки 36–39

```
38 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798426"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 41 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameEnd()
```

AST · строки 41–44

```
43 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798427"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 46 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 46–49

```
48 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798428"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 51 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 51–54

```
53 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798429"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 56 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 56–59

```
58 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798430"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 61 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 61–64

```
63 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798431"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 66 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 66–69

```
68 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798432"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 75 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SynchronizeOnBarrier()
```

AST · строки 75–78

```
77 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798433"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 84 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 84–87

```
86 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798434"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 93 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 93–96

```
95 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798435"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 102 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 102–105

```
104 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798436"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 107 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 107–110

```
109 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798437"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 112 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 112–115

```
114 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798438"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 117 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 117–120

```
119 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798439"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 122 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 122–125

```
124 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798440"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 127 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 127–130

```
129 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798441"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 136 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 136–139

```
138 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798442"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 141 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 141–144

```
143 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798443"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.cpp, строка 146 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 146–149

```
148 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798444"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::FDisplayClusterFailoverNodeCtrlDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 18 · function

```
FDisplayClusterFailoverNodeCtrlDisabled::FDisplayClusterFailoverNodeCtrlDisabled(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

AST · строки 18–20

```
19 Инициализирует — : FDisplayClusterFailoverNodeCtrlBase(InNodeController)
20 Пустое тело функции.
```

<a id="sym-798445"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 25 · prototype

```
bool FDisplayClusterFailoverNodeCtrlDisabled::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798421)

Комментарий исходника

```
~ Begin IDisplayClusterFailoverNodeController
```

<a id="sym-798446"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 26 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlDisabled::GetDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798422)

<a id="sym-798447"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 27 · prototype

```
bool FDisplayClusterFailoverNodeCtrlDisabled::HandleFailure(const FString & FailedNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798423)

<a id="sym-798448"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 33 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798424)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798449"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 34 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798425)

<a id="sym-798450"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 35 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0799.md#sym-798426)

<a id="sym-798451"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798427)

<a id="sym-798452"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798428)

<a id="sym-798453"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798429)

<a id="sym-798454"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798430)

<a id="sym-798455"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798431)

<a id="sym-798456"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 46 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0799.md#sym-798432)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-798457"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 52 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798433)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-798458"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 58 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798434)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-798459"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 64 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798435)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-798460"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 65 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798436)

<a id="sym-798461"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 66 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798437)

<a id="sym-798462"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 67 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798438)

<a id="sym-798463"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 68 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798439)

<a id="sym-798464"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 69 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798440)

<a id="sym-798465"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 75 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798441)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-798466"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 76 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798442)

<a id="sym-798467"></a>

## FDisplayClusterFailoverNodeCtrlDisabled::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlDisabled.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlDisabled::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0799.md#sym-798443)

<a id="sym-798468"></a>

## FDisplayClusterFailoverNodeCtrlEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 17 · function

```
bool FDisplayClusterFailoverNodeCtrlEditor::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-798469"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 22 · function

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlEditor::GetDataCache()
```

AST · строки 22–25

```
24 Возвращает DataCache
```

<a id="sym-798470"></a>

## FDisplayClusterFailoverNodeCtrlEditor::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 27 · function

```
bool FDisplayClusterFailoverNodeCtrlEditor::HandleFailure(const FString & FailedNodeId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-798471"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 36 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForGameStart()
```

AST · строки 36–40

```
39 Возвращает GetNodeController()->WaitForGameStart()
```

<a id="sym-798472"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 42 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameStart()
```

AST · строки 42–46

```
45 Возвращает GetNodeController()->WaitForFrameStart()
```

<a id="sym-798473"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 48 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameEnd()
```

AST · строки 48–52

```
51 Возвращает GetNodeController()->WaitForFrameEnd()
```

<a id="sym-798474"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 54 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 54–58

```
57 Возвращает GetNodeController()->GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798475"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 60 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 60–64

```
63 Возвращает GetNodeController()->GetObjectsData(InSyncGroup, OutObjectsData)
```

<a id="sym-798476"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 66 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 66–70

```
69 Возвращает GetNodeController()->GetEventsData(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798477"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 72 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 72–76

```
75 Возвращает GetNodeController()->GetNativeInputData(OutNativeInputData)
```

<a id="sym-798478"></a>

## FDisplayClusterFailoverNodeCtrlEditor::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 78 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 78–82

```
81 Возвращает GetNodeController()->PropagateStatesData(InLocalStatesData, OutClusterStatesData)
```

<a id="sym-798479"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 88 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SynchronizeOnBarrier()
```

AST · строки 88–92

```
91 Возвращает GetNodeController()->SynchronizeOnBarrier()
```

<a id="sym-798480"></a>

## FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 98 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 98–102

```
101 Возвращает GetNodeController()->EmitClusterEventJson(Event)
```

<a id="sym-798481"></a>

## FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 108 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 108–112

```
111 Возвращает GetNodeController()->EmitClusterEventBinary(Event)
```

<a id="sym-798482"></a>

## FDisplayClusterFailoverNodeCtrlEditor::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 118 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 118–122

```
121 Возвращает GetNodeController()->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, Result)
```

<a id="sym-798483"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 124 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 124–128

```
127 Возвращает GetNodeController()->WaitUntilBarrierIsCreated(BarrierId, Result)
```

<a id="sym-798484"></a>

## FDisplayClusterFailoverNodeCtrlEditor::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 130 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 130–134

```
133 Возвращает GetNodeController()->IsBarrierAvailable(BarrierId, Result)
```

<a id="sym-798485"></a>

## FDisplayClusterFailoverNodeCtrlEditor::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 136 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 136–140

```
139 Возвращает GetNodeController()->ReleaseBarrier(BarrierId, Result)
```

<a id="sym-798486"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 142 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 142–146

```
145 Возвращает static_cast<IDisplayClusterProtocolGenericBarrier&>(GetNodeController().Get()).SyncOnBarrier(BarrierId, CallerId, Result)
```

<a id="sym-798487"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 148 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 148–152

```
151 Возвращает GetNodeController()->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, Result)
```

<a id="sym-798488"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 158 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 158–162

```
161 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798489"></a>

## FDisplayClusterFailoverNodeCtrlEditor::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 164 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 164–168

```
167 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798490"></a>

## FDisplayClusterFailoverNodeCtrlEditor::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.cpp, строка 170 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 170–174

```
173 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798491"></a>

## FDisplayClusterFailoverNodeCtrlEditor::FDisplayClusterFailoverNodeCtrlEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 19 · function

```
FDisplayClusterFailoverNodeCtrlEditor::FDisplayClusterFailoverNodeCtrlEditor(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

AST · строки 19–22

```
20 Инициализирует — : FDisplayClusterFailoverNodeCtrlBase(InNodeController) , DataCache(MakeShared<FDisplayClusterCommDataCache>())
22 Пустое тело функции.
```

<a id="sym-798492"></a>

## FDisplayClusterFailoverNodeCtrlEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 27 · prototype

```
bool FDisplayClusterFailoverNodeCtrlEditor::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798468)

Комментарий исходника

```
~ Begin IDisplayClusterFailoverNodeController
```

<a id="sym-798493"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 28 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlEditor::GetDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798469)

<a id="sym-798494"></a>

## FDisplayClusterFailoverNodeCtrlEditor::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 29 · prototype

```
bool FDisplayClusterFailoverNodeCtrlEditor::HandleFailure(const FString & FailedNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798470)

<a id="sym-798495"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 35 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798471)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798496"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798472)

<a id="sym-798497"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0799.md#sym-798473)

<a id="sym-798498"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798474)

<a id="sym-798499"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798475)

<a id="sym-798500"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798476)

<a id="sym-798501"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 41 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798477)

<a id="sym-798502"></a>

## FDisplayClusterFailoverNodeCtrlEditor::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 42 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798478)

<a id="sym-798503"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 48 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0799.md#sym-798479)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-798504"></a>

## FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 54 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798480)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-798505"></a>

## FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 60 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798481)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-798506"></a>

## FDisplayClusterFailoverNodeCtrlEditor::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 66 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798482)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-798507"></a>

## FDisplayClusterFailoverNodeCtrlEditor::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 67 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798483)

<a id="sym-798508"></a>

## FDisplayClusterFailoverNodeCtrlEditor::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 68 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798484)

<a id="sym-798509"></a>

## FDisplayClusterFailoverNodeCtrlEditor::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 69 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798485)

<a id="sym-798510"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 70 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798486)

<a id="sym-798511"></a>

## FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 71 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798487)

<a id="sym-798512"></a>

## FDisplayClusterFailoverNodeCtrlEditor::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798488)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-798513"></a>

## FDisplayClusterFailoverNodeCtrlEditor::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798489)

<a id="sym-798514"></a>

## FDisplayClusterFailoverNodeCtrlEditor::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlEditor.h, строка 79 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlEditor::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0799.md#sym-798490)

<a id="sym-798515"></a>

## UE::nDisplay::Failover::Private::GetAllNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 30 · function

```
TSet<FString> UE::nDisplay::Failover::Private::GetAllNodes()
```

AST · строки 30–36

```
32 Объявляет — TSet<FString> AllNodes;
33 Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(AllNodes)
35 Возвращает AllNodes
```

<a id="sym-798516"></a>

## UE::nDisplay::Failover::Private::GetAllNodesNoPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 39 · function

```
TSet<FString> UE::nDisplay::Failover::Private::GetAllNodesNoPrimary()
```

AST · строки 39–49

```
41 Объявляет — const IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
42 Вызывает checkSlow(ClusterMgr)
44 Объявляет — TSet<FString> AllNodes;
46 Вызывает ClusterMgr->GetNodeIds(AllNodes)
47 Вызывает AllNodes.Remove(ClusterMgr->GetPrimaryNodeId())
48 Возвращает AllNodes
```

<a id="sym-798517"></a>

## UE::nDisplay::Failover::Private::GetAllNodesExceptFor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 52 · function

```
TSet<FString> UE::nDisplay::Failover::Private::GetAllNodesExceptFor(const TSet<FString> & ExcludeSet)
```

AST · строки 52–62

```
54 Объявляет — const IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
55 Вызывает checkSlow(ClusterMgr)
57 Объявляет — TSet<FString> AllNodes;
59 Вызывает ClusterMgr->GetNodeIds(AllNodes)
60 Записывает в AllNodes значение AllNodes.Difference(ExcludeSet)
61 Возвращает AllNodes
```

<a id="sym-798518"></a>

## FDisplayClusterFailoverNodeCtrlMain::FDisplayClusterFailoverNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 66 · function

```
FDisplayClusterFailoverNodeCtrlMain::FDisplayClusterFailoverNodeCtrlMain(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

AST · строки 66–72

```
67 Инициализирует — : FDisplayClusterFailoverNodeCtrlBase(InNodeController) , ThisNodeId(GDisplayCluster->GetPrivateClusterMgr()->GetNodeId()) , ThisNodeIdName(*ThisNodeId) , FailoverSettings(MakeUnique<FDisplayClusterConfigurationFailoverSettings>())
71 Пустое тело функции.
```

<a id="sym-798519"></a>

## FDisplayClusterFailoverNodeCtrlMain::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 78 · function

```
bool FDisplayClusterFailoverNodeCtrlMain::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 78–92

```
81 Объявляет — const bool bConfigSetup = SetupFailoverConfiguration(ConfigData);
82 Если (!bConfigSetup)
84   Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "Couldn't setup failover configuration")
85   Возвращает false
89 Вызывает SetupInternals()
91 Возвращает true
```

<a id="sym-798520"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 94 · function

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlMain::GetDataCache()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AsShared()
```

<a id="sym-798521"></a>

## FDisplayClusterFailoverNodeCtrlMain::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 99 · function

```
bool FDisplayClusterFailoverNodeCtrlMain::HandleFailure(const FString & FailedNodeId)
```

AST · строки 99–209

```
101 Объявляет — FScopeLock SingleThreadOnlyLock(&FailoverCS);
103 Если (FailedNodesProcessedAlready.Contains(FailedNodeId))
106   Возвращает true
108 Иначе
111   Вызывает FailedNodesProcessedAlready.Add(FailedNodeId)
114   Вызывает FailoverSettings->PrimaryBackups.ItemNames.Remove(FailedNodeId)
117 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Reported node '%ls' failure.", *FailedNodeId)
120 Если (!FailoverSettings->bEnabled)
122   Записывает в bTerminateTransactionProcessingLoop значение true
123   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover subsystem is disabled. No failures allowed.")
124   Возвращает false
128 Если (ThisNodeId.Equals(FailedNodeId, ESearchCase::IgnoreCase))
130   Записывает в bTerminateTransactionProcessingLoop значение true
131   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "This node just failed. Terminating...")
132   Возвращает false
136 Если (FailoverSettings->CriticalNodes.ItemNames.Contains(FailedNodeId))
138   Записывает в bTerminateTransactionProcessingLoop значение true
139   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Critical node '%ls' has failed. Cluster termination is required.", *FailedNodeId)
140   Возвращает false
144 Объявляет — const FString CurrentPrimaryNodeId = GDisplayCluster->GetPrivateClusterMgr()->GetPrimaryNodeId();
145 Если (!FailedNodeId.Equals(CurrentPrimaryNodeId, ESearchCase::IgnoreCase))
147   Возвращает true
151 Объявляет — FString NodeProcessing = FailedNodeId;
154 Объявляет — UE::TRWScopeLock TransactionLock(RecoveryLock, SLT_Write);
158 Цикл с условием — while (!NodeProcessing.IsEmpty())
161   Вызывает FailoverSettings->PrimaryBackups.ItemNames.Remove(NodeProcessing)
164   Если (FailoverSettings->CriticalNodes.ItemNames.Contains(NodeProcessing))
166     Записывает в bTerminateTransactionProcessingLoop значение true
167     Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Critical node '%ls' has failed. Cluster termination is required.", *NodeProcessing)
168     Возвращает false
172   Если (ThisNodeId.Equals(NodeProcessing, ESearchCase::IgnoreCase))
174     Записывает в bTerminateTransactionProcessingLoop значение true
175     Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "This node just failed. Terminating...")
176     Возвращает false
180   Объявляет — const FString NewPrimaryId = ElectNewPrimaryNode();
181   Если (NewPrimaryId.IsEmpty())
183     Записывает в bTerminateTransactionProcessingLoop значение true
184     Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "No P-node candidates left.")
185     Возвращает false
188   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Elected new P-node: '%ls'.", *NewPrimaryId)
191   Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().Broadcast(NewPrimaryId)
194   Если (!ProcessRecovery())
197     Записывает в NodeProcessing значение NewPrimaryId
199     Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "Couldn't switch to the new P-node '%ls'. Restarting recovery cycle.", *NewPrimaryId)
201   Иначе
204     Выходит из ближайшего цикла или switch — break;
208 Возвращает true
```

<a id="sym-798522"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 215 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart()
```

AST · строки 215–231

```
217 Объявляет — static const FName TxnName = TEXT("WaitForGameStart");
218 Объявляет — static const FName BarrierName = TEXT("GameStartBarrier");
220 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, BarrierName, ThisNodeIdName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->WaitForGameStart(); } );
230 Возвращает CommResult
```

<a id="sym-798523"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart::__anond7061ba60102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 225 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart::__anond7061ba60102()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [&]
226 Возвращает GetNodeController()->WaitForGameStart()
```

<a id="sym-798524"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 233 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart()
```

AST · строки 233–249

```
235 Объявляет — static const FName TxnName = TEXT("WaitForFrameStart");
236 Объявляет — static const FName BarrierName = TEXT("FrameStartBarrier");
238 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, BarrierName, ThisNodeIdName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->WaitForFrameStart(); } );
248 Возвращает CommResult
```

<a id="sym-798525"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart::__anond7061ba60202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 243 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart::__anond7061ba60202()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&]
244 Возвращает GetNodeController()->WaitForFrameStart()
```

<a id="sym-798526"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 251 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd()
```

AST · строки 251–267

```
253 Объявляет — static const FName TxnName = TEXT("WaitForFrameEnd");
254 Объявляет — static const FName BarrierName = TEXT("FrameEndBarrier");
256 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, BarrierName, ThisNodeIdName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->WaitForFrameEnd(); } );
266 Возвращает CommResult
```

<a id="sym-798527"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd::__anond7061ba60302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 261 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd::__anond7061ba60302()
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&]
262 Возвращает GetNodeController()->WaitForFrameEnd()
```

<a id="sym-798528"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 269 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 269–291

```
271 Объявляет — static const FName TxnName = TEXT("GetTimeData");
273 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionGET( TxnName, GetTimeData_OpIsCached, [&]() // OpLoad { GetTimeData_OpLoad(OutDeltaTime, OutGameTime, OutFrameTime); }, [&]() // OpSave { GetTimeData_OpSave(OutDeltaTime, OutGameTime, OutFrameTime); }, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime); } );
290 Возвращает CommResult
```

<a id="sym-798529"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 277 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60402()
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&]
278 Вызывает GetTimeData_OpLoad(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798530"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 281 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60502()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&]
282 Вызывает GetTimeData_OpSave(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798531"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 285 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetTimeData::__anond7061ba60602()
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&]
286 Возвращает GetNodeController()->GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798532"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 293 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 293–322

```
295 Объявляет — static const TMap<EDisplayClusterSyncGroup, FName> TxnNames = { { EDisplayClusterSyncGroup::PreTick, TEXT("GetObjectsData_PreTick") }, { EDisplayClusterSyncGroup::Tick, TEXT("GetObjectsData_Tick") }, { EDisplayClusterSyncGroup::PostTick, TEXT("GetObjectsData_PostTick") } };
302 Объявляет — const FName TxnName = TxnNames[InSyncGroup];
304 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionGET( TxnName, GetObjectsData_OpIsCached(InSyncGroup), // OpIsCached [&]() // OpLoad { GetObjectsData_OpLoad(InSyncGroup, OutObjectsData); }, [&]() // OpSave { GetObjectsData_OpSave(InSyncGroup, OutObjectsData); }, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->GetObjectsData(InSyncGroup, OutObjectsData); } );
321 Возвращает CommResult
```

<a id="sym-798533"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60702

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 308 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60702()
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [&]
309 Вызывает GetObjectsData_OpLoad(InSyncGroup, OutObjectsData)
```

<a id="sym-798534"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60802

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 312 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60802()
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [&]
313 Вызывает GetObjectsData_OpSave(InSyncGroup, OutObjectsData)
```

<a id="sym-798535"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60902

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 316 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetObjectsData::__anond7061ba60902()
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [&]
317 Возвращает GetNodeController()->GetObjectsData(InSyncGroup, OutObjectsData)
```

<a id="sym-798536"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 324 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 324–348

```
328 Объявляет — static const FName TxnName = TEXT("GetEventsData");
330 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionGET( TxnName, GetEventsData_OpIsCached, [&]() // OpLoad { GetEventsData_OpLoad(OutJsonEvents, OutBinaryEvents); }, [&]() // OpSave { GetEventsData_OpSave(OutJsonEvents, OutBinaryEvents); }, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->GetEventsData(OutJsonEvents, OutBinaryEvents); } );
347 Возвращает CommResult
```

<a id="sym-798537"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60a02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 334 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60a02()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&]
335 Вызывает GetEventsData_OpLoad(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798538"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60b02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 338 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60b02()
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [&]
339 Вызывает GetEventsData_OpSave(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798539"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60c02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 342 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetEventsData::__anond7061ba60c02()
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [&]
343 Возвращает GetNodeController()->GetEventsData(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798540"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 350 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 350–372

```
352 Объявляет — static const FName TxnName = TEXT("GetNativeInputData");
354 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionGET( TxnName, GetNativeInputData_OpIsCached, [&]() // OpLoad { GetNativeInputData_OpLoad(OutNativeInputData); }, [&]() // OpSave { GetNativeInputData_OpSave(OutNativeInputData); }, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->GetNativeInputData(OutNativeInputData); } );
371 Возвращает CommResult
```

<a id="sym-798541"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60d02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 358 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60d02()
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [&]
359 Вызывает GetNativeInputData_OpLoad(OutNativeInputData)
```

<a id="sym-798542"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60e02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 362 · function

```
FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60e02()
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [&]
363 Вызывает GetNativeInputData_OpSave(OutNativeInputData)
```

<a id="sym-798543"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60f02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 366 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData::__anond7061ba60f02()
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [&]
367 Возвращает GetNodeController()->GetNativeInputData(OutNativeInputData)
```

<a id="sym-798544"></a>

## FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 374 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 374–389

```
376 Объявляет — static const FName TxnName = TEXT("PropagateStatesData");
377 Объявляет — static const FName BarrierName = TEXT("SyncStatesBarrier");
379 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, BarrierName, ThisNodeIdName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->PropagateStatesData(InLocalStatesData, OutClusterStatesData); });
388 Возвращает CommResult
```

<a id="sym-798545"></a>

## FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData::__anond7061ba61002

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 384 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData::__anond7061ba61002()
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [&]
385 Возвращает GetNodeController()->PropagateStatesData(InLocalStatesData, OutClusterStatesData)
```

<a id="sym-798546"></a>

## FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 395 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier()
```

AST · строки 395–411

```
397 Объявляет — static const FName TxnName = TEXT("WaitForPresent");
398 Объявляет — static const FName BarrierName = TEXT("PresentBarrier");
400 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, BarrierName, ThisNodeIdName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->SynchronizeOnBarrier(); } );
410 Возвращает CommResult
```

<a id="sym-798547"></a>

## FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier::__anond7061ba61102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 405 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier::__anond7061ba61102()
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [&]
406 Возвращает GetNodeController()->SynchronizeOnBarrier()
```

<a id="sym-798548"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 417 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 417–429

```
419 Объявляет — static const FName TxnName = TEXT("EmitClusterEventJson");
421 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionPUSH( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->EmitClusterEventJson(Event); });
428 Возвращает CommResult
```

<a id="sym-798549"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson::__anond7061ba61202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 424 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson::__anond7061ba61202()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&]
425 Возвращает GetNodeController()->EmitClusterEventJson(Event)
```

<a id="sym-798550"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 435 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 435–447

```
437 Объявляет — static const FName TxnName = TEXT("EmitClusterEventBinary");
439 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionPUSH( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->EmitClusterEventBinary(Event); });
446 Возвращает CommResult
```

<a id="sym-798551"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary::__anond7061ba61302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 442 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary::__anond7061ba61302()
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — [&]
443 Возвращает GetNodeController()->EmitClusterEventBinary(Event)
```

<a id="sym-798552"></a>

## FDisplayClusterFailoverNodeCtrlMain::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 453 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 453–466

```
455 Объявляет — static const FName TxnName = TEXT("CreateBarrier");
457 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionMCAST( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, Result); }, UE::nDisplay::Failover::Private::GetAllNodes());
465 Возвращает CommResult
```

<a id="sym-798553"></a>

## FDisplayClusterFailoverNodeCtrlMain::CreateBarrier::__anond7061ba61402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 460 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::CreateBarrier::__anond7061ba61402()
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [&]
461 Возвращает GetNodeController()->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, Result)
```

<a id="sym-798554"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 468 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 468–480

```
470 Объявляет — static const FName TxnName = TEXT("WaitUntilBarrierIsCreated");
472 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionPUSH( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->WaitUntilBarrierIsCreated(BarrierId, Result); });
479 Возвращает CommResult
```

<a id="sym-798555"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated::__anond7061ba61502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 475 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated::__anond7061ba61502()
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [&]
476 Возвращает GetNodeController()->WaitUntilBarrierIsCreated(BarrierId, Result)
```

<a id="sym-798556"></a>

## FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 482 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 482–494

```
484 Объявляет — static const FName TxnName = TEXT("IsBarrierAvailable");
486 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionPUSH( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->IsBarrierAvailable(BarrierId, Result); });
493 Возвращает CommResult
```

<a id="sym-798557"></a>

## FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable::__anond7061ba61602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 489 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable::__anond7061ba61602()
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [&]
490 Возвращает GetNodeController()->IsBarrierAvailable(BarrierId, Result)
```

<a id="sym-798558"></a>

## FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 496 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 496–509

```
498 Объявляет — static const FName TxnName = TEXT("ReleaseBarrier");
500 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionMCAST( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->ReleaseBarrier(BarrierId, Result); }, UE::nDisplay::Failover::Private::GetAllNodes());
508 Возвращает CommResult
```

<a id="sym-798559"></a>

## FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier::__anond7061ba61702

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 503 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier::__anond7061ba61702()
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — [&]
504 Возвращает GetNodeController()->ReleaseBarrier(BarrierId, Result)
```

<a id="sym-798560"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 511 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 511–525

```
513 Объявляет — const FName TxnName = *FString::Printf(TEXT("GPBSync::%s::%s"), *BarrierId, *CallerId);
515 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, *BarrierId, *CallerId, [&]() -> EDisplayClusterCommResult // OpSendReq { return static_cast<IDisplayClusterProtocolGenericBarrier&>(GetNodeController().Get()).SyncOnBarrier(BarrierId, CallerId, Result); });
524 Возвращает CommResult
```

<a id="sym-798561"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier::__anond7061ba61802

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 520 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier::__anond7061ba61802()
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [&]
521 Возвращает static_cast<IDisplayClusterProtocolGenericBarrier&>(GetNodeController().Get()).SyncOnBarrier(BarrierId, CallerId, Result)
```

<a id="sym-798562"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 527 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 527–541

```
529 Объявляет — const FName TxnName = *FString::Printf(TEXT("GPBSync::%s::%s"), *BarrierId, *CallerId);
531 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionSYNC( TxnName, *BarrierId, *CallerId, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, Result); });
540 Возвращает CommResult
```

<a id="sym-798563"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData::__anond7061ba61902

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 536 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData::__anond7061ba61902()
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [&]
537 Возвращает GetNodeController()->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, Result)
```

<a id="sym-798564"></a>

## FDisplayClusterFailoverNodeCtrlMain::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 547 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 547–553

```
552 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-798565"></a>

## FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 555 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 555–567

```
557 Объявляет — static const FName TxnName = TEXT("PostFailureNegotiate");
559 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionRECOVERY( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->PostFailureNegotiate(InOutRecoveryData); });
566 Возвращает CommResult
```

<a id="sym-798566"></a>

## FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate::__anond7061ba61a02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 562 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate::__anond7061ba61a02()
```

Лямбда AST · строки 562–564

```
561 Захват лямбды — [&]
563 Возвращает GetNodeController()->PostFailureNegotiate(InOutRecoveryData)
```

<a id="sym-798567"></a>

## FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 569 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 569–583

```
571 Объявляет — static const FName TxnName = TEXT("RequestNodeDrop");
573 Объявляет — const EDisplayClusterCommResult CommResult = ProcessTransactionMCAST( TxnName, [&]() -> EDisplayClusterCommResult // OpSendReq { return GetNodeController()->RequestNodeDrop(NodeId, DropReason); }, // Send to this node only { NodeId });
582 Возвращает CommResult
```

<a id="sym-798568"></a>

## FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop::__anond7061ba61b02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 576 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop::__anond7061ba61b02()
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — [&]
577 Возвращает GetNodeController()->RequestNodeDrop(NodeId, DropReason)
```

<a id="sym-798569"></a>

## FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop::__anond7061ba61c02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 580 · function

```
EDisplayClusterCommResult{}, FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop::__anond7061ba61c02()
```

Комментарий исходника

```
Send to this node only
```

<a id="sym-798570"></a>

## FDisplayClusterFailoverNodeCtrlMain::SetupFailoverConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 589 · function

```
bool FDisplayClusterFailoverNodeCtrlMain::SetupFailoverConfiguration(const UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 589–605

```
591 Вызывает checkSlow(ConfigData && ConfigData->Cluster)
593 Если (!ConfigData || !ConfigData->Cluster)
595   Вызывает UE_LOGF(LogDisplayClusterFailover, Error, "Invalid configuration data")
596   Возвращает false
600 Записывает в *FailoverSettings значение ConfigData->Cluster->Failover
602 Вызывает LogFailoverConfiguration(*FailoverSettings)
604 Возвращает true
```

<a id="sym-798571"></a>

## FDisplayClusterFailoverNodeCtrlMain::LogFailoverConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 607 · function

```
void FDisplayClusterFailoverNodeCtrlMain::LogFailoverConfiguration(const FDisplayClusterConfigurationFailoverSettings & FailoverCfg)
```

AST · строки 607–624

```
609 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover config: Failover Enabled = %d", FailoverCfg.bEnabled ? 1 : 0)
611 Объявляет — const int32 PrioritizedBackupsNum = FailoverCfg.PrimaryBackups.ItemNames.Num();
612 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover config: Prioritized primary backups (%d items):", PrioritizedBackupsNum)
613 Цикл — for (int32 Idx = 0; Idx < PrioritizedBackupsNum; ++Idx)
615   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover config: Prio-backup [%2d]: %ls", Idx, *FailoverCfg.PrimaryBackups.ItemNames[Idx])
618 Объявляет — const int32 CriticalNodesNum = FailoverCfg.CriticalNodes.ItemNames.Num();
619 Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover config: Critical nodes (%d items):", CriticalNodesNum)
620 Цикл — for (int32 Idx = 0; Idx < CriticalNodesNum; ++Idx)
622   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Failover config: Critical node [%2d]: %ls", Idx, *FailoverCfg.CriticalNodes.ItemNames[Idx])
```

<a id="sym-798572"></a>

## FDisplayClusterFailoverNodeCtrlMain::SetupInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 626 · function

```
void FDisplayClusterFailoverNodeCtrlMain::SetupInternals()
```

AST · строки 626–645

```
629 Объявляет — TSet<FString> NodeIds;
630 Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(NodeIds)
633 Объявляет — const TSet<FString> OrigBackupNodes(FailoverSettings->PrimaryBackups.ItemNames);
634 Объявляет — const TSet<FString> ValidBackupNodes = OrigBackupNodes.Intersect(NodeIds);
635 Объявляет — const TSet<FString> InvalidBackupNodes = OrigBackupNodes.Difference(ValidBackupNodes);
638 Перебор — for (const FString& InvalidBackupNode : InvalidBackupNodes)
640   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Found invalid backup node '%ls'. Removing it from the backup list.", *InvalidBackupNode)
644 Записывает в FailoverSettings->PrimaryBackups.ItemNames значение ValidBackupNodes.Array()
```

<a id="sym-798573"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessRecovery

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 647 · function

```
bool FDisplayClusterFailoverNodeCtrlMain::ProcessRecovery()
```

AST · строки 647–665

```
650 Объявляет — TArray<uint8> InOutRecoveryData;
651 Вызывает GenerateNodeSyncState(InOutRecoveryData)
655 Если (PostFailureNegotiate(InOutRecoveryData) != EDisplayClusterCommResult::Ok)
657   Вызывает UE_LOGF(LogDisplayClusterFailover, Warning, "Failed to process recovery syncrhonization")
658   Возвращает false
662 Вызывает UpdateClusterSyncState(InOutRecoveryData)
664 Возвращает true
```

<a id="sym-798574"></a>

## FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 667 · function

```
FString FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode()
```

AST · строки 667–701

```
669 Объявляет — FString NewPrimaryId;
672 Если (!FailoverSettings->bEnabled)
674   Возвращает NewPrimaryId
678 Объявляет — const int32 PrioritizedBackupsNum = FailoverSettings->PrimaryBackups.ItemNames.Num();
681 Если (PrioritizedBackupsNum > 0)
683   Записывает в NewPrimaryId значение FailoverSettings->PrimaryBackups.ItemNames[0]
686 Иначе
689   Объявляет — TArray<FString> NodeIds;
690   Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(NodeIds)
693   Если (NodeIds.Num() > 0)
695     Вызывает NodeIds.Sort([](const FString& LHS, const FString& RHS) { return LHS < RHS; })
696     Записывает в NewPrimaryId значение NodeIds[0]
700 Возвращает NewPrimaryId
```

<a id="sym-798575"></a>

## FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode::__anond7061ba61d02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 695 · function

```
FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode::__anond7061ba61d02(const FString& LHS, const FString& RHS)
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — []
695 Возвращает LHS < RHS
```

<a id="sym-798576"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 703 · function

```
uint64 FDisplayClusterFailoverNodeCtrlMain::GetTransactionCounter(const FName & TransactionName)
```

AST · строки 703–707

```
705 Объявляет — FScopeLock Lock(&TransactionCoutnerCS);
706 Возвращает TransactionCoutner.FindOrAdd(TransactionName, 0)
```

<a id="sym-798577"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetAndIncrementTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 709 · function

```
uint64 FDisplayClusterFailoverNodeCtrlMain::GetAndIncrementTransactionCounter(const FName & TransactionName)
```

AST · строки 709–713

```
711 Объявляет — FScopeLock Lock(&TransactionCoutnerCS);
712 Возвращает TransactionCoutner.FindOrAdd(TransactionName, 0)++
```

<a id="sym-798578"></a>

## FDisplayClusterFailoverNodeCtrlMain::IncrementTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 715 · function

```
void FDisplayClusterFailoverNodeCtrlMain::IncrementTransactionCounter(const FName & TransactionName)
```

AST · строки 715–719

```
717 Объявляет — FScopeLock Lock(&TransactionCoutnerCS);
718 Операция — TransactionCoutner.FindOrAdd(TransactionName, 0)++
```

<a id="sym-798579"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionGET

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 721 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionGET(const FName & TransactionName,const FOpIsCached & OpIsCached,const FOpCacheWrapper & OpCacheLoad,const FOpCacheWrapper & OpCacheSave,const FOpSendReq & OpSendReq)
```

AST · строки 721–793

```
728 Объявляет — EDisplayClusterCommResult CommResult = EDisplayClusterCommResult::InternalError;
730 Объявляет — const uint64 CurrentTransactionNum = GetTransactionCounter(TransactionName);
732 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn GET beg: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
738 Цикл с условием — while (!bTerminateTransactionProcessingLoop && !IsEngineExitRequested())
740   Объявляет — FString TxnTargetNode;
744   Объявляет — UE::TRWScopeLock Lock(RecoveryLock, SLT_ReadOnly);
747   Если (::Invoke(OpIsCached))
749     Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn GET@%ls: %ls [%llu] - using cached data", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
752     Вызывает ::Invoke(OpCacheLoad)
754     Записывает в CommResult значение EDisplayClusterCommResult::Ok
755     Выходит из ближайшего цикла или switch — break;
758   Иначе
761     Записывает в TxnTargetNode значение GDisplayCluster->GetPrivateClusterMgr()->GetPrimaryNodeId()
764     Записывает в FDisplayClusterCtrlContext::Get().TargetNodeId значение *TxnTargetNode
766     Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn GET@%ls: %ls [%llu] - sending request", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
770     Записывает в CommResult значение ::Invoke(OpSendReq)
773     Если (CommResult == EDisplayClusterCommResult::Ok)
775       Вызывает ::Invoke(OpCacheSave)
776       Выходит из ближайшего цикла или switch — break;
781   Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn GET@%ls: %ls [%llu] - request failed", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
785   Вызывает GDisplayCluster->GetPrivateClusterMgr()->DropNode(TxnTargetNode, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
788 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn GET end: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
790 Вызывает IncrementTransactionCounter(TransactionName)
792 Возвращает CommResult
```

<a id="sym-798580"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionPUSH

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 795 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionPUSH(const FName & TransactionName,const FOpSendReq & OpSendReq)
```

AST · строки 795–848

```
799 Объявляет — EDisplayClusterCommResult CommResult = EDisplayClusterCommResult::InternalError;
801 Объявляет — const uint64 CurrentTransactionNum = GetTransactionCounter(TransactionName);
803 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn PUSH beg: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
809 Цикл с условием — while (!bTerminateTransactionProcessingLoop && !IsEngineExitRequested())
811   Объявляет — FString TxnTargetNode;
815   Объявляет — UE::TRWScopeLock Lock(RecoveryLock, SLT_ReadOnly);
818   Записывает в TxnTargetNode значение GDisplayCluster->GetPrivateClusterMgr()->GetPrimaryNodeId()
821   Записывает в FDisplayClusterCtrlContext::Get().TargetNodeId значение *TxnTargetNode
823   Вызывает UE_LOGF(LogDisplayClusterFailover, VeryVerbose, "Txn PUSH@%ls: %ls [%llu] - sending request", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
827   Записывает в CommResult значение ::Invoke(OpSendReq)
830   Если (CommResult == EDisplayClusterCommResult::Ok)
832     Выходит из ближайшего цикла или switch — break;
836   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Txn PUSH@%ls: %ls [%llu] - request failed", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
840   Вызывает GDisplayCluster->GetPrivateClusterMgr()->DropNode(TxnTargetNode, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
843 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn PUSH end: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
845 Вызывает IncrementTransactionCounter(TransactionName)
847 Возвращает CommResult
```

<a id="sym-798581"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionSYNC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 850 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionSYNC(const FName & TransactionName,const FName & BarrierId,const FName & CallerId,const FOpSendReq & OpSendReq)
```

AST · строки 850–923

```
856 Объявляет — EDisplayClusterCommResult CommResult = EDisplayClusterCommResult::InternalError;
858 Объявляет — const uint64 CurrentTransactionNum = GetTransactionCounter(TransactionName);
860 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn SYNC beg: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
866 Цикл с условием — while (!bTerminateTransactionProcessingLoop && !IsEngineExitRequested())
868   Объявляет — FString TxnTargetNode;
872   Объявляет — UE::TRWScopeLock Lock(RecoveryLock, SLT_ReadOnly);
875   Если (::Invoke(OpGetBarrierOpen, BarrierId, CallerId))
877     Вызывает UE_LOGF(LogDisplayClusterFailover, VeryVerbose, "Txn SYNC@%ls: %ls [%llu] - using cached data", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
881     Вызывает ::Invoke(OpAdvanceBarrierCounter, BarrierId, CallerId)
883     Записывает в CommResult значение EDisplayClusterCommResult::Ok
884     Выходит из ближайшего цикла или switch — break;
887   Иначе
890     Записывает в TxnTargetNode значение GDisplayCluster->GetPrivateClusterMgr()->GetPrimaryNodeId()
893     Записывает в FDisplayClusterCtrlContext::Get().TargetNodeId значение *TxnTargetNode
895     Вызывает UE_LOGF(LogDisplayClusterFailover, VeryVerbose, "Txn SYNC@%ls: %ls [%llu] - sending request", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
899     Записывает в CommResult значение ::Invoke(OpSendReq)
902     Если (CommResult == EDisplayClusterCommResult::Ok)
905       Вызывает ::Invoke(OpAdvanceBarrierCounter, BarrierId, CallerId)
906       Выходит из ближайшего цикла или switch — break;
911   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Txn SYNC@%ls: %ls [%llu] - request failed", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
915   Вызывает GDisplayCluster->GetPrivateClusterMgr()->DropNode(TxnTargetNode, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
918 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn SYNC end: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
920 Вызывает IncrementTransactionCounter(TransactionName)
922 Возвращает CommResult
```

<a id="sym-798582"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionMCAST

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 925 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionMCAST(const FName & TransactionName,const FOpSendReq & OpSendReq,const TSet<FString> & TargetNodes)
```

AST · строки 925–978

```
930 Объявляет — EDisplayClusterCommResult CommResult = EDisplayClusterCommResult::InternalError;
932 Объявляет — const uint64 CurrentTransactionNum = GetTransactionCounter(TransactionName);
934 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn MCAST beg: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
938 Перебор — for (const FString& TxnTargetNode : TargetNodes)
941   Если (bTerminateTransactionProcessingLoop || IsEngineExitRequested())
943     Выходит из ближайшего цикла или switch — break;
948   Объявляет — UE::TRWScopeLock Lock(RecoveryLock, SLT_ReadOnly);
951   Записывает в FDisplayClusterCtrlContext::Get().TargetNodeId значение *TxnTargetNode
953   Вызывает UE_LOGF(LogDisplayClusterFailover, VeryVerbose, "Txn MCAST@%ls: %ls [%llu] - sending request", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
957   Записывает в CommResult значение ::Invoke(OpSendReq)
960   Если (CommResult == EDisplayClusterCommResult::Ok)
962     Переходит к следующей итерации — continue;
966   Вызывает UE_LOGF(LogDisplayClusterFailover, Log, "Txn MCAST@%ls: %ls [%llu] - request failed", *TxnTargetNode, *TransactionName.ToString(), CurrentTransactionNum)
970   Вызывает GDisplayCluster->GetPrivateClusterMgr()->DropNode(TxnTargetNode, IPDisplayClusterClusterManager::ENodeDropReason::Failed)
973 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "Txn MCAST end: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
975 Вызывает IncrementTransactionCounter(TransactionName)
977 Возвращает CommResult
```

<a id="sym-798583"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionRECOVERY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.cpp, строка 980 · function

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionRECOVERY(const FName & TransactionName,const FOpSendReq & OpSendReq)
```

AST · строки 980–1004

```
985 Объявляет — const FString TxnTargetNode = GDisplayCluster->GetPrivateClusterMgr()->GetPrimaryNodeId();
987 Объявляет — const uint64 CurrentTransactionNum = GetTransactionCounter(TransactionName);
989 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "RECOVERY beg: %ls [%llu] - requesting data from '%ls'", *TransactionName.ToString(), CurrentTransactionNum, *TxnTargetNode)
993 Записывает в FDisplayClusterCtrlContext::Get().TargetNodeId значение *TxnTargetNode
996 Объявляет — const EDisplayClusterCommResult CommResult = ::Invoke(OpSendReq);
998 Вызывает UE_LOGF(LogDisplayClusterFailover, Verbose, "RECOVERY end: %ls [%llu]", *TransactionName.ToString(), CurrentTransactionNum)
1001 Вызывает IncrementTransactionCounter(TransactionName)
1003 Возвращает CommResult
```

<a id="sym-798584"></a>

## FDisplayClusterFailoverNodeCtrlMain::FDisplayClusterFailoverNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 32 · prototype

```
FDisplayClusterFailoverNodeCtrlMain::FDisplayClusterFailoverNodeCtrlMain(TSharedRef<IDisplayClusterClusterNodeController> & InNodeController)
```

[Разбор связанной реализации](symbols-0799.md#sym-798518)

<a id="sym-798585"></a>

## FDisplayClusterFailoverNodeCtrlMain::~FDisplayClusterFailoverNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 33 · prototype

```
FDisplayClusterFailoverNodeCtrlMain::~FDisplayClusterFailoverNodeCtrlMain()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798586"></a>

## FDisplayClusterFailoverNodeCtrlMain::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 38 · prototype

```
bool FDisplayClusterFailoverNodeCtrlMain::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798519)

Комментарий исходника

```
~ Begin IDisplayClusterFailoverNodeController
```

<a id="sym-798587"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 39 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> FDisplayClusterFailoverNodeCtrlMain::GetDataCache()
```

[Разбор связанной реализации](symbols-0799.md#sym-798520)

<a id="sym-798588"></a>

## FDisplayClusterFailoverNodeCtrlMain::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 40 · prototype

```
bool FDisplayClusterFailoverNodeCtrlMain::HandleFailure(const FString & FailedNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798521)

<a id="sym-798589"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 46 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798522)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798590"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 47 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798524)

<a id="sym-798591"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 48 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0799.md#sym-798526)

<a id="sym-798592"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 49 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798528)

<a id="sym-798593"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 50 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798532)

<a id="sym-798594"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 51 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798536)

<a id="sym-798595"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 52 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798540)

<a id="sym-798596"></a>

## FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 53 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798544)

<a id="sym-798597"></a>

## FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 59 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0799.md#sym-798546)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-798598"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 65 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798548)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-798599"></a>

## FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 71 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0799.md#sym-798550)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-798600"></a>

## FDisplayClusterFailoverNodeCtrlMain::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798552)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-798601"></a>

## FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798554)

<a id="sym-798602"></a>

## FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 79 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798556)

<a id="sym-798603"></a>

## FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 80 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798558)

<a id="sym-798604"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 81 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798560)

<a id="sym-798605"></a>

## FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 82 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0799.md#sym-798562)

<a id="sym-798606"></a>

## FDisplayClusterFailoverNodeCtrlMain::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 88 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798564)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-798607"></a>

## FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 89 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798565)

<a id="sym-798608"></a>

## FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 90 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0799.md#sym-798567)

<a id="sym-798609"></a>

## FDisplayClusterFailoverNodeCtrlMain::SetupFailoverConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 96 · prototype

```
bool FDisplayClusterFailoverNodeCtrlMain::SetupFailoverConfiguration(const UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798570)

Комментарий исходника

```
An auxiliary initialization function to process failover configuration setup
```

<a id="sym-798610"></a>

## FDisplayClusterFailoverNodeCtrlMain::LogFailoverConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 99 · prototype

```
void FDisplayClusterFailoverNodeCtrlMain::LogFailoverConfiguration(const FDisplayClusterConfigurationFailoverSettings & FailoverCfg)
```

[Разбор связанной реализации](symbols-0799.md#sym-798571)

Комментарий исходника

```
Reports configuration to the log stream
```

<a id="sym-798611"></a>

## FDisplayClusterFailoverNodeCtrlMain::SetupInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 102 · prototype

```
void FDisplayClusterFailoverNodeCtrlMain::SetupInternals()
```

[Разбор связанной реализации](symbols-0799.md#sym-798572)

Комментарий исходника

```
Initialize other internals
```

<a id="sym-798612"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessRecovery

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 105 · prototype

```
bool FDisplayClusterFailoverNodeCtrlMain::ProcessRecovery()
```

[Разбор связанной реализации](symbols-0799.md#sym-798573)

Комментарий исходника

```
Implements cluster recovery after primary failure
```

<a id="sym-798613"></a>

## FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 108 · prototype

```
FString FDisplayClusterFailoverNodeCtrlMain::ElectNewPrimaryNode()
```

[Разбор связанной реализации](symbols-0799.md#sym-798574)

Комментарий исходника

```
Elects new primary node if possible
```

<a id="sym-798614"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 111 · prototype

```
uint64 FDisplayClusterFailoverNodeCtrlMain::GetTransactionCounter(const FName & TransactionName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798576)

Комментарий исходника

```
Returns current transaction count
```

<a id="sym-798615"></a>

## FDisplayClusterFailoverNodeCtrlMain::GetAndIncrementTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 114 · prototype

```
uint64 FDisplayClusterFailoverNodeCtrlMain::GetAndIncrementTransactionCounter(const FName & TransactionName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798577)

Комментарий исходника

```
Returns current transaction count, and increments it
```

<a id="sym-798616"></a>

## FDisplayClusterFailoverNodeCtrlMain::IncrementTransactionCounter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 117 · prototype

```
void FDisplayClusterFailoverNodeCtrlMain::IncrementTransactionCounter(const FName & TransactionName)
```

[Разбор связанной реализации](symbols-0799.md#sym-798578)

Комментарий исходника

```
Increments transaction counter
```

<a id="sym-798617"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionGET

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 134 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionGET(const FName & TransactionName,const FOpIsCached & OpIsCached,const FOpCacheWrapper & OpCacheLoad,const FOpCacheWrapper & OpCacheSave,const FOpSendReq & OpSendReq)
```

[Разбор связанной реализации](symbols-0799.md#sym-798579)

Комментарий исходника

```
GET type of transactions

Retrieves data from the current P-node or the cache. Updates the local cache
upon successfully receiving data from the P-node. Initiates the failure
handling procedure if the P-node fails.
```

<a id="sym-798618"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionPUSH

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 149 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionPUSH(const FName & TransactionName,const FOpSendReq & OpSendReq)
```

[Разбор связанной реализации](symbols-0799.md#sym-798580)

Комментарий исходника

```
PUSH type of transactions

This type of transaction is used to send data to the P-node. It is also used
for trivial communication messages that neither send any data nor expect
to receive any in return.
```

<a id="sym-798619"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionSYNC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 161 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionSYNC(const FName & TransactionName,const FName & BarrierId,const FName & CallerId,const FOpSendReq & OpSendReq)
```

[Разбор связанной реализации](symbols-0799.md#sym-798581)

Комментарий исходника

```
SYNC type of transactions

Used for barrier synchronzation. Remembers successfull synchronization attempts.
It also uses the cluster synchronization state to decide whether synchronization
on a specified barrier is necessary at the moment.
```

<a id="sym-798620"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionMCAST

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 173 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionMCAST(const FName & TransactionName,const FOpSendReq & OpSendReq,const TSet<FString> & TargetNodes)
```

[Разбор связанной реализации](symbols-0799.md#sym-798582)

Комментарий исходника

```
MCAST type of transactions

Used for multicast calls. Each node call is performed as a separate transaction.
```

<a id="sym-798621"></a>

## FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionRECOVERY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/DisplayClusterFailoverNodeCtrlMain.h, строка 186 · prototype

```
EDisplayClusterCommResult FDisplayClusterFailoverNodeCtrlMain::ProcessTransactionRECOVERY(const FName & TransactionName,const FOpSendReq & OpSendReq)
```

[Разбор связанной реализации](symbols-0799.md#sym-798583)

Комментарий исходника

```
RECOVERY type of transactions

The transactions of this type are used during failure handling procedure. Unlike any other
transaction type, this one is performed in exclusive mode (Write Lock), therefore no other
transaction allowed to run simultaneously.
```

<a id="sym-798622"></a>

## IDisplayClusterFailoverNodeController::~IDisplayClusterFailoverNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/IDisplayClusterFailoverNodeController.h, строка 29 · prototype

```
IDisplayClusterFailoverNodeController::~IDisplayClusterFailoverNodeController()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798623"></a>

## IDisplayClusterFailoverNodeController::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/IDisplayClusterFailoverNodeController.h, строка 34 · prototype

```
bool IDisplayClusterFailoverNodeController::Initialize(const UDisplayClusterConfigurationData * ConfigData)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798624"></a>

## IDisplayClusterFailoverNodeController::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/IDisplayClusterFailoverNodeController.h, строка 37 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> IDisplayClusterFailoverNodeController::GetDataCache()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798625"></a>

## IDisplayClusterFailoverNodeController::HandleFailure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Failover/IDisplayClusterFailoverNodeController.h, строка 40 · prototype

```
bool IDisplayClusterFailoverNodeController::HandleFailure(const FString & FailedNodeId)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798626"></a>

## IPDisplayClusterClusterManager::~IPDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 26 · prototype

```
IPDisplayClusterClusterManager::~IPDisplayClusterClusterManager()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798627"></a>

## IPDisplayClusterClusterManager::GetNetApi

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 40 · prototype

```
FDisplayClusterNetApiFacade & IPDisplayClusterClusterManager::GetNetApi()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798628"></a>

## IPDisplayClusterClusterManager::GetNodeController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 43 · prototype

```
TSharedRef<IDisplayClusterClusterNodeController> IPDisplayClusterClusterManager::GetNodeController()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798629"></a>

## IPDisplayClusterClusterManager::GetDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 46 · prototype

```
TSharedRef<FDisplayClusterCommDataCache> IPDisplayClusterClusterManager::GetDataCache()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798630"></a>

## IPDisplayClusterClusterManager::GetNodeService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 49 · prototype

```
TWeakPtr<FDisplayClusterService> IPDisplayClusterClusterManager::GetNodeService(const FName & ServiceName)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798631"></a>

## IPDisplayClusterClusterManager::DropNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 52 · prototype

```
bool IPDisplayClusterClusterManager::DropNode(const FString & NodeId,ENodeDropReason DropReason)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798632"></a>

## IPDisplayClusterClusterManager::SyncTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 57 · prototype

```
void IPDisplayClusterClusterManager::SyncTimeData()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798633"></a>

## IPDisplayClusterClusterManager::CacheTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 60 · prototype

```
void IPDisplayClusterClusterManager::CacheTimeData()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798634"></a>

## IPDisplayClusterClusterManager::ExportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 63 · prototype

```
void IPDisplayClusterClusterManager::ExportTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798635"></a>

## IPDisplayClusterClusterManager::ImportTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 66 · prototype

```
void IPDisplayClusterClusterManager::ImportTimeData(const double & InDeltaTime,const double & InGameTime,const TOptional<FQualifiedFrameTime> & InFrameTime)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798636"></a>

## IPDisplayClusterClusterManager::SyncStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 71 · prototype

```
void IPDisplayClusterClusterManager::SyncStates()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798637"></a>

## IPDisplayClusterClusterManager::SyncObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 76 · prototype

```
void IPDisplayClusterClusterManager::SyncObjects(EDisplayClusterSyncGroup SyncGroup)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798638"></a>

## IPDisplayClusterClusterManager::CacheObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 79 · prototype

```
void IPDisplayClusterClusterManager::CacheObjects(EDisplayClusterSyncGroup SyncGroup)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798639"></a>

## IPDisplayClusterClusterManager::ExportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 82 · prototype

```
void IPDisplayClusterClusterManager::ExportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798640"></a>

## IPDisplayClusterClusterManager::ImportObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 85 · prototype

```
void IPDisplayClusterClusterManager::ImportObjectsData(const EDisplayClusterSyncGroup InSyncGroup,const TMap<FString,TArray<uint8>> & InObjectsData)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798641"></a>

## IPDisplayClusterClusterManager::SyncEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 90 · prototype

```
void IPDisplayClusterClusterManager::SyncEvents()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798642"></a>

## IPDisplayClusterClusterManager::CacheEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 93 · prototype

```
void IPDisplayClusterClusterManager::CacheEvents()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798643"></a>

## IPDisplayClusterClusterManager::ExportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 96 · prototype

```
void IPDisplayClusterClusterManager::ExportEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798644"></a>

## IPDisplayClusterClusterManager::ImportEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 99 · prototype

```
void IPDisplayClusterClusterManager::ImportEventsData(const TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & InJsonEvents,const TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & InBinaryEvents)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798645"></a>

## IPDisplayClusterClusterManager::ExportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 104 · prototype

```
void IPDisplayClusterClusterManager::ExportNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798646"></a>

## IPDisplayClusterClusterManager::ImportNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/IPDisplayClusterClusterManager.h, строка 107 · prototype

```
void IPDisplayClusterClusterManager::ImportNativeInputData(TMap<FString,TArray<uint8>> & InNativeInputData)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-798647"></a>

## FClientAPIBase::FClientAPIBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 16 · function

```
FClientAPIBase::FClientAPIBase(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 16–18

```
17 Инициализирует — : FailoverController(InFailoverController)
18 Пустое тело функции.
```

<a id="sym-798648"></a>

## FClientAPIBase::GetFailoverController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 23 · function

```
TSharedRef<IDisplayClusterFailoverNodeController> & FClientAPIBase::GetFailoverController()
```

Границы Ctags · строки 23–26

```
25 Возвращает FailoverController
```

<a id="sym-798649"></a>

## FClusterSyncAPI::FClusterSyncAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 45 · function

```
FClusterSyncAPI::FClusterSyncAPI(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 45–47

```
46 Инициализирует — : FClientAPIBase(InFailoverController)
47 Пустое тело функции.
```

<a id="sym-798650"></a>

## FClusterSyncAPI::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 54 · function

```
EDisplayClusterCommResult FClusterSyncAPI::WaitForGameStart()
```

AST · строки 54–58

```
56 Вызывает checkSlow(IsInGameThread())
57 Возвращает GetFailoverController()->WaitForGameStart()
```

<a id="sym-798651"></a>

## FClusterSyncAPI::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 61 · function

```
EDisplayClusterCommResult FClusterSyncAPI::WaitForFrameStart()
```

AST · строки 61–65

```
63 Вызывает checkSlow(IsInGameThread())
64 Возвращает GetFailoverController()->WaitForFrameStart()
```

<a id="sym-798652"></a>

## FClusterSyncAPI::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 68 · function

```
EDisplayClusterCommResult FClusterSyncAPI::WaitForFrameEnd()
```

AST · строки 68–72

```
70 Вызывает checkSlow(IsInGameThread())
71 Возвращает GetFailoverController()->WaitForFrameEnd()
```

<a id="sym-798653"></a>

## FClusterSyncAPI::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 75 · function

```
EDisplayClusterCommResult FClusterSyncAPI::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 75–79

```
77 Вызывает checkSlow(IsInGameThread())
78 Возвращает GetFailoverController()->GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-798654"></a>

## FClusterSyncAPI::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 82 · function

```
EDisplayClusterCommResult FClusterSyncAPI::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 82–86

```
84 Вызывает checkSlow(IsInGameThread())
85 Возвращает GetFailoverController()->GetObjectsData(InSyncGroup, OutObjectsData)
```

<a id="sym-798655"></a>

## FClusterSyncAPI::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 89 · function

```
EDisplayClusterCommResult FClusterSyncAPI::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 89–95

```
93 Вызывает checkSlow(IsInGameThread())
94 Возвращает GetFailoverController()->GetEventsData(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-798656"></a>

## FClusterSyncAPI::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 98 · function

```
EDisplayClusterCommResult FClusterSyncAPI::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 98–102

```
100 Вызывает checkSlow(IsInGameThread())
101 Возвращает GetFailoverController()->GetNativeInputData(OutNativeInputData)
```

<a id="sym-798657"></a>

## FClusterSyncAPI::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 105 · function

```
EDisplayClusterCommResult FClusterSyncAPI::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 105–109

```
107 Вызывает checkSlow(IsInGameThread())
108 Возвращает GetFailoverController()->PropagateStatesData(InLocalStatesData, OutClusterStatesData)
```

<a id="sym-798658"></a>

## FRenderSyncAPI::FRenderSyncAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 125 · function

```
FRenderSyncAPI::FRenderSyncAPI(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 125–127

```
126 Инициализирует — : FClientAPIBase(InFailoverController)
127 Пустое тело функции.
```

<a id="sym-798659"></a>

## FRenderSyncAPI::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 134 · function

```
EDisplayClusterCommResult FRenderSyncAPI::SynchronizeOnBarrier()
```

AST · строки 134–137

```
136 Возвращает static_cast<IDisplayClusterProtocolRenderSync&>(GetFailoverController().Get()).SynchronizeOnBarrier()
```

<a id="sym-798660"></a>

## FBinaryEventsAPI::FBinaryEventsAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 153 · function

```
FBinaryEventsAPI::FBinaryEventsAPI(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 153–155

```
154 Инициализирует — : FClientAPIBase(InFailoverController)
155 Пустое тело функции.
```

<a id="sym-798661"></a>

## FBinaryEventsAPI::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 162 · function

```
EDisplayClusterCommResult FBinaryEventsAPI::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 162–165

```
164 Возвращает GetFailoverController()->EmitClusterEventBinary(Event)
```

<a id="sym-798662"></a>

## FJsonEventsAPI::FJsonEventsAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 181 · function

```
FJsonEventsAPI::FJsonEventsAPI(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 181–183

```
182 Инициализирует — : FClientAPIBase(InFailoverController)
183 Пустое тело функции.
```

<a id="sym-798663"></a>

## FJsonEventsAPI::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 190 · function

```
EDisplayClusterCommResult FJsonEventsAPI::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 190–193

```
192 Возвращает GetFailoverController()->EmitClusterEventJson(Event)
```

<a id="sym-798664"></a>

## FGenericBarrierAPI::FGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 209 · function

```
FGenericBarrierAPI::FGenericBarrierAPI(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 209–211

```
210 Инициализирует — : FClientAPIBase(InFailoverController)
211 Пустое тело функции.
```

<a id="sym-798665"></a>

## FGenericBarrierAPI::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 218 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 218–221

```
220 Возвращает GetFailoverController()->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, Result)
```

<a id="sym-798666"></a>

## FGenericBarrierAPI::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 224 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 224–227

```
226 Возвращает GetFailoverController()->WaitUntilBarrierIsCreated(BarrierId, Result)
```

<a id="sym-798667"></a>

## FGenericBarrierAPI::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 230 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 230–233

```
232 Возвращает GetFailoverController()->IsBarrierAvailable(BarrierId, Result)
```

<a id="sym-798668"></a>

## FGenericBarrierAPI::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 236 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 236–239

```
238 Возвращает GetFailoverController()->ReleaseBarrier(BarrierId, Result)
```

<a id="sym-798669"></a>

## FGenericBarrierAPI::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 242 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 242–245

```
244 Возвращает static_cast<IDisplayClusterProtocolGenericBarrier&>(GetFailoverController().Get()).SyncOnBarrier(BarrierId, CallerId, Result)
```

<a id="sym-798670"></a>

## FGenericBarrierAPI::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 248 · function

```
EDisplayClusterCommResult FGenericBarrierAPI::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 248–251

```
250 Возвращает GetFailoverController()->SyncOnBarrierWithData(BarrierId, CallerId, RequestData, OutResponseData, Result)
```

<a id="sym-798671"></a>

## FDisplayClusterNetApiFacade::FDisplayClusterNetApiFacade

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.cpp, строка 256 · function

```
FDisplayClusterNetApiFacade::FDisplayClusterNetApiFacade(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

AST · строки 256–263

```
257 Инициализирует — : ClusterSyncAPI(MakeShared<FClusterSyncAPI>(InFailoverController)) , RenderSyncAPI(MakeShared<FRenderSyncAPI>(InFailoverController)) , BinaryEventsAPI(MakeShared<FBinaryEventsAPI>(InFailoverController)) , JsonEventsAPI(MakeShared<FJsonEventsAPI>(InFailoverController)) , GenericBarrierAPI(MakeShared<FGenericBarrierAPI>(InFailoverController))
262 Пустое тело функции.
```

<a id="sym-798672"></a>

## FDisplayClusterNetApiFacade::FDisplayClusterNetApiFacade

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 26 · prototype

```
FDisplayClusterNetApiFacade::FDisplayClusterNetApiFacade(TSharedRef<IDisplayClusterFailoverNodeController> & InFailoverController)
```

[Разбор связанной реализации](symbols-0799.md#sym-798671)

<a id="sym-798673"></a>

## FDisplayClusterNetApiFacade::GetClusterSyncAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 31 · function

```
TSharedRef<IDisplayClusterProtocolClusterSync> FDisplayClusterNetApiFacade::GetClusterSyncAPI()
```

AST · строки 31–35

```
33 Вызывает check(IsInGameThread())
34 Возвращает ClusterSyncAPI
```

<a id="sym-798674"></a>

## FDisplayClusterNetApiFacade::GetRenderSyncAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 38 · function

```
TSharedRef<IDisplayClusterProtocolRenderSync> FDisplayClusterNetApiFacade::GetRenderSyncAPI()
```

AST · строки 38–41

```
40 Возвращает RenderSyncAPI
```

<a id="sym-798675"></a>

## FDisplayClusterNetApiFacade::GetBinaryEventsAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 44 · function

```
TSharedRef<IDisplayClusterProtocolEventsBinary> FDisplayClusterNetApiFacade::GetBinaryEventsAPI()
```

AST · строки 44–47

```
46 Возвращает BinaryEventsAPI
```

<a id="sym-798676"></a>

## FDisplayClusterNetApiFacade::GetJsonEventsAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 50 · function

```
TSharedRef<IDisplayClusterProtocolEventsJson> FDisplayClusterNetApiFacade::GetJsonEventsAPI()
```

AST · строки 50–53

```
52 Возвращает JsonEventsAPI
```

<a id="sym-798677"></a>

## FDisplayClusterNetApiFacade::GetGenericBarrierAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/NetAPI/DisplayClusterNetApiFacade.h, строка 61 · function

```
TSharedRef<IDisplayClusterProtocolGenericBarrier> FDisplayClusterNetApiFacade::GetGenericBarrierAPI()
```

AST · строки 61–64

```
63 Возвращает GenericBarrierAPI
```

<a id="sym-798678"></a>

## FDisplayClusterCommRequestHandlerBase::FDisplayClusterCommRequestHandlerBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerBase.h, строка 16 · prototype

```
FDisplayClusterCommRequestHandlerBase::FDisplayClusterCommRequestHandlerBase()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798679"></a>

## FDisplayClusterCommRequestHandlerBase::~FDisplayClusterCommRequestHandlerBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerBase.h, строка 17 · prototype

```
FDisplayClusterCommRequestHandlerBase::~FDisplayClusterCommRequestHandlerBase()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798680"></a>

## FDisplayClusterCommRequestHandlerLocal::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 10 · function

```
FDisplayClusterCommRequestHandlerLocal & FDisplayClusterCommRequestHandlerLocal::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FDisplayClusterCommRequestHandlerLocal Instance;
13 Возвращает Instance
```

<a id="sym-798681"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 16 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForGameStart()
```

AST · строки 16–20

```
19 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798682"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 22 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForFrameStart()
```

AST · строки 22–26

```
25 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798683"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 28 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForFrameEnd()
```

AST · строки 28–32

```
31 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798684"></a>

## FDisplayClusterCommRequestHandlerLocal::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 34 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 34–50

```
36 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
38 Если (DataCache->GetTimeData_OpIsCached())
40   Вызывает DataCache->GetTimeData_OpLoad(OutDeltaTime, OutGameTime, OutFrameTime)
42 Иначе
44   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
45   Вызывает ClusterMgr->CacheTimeData()
46   Вызывает ClusterMgr->ExportTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
49 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798685"></a>

## FDisplayClusterCommRequestHandlerLocal::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 52 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 52–68

```
54 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
56 Если (DataCache->GetObjectsData_OpIsCached(InSyncGroup)())
58   Вызывает DataCache->GetObjectsData_OpLoad(InSyncGroup, OutObjectsData)
60 Иначе
62   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
63   Вызывает ClusterMgr->CacheObjects(InSyncGroup)
64   Вызывает ClusterMgr->ExportObjectsData(InSyncGroup, OutObjectsData)
67 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798686"></a>

## FDisplayClusterCommRequestHandlerLocal::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 70 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 70–86

```
72 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
74 Если (DataCache->GetEventsData_OpIsCached())
76   Вызывает DataCache->GetEventsData_OpLoad(OutJsonEvents, OutBinaryEvents)
78 Иначе
80   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
81   Вызывает ClusterMgr->CacheEvents()
82   Вызывает ClusterMgr->ExportEventsData(OutJsonEvents, OutBinaryEvents)
85 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798687"></a>

## FDisplayClusterCommRequestHandlerLocal::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 88 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 88–103

```
90 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
92 Если (DataCache->GetNativeInputData_OpIsCached())
94   Вызывает DataCache->GetNativeInputData_OpLoad(OutNativeInputData)
96 Иначе
98   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
99   Вызывает ClusterMgr->ExportNativeInputData(OutNativeInputData)
102 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798688"></a>

## FDisplayClusterCommRequestHandlerLocal::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.cpp, строка 105 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 105–109

```
108 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798689"></a>

## FDisplayClusterCommRequestHandlerLocal::UE_NONCOPYABLE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 21 · prototype

```
FDisplayClusterCommRequestHandlerLocal::UE_NONCOPYABLE(FDisplayClusterCommRequestHandlerLocal)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-798690"></a>

## FDisplayClusterCommRequestHandlerLocal::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 26 · prototype

```
FDisplayClusterCommRequestHandlerLocal & FDisplayClusterCommRequestHandlerLocal::Get()
```

[Разбор связанной реализации](symbols-0799.md#sym-798680)

Комментарий исходника

```
Singleton access
```

<a id="sym-798691"></a>

## FDisplayClusterCommRequestHandlerLocal::FDisplayClusterCommRequestHandlerLocal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 30 · prototype

```
FDisplayClusterCommRequestHandlerLocal::FDisplayClusterCommRequestHandlerLocal()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798692"></a>

## FDisplayClusterCommRequestHandlerLocal::~FDisplayClusterCommRequestHandlerLocal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 31 · prototype

```
FDisplayClusterCommRequestHandlerLocal::~FDisplayClusterCommRequestHandlerLocal()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798693"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798681)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798694"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798682)

<a id="sym-798695"></a>

## FDisplayClusterCommRequestHandlerLocal::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0799.md#sym-798683)

<a id="sym-798696"></a>

## FDisplayClusterCommRequestHandlerLocal::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798684)

<a id="sym-798697"></a>

## FDisplayClusterCommRequestHandlerLocal::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798685)

<a id="sym-798698"></a>

## FDisplayClusterCommRequestHandlerLocal::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 41 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798686)

<a id="sym-798699"></a>

## FDisplayClusterCommRequestHandlerLocal::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 42 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798687)

<a id="sym-798700"></a>

## FDisplayClusterCommRequestHandlerLocal::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerLocal.h, строка 43 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerLocal::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798688)

<a id="sym-798701"></a>

## FDisplayClusterCommRequestHandlerRemote::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 10 · function

```
FDisplayClusterCommRequestHandlerRemote & FDisplayClusterCommRequestHandlerRemote::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FDisplayClusterCommRequestHandlerRemote Instance;
13 Возвращает Instance
```

<a id="sym-798702"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 16 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForGameStart()
```

AST · строки 16–20

```
19 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798703"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 22 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForFrameStart()
```

AST · строки 22–26

```
25 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798704"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 28 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForFrameEnd()
```

AST · строки 28–32

```
31 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798705"></a>

## FDisplayClusterCommRequestHandlerRemote::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 34 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 34–49

```
36 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
38 Если (DataCache->GetTimeData_OpIsCached())
40   Вызывает DataCache->GetTimeData_OpLoad(OutDeltaTime, OutGameTime, OutFrameTime)
42 Иначе
44   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
45   Вызывает ClusterMgr->ExportTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
48 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798706"></a>

## FDisplayClusterCommRequestHandlerRemote::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 51 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 51–66

```
53 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
55 Если (DataCache->GetObjectsData_OpIsCached(InSyncGroup)())
57   Вызывает DataCache->GetObjectsData_OpLoad(InSyncGroup, OutObjectsData)
59 Иначе
61   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
62   Вызывает ClusterMgr->ExportObjectsData(InSyncGroup, OutObjectsData)
65 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798707"></a>

## FDisplayClusterCommRequestHandlerRemote::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 68 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 68–83

```
70 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
72 Если (DataCache->GetEventsData_OpIsCached())
74   Вызывает DataCache->GetEventsData_OpLoad(OutJsonEvents, OutBinaryEvents)
76 Иначе
78   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
79   Вызывает ClusterMgr->ExportEventsData(OutJsonEvents, OutBinaryEvents)
82 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798708"></a>

## FDisplayClusterCommRequestHandlerRemote::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 85 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 85–100

```
87 Объявляет — const TSharedRef<FDisplayClusterCommDataCache> DataCache = GDisplayCluster->GetPrivateClusterMgr()->GetDataCache();
89 Если (DataCache->GetNativeInputData_OpIsCached())
91   Вызывает DataCache->GetNativeInputData_OpLoad(OutNativeInputData)
93 Иначе
95   Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
96   Вызывает ClusterMgr->ExportNativeInputData(OutNativeInputData)
99 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-798709"></a>

## FDisplayClusterCommRequestHandlerRemote::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.cpp, строка 102 · function

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 102–106

```
105 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-798710"></a>

## FDisplayClusterCommRequestHandlerRemote::UE_NONCOPYABLE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 21 · prototype

```
FDisplayClusterCommRequestHandlerRemote::UE_NONCOPYABLE(FDisplayClusterCommRequestHandlerRemote)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-798711"></a>

## FDisplayClusterCommRequestHandlerRemote::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 26 · prototype

```
FDisplayClusterCommRequestHandlerRemote & FDisplayClusterCommRequestHandlerRemote::Get()
```

[Разбор связанной реализации](symbols-0799.md#sym-798701)

Комментарий исходника

```
Singleton access
```

<a id="sym-798712"></a>

## FDisplayClusterCommRequestHandlerRemote::FDisplayClusterCommRequestHandlerRemote

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 30 · prototype

```
FDisplayClusterCommRequestHandlerRemote::FDisplayClusterCommRequestHandlerRemote()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798713"></a>

## FDisplayClusterCommRequestHandlerRemote::~FDisplayClusterCommRequestHandlerRemote

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 31 · prototype

```
FDisplayClusterCommRequestHandlerRemote::~FDisplayClusterCommRequestHandlerRemote()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798714"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798702)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-798715"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0799.md#sym-798703)

<a id="sym-798716"></a>

## FDisplayClusterCommRequestHandlerRemote::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0799.md#sym-798704)

<a id="sym-798717"></a>

## FDisplayClusterCommRequestHandlerRemote::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0799.md#sym-798705)

<a id="sym-798718"></a>

## FDisplayClusterCommRequestHandlerRemote::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798706)

<a id="sym-798719"></a>

## FDisplayClusterCommRequestHandlerRemote::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 41 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0799.md#sym-798707)

<a id="sym-798720"></a>

## FDisplayClusterCommRequestHandlerRemote::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 42 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798708)

<a id="sym-798721"></a>

## FDisplayClusterCommRequestHandlerRemote::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/RequestHandler/DisplayClusterCommRequestHandlerRemote.h, строка 43 · prototype

```
EDisplayClusterCommResult FDisplayClusterCommRequestHandlerRemote::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798709)

<a id="sym-798722"></a>

## FDisplayClusterConfigManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 23 · function

```
bool FDisplayClusterConfigManager::Init(EDisplayClusterOperationMode OperationMode)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-798723"></a>

## FDisplayClusterConfigManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 28 · function

```
void FDisplayClusterConfigManager::Release()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-798724"></a>

## FDisplayClusterConfigManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 32 · function

```
bool FDisplayClusterConfigManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

AST · строки 32–38

```
34 Записывает в ClusterNodeId значение InNodeId
36 Вызывает ConfigData.Reset(InConfigData)
37 Возвращает ConfigData.IsValid()
```

<a id="sym-798725"></a>

## FDisplayClusterConfigManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 40 · function

```
void FDisplayClusterConfigManager::EndSession()
```

AST · строки 40–44

```
42 Вызывает ClusterNodeId.Empty()
43 Вызывает ConfigData.Reset()
```

<a id="sym-798726"></a>

## FDisplayClusterConfigManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 50 · function

```
FString FDisplayClusterConfigManager::GetPrimaryNodeId() const
```

AST · строки 50–53

```
52 Возвращает ConfigData ? ConfigData->Cluster->PrimaryNode.Id : FString()
```

<a id="sym-798727"></a>

## FDisplayClusterConfigManager::GetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 55 · function

```
const UDisplayClusterConfigurationClusterNode * FDisplayClusterConfigManager::GetPrimaryNode() const
```

AST · строки 55–58

```
57 Возвращает ConfigData ? ConfigData->Cluster->GetNode(GetPrimaryNodeId()) : nullptr
```

<a id="sym-798728"></a>

## FDisplayClusterConfigManager::GetLocalNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 60 · function

```
const UDisplayClusterConfigurationClusterNode * FDisplayClusterConfigManager::GetLocalNode() const
```

AST · строки 60–63

```
62 Возвращает ConfigData ? ConfigData->Cluster->GetNode(GetLocalNodeId()) : nullptr
```

<a id="sym-798729"></a>

## FDisplayClusterConfigManager::GetLocalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 65 · function

```
const UDisplayClusterConfigurationViewport * FDisplayClusterConfigManager::GetLocalViewport(const FString & ViewportId) const
```

AST · строки 65–68

```
67 Возвращает ConfigData ? ConfigData->GetViewport(GetLocalNodeId(), ViewportId) : nullptr
```

<a id="sym-798730"></a>

## FDisplayClusterConfigManager::GetLocalPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 70 · function

```
bool FDisplayClusterConfigManager::GetLocalPostprocess(const FString & PostprocessId,FDisplayClusterConfigurationPostprocess & OutPostprocess) const
```

AST · строки 70–73

```
72 Возвращает ConfigData ? ConfigData->GetPostprocess(GetLocalNodeId(), PostprocessId, OutPostprocess) : false
```

<a id="sym-798731"></a>

## FDisplayClusterConfigManager::GetLocalProjection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.cpp, строка 75 · function

```
bool FDisplayClusterConfigManager::GetLocalProjection(const FString & ViewportId,FDisplayClusterConfigurationProjection & OutProjection) const
```

AST · строки 75–78

```
77 Возвращает ConfigData ? ConfigData->GetProjectionPolicy(GetLocalNodeId(), ViewportId, OutProjection) : false
```

<a id="sym-798732"></a>

## FDisplayClusterConfigManager::FDisplayClusterConfigManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 19 · prototype

```
FDisplayClusterConfigManager::FDisplayClusterConfigManager()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798733"></a>

## FDisplayClusterConfigManager::~FDisplayClusterConfigManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 20 · prototype

```
FDisplayClusterConfigManager::~FDisplayClusterConfigManager()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798734"></a>

## FDisplayClusterConfigManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 26 · prototype

```
bool FDisplayClusterConfigManager::Init(EDisplayClusterOperationMode OperationMode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798722)

Комментарий исходника

```

IPDisplayClusterManager
```

<a id="sym-798735"></a>

## FDisplayClusterConfigManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 27 · prototype

```
void FDisplayClusterConfigManager::Release()
```

[Разбор связанной реализации](symbols-0799.md#sym-798723)

<a id="sym-798736"></a>

## FDisplayClusterConfigManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 28 · prototype

```
bool FDisplayClusterConfigManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & NodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798724)

<a id="sym-798737"></a>

## FDisplayClusterConfigManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 29 · prototype

```
void FDisplayClusterConfigManager::EndSession()
```

[Разбор связанной реализации](symbols-0799.md#sym-798725)

<a id="sym-798738"></a>

## FDisplayClusterConfigManager::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 35 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfigManager::GetConfig() const
```

Возвращает результат ConfigData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ConfigData.Get()
```

<a id="sym-798739"></a>

## FDisplayClusterConfigManager::GetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 40 · function

```
FString FDisplayClusterConfigManager::GetConfigPath() const
```

AST · строки 40–43

```
42 Возвращает ConfigData.IsValid() ? ConfigData.Get()->Meta.ImportFilePath : FString()
```

<a id="sym-798740"></a>

## FDisplayClusterConfigManager::GetLocalNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 45 · function

```
FString FDisplayClusterConfigManager::GetLocalNodeId() const
```

AST · строки 45–48

```
47 Возвращает ClusterNodeId
```

<a id="sym-798741"></a>

## FDisplayClusterConfigManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 50 · prototype

```
FString FDisplayClusterConfigManager::GetPrimaryNodeId() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798726)

<a id="sym-798742"></a>

## FDisplayClusterConfigManager::GetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 52 · prototype

```
const UDisplayClusterConfigurationClusterNode * FDisplayClusterConfigManager::GetPrimaryNode() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798727)

<a id="sym-798743"></a>

## FDisplayClusterConfigManager::GetLocalNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 53 · prototype

```
const UDisplayClusterConfigurationClusterNode * FDisplayClusterConfigManager::GetLocalNode() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798728)

<a id="sym-798744"></a>

## FDisplayClusterConfigManager::GetLocalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 54 · prototype

```
const UDisplayClusterConfigurationViewport * FDisplayClusterConfigManager::GetLocalViewport(const FString & ViewportId) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798729)

<a id="sym-798745"></a>

## FDisplayClusterConfigManager::GetLocalPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 56 · prototype

```
bool FDisplayClusterConfigManager::GetLocalPostprocess(const FString & PostprocessId,FDisplayClusterConfigurationPostprocess & OutPostprocess) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798730)

<a id="sym-798746"></a>

## FDisplayClusterConfigManager::GetLocalProjection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/DisplayClusterConfigManager.h, строка 57 · prototype

```
bool FDisplayClusterConfigManager::GetLocalProjection(const FString & ViewportId,FDisplayClusterConfigurationProjection & OutProjection) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798731)

<a id="sym-798747"></a>

## IPDisplayClusterConfigManager::~IPDisplayClusterConfigManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Config/IPDisplayClusterConfigManager.h, строка 17 · prototype

```
IPDisplayClusterConfigManager::~IPDisplayClusterConfigManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-798748"></a>

## FDisplayClusterCallbacks::OnDisplayClusterStartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 15 · function

```
FDisplayClusterStartSessionEvent & FDisplayClusterCallbacks::OnDisplayClusterStartSession()
```

Границы Ctags · строки 15–18

```
17 Возвращает DisplayClusterStartSessionEvent
```

<a id="sym-798749"></a>

## FDisplayClusterCallbacks::OnDisplayClusterEndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 20 · function

```
FDisplayClusterEndSessionEvent & FDisplayClusterCallbacks::OnDisplayClusterEndSession()
```

Границы Ctags · строки 20–23

```
22 Возвращает DisplayClusterEndSessionEvent
```

<a id="sym-798750"></a>

## FDisplayClusterCallbacks::OnDisplayClusterStartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 25 · function

```
FDisplayClusterStartFrameEvent & FDisplayClusterCallbacks::OnDisplayClusterStartFrame()
```

Границы Ctags · строки 25–28

```
27 Возвращает DisplayClusterStartFrameEvent
```

<a id="sym-798751"></a>

## FDisplayClusterCallbacks::OnDisplayClusterEndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 30 · function

```
FDisplayClusterEndFrameEvent & FDisplayClusterCallbacks::OnDisplayClusterEndFrame()
```

Границы Ctags · строки 30–33

```
32 Возвращает DisplayClusterEndFrameEvent
```

<a id="sym-798752"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 35 · function

```
FDisplayClusterPreTickEvent & FDisplayClusterCallbacks::OnDisplayClusterPreTick()
```

Границы Ctags · строки 35–38

```
37 Возвращает DisplayClusterPreTickEvent
```

<a id="sym-798753"></a>

## FDisplayClusterCallbacks::OnDisplayClusterTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 40 · function

```
FDisplayClusterTickEvent & FDisplayClusterCallbacks::OnDisplayClusterTick()
```

Границы Ctags · строки 40–43

```
42 Возвращает DisplayClusterTickEvent
```

<a id="sym-798754"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 45 · function

```
FDisplayClusterPostTickEvent & FDisplayClusterCallbacks::OnDisplayClusterPostTick()
```

Границы Ctags · строки 45–48

```
47 Возвращает DisplayClusterPostTickEvent
```

<a id="sym-798755"></a>

## FDisplayClusterCallbacks::OnDisplayClusterStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 50 · function

```
FDisplayClusterStartSceneEvent & FDisplayClusterCallbacks::OnDisplayClusterStartScene()
```

Границы Ctags · строки 50–53

```
52 Возвращает DisplayClusterStartSceneEvent
```

<a id="sym-798756"></a>

## FDisplayClusterCallbacks::OnDisplayClusterEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 55 · function

```
FDisplayClusterEndSceneEvent & FDisplayClusterCallbacks::OnDisplayClusterEndScene()
```

Границы Ctags · строки 55–58

```
57 Возвращает DisplayClusterEndSceneEvent
```

<a id="sym-798757"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 60 · function

```
FDisplayClusterPreSubmitViewFamilies & FDisplayClusterCallbacks::OnDisplayClusterPreSubmitViewFamilies()
```

Границы Ctags · строки 60–63

```
62 Возвращает DisplayClusterPreSubmitViewFamiliesEvent
```

<a id="sym-798758"></a>

## FDisplayClusterCallbacks::OnDisplayClusterCustomPresentSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 65 · function

```
FDisplayClusterCustomPresentSetEvent & FDisplayClusterCallbacks::OnDisplayClusterCustomPresentSet()
```

Границы Ctags · строки 65–68

```
67 Возвращает DisplayClusterCustomPresentSetEvent
```

<a id="sym-798759"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 70 · function

```
FDisplayClusterPresentationPreSynchronization_RHIThread & FDisplayClusterCallbacks::OnDisplayClusterPresentationPreSynchronization_RHIThread()
```

Границы Ctags · строки 70–73

```
72 Возвращает DisplayClusterPresentationPreSynchronizationEvent
```

<a id="sym-798760"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 75 · function

```
FDisplayClusterPresentationPostSynchronization_RHIThread & FDisplayClusterCallbacks::OnDisplayClusterPresentationPostSynchronization_RHIThread()
```

Границы Ctags · строки 75–78

```
77 Возвращает DisplayClusterPresentationPostSynchronizationEvent
```

<a id="sym-798761"></a>

## FDisplayClusterCallbacks::OnDisplayClusterFramePresented_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 80 · function

```
FDisplayClusterFramePresentated_RHIThread & FDisplayClusterCallbacks::OnDisplayClusterFramePresented_RHIThread()
```

Границы Ctags · строки 80–83

```
82 Возвращает DisplayClusterFramePresentedEvent
```

<a id="sym-798762"></a>

## FDisplayClusterCallbacks::OnDisplayClusterFailoverNodeDown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 85 · function

```
FDisplayClusterFailoverNodeDown & FDisplayClusterCallbacks::OnDisplayClusterFailoverNodeDown()
```

Границы Ctags · строки 85–88

```
87 Возвращает DisplayClusterFailoverNodeDownEvent
```

<a id="sym-798763"></a>

## FDisplayClusterCallbacks::OnDisplayClusterFailoverPrimaryNodeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 90 · function

```
FDisplayClusterFailoverPrimaryNodeChanged & FDisplayClusterCallbacks::OnDisplayClusterFailoverPrimaryNodeChanged()
```

Границы Ctags · строки 90–93

```
92 Возвращает DisplayClusterFailoverPrimaryNodeChangedEvent
```

<a id="sym-798764"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostTonemapPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 95 · function

```
FDisplayClusterPostTonemapPass_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostTonemapPass_RenderThread()
```

Границы Ctags · строки 95–98

```
97 Возвращает DisplayClusterPostTonemapPassEvent
```

<a id="sym-798765"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 100 · function

```
FDisplayClusterPostRenderViewFamily_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostRenderViewFamily_RenderThread()
```

Границы Ctags · строки 100–103

```
102 Возвращает DisplayClusterPostRenderViewFamilyEvent
```

<a id="sym-798766"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPreWarp_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 105 · function

```
FDisplayClusterPreWarp_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPreWarp_RenderThread()
```

Границы Ctags · строки 105–108

```
107 Возвращает DisplayClusterPreWarpEvent
```

<a id="sym-798767"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPreWarpViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 110 · function

```
FDisplayClusterPreWarpViewport_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPreWarpViewport_RenderThread()
```

Границы Ctags · строки 110–113

```
112 Возвращает DisplayClusterPreWarpViewportEvent
```

<a id="sym-798768"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostWarp_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 115 · function

```
FDisplayClusterPostWarp_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostWarp_RenderThread()
```

Границы Ctags · строки 115–118

```
117 Возвращает DisplayClusterPostWarpEvent
```

<a id="sym-798769"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostWarpViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 120 · function

```
FDisplayClusterPostWarpViewport_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostWarpViewport_RenderThread()
```

Границы Ctags · строки 120–123

```
122 Возвращает DisplayClusterPostWarpViewportEvent
```

<a id="sym-798770"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostCrossGpuTransfer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 125 · function

```
FDisplayClusterPostCrossGpuTransfer_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostCrossGpuTransfer_RenderThread()
```

Границы Ctags · строки 125–128

```
127 Возвращает DisplayClusterPostCrossGpuTransferEvent
```

<a id="sym-798771"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaCapture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 130 · function

```
FDisplayClusterPassthroughMediaCapture_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaCapture_RenderThread()
```

Границы Ctags · строки 130–133

```
132 Возвращает DisplayClusterPassthroughMediaCaptureEvent
```

<a id="sym-798772"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 135 · function

```
FDisplayClusterPassthroughMediaInput_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaInput_RenderThread()
```

Границы Ctags · строки 135–138

```
137 Возвращает DisplayClusterPassthroughMediaInputEvent
```

<a id="sym-798773"></a>

## FDisplayClusterCallbacks::OnDisplayClusterProcessLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 140 · function

```
FDisplayClusterProcessLatency_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterProcessLatency_RenderThread()
```

Границы Ctags · строки 140–143

```
142 Возвращает DisplayClusterProcessLatencyEvent
```

<a id="sym-798774"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostResolveOverridden_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 145 · function

```
FDisplayClusterPostResolveOverridden_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostResolveOverridden_RenderThread()
```

Границы Ctags · строки 145–148

```
147 Возвращает DisplayClusterPostResolveOverriddenEvent
```

<a id="sym-798775"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostFrameRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 150 · function

```
FDisplayClusterPostFrameRender_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostFrameRender_RenderThread()
```

Границы Ctags · строки 150–153

```
152 Возвращает DisplayClusterPostFrameRenderEvent
```

<a id="sym-798776"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdate_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 155 · function

```
FDisplayClusterPostBackbufferUpdate_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdate_RenderThread()
```

Границы Ctags · строки 155–158

```
157 Возвращает DisplayClusterPostBackbufferUpdateEvent
```

<a id="sym-798777"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 160 · function

```
FDisplayClusterPostBackbufferUpdated_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdated_RenderThread()
```

Границы Ctags · строки 160–163

```
162 Возвращает DisplayClusterPostBackbufferUpdatedEvent
```

<a id="sym-798778"></a>

## FDisplayClusterCallbacks::OnDisplayClusterPreProcessIcvfx_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 165 · function

```
FDisplayClusterPreProcessIcvfx_RenderThread & FDisplayClusterCallbacks::OnDisplayClusterPreProcessIcvfx_RenderThread()
```

Границы Ctags · строки 165–168

```
167 Возвращает DisplayClusterPreProcessIcvfxEvent
```

<a id="sym-798779"></a>

## FDisplayClusterCallbacks::OnDisplayClusterUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterCallbacks.h, строка 170 · function

```
FDisplayClusterUpdateViewportMediaState & FDisplayClusterCallbacks::OnDisplayClusterUpdateViewportMediaState()
```

Границы Ctags · строки 170–173

```
172 Возвращает DisplayClusterUpdateViewportMediaStateEvent
```

<a id="sym-798780"></a>

## FDisplayClusterModule::FDisplayClusterModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 24 · function

```
FDisplayClusterModule::FDisplayClusterModule()
```

AST · строки 24–35

```
26 Записывает в GDisplayCluster значение this
28 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Instantiating subsystem managers...")
31 Вызывает Managers.Add(MgrConfig = new FDisplayClusterConfigManager)
32 Вызывает Managers.Add(MgrCluster = new FDisplayClusterClusterManager)
33 Вызывает Managers.Add(MgrGame = new FDisplayClusterGameManager)
34 Вызывает Managers.Add(MgrRender = new FDisplayClusterRenderManager)
```

<a id="sym-798781"></a>

## FDisplayClusterModule::~FDisplayClusterModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 37 · function

```
FDisplayClusterModule::~FDisplayClusterModule()
```

Выполняет присваивание GDisplayCluster из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в GDisplayCluster значение nullptr
```

<a id="sym-798782"></a>

## FDisplayClusterModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 46 · function

```
void FDisplayClusterModule::StartupModule()
```

AST · строки 46–53

```
48 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "DisplayCluster module has been started")
50 Ветка препроцессора — #if WITH_EDITOR
51   Вызывает RegisterOutlinerFilters()
```

<a id="sym-798783"></a>

## FDisplayClusterModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 55 · function

```
void FDisplayClusterModule::ShutdownModule()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
58 Вызывает Release()
```

<a id="sym-798784"></a>

## FDisplayClusterModule::RegisterOutlinerFilters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 62 · function

```
void FDisplayClusterModule::RegisterOutlinerFilters()
```

AST · строки 62–77

```
64 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
66   Если (const TSharedPtr<FFilterCategory> FilterCategory = LevelEditorModule->GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
68     Объявляет — const TSharedRef<FCustomClassFilterData> LightCardActorClassData = MakeShared<FCustomClassFilterData>(ADisplayClusterLightCardActor::StaticClass(), FilterCategory, FLinearColor::White);
70     Вызывает LevelEditorModule->AddCustomClassFilterToOutliner(LightCardActorClassData)
72     Объявляет — const TSharedRef<FCustomClassFilterData> RootActorClassData = MakeShared<FCustomClassFilterData>(ADisplayClusterRootActor::StaticClass(), FilterCategory, FLinearColor::White);
74     Вызывает LevelEditorModule->AddCustomClassFilterToOutliner(RootActorClassData)
```

<a id="sym-798785"></a>

## FDisplayClusterModule::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 88 · function

```
bool FDisplayClusterModule::Init(EDisplayClusterOperationMode OperationMode)
```

AST · строки 88–108

```
90 Записывает в CurrentOperationMode значение OperationMode
92 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Initializing subsystems to %ls operation mode", *DisplayClusterTypesConverter::template ToString(CurrentOperationMode))
94 Объявляет — bool bResult = true;
95 Объявляет — auto it = Managers.CreateIterator();
96 Цикл с условием — while (bResult && it)
98   Записывает в bResult значение bResult && (*it)->Init(CurrentOperationMode)
99   Операция — ++it
102 Если (!bResult)
104   Вызывает UE_LOGF(LogDisplayClusterModule, Error, "An error occurred during internal initialization")
107 Возвращает bResult
```

<a id="sym-798786"></a>

## FDisplayClusterModule::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 110 · function

```
void FDisplayClusterModule::Release()
```

AST · строки 110–126

```
112 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Cleaning up internals...")
114 Перебор — for (IPDisplayClusterManager* Manager : Managers)
116   Вызывает Manager->Release()
117   Операция — delete Manager
120 Записывает в MgrCluster значение nullptr
121 Записывает в MgrRender значение nullptr
122 Записывает в MgrConfig значение nullptr
123 Записывает в MgrGame значение nullptr
125 Вызывает Managers.Empty()
```

<a id="sym-798787"></a>

## FDisplayClusterModule::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 128 · function

```
bool FDisplayClusterModule::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & NodeId)
```

AST · строки 128–148

```
130 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "StartSession with node ID '%ls'", *NodeId)
132 Объявляет — bool bResult = true;
133 Объявляет — auto it = Managers.CreateIterator();
134 Цикл с условием — while (bResult && it)
136   Записывает в bResult значение bResult && (*it)->StartSession(InConfigData, NodeId)
137   Операция — ++it
140 Вызывает GetCallbacks().OnDisplayClusterStartSession().Broadcast()
142 Если (!bResult)
144   Вызывает UE_LOGF(LogDisplayClusterModule, Error, "An error occurred during session start")
147 Возвращает bResult
```

<a id="sym-798788"></a>

## FDisplayClusterModule::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 150 · function

```
void FDisplayClusterModule::EndSession()
```

AST · строки 150–160

```
152 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Stopping DisplayCluster session...")
154 Вызывает GetCallbacks().OnDisplayClusterEndSession().Broadcast()
156 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
158   Вызывает Manager->EndSession()
```

<a id="sym-798789"></a>

## FDisplayClusterModule::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 162 · function

```
bool FDisplayClusterModule::StartScene(UWorld * InWorld)
```

AST · строки 162–184

```
164 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Starting game...")
166 Вызывает checkSlow(InWorld)
168 Объявляет — bool bResult = true;
169 Объявляет — auto it = Managers.CreateIterator();
170 Цикл с условием — while (bResult && it)
172   Записывает в bResult значение bResult && (*it)->StartScene(InWorld)
173   Операция — ++it
176 Если (!bResult)
178   Вызывает UE_LOGF(LogDisplayClusterModule, Error, "An error occurred during game (level) start")
181 Вызывает GetCallbacks().OnDisplayClusterStartScene().Broadcast()
183 Возвращает bResult
```

<a id="sym-798790"></a>

## FDisplayClusterModule::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 186 · function

```
void FDisplayClusterModule::EndScene()
```

AST · строки 186–196

```
188 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Stopping game...")
190 Вызывает GetCallbacks().OnDisplayClusterEndScene().Broadcast()
192 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
194   Вызывает Manager->EndScene()
```

<a id="sym-798791"></a>

## FDisplayClusterModule::StartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 198 · function

```
void FDisplayClusterModule::StartFrame(uint64 FrameNum)
```

AST · строки 198–208

```
200 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "StartFrame: frame num - %llu", FrameNum)
202 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
204   Вызывает Manager->StartFrame(FrameNum)
207 Вызывает GetCallbacks().OnDisplayClusterStartFrame().Broadcast(FrameNum)
```

<a id="sym-798792"></a>

## FDisplayClusterModule::EndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 210 · function

```
void FDisplayClusterModule::EndFrame(uint64 FrameNum)
```

AST · строки 210–220

```
212 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "EndFrame: frame num - %llu", FrameNum)
214 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
216   Вызывает Manager->EndFrame(FrameNum)
219 Вызывает GetCallbacks().OnDisplayClusterEndFrame().Broadcast(FrameNum)
```

<a id="sym-798793"></a>

## FDisplayClusterModule::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 222 · function

```
void FDisplayClusterModule::PreTick(float DeltaSeconds)
```

AST · строки 222–232

```
224 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "PreTick: delta time - %f", DeltaSeconds)
226 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
228   Вызывает Manager->PreTick(DeltaSeconds)
231 Вызывает GetCallbacks().OnDisplayClusterPreTick().Broadcast()
```

<a id="sym-798794"></a>

## FDisplayClusterModule::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 234 · function

```
void FDisplayClusterModule::Tick(float DeltaSeconds)
```

AST · строки 234–244

```
236 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "Tick: delta time - %f", DeltaSeconds)
238 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
240   Вызывает Manager->Tick(DeltaSeconds)
243 Вызывает GetCallbacks().OnDisplayClusterTick().Broadcast()
```

<a id="sym-798795"></a>

## FDisplayClusterModule::PostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.cpp, строка 246 · function

```
void FDisplayClusterModule::PostTick(float DeltaSeconds)
```

AST · строки 246–256

```
248 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "PostTick: delta time - %f", DeltaSeconds)
250 Перебор — for (IPDisplayClusterManager* const Manager : Managers)
252   Вызывает Manager->PostTick(DeltaSeconds)
255 Вызывает GetCallbacks().OnDisplayClusterPostTick().Broadcast()
```

<a id="sym-798796"></a>

## FDisplayClusterModule::FDisplayClusterModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 23 · prototype

```
FDisplayClusterModule::FDisplayClusterModule()
```

[Разбор связанной реализации](symbols-0799.md#sym-798780)

<a id="sym-798797"></a>

## FDisplayClusterModule::~FDisplayClusterModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 24 · prototype

```
FDisplayClusterModule::~FDisplayClusterModule()
```

[Разбор связанной реализации](symbols-0799.md#sym-798781)

<a id="sym-798798"></a>

## FDisplayClusterModule::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 30 · function

```
EDisplayClusterOperationMode FDisplayClusterModule::GetOperationMode() const
```

AST · строки 30–33

```
32 Возвращает CurrentOperationMode
```

<a id="sym-798799"></a>

## FDisplayClusterModule::GetRenderMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 35 · function

```
IDisplayClusterRenderManager * FDisplayClusterModule::GetRenderMgr() const
```

AST · строки 35–35

```
35 Возвращает MgrRender
```

<a id="sym-798800"></a>

## FDisplayClusterModule::GetClusterMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 36 · function

```
IDisplayClusterClusterManager * FDisplayClusterModule::GetClusterMgr() const
```

AST · строки 36–36

```
36 Возвращает MgrCluster
```

<a id="sym-798801"></a>

## FDisplayClusterModule::GetConfigMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 37 · function

```
IDisplayClusterConfigManager * FDisplayClusterModule::GetConfigMgr() const
```

AST · строки 37–37

```
37 Возвращает MgrConfig
```

<a id="sym-798802"></a>

## FDisplayClusterModule::GetGameMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 38 · function

```
IDisplayClusterGameManager * FDisplayClusterModule::GetGameMgr() const
```

AST · строки 38–38

```
38 Возвращает MgrGame
```

<a id="sym-798803"></a>

## FDisplayClusterModule::GetCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 40 · function

```
IDisplayClusterCallbacks & FDisplayClusterModule::GetCallbacks()
```

Границы Ctags · строки 40–43

```
42 Возвращает Callbacks
```

<a id="sym-798804"></a>

## FDisplayClusterModule::GetPrivateRenderMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 49 · function

```
IPDisplayClusterRenderManager * FDisplayClusterModule::GetPrivateRenderMgr() const
```

AST · строки 49–49

```
49 Возвращает MgrRender
```

<a id="sym-798805"></a>

## FDisplayClusterModule::GetPrivateClusterMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 50 · function

```
IPDisplayClusterClusterManager * FDisplayClusterModule::GetPrivateClusterMgr() const
```

AST · строки 50–50

```
50 Возвращает MgrCluster
```

<a id="sym-798806"></a>

## FDisplayClusterModule::GetPrivateConfigMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 51 · function

```
IPDisplayClusterConfigManager * FDisplayClusterModule::GetPrivateConfigMgr() const
```

AST · строки 51–51

```
51 Возвращает MgrConfig
```

<a id="sym-798807"></a>

## FDisplayClusterModule::GetPrivateGameMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 52 · function

```
IPDisplayClusterGameManager * FDisplayClusterModule::GetPrivateGameMgr() const
```

AST · строки 52–52

```
52 Возвращает MgrGame
```

<a id="sym-798808"></a>

## FDisplayClusterModule::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 58 · prototype

```
bool FDisplayClusterModule::Init(EDisplayClusterOperationMode OperationMode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798785)

Комментарий исходника

```

IPDisplayClusterManager
```

<a id="sym-798809"></a>

## FDisplayClusterModule::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 59 · prototype

```
void FDisplayClusterModule::Release()
```

[Разбор связанной реализации](symbols-0799.md#sym-798786)

<a id="sym-798810"></a>

## FDisplayClusterModule::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 60 · prototype

```
bool FDisplayClusterModule::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & NodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798787)

<a id="sym-798811"></a>

## FDisplayClusterModule::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 61 · prototype

```
void FDisplayClusterModule::EndSession()
```

[Разбор связанной реализации](symbols-0799.md#sym-798788)

<a id="sym-798812"></a>

## FDisplayClusterModule::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 62 · prototype

```
bool FDisplayClusterModule::StartScene(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0799.md#sym-798789)

<a id="sym-798813"></a>

## FDisplayClusterModule::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 63 · prototype

```
void FDisplayClusterModule::EndScene()
```

[Разбор связанной реализации](symbols-0799.md#sym-798790)

<a id="sym-798814"></a>

## FDisplayClusterModule::StartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 64 · prototype

```
void FDisplayClusterModule::StartFrame(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798791)

<a id="sym-798815"></a>

## FDisplayClusterModule::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 65 · prototype

```
void FDisplayClusterModule::PreTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798793)

<a id="sym-798816"></a>

## FDisplayClusterModule::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 66 · prototype

```
void FDisplayClusterModule::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798794)

<a id="sym-798817"></a>

## FDisplayClusterModule::PostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 67 · prototype

```
void FDisplayClusterModule::PostTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798795)

<a id="sym-798818"></a>

## FDisplayClusterModule::EndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 68 · prototype

```
void FDisplayClusterModule::EndFrame(uint64 FrameNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798792)

<a id="sym-798819"></a>

## FDisplayClusterModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 74 · prototype

```
void FDisplayClusterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0799.md#sym-798782)

Комментарий исходника

```

IModuleInterface
```

<a id="sym-798820"></a>

## FDisplayClusterModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 75 · prototype

```
void FDisplayClusterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0799.md#sym-798783)

<a id="sym-798821"></a>

## FDisplayClusterModule::RegisterOutlinerFilters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterModule.h, строка 78 · prototype

```
void FDisplayClusterModule::RegisterOutlinerFilters()
```

[Разбор связанной реализации](symbols-0799.md#sym-798784)

<a id="sym-798822"></a>

## FDisplayClusterCustomVersion::FDisplayClusterCustomVersion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/DisplayClusterVersion.h, строка 11 · prototype

```
FDisplayClusterCustomVersion::FDisplayClusterCustomVersion()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-798823"></a>

## FDisplayClusterGameManager::FDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 35 · function

```
FDisplayClusterGameManager::FDisplayClusterGameManager()
```

AST · строки 35–40

```
36 Инициализирует — : ConfigData(nullptr) , CurrentOperationMode(EDisplayClusterOperationMode::Disabled) , CurrentWorld(nullptr)
39 Пустое тело функции.
```

<a id="sym-798824"></a>

## FDisplayClusterGameManager::~FDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 42 · function

```
FDisplayClusterGameManager::~FDisplayClusterGameManager()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-798825"></a>

## FDisplayClusterGameManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 50 · function

```
bool FDisplayClusterGameManager::Init(EDisplayClusterOperationMode OperationMode)
```

AST · строки 50–55

```
52 Записывает в CurrentOperationMode значение OperationMode
54 Возвращает true
```

<a id="sym-798826"></a>

## FDisplayClusterGameManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 57 · function

```
void FDisplayClusterGameManager::Release()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-798827"></a>

## FDisplayClusterGameManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 61 · function

```
bool FDisplayClusterGameManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

AST · строки 61–66

```
63 Записывает в ClusterNodeId значение InNodeId
64 Записывает в ConfigData значение InConfigData
65 Возвращает true
```

<a id="sym-798828"></a>

## FDisplayClusterGameManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 68 · function

```
void FDisplayClusterGameManager::EndSession()
```

Передаёт управление ClusterNodeId.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ClusterNodeId.Reset()
```

<a id="sym-798829"></a>

## FDisplayClusterGameManager::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 73 · function

```
bool FDisplayClusterGameManager::StartScene(UWorld * InWorld)
```

AST · строки 73–160

```
75 Объявляет — FScopeLock Lock(&InternalsSyncScope);
77 Если (!InWorld || !ConfigData)
79   Возвращает false
82 Записывает в CurrentWorld значение InWorld
85 Объявляет — ADisplayClusterRootActor* RootActor = FindRootActor(InWorld, ConfigData);
87 Если (GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster)
90   Если (RootActor)
92     Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Chose DCRA '%ls' corresponding to asset '%ls'", *RootActor->GetName(), *ConfigData->Info.AssetPath )
97     Вызывает RootActor->OverrideFromConfig(ConfigData)
103   Иначе
106     Объявляет — FVector StartLocation = FVector::ZeroVector;
107     Объявляет — FRotator StartRotation = FRotator::ZeroRotator;
110     Объявляет — TActorIterator<APlayerStart> It(InWorld);
111     Если (It)
113       Записывает в StartLocation значение (*It)->GetActorLocation()
114       Записывает в StartRotation значение (*It)->GetActorRotation()
120     Объявляет — const FString AssetPath = (ConfigData->Info.AssetPath.EndsWith(TEXT("_C")) ? ConfigData->Info.AssetPath : ConfigData->Info.AssetPath + TEXT("_C"));
124     Если (UClass* ActorClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, *AssetPath)))
127       Если (AActor* NewActor = CurrentWorld->SpawnActor<AActor>(ActorClass, StartLocation, StartRotation, FActorSpawnParameters()))
129         Записывает в RootActor значение Cast<ADisplayClusterRootActor>(NewActor)
131         Если (RootActor)
133           Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Instantiated DCRA from asset '%ls'", *ConfigData->Info.AssetPath)
136           Вызывает RootActor->OverrideFromConfig(ConfigData)
142     Если (!RootActor)
144       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Couldn't find a configuration asset '%ls'. Initializing default DCRA...", *ConfigData->Info.AssetPath)
146       Записывает в RootActor значение CurrentWorld->SpawnActor<ADisplayClusterRootActor>(ADisplayClusterRootActor::StaticClass(), StartLocation, StartRotation, FActorSpawnParameters())
147       Если (RootActor)
149         Вызывает RootActor->InitializeFromConfig(ConfigData)
157 Вызывает DisplayClusterRootActorRef.SetSceneActor(RootActor)
159 Возвращает true
```

<a id="sym-798830"></a>

## FDisplayClusterGameManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 162 · function

```
void FDisplayClusterGameManager::EndScene()
```

AST · строки 162–167

```
164 Объявляет — FScopeLock Lock(&InternalsSyncScope);
165 Вызывает DisplayClusterRootActorRef.ResetSceneActor()
166 Записывает в CurrentWorld значение nullptr
```

<a id="sym-798831"></a>

## FDisplayClusterGameManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 169 · function

```
void FDisplayClusterGameManager::PreTick(float DeltaSeconds)
```

AST · строки 169–187

```
173 Если (const AActor* const DCRA = DisplayClusterRootActorRef.GetOrFindSceneActor())
175   Если (const ULevel* const Level = DCRA->GetLevel())
177     Если (!Level->bIsVisible)
179       Если (ULevelStreaming* const StreamingLevel = FLevelUtils::FindStreamingLevel(Level))
181         Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "A streaming level containing the active DCRA instance is currently invisible. Forcing level visibility on.")
182         Вызывает StreamingLevel->SetShouldBeVisible(true)
```

<a id="sym-798832"></a>

## FDisplayClusterGameManager::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 193 · function

```
ADisplayClusterRootActor * FDisplayClusterGameManager::GetRootActor() const
```

AST · строки 193–197

```
195 Объявляет — FScopeLock Lock(&InternalsSyncScope);
196 Возвращает Cast<ADisplayClusterRootActor>(DisplayClusterRootActorRef.GetOrFindSceneActor())
```

<a id="sym-798833"></a>

## FDisplayClusterGameManager::GetAllRootActorsFromWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 202 · function

```
TArray<ADisplayClusterRootActor * > FDisplayClusterGameManager::GetAllRootActorsFromWorld(UWorld * InWorld)
```

AST · строки 202–223

```
204 Объявляет — TArray<ADisplayClusterRootActor*> FoundActors;
205 Вызывает FoundActors.Reserve(16)
208 Вызывает FindRootActorsInWorld(InWorld, FoundActors)
211 Объявляет — const TArray<ULevelStreaming*>& StreamingLevels = InWorld->GetStreamingLevels();
212 Перебор — for (const ULevelStreaming* const StreamingLevel : StreamingLevels)
214   Если (StreamingLevel && StreamingLevel->GetLevelStreamingState() == ELevelStreamingState::LoadedVisible)
217     Объявляет — const TSoftObjectPtr<UWorld>& SubWorldAsset = StreamingLevel->GetWorldAsset();
218     Вызывает FindRootActorsInWorld(SubWorldAsset.Get(), FoundActors)
222 Возвращает FoundActors
```

<a id="sym-798834"></a>

## FDisplayClusterGameManager::FindRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 225 · function

```
ADisplayClusterRootActor * FDisplayClusterGameManager::FindRootActor(UWorld * InWorld,UDisplayClusterConfigurationData * InConfigData)
```

AST · строки 225–287

```
227 Объявляет — TArray<ADisplayClusterRootActor*> FoundActors = FDisplayClusterGameManager::GetAllRootActorsFromWorld(InWorld);
229 Ветка препроцессора — #if WITH_EDITOR
230   Если (InWorld->IsPlayInEditor())
236     Объявляет — TArray<ADisplayClusterRootActor*> FoundActorsForPIE;
237     Перебор — for (ADisplayClusterRootActor* RootActorIt : FoundActors)
239       Если (RootActorIt && !(RootActorIt->PreviewNodeId.IsEmpty() || RootActorIt->PreviewNodeId == DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone))
241         Вызывает FoundActorsForPIE.Add(RootActorIt)
245     Если (FoundActorsForPIE.IsEmpty())
248       Возвращает nullptr
251     Объявляет — ADisplayClusterRootActor* ActiveRootActor = FoundActorsForPIE[0];
253     Если (FoundActorsForPIE.Num() > 1)
255       Объявляет — FString PreviewActorsNames;
256       Перебор — for (ADisplayClusterRootActor* RootActorIt : FoundActorsForPIE)
258         Если (PreviewActorsNames.IsEmpty())
260           Вызывает PreviewActorsNames.Appendf(TEXT("%s"), *RootActorIt->GetName())
262         Иначе
264           Вызывает PreviewActorsNames.Appendf(TEXT(", %s"), *RootActorIt->GetName())
269       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Multiple PIE Preview Nodes selected at DisplayClusterRootActors - %ls. Active : %ls", *PreviewActorsNames , *ActiveRootActor->GetName())
272     Возвращает ActiveRootActor
277 Перебор — for (ADisplayClusterRootActor* Actor : FoundActors)
280   Если (DoesRootActorMatchTheAsset(Actor, InConfigData->Info.AssetPath))
282     Возвращает Actor
286 Возвращает nullptr
```

<a id="sym-798835"></a>

## FDisplayClusterGameManager::FindRootActorsInWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 289 · function

```
void FDisplayClusterGameManager::FindRootActorsInWorld(UWorld * InWorld,TArray<ADisplayClusterRootActor * > & OutActors)
```

AST · строки 289–307

```
291 Если (InWorld && InWorld->PersistentLevel)
293   Объявляет — UClass* DisplayClusterRootActorClass = StaticLoadClass(UObject::StaticClass(), nullptr, TEXT("/Script/DisplayCluster.DisplayClusterRootActor"), NULL, LOAD_None, NULL);
294   Если (DisplayClusterRootActorClass)
296     Цикл — for (TActorIterator<AActor> It(InWorld, DisplayClusterRootActorClass, EActorIteratorFlags::SkipPendingKill); It; ++It)
298       Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(*It);
299       Если (RootActor != nullptr && !RootActor->IsTemplate())
301         Вызывает UE_LOGF(LogDisplayClusterGame, VeryVerbose, "Found root actor - %ls", *RootActor->GetName())
302         Вызывает OutActors.Add(RootActor)
```

<a id="sym-798836"></a>

## FDisplayClusterGameManager::DoesRootActorMatchTheAsset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.cpp, строка 309 · function

```
bool FDisplayClusterGameManager::DoesRootActorMatchTheAsset(ADisplayClusterRootActor * RootActor,const FString & AssetReference)
```

AST · строки 309–335

```
312 Если (RootActor->IsBlueprint())
315   Цикл — for (UClass* Class = RootActor->GetClass(); Class; Class = Class->GetSuperClass())
318     Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(Class))
321       Объявляет — FString AssetPath = BPClass->GetPathName();
322       Вызывает AssetPath.RemoveFromEnd(TEXT("_C"))
325       Если (AssetPath.Equals(AssetReference, ESearchCase::IgnoreCase))
328         Возвращает true
334 Возвращает false
```

<a id="sym-798837"></a>

## FDisplayClusterGameManager::FDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 25 · prototype

```
FDisplayClusterGameManager::FDisplayClusterGameManager()
```

[Разбор связанной реализации](symbols-0799.md#sym-798823)

<a id="sym-798838"></a>

## FDisplayClusterGameManager::~FDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 26 · prototype

```
FDisplayClusterGameManager::~FDisplayClusterGameManager()
```

[Разбор связанной реализации](symbols-0799.md#sym-798824)

<a id="sym-798839"></a>

## FDisplayClusterGameManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 32 · prototype

```
bool FDisplayClusterGameManager::Init(EDisplayClusterOperationMode OperationMode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798825)

Комментарий исходника

```

IPDisplayClusterManager
```

<a id="sym-798840"></a>

## FDisplayClusterGameManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 33 · prototype

```
void FDisplayClusterGameManager::Release()
```

[Разбор связанной реализации](symbols-0799.md#sym-798826)

<a id="sym-798841"></a>

## FDisplayClusterGameManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 34 · prototype

```
bool FDisplayClusterGameManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798827)

<a id="sym-798842"></a>

## FDisplayClusterGameManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 35 · prototype

```
void FDisplayClusterGameManager::EndSession()
```

[Разбор связанной реализации](symbols-0799.md#sym-798828)

<a id="sym-798843"></a>

## FDisplayClusterGameManager::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 36 · prototype

```
bool FDisplayClusterGameManager::StartScene(UWorld * World)
```

[Разбор связанной реализации](symbols-0799.md#sym-798829)

<a id="sym-798844"></a>

## FDisplayClusterGameManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 37 · prototype

```
void FDisplayClusterGameManager::EndScene()
```

[Разбор связанной реализации](symbols-0799.md#sym-798830)

<a id="sym-798845"></a>

## FDisplayClusterGameManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 38 · prototype

```
void FDisplayClusterGameManager::PreTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798831)

<a id="sym-798846"></a>

## FDisplayClusterGameManager::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 44 · prototype

```
ADisplayClusterRootActor * FDisplayClusterGameManager::GetRootActor() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798832)

Комментарий исходника

```

IDisplayClusterGameManager
```

<a id="sym-798847"></a>

## FDisplayClusterGameManager::GetAllRootActorsFromWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 45 · prototype

```
TArray<ADisplayClusterRootActor * > FDisplayClusterGameManager::GetAllRootActorsFromWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0799.md#sym-798833)

<a id="sym-798848"></a>

## FDisplayClusterGameManager::GetWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 46 · function

```
UWorld * FDisplayClusterGameManager::GetWorld() const
```

AST · строки 46–47

```
47 Возвращает CurrentWorld
```

<a id="sym-798849"></a>

## FDisplayClusterGameManager::FindRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 51 · prototype

```
ADisplayClusterRootActor * FDisplayClusterGameManager::FindRootActor(UWorld * World,UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0799.md#sym-798834)

Комментарий исходника

```
The main function to look for a proper DCRA in a level and its sublevels
```

<a id="sym-798850"></a>

## FDisplayClusterGameManager::FindRootActorsInWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 54 · prototype

```
void FDisplayClusterGameManager::FindRootActorsInWorld(UWorld * World,TArray<ADisplayClusterRootActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0799.md#sym-798835)

Комментарий исходника

```
Auxiliary function that looks up for all DCRA instances in a level
```

<a id="sym-798851"></a>

## FDisplayClusterGameManager::DoesRootActorMatchTheAsset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/DisplayClusterGameManager.h, строка 57 · prototype

```
bool FDisplayClusterGameManager::DoesRootActorMatchTheAsset(ADisplayClusterRootActor * RootActorconst,const FString & AssetReference)
```

[Разбор связанной реализации](symbols-0799.md#sym-798836)

Комментарий исходника

```
Checks if a DCRA instance corresponds to a specified asset
```

<a id="sym-798852"></a>

## UDisplayClusterGameEngine::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 64 · function

```
void UDisplayClusterGameEngine::Init(class IEngineLoop * InEngineLoop)
```

AST · строки 64–165

```
66 Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "UDisplayClusterGameEngine::Init")
69 Записывает в OperationMode значение DetectOperationMode()
72 Вызывает ModifyCVars()
75 Если (!GDisplayCluster->Init(OperationMode))
77   Вызывает FDisplayClusterAppExit::ExitApplication(FString("Couldn't initialize DisplayCluster module"), FDisplayClusterAppExit::EExitType::KillImmediately)
83 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().AddLambda([this]() { PreExitImpl(); })
88 Если (OperationMode == EDisplayClusterOperationMode::Cluster)
93   Объявляет — auto ParseCommandArg = [](const FString& CommandLine, const FString& ArgName, FString& OutArgVal) { const FString Tag = FString::Printf(TEXT("-%s="), *ArgName); const int32 TagPos = CommandLine.Find(Tag); if (TagPos == INDEX_NONE) { // Try old method, where the '-' prefix is missing and quoted values with spaces are not supported. return FParse::Value(*CommandLine, *ArgName, OutArgVal); } const TCHAR* TagValue = &CommandLine[TagPos + Tag.Len()]; return FParse::Token(TagValue, OutArgVal, false); };
109   Объявляет — FString ConfigPath;
110   Если (!ParseCommandArg(FCommandLine::Get(), DisplayClusterStrings::args::Config, ConfigPath))
112     Вызывает FDisplayClusterAppExit::ExitApplication(FString("No config file specified. Cluster operation mode requires config file."), FDisplayClusterAppExit::EExitType::KillImmediately)
116   Вызывает DisplayClusterHelpers::str::TrimStringValue(ConfigPath)
119   Объявляет — const EDisplayClusterConfigurationVersion ConfigVersion = IDisplayClusterConfiguration::Get().GetConfigVersion(ConfigPath);
120   Если (!ValidateConfigFile(ConfigPath))
122     Вызывает FDisplayClusterAppExit::ExitApplication(FString("An invalid or outdated configuration file was specified. Please consider using nDisplay configurator to update the config files."), FDisplayClusterAppExit::EExitType::KillImmediately)
126   Объявляет — UDisplayClusterConfigurationData* ConfigData = IDisplayClusterConfiguration::Get().LoadConfig(ConfigPath);
127   Если (!ConfigData)
129     Вызывает FDisplayClusterAppExit::ExitApplication(FString("An error occurred during loading the configuration file"), FDisplayClusterAppExit::EExitType::KillImmediately)
133   Объявляет — FString NodeId;
134   Если (!ParseCommandArg(FCommandLine::Get(), DisplayClusterStrings::args::Node, NodeId))
136     Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Node ID is not specified. Trying to resolve from host address...")
139     Если (!GetResolvedNodeId(ConfigData, NodeId))
141       Вызывает FDisplayClusterAppExit::ExitApplication(FString("Couldn't resolve node ID. Try to specify host addresses explicitly."), FDisplayClusterAppExit::EExitType::KillImmediately)
144     Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Node ID has been successfully resolved: %ls", *NodeId)
148   Вызывает DisplayClusterHelpers::str::TrimStringValue(NodeId)
151   Если (!GDisplayCluster->StartSession(ConfigData, NodeId))
153     Вызывает FDisplayClusterAppExit::ExitApplication(FString("Couldn't start DisplayCluster session"), FDisplayClusterAppExit::EExitType::KillImmediately)
157   Вызывает InitializeInternals()
161 Вызывает UGameEngine::Init(InEngineLoop)
163 Вызывает OnOverrideBrowseURL.BindUObject(this, &UDisplayClusterGameEngine::BrowseLoadMap)
164 Вызывает OnOverridePendingNetGameUpdate.BindUObject(this, &UDisplayClusterGameEngine::PendingLevelUpdate)
```

<a id="sym-798853"></a>

## UDisplayClusterGameEngine::Init::__anonef798c660102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 84 · function

```
UDisplayClusterGameEngine::Init::__anonef798c660102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Вызывает PreExitImpl()
```

<a id="sym-798854"></a>

## UDisplayClusterGameEngine::Init::__anonef798c660202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 94 · function

```
UDisplayClusterGameEngine::Init::__anonef798c660202(const FString& CommandLine, const FString& ArgName, FString& OutArgVal)
```

Лямбда AST · строки 94–106

```
93 Захват лямбды — []
95 Объявляет — const FString Tag = FString::Printf(TEXT("-%s="), *ArgName);
96 Объявляет — const int32 TagPos = CommandLine.Find(Tag);
98 Если (TagPos == INDEX_NONE)
101   Возвращает FParse::Value(*CommandLine, *ArgName, OutArgVal)
104 Объявляет — const TCHAR* TagValue = &CommandLine[TagPos + Tag.Len()];
105 Возвращает FParse::Token(TagValue, OutArgVal, false)
```

<a id="sym-798855"></a>

## UDisplayClusterGameEngine::DetectOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 167 · function

```
EDisplayClusterOperationMode UDisplayClusterGameEngine::DetectOperationMode() const
```

AST · строки 167–178

```
169 Объявляет — EDisplayClusterOperationMode OpMode = EDisplayClusterOperationMode::Disabled;
170 Если (FParse::Param(FCommandLine::Get(), DisplayClusterStrings::args::Cluster))
172   Записывает в OpMode значение EDisplayClusterOperationMode::Cluster
175 Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Detected operation mode: %ls", *DisplayClusterTypesConverter::template ToString(OpMode))
177 Возвращает OpMode
```

<a id="sym-798856"></a>

## UDisplayClusterGameEngine::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 180 · function

```
bool UDisplayClusterGameEngine::InitializeInternals()
```

AST · строки 180–211

```
183 Объявляет — const IPDisplayCluster* const DCAPI = GDisplayCluster;
184 Если (!DCAPI)
186   Вызывает UE_LOGF(LogDisplayClusterEngine, Warning, "Could not initialize DC game engine, invalid GDisplayCluster")
187   Возвращает false
191 Объявляет — const UDisplayClusterConfigurationData* Config = DCAPI->GetPrivateConfigMgr()->GetConfig();
192 Вызывает check(Config)
195 Записывает в Diagnostics значение Config->Diagnostics
198 Объявляет — FOnClusterEventJsonListener GameSyncTransition = FOnClusterEventJsonListener::CreateUObject(this, &UDisplayClusterGameEngine::GameSyncChange);
199 Вызывает DCAPI->GetPrivateClusterMgr()->AddClusterEventJsonListener(GameSyncTransition)
202 Объявляет — const UDisplayClusterConfigurationClusterNode* CfgLocalNode = DCAPI->GetPrivateConfigMgr()->GetLocalNode();
203 Объявляет — const bool bSoundEnabled = (CfgLocalNode ? CfgLocalNode->bIsSoundEnabled : false);
204 Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Configuring sound enabled: %ls", *DisplayClusterTypesConverter::template ToString(bSoundEnabled))
205 Если (!bSoundEnabled)
207   Записывает в AudioDeviceManager значение nullptr
210 Возвращает true
```

<a id="sym-798857"></a>

## UDisplayClusterGameEngine::GetResolvedNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 214 · function

```
bool UDisplayClusterGameEngine::GetResolvedNodeId(const UDisplayClusterConfigurationData * ConfigData,FString & NodeId) const
```

AST · строки 214–266

```
216 Объявляет — TArray<TSharedPtr<FInternetAddr>> LocalAddresses;
217 Если (!ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(LocalAddresses))
219   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Couldn't get local addresses list. Cannot find node ID by its address.")
220   Возвращает false
223 Если (LocalAddresses.Num() < 1)
225   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "No local addresses found")
226   Возвращает false
231 Если (!IsValid(ConfigData) || !IsValid(ConfigData->Cluster))
233   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "Cannot resolve the node ID: the nDisplay config %ls could not be resolved.", !IsValid(ConfigData) ? TEXT("data") : TEXT("cluster"))
237   Возвращает false
240 Перебор — for (const auto& ClusterNodeIt : ConfigData->Cluster->Nodes)
242   Если (ClusterNodeIt.Key.IsEmpty() || !IsValid(ClusterNodeIt.Value))
244     Переходит к следующей итерации — continue;
247   Перебор — for (const auto& LocalAddress : LocalAddresses)
249     Объявляет — const FIPv4Endpoint ep(LocalAddress);
250     Объявляет — const FString epaddr = ep.Address.ToString();
252     Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "Comparing addresses: %ls - %ls", *epaddr, *ClusterNodeIt.Value->Host)
255     Если (epaddr.Equals(ClusterNodeIt.Value->Host, ESearchCase::IgnoreCase))
258       Записывает в NodeId значение ClusterNodeIt.Key
259       Возвращает true
265 Возвращает false
```

<a id="sym-798858"></a>

## UDisplayClusterGameEngine::ValidateConfigFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 268 · function

```
bool UDisplayClusterGameEngine::ValidateConfigFile(const FString & FilePath)
```

AST · строки 268–296

```
270 Объявляет — const EDisplayClusterConfigurationVersion ConfigVersion = IDisplayClusterConfiguration::Get().GetConfigVersion(FilePath);
271 Выбор ветви — switch (ConfigVersion)
273   Ветка EDisplayClusterConfigurationVersion::Version_426
275     Вызывает UE_LOGF(LogDisplayClusterEngine, Error, "Detected old (.ndisplay 4.26 or .ndisplay 4.27p1) config format. Please upgrade to the actual version.")
276     Возвращает true
278   Ветка EDisplayClusterConfigurationVersion::Version_427
280     Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Detected (.ndisplay 4.27) config format")
281     Возвращает true
283   Ветка EDisplayClusterConfigurationVersion::Version_500
285     Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Detected (.ndisplay 5.00) config format")
286     Возвращает true
288   Ветка EDisplayClusterConfigurationVersion::Unknown
289   Ветка default
291     Вызывает UE_LOGF(LogDisplayClusterEngine, Error, "Unknown or unsupported config format")
292     Выходит из ближайшего цикла или switch — break;
295 Возвращает false
```

<a id="sym-798859"></a>

## UDisplayClusterGameEngine::PreExit

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 298 · function

```
void UDisplayClusterGameEngine::PreExit()
```

AST · строки 298–304

```
300 Вызывает PreExitImpl()
303 Вызывает UGameEngine::PreExit()
```

<a id="sym-798860"></a>

## UDisplayClusterGameEngine::PreExitImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 306 · function

```
void UDisplayClusterGameEngine::PreExitImpl()
```

AST · строки 306–317

```
308 Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "UDisplayClusterGameEngine::PreExitImpl")
310 Если (OperationMode == EDisplayClusterOperationMode::Cluster)
313   Вызывает GDisplayCluster->EndScene()
315   Вызывает GDisplayCluster->EndSession()
```

<a id="sym-798861"></a>

## UDisplayClusterGameEngine::LoadMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 319 · function

```
bool UDisplayClusterGameEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

AST · строки 319–368

```
321 Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "UDisplayClusterGameEngine::LoadMap, URL=%ls", *URL.ToString())
323 Если (OperationMode == EDisplayClusterOperationMode::Cluster)
326   Вызывает GDisplayCluster->EndScene()
329   Если (!Super::LoadMap(WorldContext, URL, Pending, Error))
331     Возвращает false
335   Вызывает GDisplayCluster->StartScene(WorldContext.World())
336   Записывает в WorldContextObject значение WorldContext.World()
338   Вызывает UGameplayStatics::SetGamePaused(WorldContextObject, BarrierAvoidanceOn())
340   Если (BarrierAvoidanceOn() && RunningMode != EDisplayClusterRunningMode::Startup)
342     Объявляет — IPDisplayClusterClusterManager& ClusterMgr = *GDisplayCluster->GetPrivateClusterMgr();
344     Объявляет — FDisplayClusterClusterEventJson WaitForGameEvent;
345     Записывает в WaitForGameEvent.Category значение DisplayClusterGameEngineUtils::WaitForGameCategory
346     Записывает в WaitForGameEvent.Type значение URL.ToString()
347     Записывает в WaitForGameEvent.Name значение ClusterMgr.GetNodeId()
348     Записывает в WaitForGameEvent.bIsSystemEvent значение true
349     Записывает в WaitForGameEvent.bShouldDiscardOnRepeat значение false
351     Вызывает ClusterMgr.EmitClusterEventJson(WaitForGameEvent, false)
353     Записывает в RunningMode значение EDisplayClusterRunningMode::WaitingForSync
355     Вызывает UE_LOGF(LogDisplayClusterEngine, Display, "LoadMap occurred after startup for Level %ls", *WaitForGameEvent.Type)
357   Иначе
359     Вызывает CheckGameStartBarrier()
362 Иначе
364   Возвращает Super::LoadMap(WorldContext, URL, Pending, Error)
367 Возвращает true
```

<a id="sym-798862"></a>

## UDisplayClusterGameEngine::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 370 · function

```
void UDisplayClusterGameEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

AST · строки 370–426

```
372 Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "UDisplayClusterGameEngine::Tick, Delta=%f, Idle=%d", DeltaSeconds, bIdleMode ? 1 : 0)
374 Если (CanTick())
376   Объявляет — IPDisplayClusterClusterManager& ClusterMgr = *GDisplayCluster->GetPrivateClusterMgr();
380   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "Sync frame start")
381   Вызывает ClusterMgr.GetNetApi().GetClusterSyncAPI()->WaitForFrameStart()
384   Вызывает GDisplayCluster->StartFrame(GFrameCounter)
386   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "DisplayCluster delta seconds: %f", DeltaSeconds)
389   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "Perform PreTick()")
390   Вызывает GDisplayCluster->PreTick(DeltaSeconds)
393   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "Perform UGameEngine::Tick()")
394   Вызывает Super::Tick(DeltaSeconds, bIdleMode || bForcedTickIdleMode)
397   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "Perform PostTick()")
398   Вызывает GDisplayCluster->PostTick(DeltaSeconds)
400   Если (Diagnostics.bSimulateLag)
402     Объявляет — const float LagTime = FMath::RandRange(Diagnostics.MinLagTime, Diagnostics.MaxLagTime);
403     Вызывает UE_LOGF(LogDisplayClusterEngine, Log, "Simulating lag: %f seconds", LagTime)
404     Вызывает FPlatformProcess::Sleep(LagTime)
409   Вызывает ClusterMgr.GetNetApi().GetClusterSyncAPI()->WaitForFrameEnd()
412   Вызывает GDisplayCluster->EndFrame(GFrameCounter)
414   Если (bIsRenderingSuspended)
416     Записывает в bIsRenderingSuspended значение false
419   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "Sync frame end")
421 Иначе
423   Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "UDisplayClusterGameEngine::Tick, Tick() is not allowed")
424   Вызывает Super::Tick(DeltaSeconds, bIdleMode)
```

<a id="sym-798863"></a>

## UDisplayClusterGameEngine::UpdateTimeAndHandleMaxTickRate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 429 · function

```
void UDisplayClusterGameEngine::UpdateTimeAndHandleMaxTickRate()
```

AST · строки 429–440

```
431 Вызывает UE_LOGF(LogDisplayClusterEngine, Verbose, "UDisplayClusterGameEngine::UpdateTimeAndHandleMaxTickRate")
433 Вызывает UEngine::UpdateTimeAndHandleMaxTickRate()
435 Если (CanTick())
438   Вызывает GDisplayCluster->GetPrivateClusterMgr()->SyncTimeData()
```

<a id="sym-798864"></a>

## UDisplayClusterGameEngine::CanTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 442 · function

```
bool UDisplayClusterGameEngine::CanTick() const
```

AST · строки 442–447

```
444 Возвращает (RunningMode == EDisplayClusterRunningMode::Synced || RunningMode == EDisplayClusterRunningMode::WaitingForSync) && OperationMode == EDisplayClusterOperationMode::Cluster
```

<a id="sym-798865"></a>

## UDisplayClusterGameEngine::BarrierAvoidanceOn

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 449 · function

```
bool UDisplayClusterGameEngine::BarrierAvoidanceOn() const
```

AST · строки 449–452

```
451 Возвращает CVarGameStartBarrierAvoidance.GetValueOnGameThread() != 0
```

<a id="sym-798866"></a>

## UDisplayClusterGameEngine::OutOfSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 454 · function

```
bool UDisplayClusterGameEngine::OutOfSync() const
```

AST · строки 454–457

```
456 Возвращает SyncMap.Num() != 0
```

<a id="sym-798867"></a>

## UDisplayClusterGameEngine::ReceivedSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 459 · function

```
void UDisplayClusterGameEngine::ReceivedSync(const FString & Level,const FString & NodeId)
```

AST · строки 459–477

```
461 Вызывает UE_LOGF(LogDisplayClusterEngine,Display, "GameSyncChange event received.")
462 Объявляет — TSet<FString> &SyncItem = SyncMap.FindOrAdd(Level);
463 Вызывает SyncItem.Add(NodeId)
464 Если (SyncItem.Num() == GDisplayCluster->GetPrivateClusterMgr()->GetNodesAmount())
466   Вызывает SyncMap.Remove(Level)
468 Перебор — for (const TTuple<FString, TSet<FString>>& SyncObj : SyncMap)
470   Объявляет — FString Join = Algo::Accumulate(SyncObj.Value, FString(), [](FString Result, const FString& Value) { Result = Result + ", " + Value; return MoveTemp(Result); });
475   Вызывает UE_LOGF(LogDisplayClusterEngine,Display, "    %ls -> %ls", *SyncObj.Key, *Join)
```

<a id="sym-798868"></a>

## UDisplayClusterGameEngine::ReceivedSync::__anonef798c660302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 471 · function

```
UDisplayClusterGameEngine::ReceivedSync::__anonef798c660302(FString Result, const FString& Value)
```

Лямбда AST · строки 471–474

```
470 Захват лямбды — []
472 Записывает в Result значение Result + ", " + Value
473 Возвращает MoveTemp(Result)
```

<a id="sym-798869"></a>

## UDisplayClusterGameEngine::CheckGameStartBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 479 · function

```
void UDisplayClusterGameEngine::CheckGameStartBarrier()
```

AST · строки 479–505

```
481 Если (!BarrierAvoidanceOn())
483   Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetClusterSyncAPI()->WaitForGameStart()
485 Иначе
487   Если (!OutOfSync())
489     Вызывает UE_LOGF(LogDisplayClusterEngine, Display, "CheckGameStartBarrier - we are no longer out of sync. Restoring Play.")
490     Если (RunningMode == EDisplayClusterRunningMode::Startup)
492       Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetClusterSyncAPI()->WaitForGameStart()
494     Вызывает UGameplayStatics::SetGamePaused(WorldContextObject,false)
495     Записывает в RunningMode значение EDisplayClusterRunningMode::Synced
497   Иначе
497     Если (!UGameplayStatics::IsGamePaused(WorldContextObject))
499       Вызывает UE_LOGF(LogDisplayClusterEngine, Display, "CheckGameStartBarrier - we are out of sync. Pausing Play.")
502       Вызывает UGameplayStatics::SetGamePaused(WorldContextObject,true)
```

<a id="sym-798870"></a>

## UDisplayClusterGameEngine::GameSyncChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 507 · function

```
void UDisplayClusterGameEngine::GameSyncChange(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 507–517

```
509 Если (BarrierAvoidanceOn())
511   Если (InEvent.Category == DisplayClusterGameEngineUtils::WaitForGameCategory)
513     Вызывает ReceivedSync(InEvent.Type,InEvent.Name)
514     Вызывает CheckGameStartBarrier()
```

<a id="sym-798871"></a>

## UDisplayClusterGameEngine::BrowseLoadMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 519 · function

```
EBrowseReturnVal::Type UDisplayClusterGameEngine::BrowseLoadMap(FWorldContext & WorldContext,FURL URL,FString & Error)
```

AST · строки 519–606

```
521 Объявляет — FString DisplayClusterServerType;
522 Вызывает FParse::Value(FCommandLine::Get(), TEXT("dc_replicationserver_type"), DisplayClusterServerType)
524 Объявляет — const bool IsDisplayCluster = (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster);
525 Объявляет — const bool IsDisplayClusterListenServer = IsDisplayCluster && DisplayClusterServerType.Equals(TEXT("listen"));
527 Если (URL.IsLocalInternal() && !IsDisplayClusterListenServer)
530   Возвращает LoadMap(WorldContext, URL, NULL, Error) ? EBrowseReturnVal::Success : EBrowseReturnVal::Failure
532 Иначе
532   Если ((URL.IsInternal() && GIsClient) || (URL.IsLocalInternal() && IsDisplayClusterListenServer))
534     Объявляет — EBrowseReturnVal::Type BrowseResult = EBrowseReturnVal::Failure;
536     Если (IsDisplayClusterListenServer)
538       Записывает в BrowseResult значение LoadMap(WorldContext, URL, NULL, Error) ? EBrowseReturnVal::Success : EBrowseReturnVal::Failure
541     Если ((URL.IsInternal() && GIsClient) || (BrowseResult == EBrowseReturnVal::Success))
544       Если (WorldContext.PendingNetGame)
546         Вызывает CancelPending(WorldContext)
550       Если (WorldContext.World() && ShouldShutdownWorldNetDriver())
552         Вызывает ShutdownWorldNetDriver(WorldContext.World())
555       Записывает в WorldContext.PendingNetGame значение NewObject<UPendingNetGame>()
556       Вызывает WorldContext.PendingNetGame->Initialize(URL)
557       Вызывает WorldContext.PendingNetGame->InitNetDriver()
559       Объявляет — UNetDriver* PendingNetDriver = WorldContext.PendingNetGame->GetNetDriver();
561       Если (IsDisplayCluster && PendingNetDriver)
563         Объявляет — const bool bIsDisplayClusterNetDriver = PendingNetDriver->GetClass()->GetName().Equals(TEXT("DisplayClusterNetDriver"));
565         Если (bIsDisplayClusterNetDriver)
569           Записывает в bForcedTickIdleMode значение true
575           Записывает в bIsRenderingSuspended значение true
579       Если (!WorldContext.PendingNetGame)
582         Записывает в Error значение NSLOCTEXT("Engine", "PendingNetGameInitFailure", "Error initializing the network driver.").ToString()
583         Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::PendingNetGameCreateFailure, Error)
584         Возвращает EBrowseReturnVal::Failure
587       Если (!WorldContext.PendingNetGame->NetDriver)
591         Вызывает BroadcastTravelFailure(WorldContext.World(), ETravelFailure::PendingNetGameCreateFailure, WorldContext.PendingNetGame->ConnectionError)
592         Записывает в WorldContext.PendingNetGame значение NULL
593         Возвращает EBrowseReturnVal::Failure
595       Возвращает EBrowseReturnVal::Pending
598   Иначе
598     Если (URL.IsInternal())
601       Записывает в Error значение NSLOCTEXT("Engine", "ServerOpen", "Servers can't open network URLs").ToString()
602       Возвращает EBrowseReturnVal::Failure
605 Возвращает EBrowseReturnVal::Failure
```

<a id="sym-798872"></a>

## UDisplayClusterGameEngine::PendingLevelUpdate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 608 · function

```
void UDisplayClusterGameEngine::PendingLevelUpdate(FWorldContext & Context,float DeltaSeconds)
```

AST · строки 608–687

```
611 Если (Context.PendingNetGame)
613   Вызывает Context.PendingNetGame->Tick(DeltaSeconds)
614   Если (Context.PendingNetGame && Context.PendingNetGame->ConnectionError.Len() > 0)
616     Вызывает BroadcastNetworkFailure(NULL, Context.PendingNetGame->NetDriver, ENetworkFailure::PendingConnectionFailure, Context.PendingNetGame->ConnectionError)
617     Вызывает CancelPending(Context)
619   Иначе
619     Если (Context.PendingNetGame && Context.PendingNetGame->bSuccessfullyConnected && !Context.PendingNetGame->bSentJoinRequest && !Context.PendingNetGame->bLoadedMapSuccessfully && (Context.OwningGameInstance == NULL || !Context.OwningGameInstance->DelayPendingNetGameTravel()))
621       Если (Context.PendingNetGame->HasFailedTravel())
623         Вызывает BrowseToDefaultMap(Context)
624         Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::TravelFailure, TEXT("Travel failed for unknown reason"))
626       Иначе
626         Если (!MakeSureMapNameIsValid(Context.PendingNetGame->URL.Map))
628           Вызывает BrowseToDefaultMap(Context)
629           Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::PackageMissing, Context.PendingNetGame->URL.Map)
631         Иначе
631           Если (!Context.PendingNetGame->bLoadedMapSuccessfully)
634             Объявляет — FString Error;
635             Объявляет — FString DisplayClusterServerType;
636             Вызывает FParse::Value(FCommandLine::Get(), TEXT("dc_replicationserver_type"), DisplayClusterServerType)
638             Объявляет — const bool IsDisplayCluster = FParse::Param(FCommandLine::Get(), TEXT("dc_cluster"));
639             Объявляет — const bool IsDisplayClusterListenServer = IsDisplayCluster && DisplayClusterServerType.Equals(TEXT("listen"));
641             Объявляет — bool bLoadedMapSuccessfully = true;
643             Если (IsDisplayClusterListenServer)
645               Вызывает MovePendingLevel(Context)
647             Иначе
649               Записывает в bLoadedMapSuccessfully значение LoadMap(Context, Context.PendingNetGame->URL, Context.PendingNetGame, Error)
652             Если (Context.PendingNetGame != nullptr)
654               Если (!Context.PendingNetGame->LoadMapCompleted(this, Context, bLoadedMapSuccessfully, Error))
656                 Вызывает BrowseToDefaultMap(Context)
657                 Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::LoadMapFailure, Error)
660             Иначе
662               Вызывает BrowseToDefaultMap(Context)
663               Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::TravelFailure, Error)
668   Если (Context.PendingNetGame && Context.PendingNetGame->bLoadedMapSuccessfully && (Context.OwningGameInstance == NULL || !Context.OwningGameInstance->DelayCompletionOfPendingNetGameTravel()))
670     Если (!Context.PendingNetGame->HasFailedTravel())
672       Вызывает Context.PendingNetGame->TravelCompleted(this, Context)
673       Записывает в Context.PendingNetGame значение nullptr
675     Иначе
677       Вызывает CancelPending(Context)
678       Вызывает BrowseToDefaultMap(Context)
679       Вызывает BroadcastTravelFailure(Context.World(), ETravelFailure::LoadMapFailure, TEXT("Travel failed for unknown reason"))
683 Иначе
683   Если (TransitionType == ETransitionType::WaitingToConnect)
685     Записывает в TransitionType значение ETransitionType::None
```

<a id="sym-798873"></a>

## UDisplayClusterGameEngine::ModifyCVars

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterGameEngine.cpp, строка 689 · function

```
void UDisplayClusterGameEngine::ModifyCVars()
```

AST · строки 689–699

```
695 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.D3D12.PresentOnSubmissionThread")))
697   Вызывает CVar->Set(false)
```

<a id="sym-798874"></a>

## UDisplayClusterPlayerInput::UDisplayClusterPlayerInput

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterPlayerInput.cpp, строка 25 · function

```
UDisplayClusterPlayerInput::UDisplayClusterPlayerInput()
```

AST · строки 25–48

```
26 Инициализирует — : Super() , bReplicatePrimary(false)
30 Если (GDisplayCluster && GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster)
32   Если (const IPDisplayClusterConfigManager* const ConfigMgr = GDisplayCluster->GetPrivateConfigMgr())
34     Если (const UDisplayClusterConfigurationData* ConfigData = ConfigMgr->GetConfig())
36       Объявляет — const FString& SyncPolicyType = ConfigData->Cluster->Sync.InputSyncPolicy.Type;
37       Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Native input sync policy: %ls", *SyncPolicyType)
40       Если (SyncPolicyType.Equals(DisplayClusterConfigurationStrings::config::cluster::input_sync::InputSyncPolicyReplicatePrimary, ESearchCase::IgnoreCase))
43         Записывает в bReplicatePrimary значение true
```

<a id="sym-798875"></a>

## UDisplayClusterPlayerInput::ProcessInputStack

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterPlayerInput.cpp, строка 50 · function

```
void UDisplayClusterPlayerInput::ProcessInputStack(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

AST · строки 50–59

```
53 Если (bReplicatePrimary)
55   Вызывает ProcessPolicy_ReplicatePrimary(InputComponentStack, DeltaTime, bGamePaused)
58 Вызывает Super::ProcessInputStack(InputComponentStack, DeltaTime, bGamePaused)
```

<a id="sym-798876"></a>

## UDisplayClusterPlayerInput::SerializeKeyStateMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterPlayerInput.cpp, строка 61 · function

```
bool UDisplayClusterPlayerInput::SerializeKeyStateMap(TMap<FString,TArray<uint8>> & OutKeyStateMap)
```

AST · строки 61–105

```
64 Объявляет — TMap<FKey, FKeyState>& StateMap = GetKeyStateMap();
65 Перебор — for (TPair<FKey, FKeyState>& It : StateMap)
68   Объявляет — TArray<uint8> KeyStateBuffer;
69   Объявляет — FMemoryWriter KeyStateWriter(KeyStateBuffer);
72   Операция — KeyStateWriter << It.Value.RawValue
73   Операция — KeyStateWriter << It.Value.Value
74   Операция — KeyStateWriter << It.Value.LastUpDownTransitionTime
75   Операция — KeyStateWriter << It.Value.SampleCountAccumulator
76   Операция — KeyStateWriter << It.Value.RawValueAccumulator
79   Объявляет — uint8 BitField = 0;
80   Обновляет BitField операцией |= с (It.Value.bDown & 0x01) << 0
81   Обновляет BitField операцией |= с (It.Value.bDownPrevious & 0x01) << 1
82   Обновляет BitField операцией |= с (It.Value.bConsumed & 0x01) << 2
83   Обновляет BitField операцией |= с (It.Value.bWasJustFlushed & 0x01) << 3
84   Обновляет BitField операцией |= с (It.Value.PairSampledAxes & 0x07) << 4
85   Операция — KeyStateWriter << BitField
88   Цикл — for (int ArrayIdx = 0; ArrayIdx < IE_MAX; ++ArrayIdx)
90     Операция — KeyStateWriter << It.Value.EventCounts[ArrayIdx]
94   Цикл — for (int ArrayIdx = 0; ArrayIdx < IE_MAX; ++ArrayIdx)
96     Операция — KeyStateWriter << It.Value.EventAccumulator[ArrayIdx]
99   Объявляет — FString KeyName = It.Key.ToString();
100   Вызывает UE_LOGF(LogDisplayClusterGame, VeryVerbose, "Input data serialized: %ls @ %d bytes", *KeyName, KeyStateBuffer.Num())
101   Вызывает OutKeyStateMap.Emplace(MoveTemp(KeyName), MoveTemp(KeyStateBuffer))
104 Возвращает true
```

<a id="sym-798877"></a>

## UDisplayClusterPlayerInput::DeserializeKeyStateMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterPlayerInput.cpp, строка 107 · function

```
bool UDisplayClusterPlayerInput::DeserializeKeyStateMap(const TMap<FString,TArray<uint8>> & InKeyStateMap)
```

AST · строки 107–158

```
109 Объявляет — TMap<FKey, FKeyState>& StateMap = GetKeyStateMap();
112 Вызывает StateMap.Reset()
115 Перебор — for (const TPair<FString, TArray<uint8>>& It : InKeyStateMap)
117   Вызывает UE_LOGF(LogDisplayClusterGame, VeryVerbose, "Deserializing input data: %ls @ %d bytes", *It.Key, It.Value.Num())
120   Объявляет — FKey Key(*It.Key);
121   Объявляет — FKeyState KeyState;
123   Объявляет — FMemoryReader KeyStateReader(It.Value);
126   Операция — KeyStateReader << KeyState.RawValue
127   Операция — KeyStateReader << KeyState.Value
128   Операция — KeyStateReader << KeyState.LastUpDownTransitionTime
129   Операция — KeyStateReader << KeyState.SampleCountAccumulator
130   Операция — KeyStateReader << KeyState.RawValueAccumulator
133   Объявляет — uint8 BitField = 0;
134   Операция — KeyStateReader << BitField
135   Записывает в KeyState.bDown значение (BitField >> 0) & 0x01
136   Записывает в KeyState.bDownPrevious значение (BitField >> 1) & 0x01
137   Записывает в KeyState.bConsumed значение (BitField >> 2) & 0x01
138   Записывает в KeyState.bWasJustFlushed значение (BitField >> 3) & 0x01
139   Записывает в KeyState.PairSampledAxes значение (BitField >> 4) & 0x07
142   Цикл — for (int ArrayIdx = 0; ArrayIdx < IE_MAX; ++ArrayIdx)
144     Операция — KeyStateReader << KeyState.EventCounts[ArrayIdx]
148   Цикл — for (int ArrayIdx = 0; ArrayIdx < IE_MAX; ++ArrayIdx)
150     Операция — KeyStateReader << KeyState.EventAccumulator[ArrayIdx]
154   Вызывает StateMap.Emplace(MoveTemp(Key), MoveTemp(KeyState))
157 Возвращает true
```

<a id="sym-798878"></a>

## UDisplayClusterPlayerInput::ProcessPolicy_ReplicatePrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterPlayerInput.cpp, строка 160 · function

```
void UDisplayClusterPlayerInput::ProcessPolicy_ReplicatePrimary(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

AST · строки 160–182

```
162 Вызывает UE_LOGF(LogDisplayClusterGame, Verbose, "Processing input stack...")
164 Если (IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr())
166   Объявляет — TMap<FString, TArray<uint8>> KeyStates;
171   Вызывает SerializeKeyStateMap(KeyStates)
172   Вызывает ClusterMgr->ImportNativeInputData(KeyStates)
176   Если (!ClusterMgr->IsPrimary())
178     Вызывает ClusterMgr->GetNetApi().GetClusterSyncAPI()->GetNativeInputData(KeyStates)
179     Вызывает DeserializeKeyStateMap(KeyStates)
```

<a id="sym-798879"></a>

## FCompareViewFamilyBySizeAndGPU::operator ()

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 104 · function

```
bool FCompareViewFamilyBySizeAndGPU::operator ()(const FSceneViewFamilyContext & A,const FSceneViewFamilyContext & B) const
```

AST · строки 104–122

```
106 Объявляет — FIntPoint SizeA = A.RenderTarget->GetSizeXY();
107 Объявляет — FIntPoint SizeB = B.RenderTarget->GetSizeXY();
108 Объявляет — int32 AreaA = SizeA.X * SizeA.Y;
109 Объявляет — int32 AreaB = SizeB.X * SizeB.Y;
111 Если (AreaA != AreaB)
114   Возвращает AreaA > AreaB
117 Объявляет — int32 GPUIndexA = A.Views[0]->GPUMask.GetFirstIndex();
118 Объявляет — int32 GPUIndexB = B.Views[0]->GPUMask.GetFirstIndex();
121 Возвращает GPUIndexA > GPUIndexB
```

<a id="sym-798880"></a>

## UDisplayClusterViewportClient::UDisplayClusterViewportClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 125 · function

```
UDisplayClusterViewportClient::UDisplayClusterViewportClient(FVTableHelper & Helper)
```

AST · строки 125–128

```
126 Инициализирует — : Super(Helper)
127 Пустое тело функции.
```

<a id="sym-798881"></a>

## UDisplayClusterViewportClient::~UDisplayClusterViewportClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 130 · function

```
UDisplayClusterViewportClient::~UDisplayClusterViewportClient()
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-798882"></a>

## GetCanvasByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 135 · function

```
UCanvas * GetCanvasByName(FName CanvasName)
```

AST · строки 135–154

```
138 Объявляет — static TMap<FName, UCanvas*> CanvasMap;
139 Объявляет — UCanvas** FoundCanvas = CanvasMap.Find(CanvasName);
140 Если (!FoundCanvas)
142   Объявляет — UCanvas* CanvasObject = FindObject<UCanvas>(GetTransientPackage(), *CanvasName.ToString());
143   Если (!CanvasObject)
145     Записывает в CanvasObject значение NewObject<UCanvas>(GetTransientPackage(), CanvasName)
146     Вызывает CanvasObject->AddToRoot()
149   Вызывает CanvasMap.Add(CanvasName, CanvasObject)
150   Возвращает CanvasObject
153 Возвращает *FoundCanvas
```

<a id="sym-798883"></a>

## FDisplayClusterSceneViewport::FDisplayClusterSceneViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 160 · function

```
FDisplayClusterSceneViewport::FDisplayClusterSceneViewport(const TSharedPtr<SViewport> & InViewportWidget)
```

AST · строки 160–162

```
161 Инициализирует — : FSceneViewport(InViewportWidget)
162 Пустое тело функции.
```

<a id="sym-798884"></a>

## FDisplayClusterSceneViewport::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 164 · function

```
TSharedRef<FDisplayClusterSceneViewport> FDisplayClusterSceneViewport::Create(UDisplayClusterViewportClient * InViewportClient,const TSharedPtr<SViewport> & InViewportWidget)
```

AST · строки 164–167

```
166 Возвращает FSceneViewport::Create<FDisplayClusterSceneViewport>(InViewportClient, InViewportWidget)
```

<a id="sym-798885"></a>

## FDisplayClusterSceneViewport::~FDisplayClusterSceneViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 169 · function

```
FDisplayClusterSceneViewport::~FDisplayClusterSceneViewport()
```

AST · строки 169–175

```
171 Цикл — for (auto It = CpuHistoryByDescription.CreateIterator(); It; ++It)
173   Операция — delete It.Value()
```

<a id="sym-798886"></a>

## FDisplayClusterSceneViewport::GetNextHistoryWriteAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 177 · function

```
float * FDisplayClusterSceneViewport::GetNextHistoryWriteAddress(const FString & Description)
```

AST · строки 177–188

```
179 Объявляет — FRWScopeLock Lock(CpuHistoryMutex, SLT_Write);
181 Объявляет — FCpuProfileHistory*& History = CpuHistoryByDescription.FindOrAdd(Description);
182 Если (!History)
184   Записывает в History значение new FCpuProfileHistory
187 Возвращает &History->Times[(History->HistoryIndex++) % FCpuProfileHistory::HistoryCount]
```

<a id="sym-798887"></a>

## FDisplayClusterSceneViewport::RightJustify

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 191 · function

```
void FDisplayClusterSceneViewport::RightJustify(FCanvas * Canvas,UFont * StatsFont,const int32 X,const int32 Y,TCHAR const * Text,FLinearColor const & Color)
```

AST · строки 191–196

```
193 Объявляет — int32 ColumnSizeX, ColumnSizeY;
194 Вызывает StringSize(StatsFont, ColumnSizeX, ColumnSizeY, Text)
195 Вызывает Canvas->DrawShadowedString(X - ColumnSizeX, Y, Text, StatsFont, Color)
```

<a id="sym-798888"></a>

## FDisplayClusterSceneViewport::FetchHistoryAverage

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 199 · function

```
float FDisplayClusterSceneViewport::FetchHistoryAverage(const FString & Description) const
```

AST · строки 199–222

```
201 Объявляет — const FCpuProfileHistory* const* History = CpuHistoryByDescription.Find(Description);
203 Объявляет — float Average = 0.f;
204 Если (History)
206   Объявляет — float ValidResultCount = 0.f;
207   Цикл — for (uint32 HistoryIndex = 0; HistoryIndex < FCpuProfileHistory::HistoryCount; HistoryIndex++)
209     Объявляет — float HistoryTime = (*History)->Times[HistoryIndex];
210     Если (HistoryTime > 0.f)
212       Обновляет Average операцией += с HistoryTime
213       Обновляет ValidResultCount операцией += с 1.f
216   Если (ValidResultCount > 0.f)
218     Обновляет Average операцией /= с ValidResultCount
221 Возвращает Average
```

<a id="sym-798889"></a>

## FDisplayClusterSceneViewport::FCpuProfileHistory::FCpuProfileHistory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 226 · function

```
FDisplayClusterSceneViewport::FCpuProfileHistory::FCpuProfileHistory()
```

Передаёт управление FMemory::Memset с аргументами *this, 0. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает FMemory::Memset(*this, 0)
```

<a id="sym-798890"></a>

## UDisplayClusterViewportClient::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 246 · function

```
TSharedRef<FSceneViewport> UDisplayClusterViewportClient::CreateViewport(TSharedPtr<SViewport> InViewportWidget)
```

Возвращает результат FDisplayClusterSceneViewport::Create с аргументами this, InViewportWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает FDisplayClusterSceneViewport::Create(this, InViewportWidget)
```

<a id="sym-798891"></a>

## UDisplayClusterViewportClient::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 251 · function

```
void UDisplayClusterViewportClient::Init(struct FWorldContext & WorldContext,UGameInstance * OwningGameInstance,bool bCreateNewAudioDevice)
```

AST · строки 251–300

```
253 Объявляет — const bool bIsNDisplayClusterMode = (GEngine->StereoRenderingDevice.IsValid() && GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster);
254 Если (bIsNDisplayClusterMode)
257   Объявляет — IConsoleVariable* const ForceLoadCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.CompositionForceRenderTargetLoad"));
258   Если (ForceLoadCVar)
260     Вызывает ForceLoadCVar->Set(int32(1))
264   Объявляет — IConsoleVariable* const RTResizeForceOverrideCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SceneRenderTargetResizeMethodForceOverride"));
265   Если (RTResizeForceOverrideCVar)
267     Вызывает RTResizeForceOverrideCVar->Set(int32(1))
271   Объявляет — IConsoleVariable* const RTResizeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SceneRenderTargetResizeMethod"));
272   Если (RTResizeCVar)
274     Вызывает RTResizeCVar->Set(int32(2))
278   Объявляет — IConsoleVariable* const MaximumFrameLatencyCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("RHI.MaximumFrameLatency"));
279   Если (MaximumFrameLatencyCVar)
281     Вызывает MaximumFrameLatencyCVar->Set(int32(1))
285   Объявляет — IConsoleVariable* const AllowMotionBlurInVR = IConsoleManager::Get().FindConsoleVariable(TEXT("vr.AllowMotionBlurInVR"));
286   Если (AllowMotionBlurInVR)
288     Вызывает AllowMotionBlurInVR->Set(int32(1))
293   Если (GDisplayClusterReplaceHasFocusFunction)
295     Вызывает FApp::SetHasFocusFunction([]() { return true; })
299 Вызывает Super::Init(WorldContext, OwningGameInstance, bCreateNewAudioDevice)
```

<a id="sym-798892"></a>

## UDisplayClusterViewportClient::Init::__anon3720aa750102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 295 · function

```
UDisplayClusterViewportClient::Init::__anon3720aa750102()
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает true
```

<a id="sym-798893"></a>

## UDisplayClusterViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 302 · function

```
void UDisplayClusterViewportClient::Draw(FViewport * InViewport,FCanvas * SceneCanvas)
```

AST · строки 302–825

```
306 Объявляет — const bool bIsNDisplayClusterMode = (GEngine->StereoRenderingDevice.IsValid() && GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster);
309 Объявляет — IDisplayClusterRenderDevice* const DCRenderDevice = bIsNDisplayClusterMode ? static_cast<IDisplayClusterRenderDevice* const>(GEngine->StereoRenderingDevice.Get()) : nullptr;
311 Если (!bIsNDisplayClusterMode || DCRenderDevice == nullptr)
313   Ветка препроцессора — #if WITH_EDITOR
315     Если (!IsRunningGame() && Draw_PIE(InViewport, SceneCanvas))
317       Завершает вызов без значения
320   Возвращает UGameViewportClient::Draw(InViewport, SceneCanvas)
324 Объявляет — UWorld* const MyWorld = GetWorld();
325 Если (MyWorld == nullptr)
327   Завершает вызов без значения
334 Вызывает check(SceneCanvas)
335 Вызывает check(GEngine)
337 Вызывает OnBeginDraw().Broadcast()
339 Объявляет — const bool bStereoRendering = GEngine->IsStereoscopic3D(InViewport);
340 Объявляет — FCanvas* DebugCanvas = InViewport->GetDebugCanvas();
343 Объявляет — static FName CanvasObjectName(TEXT("CanvasObject"));
344 Объявляет — UCanvas* CanvasObject = GetCanvasByName(CanvasObjectName);
345 Записывает в CanvasObject->Canvas значение SceneCanvas
348 Объявляет — FIntPoint DebugCanvasSize = InViewport->GetSizeXY();
349 Если (bStereoRendering && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
351   Записывает в DebugCanvasSize значение GEngine->XRSystem->GetHMDDevice()->GetIdealDebugCanvasRenderTargetSize()
354 Объявляет — static FName DebugCanvasObjectName(TEXT("DebugCanvasObject"));
355 Объявляет — UCanvas* DebugCanvasObject = GetCanvasByName(DebugCanvasObjectName);
356 Вызывает DebugCanvasObject->Init(DebugCanvasSize.X, DebugCanvasSize.Y, NULL, DebugCanvas)
358 Если (DebugCanvas)
360   Вызывает DebugCanvas->SetScaledToRenderTarget(bStereoRendering)
361   Вызывает DebugCanvas->SetStereoRendering(bStereoRendering)
363   Объявляет — const bool bGuiPropagationActive = FDisplayClusterGuiLayerController::Get().IsEnabled();
364   Вызывает DebugCanvas->SetWriteDestinationAlpha(bGuiPropagationActive)
366 Если (SceneCanvas)
368   Вызывает SceneCanvas->SetScaledToRenderTarget(bStereoRendering)
369   Вызывает SceneCanvas->SetStereoRendering(bStereoRendering)
373 Объявляет — const bool bForcePathTracing = InViewport->GetClient()->GetEngineShowFlags()->PathTracing;
374 Если (bForcePathTracing)
376   Вызывает EngineShowFlags.SetPathTracing(true)
377   Записывает в ViewModeIndex значение VMI_PathTracing
380 Объявляет — APlayerController* const PlayerController = GEngine->GetFirstLocalPlayerController(GetWorld());
381 Объявляет — ULocalPlayer* LocalPlayer = nullptr;
382 Если (PlayerController)
384   Записывает в LocalPlayer значение PlayerController->GetLocalPlayer()
387 Если (!PlayerController || !LocalPlayer)
389   Возвращает Super::Draw(InViewport, SceneCanvas)
393 Объявляет — TArray<FSceneViewFamilyContext*> ViewFamilies;
396 Объявляет — FDisplayClusterRenderFrame RenderFrame;
397 Если (!DCRenderDevice->BeginNewFrame(InViewport, MyWorld, RenderFrame))
400   Завершает вызов без значения
403 Объявляет — IDisplayClusterViewportManager* RenderFrameViewportManager = RenderFrame.GetViewportManager();
404 Если (!RenderFrameViewportManager)
407   Завершает вызов без значения
411 Вызывает DCRenderDevice->InitializeNewFrame()
413 Перебор — for (FDisplayClusterRenderFrameTarget& DCRenderTarget : RenderFrame.RenderTargets)
415   Перебор — for (FDisplayClusterRenderFrameTargetViewFamily& DCViewFamily : DCRenderTarget.ViewFamilies)
418     Вызывает ViewFamilies.Add(new FSceneViewFamilyContext(RenderFrameViewportManager->CreateViewFamilyConstructionValues( DCRenderTarget, MyWorld->Scene, EngineShowFlags, false // bAdditionalViewFamily (filled in later, after list of families is known, and optionally reordered) )))
424     Объявляет — FSceneViewFamilyContext& ViewFamily = *ViewFamilies.Last();
425     Объявляет — bool bIsFamilyVisible = false;
428     Вызывает RenderFrameViewportManager->ConfigureViewFamily(DCRenderTarget, DCViewFamily, ViewFamily)
430     Записывает в ViewFamily.ViewMode значение EViewModeIndex(ViewModeIndex)
431     Вызывает EngineShowFlagOverride(ESFIM_Game, ViewFamily.ViewMode, ViewFamily.EngineShowFlags, false)
433     Если (ViewFamily.EngineShowFlags.VisualizeBuffer && AllowDebugViewmodes())
436       Объявляет — FName NewBufferVisualizationMode = NAME_None;
437       Объявляет — static IConsoleVariable* ICVar = IConsoleManager::Get().FindConsoleVariable(FBufferVisualizationData::GetVisualizationTargetConsoleCommandName());
438       Если (ICVar)
440         Объявляет — static const FName OverviewName = TEXT("Overview");
441         Объявляет — FString ModeNameString = ICVar->GetString();
442         Объявляет — FName ModeName = *ModeNameString;
443         Если (ModeNameString.IsEmpty() || ModeName == OverviewName || ModeName == NAME_None)
445           Записывает в NewBufferVisualizationMode значение NAME_None
447         Иначе
449           Если (GetBufferVisualizationData().GetMaterial(ModeName) == NULL)
452             Вызывает UE_LOGF(LogConsoleResponse, Warning, "Buffer visualization mode '%ls' does not exist", *ModeNameString)
453             Записывает в NewBufferVisualizationMode значение GetCurrentBufferVisualizationMode()
455             Вызывает ICVar->Set(*NewBufferVisualizationMode.GetPlainNameString(), ECVF_SetByCode)
457           Иначе
459             Записывает в NewBufferVisualizationMode значение ModeName
464       Если (NewBufferVisualizationMode != GetCurrentBufferVisualizationMode())
466         Вызывает SetCurrentBufferVisualizationMode(NewBufferVisualizationMode)
470     Объявляет — TMap<ULocalPlayer*, FSceneView*> PlayerViewMap;
471     Объявляет — FAudioDeviceHandle RetrievedAudioDevice = MyWorld->GetAudioDevice();
472     Объявляет — TArray<FSceneView*> Views;
474     Перебор — for (FDisplayClusterRenderFrameTargetView& DCView : DCViewFamily.Views)
476       Объявляет — const FDisplayClusterViewport_Context ViewportContext = DCView.Viewport->GetContexts()[DCView.ContextNum];
479       Объявляет — FVector ViewLocation;
480       Объявляет — FRotator ViewRotation;
481       Объявляет — FSceneView* View = RenderFrameViewportManager->CalcSceneView(LocalPlayer, &ViewFamily, ViewLocation, ViewRotation, InViewport, nullptr, ViewportContext.StereoViewIndex);
483       Если (View && (!DCView.IsViewportContextCanBeRendered() || ViewFamily.RenderTarget == nullptr))
485         Вызывает ViewFamily.Views.Remove(View)
487         Операция — delete View
488         Записывает в View значение nullptr
491       Если (View)
493         Вызывает Views.Add(View)
496         Записывает в View->bIsInstancedStereoEnabled значение false
497         Записывает в View->bShouldBindInstancedViewUB значение false
499         Если (View->Family->EngineShowFlags.Wireframe)
502           Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
503           Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
505         Иначе
505           Если (View->Family->EngineShowFlags.OverrideDiffuseAndSpecular)
507             Записывает в View->DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
508             Записывает в View->SpecularOverrideParameter значение FVector4f(.1f, .1f, .1f, 0.0f)
510           Иначе
510             Если (View->Family->EngineShowFlags.LightingOnlyOverride)
512               Записывает в View->DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
513               Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
515             Иначе
515               Если (View->Family->EngineShowFlags.ReflectionOverride)
517                 Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
518                 Записывает в View->SpecularOverrideParameter значение FVector4f(1, 1, 1, 0.0f)
519                 Записывает в View->NormalOverrideParameter значение FVector4f(0, 0, 1, 0.0f)
520                 Записывает в View->RoughnessOverrideParameter значение FVector2f(0.0f, 0.0f)
523         Если (!View->Family->EngineShowFlags.Diffuse)
525           Записывает в View->DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
528         Если (!View->Family->EngineShowFlags.Specular)
530           Записывает в View->SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
533         Если (!View->Family->EngineShowFlags.MaterialNormal)
535           Записывает в View->NormalOverrideParameter значение FVector4f(0.0f, 0.0f, 1.0f, 0.0f)
538         Если (!View->Family->EngineShowFlags.MaterialAmbientOcclusion)
540           Записывает в View->AmbientOcclusionOverrideParameter значение FVector2f(1.0f, 0.0f)
543         Записывает в View->CurrentBufferVisualizationMode значение GetCurrentBufferVisualizationMode()
545         Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
551         Записывает в LocalPlayer->LastViewLocation значение ViewLocation
553         Вызывает PlayerViewMap.Add(LocalPlayer, View)
556         Если (RetrievedAudioDevice && PlayerController != NULL)
558           Объявляет — bool bUpdateListenerPosition = true;
562           Если (GEngine)
564             Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
567             Если (AudioDeviceManager->GetNumMainAudioDeviceWorlds() > 1)
569               Объявляет — uint32 MainAudioDeviceID = GEngine->GetMainAudioDeviceID();
570               Если (AudioDevice->DeviceID == MainAudioDeviceID && !HasAudioFocus())
572                 Записывает в bUpdateListenerPosition значение false
577           Если (bUpdateListenerPosition)
579             Объявляет — FVector Location;
580             Объявляет — FVector ProjFront;
581             Объявляет — FVector ProjRight;
582             Вызывает PlayerController->GetAudioListenerPosition(Location, ProjFront, ProjRight)
584             Объявляет — FTransform ListenerTransform(FRotationMatrix::MakeFromXY(ProjFront, ProjRight));
587             Если (GEngine->XRSystem.IsValid() && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabled())
589               Объявляет — const FVector Offset = GEngine->XRSystem->GetAudioListenerOffset();
590               Обновляет Location операцией += с ListenerTransform.TransformPositionNoScale(Offset)
593             Вызывает ListenerTransform.SetTranslation(Location)
594             Вызывает ListenerTransform.NormalizeRotation()
596             Объявляет — uint32 ViewportIndex = PlayerViewMap.Num() - 1;
597             Вызывает RetrievedAudioDevice->SetListener(MyWorld, ViewportIndex, ListenerTransform, (View->bCameraCut ? 0.f : MyWorld->GetDeltaSeconds()))
599             Объявляет — FVector OverrideAttenuation;
600             Если (PlayerController->GetAudioListenerAttenuationOverridePosition(OverrideAttenuation))
602               Вызывает RetrievedAudioDevice->SetListenerAttenuationOverride(ViewportIndex, OverrideAttenuation)
604             Иначе
606               Вызывает RetrievedAudioDevice->ClearListenerAttenuationOverride(ViewportIndex)
613         Объявляет — const float StreamingScale = 1.f / FMath::Clamp<float>(View->LODDistanceFactor, .2f, 1.f);
614         Вызывает IStreamingManager::Get().AddViewInformation(View->ViewMatrices.GetViewOrigin(), View->UnscaledViewRect.Width(), View->UnscaledViewRect.Width() * View->ViewMatrices.GetViewToClip().M[0][0], StreamingScale)
615         Вызывает MyWorld->ViewLocationsRenderedLastFrame.Add(View->ViewMatrices.GetViewOrigin())
617         Объявляет — FWorldCachedViewInfo& WorldViewInfo = World->CachedViewInfoRenderedLastFrame.AddDefaulted_GetRef();
618         Записывает в WorldViewInfo.ViewMatrix значение View->ViewMatrices.GetWorldToView()
619         Записывает в WorldViewInfo.ProjectionMatrix значение View->ViewMatrices.GetViewToClip()
620         Записывает в WorldViewInfo.ViewProjectionMatrix значение View->ViewMatrices.GetWorldToClip()
621         Записывает в WorldViewInfo.ViewToWorld значение View->ViewMatrices.GetViewToWorld()
622         Записывает в World->LastRenderTime значение World->GetTimeSeconds()
626     Ветка препроцессора — #if CSV_PROFILER_STATS
627       Вызывает UpdateCsvCameraStats(PlayerViewMap)
629     Если (ViewFamily.Views.Num() > 0)
631       Вызывает FinalizeViews(&ViewFamily, PlayerViewMap)
634       Объявляет — EDisplayClusterViewportRenderingFlags ViewportRenderingFlags = EDisplayClusterViewportRenderingFlags::None;
635       Если (bStereoRendering)
637         Вызывает EnumAddFlags(ViewportRenderingFlags, EDisplayClusterViewportRenderingFlags::StereoRendering)
642       Вызывает RenderFrameViewportManager->PostConfigureViewFamily(DCRenderTarget, DCViewFamily, ViewFamily, Views, ViewportRenderingFlags, GetDPIScale())
645       Записывает в ViewFamily.bIsHDR значение GetWindow().IsValid() ? GetWindow().Get()->GetIsHDR() : false
647       Ветка препроцессора — #if WITH_MGPU
648         Записывает в ViewFamily.bForceCopyCrossGPU значение GDisplayClusterForceCopyCrossGPU != 0
651       Записывает в ViewFamily.ProfileDescription значение DCViewFamily.Views[0].Viewport->GetId()
654       Если (!bDisableWorldRendering && PlayerViewMap.Num() > 0 && FSlateApplication::Get().GetPlatformApplication()->IsAllowedToRender())
657         Записывает в bIsFamilyVisible значение true
661     Если (!bIsFamilyVisible)
664       Операция — delete ViewFamilies.Pop()
670 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().Broadcast(ViewFamilies)
673 Если (!ViewFamilies.IsEmpty())
675   Если (ViewFamilies.Num() > 1)
677     Ветка препроцессора — #if WITH_MGPU
678       Если (GDisplayClusterSortViews)
680         Вызывает ViewFamilies.StableSort(FCompareViewFamilyBySizeAndGPU())
685     Записывает в ViewFamilies[0]->bAdditionalViewFamily значение false
686     Записывает в ViewFamilies[0]->bIsFirstViewInMultipleViewFamily значение true
688     Цикл — for (int32 FamilyIndex = 1; FamilyIndex < ViewFamilies.Num(); FamilyIndex++)
690       Объявляет — FSceneViewFamily& ViewFamily = *ViewFamilies[FamilyIndex];
691       Записывает в ViewFamily.bAdditionalViewFamily значение true
692       Записывает в ViewFamily.bIsFirstViewInMultipleViewFamily значение false
696   Если (GDisplayClusterSingleRender)
698     Вызывает GetRendererModule().BeginRenderingViewFamilies( SceneCanvas, MakeArrayView(reinterpret_cast<FSceneViewFamily* const*>(ViewFamilies.GetData()), ViewFamilies.Num()))
701   Иначе
703     Перебор — for (FSceneViewFamilyContext* ViewFamilyContext : ViewFamilies)
705       Объявляет — FSceneViewFamily& ViewFamily = *ViewFamilyContext;
707       Вызывает GetRendererModule().BeginRenderingViewFamily(SceneCanvas, &ViewFamily)
709       Если (GNumExplicitGPUsForRendering > 1)
711         Объявляет — const FRHIGPUMask SubmitGPUMask = ViewFamily.Views.Num() == 1 ? ViewFamily.Views[0]->GPUMask : FRHIGPUMask::All();
712         Вызывает ENQUEUE_RENDER_COMMAND(UDisplayClusterViewportClient_SubmitCommandList)( [SubmitGPUMask](FRHICommandListImmediate& RHICmdList) { SCOPED_GPU_MASK(RHICmdList, SubmitGPUMask); RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread); })
722 Иначе
725   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
730 Вызывает DCRenderDevice->FinalizeNewFrame()
732 Если (!GUseUnifiedTimeBudgetForStreaming)
735   Вызывает MyWorld->UpdateLevelStreaming()
739 Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
740 Вызывает World->FlushLineBatchers(LineBatchersToFlush)
743 Если (MyWorld->FXSystem)
745   Вызывает MyWorld->FXSystem->DrawDebug(SceneCanvas)
748 Ветка препроцессора — #if WITH_STATE_STREAM
749   Если (IStateStreamManager* Manager = MyWorld->GetStateStreamManager())
751     Объявляет — class FStateStreamDebugRenderer : public IStateStreamDebugRenderer { public: FStateStreamDebugRenderer(FViewport* V, UCanvas* C) : Viewport(V), Canvas(C) {} virtual void DrawText(const FStringView& Text, const FColor& Color) override { Canvas->SetDrawColor(Color); Canvas->DrawText(GEngine->GetSmallFont(), Text, 100, Y); Y += 20; } virtual void DrawText(uint32 InX, uint32 InY, const FStringView& Text, const FColor& Color) override { Canvas->SetDrawColor(Color); Canvas->DrawText(GEngine->GetSmallFont(), Text, InX, InY); } uint32 Y = 200; FViewport* Viewport; UCanvas* Canvas; } StateStreamDebugRenderer(InViewport, DebugCanvasObject);
773     Вызывает Manager->Game_DebugRender(StateStreamDebugRenderer)
779 Вызывает SceneCanvas->Flush_GameThread()
782 Вызывает RenderFrameViewportManager->RenderFrame(InViewport)
784 Вызывает OnDrawn().Broadcast()
787 Вызывает PostRender(DebugCanvasObject)
791 Объявляет — FVector PlayerCameraLocation = FVector::ZeroVector;
792 Объявляет — FRotator PlayerCameraRotation = FRotator::ZeroRotator;
793 Вызывает PlayerController->GetPlayerViewPoint(PlayerCameraLocation, PlayerCameraRotation)
795 Если (DebugCanvas)
797   Вызывает DrawStatsHUD(MyWorld, InViewport, DebugCanvas, DebugCanvasObject, DebugProperties, PlayerCameraLocation, PlayerCameraRotation)
799   Если (GDisplayClusterDebugDraw && !ViewFamilies.IsEmpty())
801     Вызывает UDebugDrawService::Draw(ViewFamilies.Last()->EngineShowFlags, InViewport, const_cast<FSceneView*>(ViewFamilies.Last()->Views[0]), DebugCanvas, DebugCanvasObject)
806   Вызывает DebugCanvasObject->Init(DebugCanvasSize.X, DebugCanvasSize.Y, NULL, DebugCanvas)
809   Если (ViewportConsole)
811     Вызывает ViewportConsole->PostRender_Console(DebugCanvasObject)
815 Если (!ViewFamilies.IsEmpty())
817   Перебор — for (FSceneViewFamilyContext* ViewFamilyContext : ViewFamilies)
819     Операция — delete ViewFamilyContext
821   Вызывает ViewFamilies.Empty()
824 Вызывает OnEndDraw().Broadcast()
```

<a id="sym-798894"></a>

## UDisplayClusterViewportClient::Draw::__anon3720aa750202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 714 · function

```
UDisplayClusterViewportClient::Draw::__anon3720aa750202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 714–717

```
713 Захват лямбды — [SubmitGPUMask]
715 Вызывает SCOPED_GPU_MASK(RHICmdList, SubmitGPUMask)
716 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
```

<a id="sym-798895"></a>

## UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::FStateStreamDebugRenderer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 754 · function

```
UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::FStateStreamDebugRenderer(FViewport * V,UCanvas * C)
```

AST · строки 754–754

```
754 Инициализирует — : Viewport(V), Canvas(C)
754 Пустое тело функции.
```

<a id="sym-798896"></a>

## UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::DrawText

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 756 · function

```
void UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::DrawText(const FStringView & Text,const FColor & Color)
```

AST · строки 756–761

```
758 Вызывает Canvas->SetDrawColor(Color)
759 Вызывает Canvas->DrawText(GEngine->GetSmallFont(), Text, 100, Y)
760 Обновляет Y операцией += с 20
```

<a id="sym-798897"></a>

## UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::DrawText

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 763 · function

```
void UDisplayClusterViewportClient::Draw::FStateStreamDebugRenderer::DrawText(uint32 InX,uint32 InY,const FStringView & Text,const FColor & Color)
```

AST · строки 763–767

```
765 Вызывает Canvas->SetDrawColor(Color)
766 Вызывает Canvas->DrawText(GEngine->GetSmallFont(), Text, InX, InY)
```

<a id="sym-798898"></a>

## UDisplayClusterViewportClient::Draw_PIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterViewportClient.cpp, строка 831 · function

```
bool UDisplayClusterViewportClient::Draw_PIE(FViewport * InViewport,FCanvas * SceneCanvas)
```

AST · строки 831–878

```
833 Объявляет — IDisplayClusterGameManager* GameMgr = GDisplayCluster->GetGameMgr();
835 Если (GameMgr == nullptr || !IsInGameThread())
837   Возвращает false
841 Объявляет — ADisplayClusterRootActor* const RootActor = GameMgr->GetRootActor();
842 Если (!RootActor || !RootActor->IsPrimaryRootActorForPIE())
844   Возвращает false
847 Вызывает check(SceneCanvas)
848 Вызывает check(GEngine)
851 Если (IDisplayClusterViewportManager* ViewportManager = RootActor->GetOrCreateViewportManager())
857   Если (ViewportManager->GetConfiguration().IsRootActorExclusivelyLocked())
859     Возвращает false
862   Объявляет — const EDisplayClusterRenderFrameMode RenderFrameMode = ViewportManager->GetConfiguration().GetRenderModeForPIE();
863   Если (ViewportManager->GetViewportManagerPreview().InitializeClusterNodePreview(RenderFrameMode, GetWorld(), RootActor->PreviewNodeId, InViewport))
865     Вызывает OnBeginDraw().Broadcast()
867     Вызывает ViewportManager->GetViewportManagerPreview().RenderClusterNodePreview(INDEX_NONE, InViewport, SceneCanvas)
869     Вызывает SceneCanvas->Flush_GameThread()
871     Вызывает OnEndDraw().Broadcast()
873     Возвращает true
877 Возвращает false
```

<a id="sym-798899"></a>

## UDisplayClusterWorldSubsystem::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterWorldSubsystem.cpp, строка 9 · function

```
void UDisplayClusterWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 9–14

```
13 Вызывает GetWorld()->OnLevelsChanged().AddUObject(this, &UDisplayClusterWorldSubsystem::OnLevelsChanged)
```

<a id="sym-798900"></a>

## UDisplayClusterWorldSubsystem::Deinitialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterWorldSubsystem.cpp, строка 16 · function

```
void UDisplayClusterWorldSubsystem::Deinitialize()
```

AST · строки 16–19

```
18 Вызывает GetWorld()->OnLevelsChanged().RemoveAll(this)
```

<a id="sym-798901"></a>

## UDisplayClusterWorldSubsystem::OnLevelsChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Basics/DisplayClusterWorldSubsystem.cpp, строка 21 · function

```
void UDisplayClusterWorldSubsystem::OnLevelsChanged()
```

AST · строки 21–35

```
25 Если (UDisplayClusterGameEngine* GameEngine = Cast<UDisplayClusterGameEngine>(GEngine))
27   Если (GameEngine->GetOperationMode() == EDisplayClusterOperationMode::Cluster && GameEngine->GetWorld() == GetWorld())
29     Вызывает GDisplayCluster->EndScene()
30     Вызывает GDisplayCluster->StartScene(GetWorld())
```

<a id="sym-798902"></a>

## UDisplayClusterCameraComponent::UDisplayClusterCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 22 · function

```
UDisplayClusterCameraComponent::UDisplayClusterCameraComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–47

```
23 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bEnableGizmo(true) , BaseGizmoScale(0.5f, 0.5f, 0.5f) , GizmoScaleMultiplier(1.f) #endif , InterpupillaryDistance(6.4f) , bSwapEyes(false) , StereoOffset(EDisplayClusterEyeStereoOffset::None)
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (GIsEditor)
36     Объявляет — ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject = TEXT("/nDisplay/Icons/S_nDisplayViewOrigin");
37     Записывает в SpriteTexture значение SpriteTextureObject.Get()
41   Записывает в PrimaryComponentTick.bCanEverTick значение true
42   Записывает в PrimaryComponentTick.TickGroup значение TG_PostUpdateWork
43   Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
44   Записывает в bAutoActivate значение true
```

<a id="sym-798903"></a>

## UDisplayClusterCameraComponent::ApplyViewPointComponentPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 49 · function

```
void UDisplayClusterCameraComponent::ApplyViewPointComponentPostProcessesToViewport(IDisplayClusterViewport * InViewport)
```

AST · строки 49–96

```
51 Вызывает check(InViewport && !EnumHasAnyFlags(InViewport->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource))
59 Объявляет — using namespace UE::DisplayClusterViewportHelpers;
61 Объявляет — const UDisplayClusterCameraComponent& CfgCameraComponent = GetMatchingComponentFromRootActor(InViewport->GetConfiguration(), EDisplayClusterRootActorType::Configuration, *this);
63 Объявляет — const bool bICVFXCameraBeingUsed = CfgCameraComponent.IsICVFXCameraBeingUsed();
64 Объявляет — const bool bUseTargetCamera = CfgCameraComponent.IsActiveEngineCameraBeingUsed() || bICVFXCameraBeingUsed || CfgCameraComponent.IsExternalCameraBeingUsed();
70 Если (bUseTargetCamera)
72   Объявляет — const EDisplayClusterViewportCameraPostProcessFlags CameraPostProcessingFlags = CfgCameraComponent.GetCameraPostProcessFlags();
75   Если (UDisplayClusterICVFXCameraComponent* SceneICVFXCameraComponent = !bICVFXCameraBeingUsed ? nullptr : GetRootActorComponentByName<UDisplayClusterICVFXCameraComponent>(InViewport->GetConfiguration(), EDisplayClusterRootActorType::Scene, CfgCameraComponent.ICVFXCameraComponentName))
80     Вызывает SceneICVFXCameraComponent->ApplyICVFXCameraPostProcessesToViewport(InViewport, CameraPostProcessingFlags)
82   Иначе
85     Объявляет — FMinimalViewInfo CustomViewInfo;
86     Если (CfgCameraComponent.GetTargetCameraDesiredViewInternal(InViewport->GetConfiguration(), CustomViewInfo))
89       Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::FilterPostProcessSettings(CustomViewInfo.PostProcessSettings, CameraPostProcessingFlags)
92       Вызывает InViewport->GetViewport_CustomPostProcessSettings().AddCustomPostProcess(IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override, CustomViewInfo.PostProcessSettings, CustomViewInfo.PostProcessBlendWeight, true)
```

<a id="sym-798904"></a>

## UDisplayClusterCameraComponent::GetTargetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 98 · function

```
UCameraComponent * UDisplayClusterCameraComponent::GetTargetCameraComponent(const IDisplayClusterViewportConfiguration & InViewportConfiguration) const
```

AST · строки 98–134

```
100 Объявляет — using namespace UE::DisplayClusterViewportHelpers;
102 Объявляет — const UDisplayClusterCameraComponent& CfgCameraComponent = GetMatchingComponentFromRootActor(InViewportConfiguration, EDisplayClusterRootActorType::Configuration, *this);
105 Если (CfgCameraComponent.IsActiveEngineCameraBeingUsed())
107   Возвращает nullptr
111 Если (CfgCameraComponent.IsICVFXCameraBeingUsed())
113   Если (UCameraComponent* SceneCameraComponent = GetRootActorComponentByName<UCameraComponent>(InViewportConfiguration, EDisplayClusterRootActorType::Scene, CfgCameraComponent.ICVFXCameraComponentName))
116     Если (SceneCameraComponent->IsA<UDisplayClusterICVFXCameraComponent>())
118       Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(SceneCameraComponent))
120         Если (UCineCameraComponent* ExtCineCameraComponent = ICVFXCameraComponent->GetActualCineCameraComponent())
123           Возвращает ExtCineCameraComponent
128     Возвращает SceneCameraComponent
133 Возвращает CfgCameraComponent.GetExternalCineCameraActorComponent()
```

<a id="sym-798905"></a>

## UDisplayClusterCameraComponent::CanOverrideEyePosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 136 · function

```
bool UDisplayClusterCameraComponent::CanOverrideEyePosition() const
```

AST · строки 136–145

```
139 Если (IsICVFXCameraBeingUsed())
141   Возвращает bUseICVFXCameraComponentTracking
144 Возвращает false
```

<a id="sym-798906"></a>

## UDisplayClusterCameraComponent::IsViewPointOverrideCameraPosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 147 · function

```
bool UDisplayClusterCameraComponent::IsViewPointOverrideCameraPosition() const
```

AST · строки 147–163

```
150 Если (IsICVFXCameraBeingUsed())
152   Возвращает !bUseICVFXCameraComponentTracking
156 Если (ShouldFollowCameraLocation())
158   Возвращает false
162 Возвращает true
```

<a id="sym-798907"></a>

## UDisplayClusterCameraComponent::GetTargetCameraDesiredViewInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 165 · function

```
bool UDisplayClusterCameraComponent::GetTargetCameraDesiredViewInternal(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FMinimalViewInfo & InOutViewInfo,float * OutCustomNCP) const
```

AST · строки 165–204

```
167 Объявляет — using namespace UE::DisplayClusterViewportHelpers;
170 Объявляет — const UDisplayClusterCameraComponent& CfgCameraComponent = GetMatchingComponentFromRootActor(InViewportConfiguration, EDisplayClusterRootActorType::Configuration, *this);
172 Объявляет — const EDisplayClusterViewportCameraPostProcessFlags CameraPostProcessingFlags = CfgCameraComponent.GetCameraPostProcessFlags();
173 Объявляет — const bool bUseCameraPostprocess = EnumHasAnyFlags(CameraPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnablePostProcess);
175 Объявляет — float* OutCustomNearClippingPlane = OutCustomNCP;
176 Если (!EnumHasAnyFlags(CameraPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableNearClippingPlane))
179   Записывает в OutCustomNearClippingPlane значение nullptr
182 Объявляет — bool bViewInfoChanged = false;
185 Если (CfgCameraComponent.IsActiveEngineCameraBeingUsed())
188   Записывает в bViewInfoChanged значение IDisplayClusterViewport::GetPlayerCameraView(InViewportConfiguration.GetCurrentWorld(), bUseCameraPostprocess, InOutViewInfo, OutCustomNearClippingPlane)
190 Иначе
190   Если (UCameraComponent* SceneCameraComponent = GetTargetCameraComponent(InViewportConfiguration))
193     Записывает в bViewInfoChanged значение IDisplayClusterViewport::GetCameraComponentView(SceneCameraComponent, InViewportConfiguration.GetRootActorWorldDeltaSeconds(), bUseCameraPostprocess, InOutViewInfo, OutCustomNearClippingPlane)
196 Если (IsViewPointOverrideCameraPosition())
199   Записывает в InOutViewInfo.Location значение GetComponentLocation()
200   Записывает в InOutViewInfo.Rotation значение GetComponentRotation()
203 Возвращает bViewInfoChanged
```

<a id="sym-798908"></a>

## UDisplayClusterCameraComponent::GetDesiredView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 206 · function

```
void UDisplayClusterCameraComponent::GetDesiredView(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane) const
```

AST · строки 206–226

```
208 Если (GetTargetCameraDesiredViewInternal(InViewportConfiguration, InOutViewInfo, OutCustomNearClippingPlane))
210   Завершает вызов без значения
214 Записывает в InOutViewInfo.PostProcessBlendWeight значение 0.f
216 Если (OutCustomNearClippingPlane)
219   Записывает в *OutCustomNearClippingPlane значение -1.f
224 Записывает в InOutViewInfo.Location значение GetComponentLocation()
225 Записывает в InOutViewInfo.Rotation значение GetComponentRotation()
```

<a id="sym-798909"></a>

## UDisplayClusterCameraComponent::GetEyePosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 228 · function

```
void UDisplayClusterCameraComponent::GetEyePosition(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FVector & OutViewLocation,FRotator & OutViewRotation)
```

AST · строки 228–247

```
231 Если (CanOverrideEyePosition())
233   Объявляет — FMinimalViewInfo ViewInfo;
234   Если (GetTargetCameraDesiredViewInternal(InViewportConfiguration, ViewInfo))
236     Записывает в OutViewLocation значение ViewInfo.Location
237     Записывает в OutViewRotation значение ViewInfo.Rotation
239     Завершает вызов без значения
245 Записывает в OutViewLocation значение GetComponentLocation()
246 Записывает в OutViewRotation значение GetComponentRotation()
```

<a id="sym-798910"></a>

## UDisplayClusterCameraComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 250 · function

```
void UDisplayClusterCameraComponent::SetVisualizationScale(float Scale)
```

AST · строки 250–254

```
252 Записывает в GizmoScaleMultiplier значение Scale
253 Вызывает RefreshVisualRepresentation()
```

<a id="sym-798911"></a>

## UDisplayClusterCameraComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 256 · function

```
void UDisplayClusterCameraComponent::SetVisualizationEnabled(bool bEnabled)
```

AST · строки 256–260

```
258 Записывает в bEnableGizmo значение bEnabled
259 Вызывает RefreshVisualRepresentation()
```

<a id="sym-798912"></a>

## UDisplayClusterCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 263 · function

```
void UDisplayClusterCameraComponent::OnRegister()
```

AST · строки 263–294

```
265 Ветка препроцессора — #if WITH_EDITOR
266   Если (GIsEditor && !IsRunningCommandlet())
268     Если (SpriteComponent == nullptr)
270       Записывает в SpriteComponent значение NewObject<UBillboardComponent>(this, NAME_None, RF_Transactional | RF_TextExportTransient)
271       Если (SpriteComponent)
273         Вызывает SpriteComponent->SetupAttachment(this)
274         Вызывает SpriteComponent->SetIsVisualizationComponent(true)
275         Вызывает SpriteComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
276         Вызывает SpriteComponent->SetMobility(EComponentMobility::Movable)
277         Записывает в SpriteComponent->Sprite значение SpriteTexture
278         Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("NDisplayViewOrigin")
279         Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("DisplayClusterCameraComponent", "NDisplayViewOriginSpriteInfo", "nDisplay View Point")
280         Вызывает SpriteComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
281         Записывает в SpriteComponent->bHiddenInGame значение true
282         Записывает в SpriteComponent->bIsScreenSizeScaled значение true
283         Записывает в SpriteComponent->CastShadow значение false
284         Записывает в SpriteComponent->CreationMethod значение CreationMethod
285         Вызывает SpriteComponent->RegisterComponentWithWorld(GetWorld())
290   Вызывает RefreshVisualRepresentation()
293 Вызывает Super::OnRegister()
```

<a id="sym-798913"></a>

## UDisplayClusterCameraComponent::CanEditChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 297 · function

```
bool UDisplayClusterCameraComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 297–315

```
300 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
301 Если (bIsEditable && InProperty)
304   Объявляет — const FName PropertyName = InProperty->GetFName();
305   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, bUseICVFXCameraComponentTracking) || PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, bEnableICVFXDepthOfFieldCompensation) || PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, bEnableICVFXColorGrading) || PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, bEnableICVFXMotionBlur))
310     Возвращает IsICVFXCameraBeingUsed()
314 Возвращает bIsEditable
```

<a id="sym-798914"></a>

## UDisplayClusterCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 317 · function

```
void UDisplayClusterCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 317–322

```
319 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
321 Вызывает RefreshVisualRepresentation()
```

<a id="sym-798915"></a>

## UDisplayClusterCameraComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 324 · function

```
void UDisplayClusterCameraComponent::RefreshVisualRepresentation()
```

AST · строки 324–334

```
327 Если (SpriteComponent)
329   Вызывает SpriteComponent->SetVisibility(bEnableGizmo)
330   Вызывает SpriteComponent->SetWorldScale3D(BaseGizmoScale * GizmoScaleMultiplier)
332   Вызывает SpriteComponent->MarkRenderStateDirty()
```

<a id="sym-798916"></a>

## UDisplayClusterCameraComponent::IsActiveEngineCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 337 · function

```
bool UDisplayClusterCameraComponent::IsActiveEngineCameraBeingUsed() const
```

Результат определяет оператор == для левого операнда TargetCameraType и правого операнда EDisplayClusterTargetCameraType::ActiveEngineCamera.

AST · строки 337–340

```
339 Возвращает TargetCameraType == EDisplayClusterTargetCameraType::ActiveEngineCamera
```

<a id="sym-798917"></a>

## UDisplayClusterCameraComponent::IsICVFXCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 342 · function

```
bool UDisplayClusterCameraComponent::IsICVFXCameraBeingUsed() const
```

AST · строки 342–345

```
344 Возвращает TargetCameraType == EDisplayClusterTargetCameraType::ICVFXCameraComponent && !ICVFXCameraComponentName.IsEmpty()
```

<a id="sym-798918"></a>

## UDisplayClusterCameraComponent::IsExternalCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 347 · function

```
bool UDisplayClusterCameraComponent::IsExternalCameraBeingUsed() const
```

AST · строки 347–350

```
349 Возвращает TargetCameraType == EDisplayClusterTargetCameraType::ExternalCineCameraActor && !IsICVFXCameraBeingUsed() && ExternalCineCameraActor.IsValid()
```

<a id="sym-798919"></a>

## UDisplayClusterCameraComponent::ShouldFollowCameraLocation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 352 · function

```
bool UDisplayClusterCameraComponent::ShouldFollowCameraLocation() const
```

AST · строки 352–368

```
354 Если (bFollowCameraPosition)
356   Если (IsExternalCameraBeingUsed())
358     Возвращает true
361   Если (IsActiveEngineCameraBeingUsed())
363     Возвращает true
367 Возвращает false
```

<a id="sym-798920"></a>

## UDisplayClusterCameraComponent::GetCameraPostProcessFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 370 · function

```
EDisplayClusterViewportCameraPostProcessFlags UDisplayClusterCameraComponent::GetCameraPostProcessFlags() const
```

AST · строки 370–410

```
372 Объявляет — EDisplayClusterViewportCameraPostProcessFlags OutPostProcessFlags = EDisplayClusterViewportCameraPostProcessFlags::None;
374 Если (bEnablePostProcess)
376   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnablePostProcess)
380 Если (bEnableDepthOfField || IsICVFXCameraBeingUsed())
382   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableDepthOfField)
386 Если (bEnableNearClippingPlane || IsICVFXCameraBeingUsed())
388   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableNearClippingPlane)
392 Если (bEnableICVFXColorGrading && IsICVFXCameraBeingUsed())
394   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXColorGrading)
398 Если (bEnableICVFXMotionBlur && IsICVFXCameraBeingUsed())
400   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXMotionBlur)
404 Если (bEnableICVFXDepthOfFieldCompensation && IsICVFXCameraBeingUsed())
406   Вызывает EnumAddFlags(OutPostProcessFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXDepthOfFieldCompensation)
409 Возвращает OutPostProcessFlags
```

<a id="sym-798921"></a>

## UDisplayClusterCameraComponent::GetExternalCineCameraActorComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 412 · function

```
UCameraComponent * UDisplayClusterCameraComponent::GetExternalCineCameraActorComponent() const
```

AST · строки 412–423

```
414 Если (IsExternalCameraBeingUsed())
416   Если (ACineCameraActor* CineCamera = ExternalCineCameraActor.Get())
418     Возвращает CineCamera->GetCameraComponent()
422 Возвращает nullptr
```

<a id="sym-798922"></a>

## UDisplayClusterCameraComponent::GetEditorPreviewCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 426 · function

```
UCameraComponent * UDisplayClusterCameraComponent::GetEditorPreviewCameraComponent()
```

AST · строки 426–443

```
428 Объявляет — using namespace UE::DisplayClusterViewportHelpers;
430 Если (IsICVFXCameraBeingUsed())
432   Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = GetOwnerRootActorComponentByName<UDisplayClusterICVFXCameraComponent>(this, ICVFXCameraComponentName))
434     Возвращает ICVFXCameraComponent
437 Иначе
437   Если (UCameraComponent* CameraComponent = GetExternalCineCameraActorComponent())
439     Возвращает CameraComponent
442 Возвращает nullptr
```

<a id="sym-798923"></a>

## UDisplayClusterCameraComponent::GetEditorPreviewInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 445 · function

```
bool UDisplayClusterCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

AST · строки 445–453

```
447 Если (UCameraComponent* CameraComponent = GetEditorPreviewCameraComponent())
449   Возвращает CameraComponent->GetEditorPreviewInfo(DeltaTime, ViewOut)
452 Возвращает false
```

<a id="sym-798924"></a>

## UDisplayClusterCameraComponent::GetCustomEditorPreviewWidget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterCameraComponent.cpp, строка 455 · function

```
TSharedPtr<SWidget> UDisplayClusterCameraComponent::GetCustomEditorPreviewWidget()
```

AST · строки 455–463

```
457 Если (UCameraComponent* CameraComponent = GetEditorPreviewCameraComponent())
459   Возвращает CameraComponent->GetCustomEditorPreviewWidget()
462 Возвращает nullptr
```

<a id="sym-798925"></a>

## ADisplayClusterChromakeyCardActor::ADisplayClusterChromakeyCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 11 · function

```
ADisplayClusterChromakeyCardActor::ADisplayClusterChromakeyCardActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–22

```
12 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(LightCardStageActorComponentName))
14 Записывает в StageActorComponent значение CreateOptionalDefaultSubobject<UDisplayClusterChromakeyCardStageActorComponent>(TEXT("ChromakeyStageActorComponent"))
16 Ветка препроцессора — #if WITH_EDITOR
17   Если (GIsEditor && !IsTemplate())
19     Записывает в PropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &ADisplayClusterChromakeyCardActor::OnObjectPropertyChanged)
```

<a id="sym-798926"></a>

## ADisplayClusterChromakeyCardActor::~ADisplayClusterChromakeyCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 24 · function

```
ADisplayClusterChromakeyCardActor::~ADisplayClusterChromakeyCardActor()
```

AST · строки 24–32

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (PropertyChangedHandle.IsValid())
29     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PropertyChangedHandle)
```

<a id="sym-798927"></a>

## ADisplayClusterChromakeyCardActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 34 · function

```
void ADisplayClusterChromakeyCardActor::Tick(float DeltaSeconds)
```

Передаёт управление Super::Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-798928"></a>

## ADisplayClusterChromakeyCardActor::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 40 · function

```
void ADisplayClusterChromakeyCardActor::PostEditUndo()
```

AST · строки 40–61

```
42 Вызывает Super::PostEditUndo()
44 Если (!GIsEditor && !IsTemplate())
46   Если (const UWorld* World = GetWorld())
48     Объявляет — TWeakObjectPtr<ADisplayClusterChromakeyCardActor> WeakPtrThis(this);
52     Вызывает World->GetTimerManager().SetTimerForNextTick([WeakPtrThis]() { if (WeakPtrThis.IsValid()) { WeakPtrThis->UpdateChromakeySettings(); } })
```

<a id="sym-798929"></a>

## ADisplayClusterChromakeyCardActor::PostEditUndo::__anonb1d902050102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 53 · function

```
ADisplayClusterChromakeyCardActor::PostEditUndo::__anonb1d902050102()
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [WeakPtrThis]
54 Если (WeakPtrThis.IsValid())
56   Вызывает WeakPtrThis->UpdateChromakeySettings()
```

<a id="sym-798930"></a>

## ADisplayClusterChromakeyCardActor::AddToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 65 · function

```
void ADisplayClusterChromakeyCardActor::AddToRootActor(ADisplayClusterRootActor * InRootActor)
```

AST · строки 65–70

```
67 Вызывает Super::AddToRootActor(InRootActor)
68 Вызывает UpdateChromakeySettings()
```

<a id="sym-798931"></a>

## ADisplayClusterChromakeyCardActor::RemoveFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 72 · function

```
void ADisplayClusterChromakeyCardActor::RemoveFromRootActor()
```

AST · строки 72–76

```
74 Вызывает Super::RemoveFromRootActor()
75 Вызывает UpdateChromakeySettings()
```

<a id="sym-798932"></a>

## ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 78 · function

```
bool ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera(const UDisplayClusterICVFXCameraComponent * InCamera) const
```

AST · строки 78–114

```
80 Вызывает check(InCamera)
82 Если (const UDisplayClusterChromakeyCardStageActorComponent* ChromakeyCardComponent = Cast<UDisplayClusterChromakeyCardStageActorComponent>(StageActorComponent))
84   Если (ChromakeyCardComponent->IsReferencedByICVFXCamera(InCamera))
86     Возвращает true
90 Объявляет — const ADisplayClusterRootActor* RootActor = GetRootActorOwner();
91 Объявляет — const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* ChromakeyRenderSettings = RootActor ? InCamera->GetCameraSettingsICVFX().Chromakey.GetChromakeyRenderSettings(RootActor->GetStageSettings()) : nullptr;
92 Если (!ChromakeyRenderSettings)
94   Возвращает false
97 Если (ChromakeyRenderSettings->ShowOnlyList.Actors.Contains(this))
99   Возвращает true
102 Перебор — for (const FName& ThisLayer : Layers)
104   Если (const FActorLayer* ExistingLayer = ChromakeyRenderSettings->ShowOnlyList.ActorLayers.FindByPredicate([ThisLayer](const FActorLayer& Layer) { return Layer.Name == ThisLayer; }))
109     Возвращает true
113 Возвращает false
```

<a id="sym-798933"></a>

## ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera::__anonb1d902050202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 105 · function

```
ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera::__anonb1d902050202(const FActorLayer& Layer)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [ThisLayer]
106 Возвращает Layer.Name == ThisLayer
```

<a id="sym-798934"></a>

## ADisplayClusterChromakeyCardActor::UpdateChromakeySettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 116 · function

```
void ADisplayClusterChromakeyCardActor::UpdateChromakeySettings()
```

AST · строки 116–160

```
118 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ADisplayClusterChromakeyCardActor::UpdateChromakeySettings"), STAT_UpdateChromakeySettings, STATGROUP_NDisplay)
120 Если (const ADisplayClusterRootActor* RootActor = GetRootActorOwner())
122   Объявляет — int32 Count = 0;
123   Объявляет — FLinearColor ChromaColor(ForceInitToZero);
124   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXComponents;
125   Вызывает RootActor->GetComponents(ICVFXComponents)
127   Перебор — for (const UDisplayClusterICVFXCameraComponent* Component : ICVFXComponents)
129     Если (IsReferencedByICVFXCamera(Component))
131       Обновляет ChromaColor операцией += с Component->GetCameraSettingsICVFX().Chromakey.GetChromakeyColor(RootActor->GetStageSettings())
132       Операция — Count++
136   Объявляет — const FLinearColor NewColor = Count > 0 ? ChromaColor / Count : FLinearColor::Green;
137   Если (NewColor != Color)
139     Ветка препроцессора — #if WITH_EDITOR
140       Если (GIsEditor)
142         Вызывает Modify(false)
146     Записывает в Color значение NewColor
148     Ветка препроцессора — #if WITH_EDITOR
149       Если (GIsEditor)
153         Объявляет — FProperty* Property = FindFieldChecked<FProperty>(StaticClass(), GET_MEMBER_NAME_CHECKED(ADisplayClusterChromakeyCardActor, Color));
154         Объявляет — TArray<const FProperty*> ChangedProperties { Property };
155         Вызывает SnapshotTransactionBuffer(this, ChangedProperties)
```

<a id="sym-798935"></a>

## ADisplayClusterChromakeyCardActor::OnObjectPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardActor.cpp, строка 163 · function

```
void ADisplayClusterChromakeyCardActor::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 163–172

```
166 Если (InObject && ((InObject->IsA<UDisplayClusterICVFXCameraComponent>() && IsReferencedByICVFXCamera(CastChecked<UDisplayClusterICVFXCameraComponent>(InObject))) || InObject == this))
170   Вызывает UpdateChromakeySettings()
```

<a id="sym-798936"></a>

## UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardStageActorComponent.cpp, строка 8 · function

```
void UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8–41

```
10 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
12 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
14 Объявляет — auto RemoveInvalidComponents = [this]() { for (auto ComponentIt = ICVFXCameras.CreateIterator(); ComponentIt; ++ComponentIt) { if (ComponentIt->OtherActor.IsValid() && ComponentIt->OtherActor.Get() != RootActor.Get()) { ComponentIt.RemoveCurrent(); } } };
26 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterChromakeyCardStageActorComponent, RootActor))
28   Вызывает RemoveInvalidComponents()
29   Вызывает PopulateICVFXOwners()
31 Иначе
31   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterChromakeyCardStageActorComponent, ICVFXCameras) && PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
34     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
35     Если (ArrayIndex >= 0 && ArrayIndex < ICVFXCameras.Num())
37       Записывает в RootActor значение Cast<ADisplayClusterRootActor>(ICVFXCameras[ArrayIndex].OtherActor.Get())
38       Вызывает RemoveInvalidComponents()
```

<a id="sym-798937"></a>

## UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty::__anon1fef774c0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardStageActorComponent.cpp, строка 15 · function

```
UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty::__anon1fef774c0102()
```

Лямбда AST · строки 15–23

```
14 Захват лямбды — [this]
16 Цикл — for (auto ComponentIt = ICVFXCameras.CreateIterator(); ComponentIt; ++ComponentIt)
18   Если (ComponentIt->OtherActor.IsValid() && ComponentIt->OtherActor.Get() != RootActor.Get())
20     Вызывает ComponentIt.RemoveCurrent()
```

<a id="sym-798938"></a>

## UDisplayClusterChromakeyCardStageActorComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardStageActorComponent.cpp, строка 44 · function

```
void UDisplayClusterChromakeyCardStageActorComponent::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

AST · строки 44–48

```
46 Вызывает Super::SetRootActor(InRootActor)
47 Вызывает PopulateICVFXOwners()
```

<a id="sym-798939"></a>

## UDisplayClusterChromakeyCardStageActorComponent::IsReferencedByICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardStageActorComponent.cpp, строка 50 · function

```
bool UDisplayClusterChromakeyCardStageActorComponent::IsReferencedByICVFXCamera(const UDisplayClusterICVFXCameraComponent * InCamera) const
```

AST · строки 50–62

```
53 Перебор — for (const FSoftComponentReference& ComponentReference : GetICVFXCameras())
55   Если (ComponentReference.GetComponent(InCamera->GetOwner()) == InCamera)
57     Возвращает true
61 Возвращает false
```

<a id="sym-798940"></a>

## UDisplayClusterChromakeyCardStageActorComponent::PopulateICVFXOwners

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterChromakeyCardStageActorComponent.cpp, строка 64 · function

```
void UDisplayClusterChromakeyCardStageActorComponent::PopulateICVFXOwners()
```

AST · строки 64–82

```
66 Если (RootActor.Get())
68   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXComponents;
69   Вызывает RootActor.Get()->GetComponents(ICVFXComponents)
71   Вызывает ICVFXCameras.Reset(ICVFXComponents.Num())
73   Перебор — for (UDisplayClusterICVFXCameraComponent* ICVFXComponent : ICVFXComponents)
75     Объявляет — FSoftComponentReference ComponentReference;
76     Записывает в ComponentReference.OtherActor значение RootActor.Get()
77     Записывает в ComponentReference.ComponentProperty значение ICVFXComponent->GetFName()
79     Вызывает ICVFXCameras.Add(MoveTemp(ComponentReference))
```

<a id="sym-798941"></a>

## UE::DisplayClusterICVFXCameraComponent::AdaptResolutionToAspectRatio

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 56 · function

```
FIntPoint UE::DisplayClusterICVFXCameraComponent::AdaptResolutionToAspectRatio(const FIntPoint & InResolution,const float InDesiredAspectRatio)
```

AST · строки 56–100

```
59 Объявляет — const EICVFXCameraAdaptResolutionMethod ResizeMethod = (EICVFXCameraAdaptResolutionMethod)(FMath::Clamp( GDisplayClusterICVFXCameraAdaptResolution, 0, (uint8)EICVFXCameraAdaptResolutionMethod::MAX));
63 Выбор ветви — switch (ResizeMethod)
65   Ветка EICVFXCameraAdaptResolutionMethod::PreservePixelArea
70     Объявляет — const int32 Pixels = InResolution.X * InResolution.Y;
71     Объявляет — const float Height = FMath::Sqrt(Pixels / InDesiredAspectRatio);
72     Объявляет — const float Width = InDesiredAspectRatio * Height;
75     Возвращает FIntPoint(FMath::RoundToInt(Width), FMath::RoundToInt(Height))
78   Ветка EICVFXCameraAdaptResolutionMethod::PreserveLongestDimension
81     Объявляет — const float BasisDimension = InResolution.GetMax();
83     Объявляет — const float Width = (InDesiredAspectRatio >= 1.0) ? BasisDimension : BasisDimension * InDesiredAspectRatio;
87     Объявляет — const float Height = (InDesiredAspectRatio >= 1.0) ? BasisDimension / InDesiredAspectRatio : BasisDimension;
92     Возвращает FIntPoint(FMath::RoundToInt(Width), FMath::RoundToInt(Height))
95   Ветка default
96     Выходит из ближайшего цикла или switch — break;
99 Возвращает InResolution
```

<a id="sym-798942"></a>

## UDisplayClusterICVFXCameraComponent::UDisplayClusterICVFXCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 103 · function

```
UDisplayClusterICVFXCameraComponent::UDisplayClusterICVFXCameraComponent(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-798943"></a>

## UDisplayClusterICVFXCameraComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 108 · function

```
void UDisplayClusterICVFXCameraComponent::Serialize(FArchive & Ar)
```

AST · строки 108–113

```
110 Вызывает Super::Serialize(Ar)
112 Вызывает Ar.UsingCustomVersion(FDisplayClusterICVFXCameraCustomVersion::GUID)
```

<a id="sym-798944"></a>

## UDisplayClusterICVFXCameraComponent::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 115 · function

```
void UDisplayClusterICVFXCameraComponent::PostLoad()
```

AST · строки 115–141

```
117 Вызывает Super::PostLoad()
119 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
120 Объявляет — const int32 CustomVersion = GetLinkerCustomVersion(FDisplayClusterICVFXCameraCustomVersion::GUID);
121 Если (CustomVersion < FDisplayClusterICVFXCameraCustomVersion::UpdateChromakeyConfig)
123   Объявляет — const bool bHasCustomArchetype = GetArchetype() != StaticClass()->GetDefaultObject(false);
124   Объявляет — const int32 ArchetypeVersion = GetArchetype()->GetLinkerCustomVersion(FDisplayClusterICVFXCameraCustomVersion::GUID);
129   Если (!bHasCustomArchetype || ArchetypeVersion < FDisplayClusterICVFXCameraCustomVersion::UpdateChromakeyConfig)
131     Объявляет — const bool bCustomChromakey = CameraSettings.Chromakey.ChromakeyRenderTexture.bEnable_DEPRECATED;
132     Записывает в CameraSettings.Chromakey.ChromakeyType значение bCustomChromakey ? EDisplayClusterConfigurationICVFX_ChromakeyType::CustomChromakey : EDisplayClusterConfigurationICVFX_ChromakeyType::InnerFrustum
137     Записывает в CameraSettings.Chromakey.ChromakeySettingsSource значение EDisplayClusterConfigurationICVFX_ChromakeySettingsSource::ICVFXCamera
140 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-798945"></a>

## UDisplayClusterICVFXCameraComponent::PostApplyToComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 143 · function

```
void UDisplayClusterICVFXCameraComponent::PostApplyToComponent()
```

AST · строки 143–148

```
145 Вызывает Super::PostApplyToComponent()
147 Вызывает CameraSettings.CameraDepthOfField.UpdateDynamicCompensationLUT()
```

<a id="sym-798946"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 150 · function

```
void UDisplayClusterICVFXCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & InOutViewInfo)
```

AST · строки 150–170

```
152 Объявляет — const ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
153 Если (RootActor == nullptr)
155   Завершает вызов без значения
158 Если (UCineCameraComponent* ExternalCineCameraComponent = CameraSettings.GetExternalCineCameraComponent())
161   Вызывает ExternalCineCameraComponent->GetCameraView(DeltaTime, InOutViewInfo)
163 Иначе
166   Вызывает UCineCameraComponent::GetCameraView(DeltaTime, InOutViewInfo)
169 Вызывает CameraSettings.SetupViewInfo(RootActor->GetStageSettings(), InOutViewInfo)
```

<a id="sym-798947"></a>

## UDisplayClusterICVFXCameraComponent::GetActualCineCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 172 · function

```
UCineCameraComponent * UDisplayClusterICVFXCameraComponent::GetActualCineCameraComponent()
```

AST · строки 172–177

```
174 Объявляет — UCineCameraComponent* ExternalCineCameraComponent = CameraSettings.GetExternalCineCameraComponent();
176 Возвращает ExternalCineCameraComponent ? ExternalCineCameraComponent : this
```

<a id="sym-798948"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraUniqueId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 179 · function

```
FString UDisplayClusterICVFXCameraComponent::GetCameraUniqueId() const
```

AST · строки 179–182

```
181 Возвращает GetFName().ToString()
```

<a id="sym-798949"></a>

## UDisplayClusterICVFXCameraComponent::GetEditorPreviewInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 185 · function

```
bool UDisplayClusterICVFXCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

AST · строки 185–191

```
187 Объявляет — UCineCameraComponent* ExternalCineCameraComponent = CameraSettings.GetExternalCineCameraComponent();
188 Возвращает ExternalCineCameraComponent ? ExternalCineCameraComponent->GetEditorPreviewInfo(DeltaTime, ViewOut) : UCameraComponent::GetEditorPreviewInfo(DeltaTime, ViewOut)
```

<a id="sym-798950"></a>

## UDisplayClusterICVFXCameraComponent::GetCustomEditorPreviewWidget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 193 · function

```
TSharedPtr<SWidget> UDisplayClusterICVFXCameraComponent::GetCustomEditorPreviewWidget()
```

AST · строки 193–199

```
195 Объявляет — UCineCameraComponent* ExternalCineCameraComponent = CameraSettings.GetExternalCineCameraComponent();
196 Возвращает ExternalCineCameraComponent ? ExternalCineCameraComponent->GetCustomEditorPreviewWidget() : UCameraComponent::GetCustomEditorPreviewWidget()
```

<a id="sym-798951"></a>

## UDisplayClusterICVFXCameraComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 202 · function

```
void UDisplayClusterICVFXCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 202–237

```
204 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
206 Вызывает UpdateOverscanEstimatedFrameSize()
208 Если (CameraSettings.CameraDepthOfField.bAutomaticallySetDistanceToWall)
210   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UDisplayClusterICVFXCameraComponent Query Distance To Wall")
212   Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
214     Объявляет — FVector CameraLocation = FVector::ZeroVector;
215     Объявляет — FVector CameraDirection = FVector::XAxisVector;
216     Если (ACineCameraActor* ExternalCineCameraActor = CameraSettings.GetExternalCineCameraActor())
218       Записывает в CameraLocation значение ExternalCineCameraActor->GetActorLocation()
219       Записывает в CameraDirection значение ExternalCineCameraActor->GetActorRotation().RotateVector(FVector::XAxisVector)
221     Иначе
223       Записывает в CameraLocation значение GetComponentLocation()
224       Записывает в CameraDirection значение GetComponentRotation().RotateVector(FVector::XAxisVector)
227     Объявляет — float DistanceToWall = 0.0;
231     Если (RootActor->GetDistanceToStageGeometry(CameraLocation, CameraDirection, DistanceToWall))
233       Записывает в CameraSettings.CameraDepthOfField.DistanceToWall значение DistanceToWall
```

<a id="sym-798952"></a>

## UDisplayClusterICVFXCameraComponent::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 239 · function

```
bool UDisplayClusterICVFXCameraComponent::IsICVFXEnabled() const
```

AST · строки 239–258

```
241 Если (!GDisplayCluster)
243   Возвращает false
246 Если (const ADisplayClusterRootActor* const RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
248   Если (const IDisplayClusterViewportConfiguration* const Configuration = RootActor->GetViewportConfiguration())
250     Если (const UDisplayClusterConfigurationData* const ConfigurationData = Configuration->GetConfigurationData())
252       Возвращает GetCameraSettingsICVFX().IsICVFXEnabled(*ConfigurationData, Configuration->GetClusterNodeId())
257 Возвращает false
```

<a id="sym-798953"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 260 · function

```
const FDisplayClusterConfigurationICVFX_CameraSettings & UDisplayClusterICVFXCameraComponent::GetCameraSettingsICVFX() const
```

Границы Ctags · строки 260–263

```
262 Возвращает CameraSettings
```

<a id="sym-798954"></a>

## UDisplayClusterICVFXCameraComponent::ApplyICVFXCameraPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 265 · function

```
void UDisplayClusterICVFXCameraComponent::ApplyICVFXCameraPostProcessesToViewport(IDisplayClusterViewport * InViewport,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

AST · строки 265–275

```
267 Если (InViewport)
269   Объявляет — using namespace UE::DisplayClusterViewportHelpers;
271   Объявляет — const UDisplayClusterICVFXCameraComponent& CfgICVFXCameraComponent = GetMatchingComponentFromRootActor(InViewport->GetConfiguration(), EDisplayClusterRootActorType::Configuration, *this);
273   Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplApplyICVFXCameraPostProcessesToViewport(InViewport->ToSharedRef().Get(), *this, CfgICVFXCameraComponent.GetCameraSettingsICVFX(), InPostProcessingFlags)
```

<a id="sym-798955"></a>

## UDisplayClusterICVFXCameraComponent::GetICVFXCameraShaderParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 277 · function

```
FDisplayClusterShaderParameters_ICVFX::FCameraSettings UDisplayClusterICVFXCameraComponent::GetICVFXCameraShaderParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 277–338

```
279 Объявляет — FDisplayClusterShaderParameters_ICVFX::FCameraSettings OutCameraSettings;
281 Объявляет — const float CameraMult = CameraSettings.GetCameraBufferRatio(InStageSettings) * CameraSettings.CustomFrustum.GetCameraAdaptResolutionRatio(InStageSettings);
285 Объявляет — const FIntPoint CameraFrameSize = GetICVFXCameraFrameSize(InStageSettings, InCameraSettings);
286 Объявляет — const FIntPoint RealInnerFrustumResolution(CameraFrameSize.X * CameraMult, CameraFrameSize.Y * CameraMult);
289 Объявляет — const FString UniqueComponentName = FString::Printf(TEXT("%s.%s"), *GetOwner()->GetName(), *GetName());
291 Объявляет — FIntRect RealViewportRect(FIntPoint(0, 0), RealInnerFrustumResolution);
292 Объявляет — FDisplayClusterViewport_CustomFrustumSettings RealFrustumSettings;
293 Объявляет — FDisplayClusterViewport_CustomFrustumRuntimeSettings RealFrustumRuntimeSettings;
295 Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(CameraSettings.CustomFrustum, RealFrustumSettings)
296 Вызывает FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings( UniqueComponentName, RealFrustumSettings, RealFrustumRuntimeSettings, RealViewportRect, TEXT("ShaderParameters CustomFrustum"))
299 Объявляет — const FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPercent& Angles = RealFrustumRuntimeSettings.CustomFrustumPercent;
303 Если (InCameraSettings.Border.Enable)
305   Объявляет — const float RealThicknessScaleValue = 0.1f;
307   Записывает в OutCameraSettings.InnerCameraBorderColor значение InCameraSettings.Border.Color
308   Записывает в OutCameraSettings.InnerCameraBorderThickness значение InCameraSettings.Border.Thickness
310 Иначе
313   Записывает в OutCameraSettings.InnerCameraBorderColor значение FLinearColor::Black
314   Записывает в OutCameraSettings.InnerCameraBorderThickness значение 0.0f
320 Объявляет — FVector4 SoftEdge( // remap values from 0-1 GUI range into acceptable 0.0 - 0.25 shader range FMath::GetMappedRangeValueClamped(FVector2D(0.0, 1.0f), FVector2D(0.0, 0.25), InCameraSettings.SoftEdge.Horizontal), // Left FMath::GetMappedRangeValueClamped(FVector2D(0.0, 1.0f), FVector2D(0.0, 0.25), InCameraSettings.SoftEdge.Vertical), // Top // ZW now used in other way // Z for new parameter Feather InCameraSettings.SoftEdge.Feather );
331 Обновляет SoftEdge.X операцией /= с (1 + Angles.Left + Angles.Right)
332 Обновляет SoftEdge.Y операцией /= с (1 + Angles.Top + Angles.Bottom)
334 Записывает в OutCameraSettings.SoftEdge значение SoftEdge
337 Возвращает OutCameraSettings
```

<a id="sym-798956"></a>

## UDisplayClusterICVFXCameraComponent::GetICVFXCameraFrameSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 340 · function

```
FIntPoint UDisplayClusterICVFXCameraComponent::GetICVFXCameraFrameSize(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 340–399

```
342 Объявляет — using namespace UE::DisplayClusterICVFXCameraComponent;
344 Объявляет — const FIntPoint CameraFrameSize = InCameraSettings.RenderSettings.CustomFrameSize.bUseCustomSize ? FIntPoint(InCameraSettings.RenderSettings.CustomFrameSize.CustomWidth, InCameraSettings.RenderSettings.CustomFrameSize.CustomHeight) : FIntPoint(InStageSettings.DefaultFrameSize.Width, InStageSettings.DefaultFrameSize.Height);
348 Объявляет — UCineCameraComponent* ActualCineCameraComponent = GetActualCineCameraComponent();
349 Если (!ActualCineCameraComponent)
352   Возвращает CameraFrameSize
356 Объявляет — const bool bAdaptFrameSize = InCameraSettings.RenderSettings.CustomFrameSize.bUseCustomSize ? InCameraSettings.RenderSettings.CustomFrameSize.bAdaptSize : InStageSettings.DefaultFrameSize.bAdaptSize;
361 Объявляет — const double CroppedSensorWidth = FMath::Tan(FMath::DegreesToRadians(ActualCineCameraComponent->GetHorizontalFieldOfView()) / 2.f) * 2.f * ActualCineCameraComponent->CurrentFocalLength;
362 Объявляет — const double CroppedSensorHeight = FMath::Tan(FMath::DegreesToRadians(ActualCineCameraComponent->GetVerticalFieldOfView()) / 2.f) * 2.f * ActualCineCameraComponent->CurrentFocalLength;
364 Если (!(CroppedSensorWidth > 0.f && CroppedSensorHeight > 0.f) || !bAdaptFrameSize)
368   Возвращает CameraFrameSize
372 Объявляет — double CroppedSensorAR = CroppedSensorWidth / CroppedSensorHeight;
375 Если (InCameraSettings.CustomFrustum.bEnable && !InCameraSettings.CustomFrustum.bAdaptResolution)
378   Объявляет — const FString UniqueComponentName = FString::Printf(TEXT("%s.%s"), *GetOwner()->GetName(), *GetName());
381   Объявляет — FDisplayClusterViewport_CustomFrustumSettings CustomFrustumSettings;
382   Объявляет — FDisplayClusterViewport_CustomFrustumRuntimeSettings CustomFrustumRuntimeSettings;
384   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(InCameraSettings.CustomFrustum, CustomFrustumSettings)
386   Объявляет — FIntPoint DesiredSize = AdaptResolutionToAspectRatio(CameraFrameSize, CroppedSensorAR);
387   Объявляет — FIntRect ViewportRect(FIntPoint(0, 0), DesiredSize);
388   Вызывает FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings( UniqueComponentName, CustomFrustumSettings, CustomFrustumRuntimeSettings, ViewportRect, TEXT("CameraFrame Size CustomFrustum"))
393   Обновляет CroppedSensorAR операцией *= с CustomFrustumRuntimeSettings.CustomFrustumPercent.GetAspectRatioMult()
396 Объявляет — const FIntPoint AdaptedCameraFrameSize = AdaptResolutionToAspectRatio(CameraFrameSize, CroppedSensorAR);
398 Возвращает AdaptedCameraFrameSize
```

<a id="sym-798957"></a>

## UDisplayClusterICVFXCameraComponent::UpdateOverscanEstimatedFrameSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 401 · function

```
void UDisplayClusterICVFXCameraComponent::UpdateOverscanEstimatedFrameSize()
```

AST · строки 401–462

```
403 Объявляет — const ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
404 Если (RootActor == nullptr)
406   Завершает вызов без значения
410 Объявляет — const FString UniqueComponentName = FString::Printf(TEXT("%s.%s"), *GetOwner()->GetName(), *GetName());
412 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings& StageSettings = RootActor->GetStageSettings();
415 Объявляет — FDisplayClusterConfigurationICVFX_CameraSettings EstimatedCameraSettings = CameraSettings;
416 Записывает в EstimatedCameraSettings.CustomFrustum.bEnable значение true
417 Записывает в EstimatedCameraSettings.CustomFrustum.bAdaptResolution значение true
419 Объявляет — const float CameraMult = EstimatedCameraSettings.GetCameraBufferRatio(StageSettings) * EstimatedCameraSettings.CustomFrustum.GetCameraAdaptResolutionRatio(StageSettings);
423 Объявляет — const FIntPoint CameraFrameSize = GetICVFXCameraFrameSize(StageSettings, EstimatedCameraSettings);
424 Объявляет — const FIntPoint EstimatedInnerFrustumResolution(CameraFrameSize.X * CameraMult, CameraFrameSize.Y * CameraMult);
426 Объявляет — FIntRect EstimatedViewportRect(FIntPoint(0, 0), EstimatedInnerFrustumResolution);
427 Объявляет — FDisplayClusterViewport_CustomFrustumSettings EstimatedFrustumSettings;
428 Объявляет — FDisplayClusterViewport_CustomFrustumRuntimeSettings EstimatedFrustumRuntimeSettings;
430 Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(EstimatedCameraSettings.CustomFrustum, EstimatedFrustumSettings)
431 Вызывает FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings( UniqueComponentName, EstimatedFrustumSettings, EstimatedFrustumRuntimeSettings, EstimatedViewportRect, TEXT("Estimated CustomFrustum"))
435 Записывает в CameraSettings.CustomFrustum.EstimatedOverscanResolution значение EstimatedViewportRect.Size()
439 Объявляет — const float CameraMult = CameraSettings.GetCameraBufferRatio(StageSettings) * CameraSettings.CustomFrustum.GetCameraAdaptResolutionRatio(StageSettings);
443 Объявляет — const FIntPoint CameraFrameSize = GetICVFXCameraFrameSize(StageSettings, CameraSettings);
444 Объявляет — const FIntPoint RealInnerFrustumResolution(CameraFrameSize.X * CameraMult, CameraFrameSize.Y * CameraMult);
446 Объявляет — FIntRect RealViewportRect(FIntPoint(0, 0), RealInnerFrustumResolution);
447 Объявляет — FDisplayClusterViewport_CustomFrustumSettings RealFrustumSettings;
448 Объявляет — FDisplayClusterViewport_CustomFrustumRuntimeSettings RealFrustumRuntimeSettings;
450 Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(CameraSettings.CustomFrustum, RealFrustumSettings)
451 Вызывает FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings( UniqueComponentName, RealFrustumSettings, RealFrustumRuntimeSettings, RealViewportRect, TEXT("Real CustomFrustum"))
455 Записывает в CameraSettings.CustomFrustum.InnerFrustumResolution значение RealViewportRect.Size()
458 Объявляет — const int32 EstimatedPixel = CameraSettings.CustomFrustum.EstimatedOverscanResolution.X * CameraSettings.CustomFrustum.EstimatedOverscanResolution.Y;
459 Объявляет — const int32 BasePixels = CameraSettings.CustomFrustum.InnerFrustumResolution.X * CameraSettings.CustomFrustum.InnerFrustumResolution.Y;
461 Записывает в CameraSettings.CustomFrustum.OverscanPixelsIncrease значение ((float)(EstimatedPixel) / (float)(BasePixels))
```

<a id="sym-798958"></a>

## UDisplayClusterICVFXCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 464 · function

```
void UDisplayClusterICVFXCameraComponent::OnRegister()
```

AST · строки 464–487

```
466 Вызывает Super::OnRegister()
472 Если (!GIsReconstructingBlueprintInstances)
474   Вызывает CameraSettings.CameraDepthOfField.UpdateDynamicCompensationLUT()
477 Ветка препроцессора — #if WITH_EDITORONLY_DATA
479   Если (DrawFrustum != nullptr)
481     Записывает в DrawFrustum->bFrustumEnabled значение false
485   Вызывает UpdateICVFXPreviewState()
```

<a id="sym-798959"></a>

## UDisplayClusterICVFXCameraComponent::SetDepthOfFieldParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 489 · function

```
void UDisplayClusterICVFXCameraComponent::SetDepthOfFieldParameters(const FDisplayClusterConfigurationICVFX_CameraDepthOfField & NewDepthOfFieldParams)
```

AST · строки 489–517

```
491 Записывает в CameraSettings.CameraDepthOfField.bEnableDepthOfFieldCompensation значение NewDepthOfFieldParams.bEnableDepthOfFieldCompensation
492 Записывает в CameraSettings.CameraDepthOfField.bAutomaticallySetDistanceToWall значение NewDepthOfFieldParams.bAutomaticallySetDistanceToWall
493 Записывает в CameraSettings.CameraDepthOfField.DistanceToWallOffset значение NewDepthOfFieldParams.DistanceToWallOffset
495 Если (!NewDepthOfFieldParams.bAutomaticallySetDistanceToWall)
497   Записывает в CameraSettings.CameraDepthOfField.DistanceToWall значение NewDepthOfFieldParams.DistanceToWall
500 Объявляет — bool bGenerateNewLUT = false;
501 Если (CameraSettings.CameraDepthOfField.DepthOfFieldGain != NewDepthOfFieldParams.DepthOfFieldGain)
503   Записывает в CameraSettings.CameraDepthOfField.DepthOfFieldGain значение NewDepthOfFieldParams.DepthOfFieldGain
504   Записывает в bGenerateNewLUT значение true
507 Если (CameraSettings.CameraDepthOfField.CompensationLUT != NewDepthOfFieldParams.CompensationLUT)
509   Записывает в CameraSettings.CameraDepthOfField.CompensationLUT значение NewDepthOfFieldParams.CompensationLUT
510   Записывает в bGenerateNewLUT значение true
513 Если (bGenerateNewLUT)
515   Вызывает CameraSettings.CameraDepthOfField.UpdateDynamicCompensationLUT()
```

<a id="sym-798960"></a>

## UDisplayClusterICVFXCameraComponent::PreEditChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 520 · function

```
void UDisplayClusterICVFXCameraComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 520–526

```
522 Вызывает Super::PreEditChange(PropertyThatWillChange)
525 Записывает в ExternalCameraCachedValue значение CameraSettings.ExternalCameraActor
```

<a id="sym-798961"></a>

## UDisplayClusterICVFXCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 528 · function

```
void UDisplayClusterICVFXCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 528–540

```
530 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
532 Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
533 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_CameraDepthOfField, CompensationLUT) || (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_CameraDepthOfField, DepthOfFieldGain) && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive))
536   Вызывает CameraSettings.CameraDepthOfField.UpdateDynamicCompensationLUT()
539 Вызывает UpdateICVFXPreviewState()
```

<a id="sym-798962"></a>

## UDisplayClusterICVFXCameraComponent::UpdateICVFXPreviewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterICVFXCameraComponent.cpp, строка 542 · function

```
void UDisplayClusterICVFXCameraComponent::UpdateICVFXPreviewState()
```

AST · строки 542–582

```
545 Если (ACineCameraActor* ExternalCineCameraActor = CameraSettings.GetExternalCineCameraActor())
547   Объявляет — UCineCameraComponent* ExternalCineCameraComponent = ExternalCineCameraActor->GetCineCameraComponent();
548   Если (IsValid(ExternalCineCameraComponent))
550     Записывает в ExternalCineCameraComponent->bDrawFrustumAllowed значение false
553   Объявляет — UDrawFrustumComponent* DrawFustumComponent = Cast<UDrawFrustumComponent>(ExternalCineCameraActor->GetComponentByClass(UDrawFrustumComponent::StaticClass()));
554   Если (IsValid(DrawFustumComponent))
556     Записывает в DrawFustumComponent->bFrustumEnabled значение false
557     Вызывает DrawFustumComponent->MarkRenderStateDirty()
560   Если (IsValid(ProxyMeshComponent))
562     Вызывает ProxyMeshComponent->DestroyComponent()
563     Записывает в ProxyMeshComponent значение nullptr
568 Если (ACineCameraActor* ExternalCineCameraCachedActor = ExternalCameraCachedValue.Get())
570   Если (IsValid(ExternalCineCameraCachedActor))
572     Объявляет — UDrawFrustumComponent* DrawFustumComponent = Cast<UDrawFrustumComponent>(ExternalCineCameraCachedActor->GetComponentByClass(UDrawFrustumComponent::StaticClass()));
573     Если (IsValid(DrawFustumComponent))
575       Записывает в DrawFustumComponent->bFrustumEnabled значение true
576       Вызывает DrawFustumComponent->MarkRenderStateDirty()
580   Вызывает ExternalCameraCachedValue.Reset()
```

<a id="sym-798963"></a>

## UDisplayClusterLabelComponent::UDisplayClusterLabelComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 15 · function

```
UDisplayClusterLabelComponent::UDisplayClusterLabelComponent()
```

AST · строки 15–34

```
17 Записывает в PrimaryComponentTick.bCanEverTick значение true
19 Записывает в WidgetComponent значение CreateDefaultSubobject<UDisplayClusterWidgetComponent>(TEXT("LabelWidget"))
23 Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Transparent)
24 Вызывает WidgetComponent->SetTranslucencySortDistanceOffset(-100.f)
25 Вызывает WidgetComponent->SetUsingAbsoluteScale(true)
26 Вызывает WidgetComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
27 Вызывает WidgetComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
28 Вызывает WidgetComponent->SetCollisionObjectType(ECollisionChannel::ECC_Visibility)
30 Записывает в WidgetClass значение TSoftClassPtr<UDisplayClusterLabelWidget>(FSoftClassPath(TEXT("/nDisplay/Widgets/BP_DisplayClusterLabelWidget.BP_DisplayClusterLabelWidget_C")))
32 Вызывает SetRelativeRotation(FRotator(90.f, 0.f, -90.f))
33 Вызывает SetVisibility(false)
```

<a id="sym-798964"></a>

## UDisplayClusterLabelComponent::SetLabelConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 36 · function

```
void UDisplayClusterLabelComponent::SetLabelConfiguration(const FDisplayClusterLabelConfiguration & InConfiguration)
```

AST · строки 36–42

```
38 Вызывает SetRootActor(InConfiguration.RootActor)
39 Вызывает SetWidgetScale(InConfiguration.Scale)
40 Вызывает SetVisibility(InConfiguration.bVisible)
41 Записывает в LabelFlags значение InConfiguration.LabelFlags
```

<a id="sym-798965"></a>

## UDisplayClusterLabelComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 44 · function

```
void UDisplayClusterLabelComponent::SetRootActor(ADisplayClusterRootActor * InActor)
```

Выполняет присваивание RootActor из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в RootActor значение InActor
```

<a id="sym-798966"></a>

## UDisplayClusterLabelComponent::SetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 49 · function

```
void UDisplayClusterLabelComponent::SetWidgetScale(float NewValue)
```

AST · строки 49–53

```
51 Записывает в WidgetScale значение NewValue
52 Вызывает WidgetComponent->SetWidgetScale(WidgetScale)
```

<a id="sym-798967"></a>

## UDisplayClusterLabelComponent::GetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 55 · function

```
float UDisplayClusterLabelComponent::GetWidgetScale() const
```

AST · строки 55–58

```
57 Возвращает WidgetScale
```

<a id="sym-798968"></a>

## UDisplayClusterLabelComponent::SetLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 60 · function

```
void UDisplayClusterLabelComponent::SetLabelFlags(EDisplayClusterLabelFlags InFlags)
```

Передаёт управление EnumAddFlags с аргументами LabelFlags, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает EnumAddFlags(LabelFlags, InFlags)
```

<a id="sym-798969"></a>

## UDisplayClusterLabelComponent::ClearLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 65 · function

```
void UDisplayClusterLabelComponent::ClearLabelFlags(EDisplayClusterLabelFlags InFlags)
```

Передаёт управление EnumRemoveFlags с аргументами LabelFlags, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает EnumRemoveFlags(LabelFlags, InFlags)
```

<a id="sym-798970"></a>

## UDisplayClusterLabelComponent::HasAnyLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 70 · function

```
bool UDisplayClusterLabelComponent::HasAnyLabelFlags(EDisplayClusterLabelFlags InFlags) const
```

AST · строки 70–73

```
72 Возвращает EnumHasAnyFlags(GetLabelFlags(), InFlags)
```

<a id="sym-798971"></a>

## UDisplayClusterLabelComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 75 · function

```
void UDisplayClusterLabelComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 75–86

```
78 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
80 Вызывает CheckForVisibilityChange()
82 Если (IsVisible())
84   Вызывает UpdateWidgetComponent()
```

<a id="sym-798972"></a>

## UDisplayClusterLabelComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 88 · function

```
void UDisplayClusterLabelComponent::OnRegister()
```

AST · строки 88–96

```
90 Вызывает Super::OnRegister()
92 Вызывает CheckForVisibilityChange()
94 Вызывает WidgetComponent->SetupAttachment(this)
95 Вызывает WidgetComponent->SetWidgetClass(WidgetClass.LoadSynchronous())
```

<a id="sym-798973"></a>

## UDisplayClusterLabelComponent::GetWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 98 · function

```
UWidgetComponent * UDisplayClusterLabelComponent::GetWidgetComponent() const
```

Возвращает результат WidgetComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает WidgetComponent.Get()
```

<a id="sym-798974"></a>

## UDisplayClusterLabelComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 105 · function

```
void UDisplayClusterLabelComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 105–113

```
107 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
109 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterLabelComponent, WidgetClass))
111   Вызывает WidgetComponent->SetWidgetClass(WidgetClass.Get())
```

<a id="sym-798975"></a>

## UDisplayClusterLabelComponent::UpdateWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 117 · function

```
void UDisplayClusterLabelComponent::UpdateWidgetComponent()
```

AST · строки 117–186

```
119 Объявляет — FString LabelString;
120 Если (const ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(GetOwner()))
122   Ветка препроцессора — #if WITH_EDITOR
123     Записывает в LabelString значение LightCardActor->GetActorLabel()
124     Ветка препроцессора — #else
125       Записывает в LabelString значение LightCardActor->GetName()
128   Если (!RootActor.IsValid())
132     Вызывает SetRootActor(LightCardActor->GetRootActorOwner())
135   Ветка препроцессора — #if WITH_EDITOR
136     Объявляет — const bool bIsGame = !GIsEditor;
137     Ветка препроцессора — #else
138       Объявляет — const bool bIsGame = true;
141   Если (bIsGame)
143     Объявляет — const USceneComponent* Viewpoint = RootActor.IsValid() ? RootActor->GetCommonViewPoint() : nullptr;
144     Если (Viewpoint != nullptr)
146       Объявляет — const FTransform LightCardTransform = LightCardActor->GetStageActorTransform();
147       Объявляет — const FVector LightCardLocation = LightCardTransform.GetLocation();
148       Объявляет — const FVector DestinationPoint = Viewpoint->GetComponentLocation();
151       Объявляет — FRotator Rotation = UKismetMathLibrary::FindLookAtRotation(LightCardLocation, DestinationPoint);
152       Записывает в Rotation.Roll значение 0.f
154       Вызывает WidgetComponent->SetWorldRotation(Rotation)
157       Объявляет — const float Distance = (DestinationPoint - LightCardLocation).Length();
159       Объявляет — const float BaseLabelScale = 0.0025f;
160       Объявляет — const FVector VectorScale(Distance * BaseLabelScale * WidgetScale);
162       Вызывает WidgetComponent->SetWorldScale3D(VectorScale)
166 Иначе
168   Записывает в LabelString значение TEXT("Label")
171 Если (WidgetComponent->GetWidgetClass() != WidgetClass.Get() || (WidgetClass.IsValid() && WidgetComponent->GetWidget() == nullptr))
174   Вызывает WidgetComponent->SetWidgetClass(WidgetClass.Get())
175   Вызывает WidgetComponent->InitWidget()
178 Если (UDisplayClusterLabelWidget* Widget = Cast<UDisplayClusterLabelWidget>(WidgetComponent->GetWidget()))
180   Вызывает Widget->SetLabelText(FText::FromString(LabelString))
183 Ветка препроцессора — #if WITH_EDITOR
184   Вызывает WidgetComponent->SetHiddenInSceneCapture(true)
```

<a id="sym-798976"></a>

## UDisplayClusterLabelComponent::CheckForVisibilityChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelComponent.cpp, строка 188 · function

```
void UDisplayClusterLabelComponent::CheckForVisibilityChange()
```

AST · строки 188–214

```
193 Ветка препроцессора — #if WITH_EDITOR
194   Объявляет — const bool bIsGame = !GIsEditor;
195   Ветка препроцессора — #else
196     Объявляет — const bool bIsGame = true;
199 Объявляет — bool bDisplayWidget = GetVisibleFlag();
201 Если (bIsGame && !HasAnyLabelFlags(EDisplayClusterLabelFlags::DisplayInGame))
203   Записывает в bDisplayWidget значение false
205 Иначе
205   Если (!bIsGame && !HasAnyLabelFlags(EDisplayClusterLabelFlags::DisplayInEditor))
207     Записывает в bDisplayWidget значение false
210 Если (bDisplayWidget != WidgetComponent->GetVisibleFlag())
212   Вызывает WidgetComponent->SetVisibility(bDisplayWidget)
```

<a id="sym-798977"></a>

## UDisplayClusterLabelWidget::SetLabelText

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLabelWidget.h, строка 20 · prototype

```
void UDisplayClusterLabelWidget::SetLabelText(const FText & InText)
```

Явное объявление · строки 20–20

```
20 Объявляет событие UDisplayClusterLabelWidget::SetLabelText для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-798978"></a>

## ADisplayClusterLightCardActor::ADisplayClusterLightCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 51 · function

```
ADisplayClusterLightCardActor::ADisplayClusterLightCardActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–126

```
52 Инициализирует — : Super(ObjectInitializer) , DistanceFromCenter(300.f) , Longitude(0.f) , Latitude(30.f) , Spin(0.f) , Pitch(0.f) , Yaw(0.f) , Scale(FVector2D(1.f)) , RadialOffset(-1) , bAlwaysFlushToWall(true) , PerLightcardRenderMode(EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Default) , Mask(EDisplayClusterLightCardMask::Circle) , Texture(nullptr) , Color(FLinearColor(1.f, 1.f, 1.f, 1.f)) , Temperature(6500) , Tint(0.f) , Exposure(0.f) , Gain(1.f) , Opacity(1.f) , Feathering(0.f)
73 Записывает в PrimaryActorTick.bCanEverTick значение true
75 Записывает в DefaultSceneRootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("DefaultSceneRoot"))
76 Вызывает SetRootComponent(DefaultSceneRootComponent)
78 Записывает в MainSpringArmComponent значение CreateDefaultSubobject<USpringArmComponent>(TEXT("MainSpringArm"))
79 Вызывает MainSpringArmComponent->AttachToComponent(DefaultSceneRootComponent, FAttachmentTransformRules::KeepRelativeTransform)
80 Записывает в MainSpringArmComponent->bDoCollisionTest значение false
82 Записывает в LightCardTransformerComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("LightCardTransformer"))
83 Вызывает LightCardTransformerComponent->AttachToComponent(MainSpringArmComponent, FAttachmentTransformRules::KeepRelativeTransform)
86 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PlaneObj(TEXT("/nDisplay/LightCard/SM_LightCardPlane"));
88 Записывает в LightCardComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("LightCard"))
89 Вызывает LightCardComponent->AttachToComponent(LightCardTransformerComponent, FAttachmentTransformRules::KeepRelativeTransform)
90 Вызывает LightCardComponent->SetCollisionProfileName(TEXT("OverlapAllDynamic"))
91 Записывает в LightCardComponent->Mobility значение EComponentMobility::Movable
92 Вызывает LightCardComponent->SetStaticMesh(PlaneObj.Object)
95 Вызывает LightCardComponent->SetGenerateOverlapEvents(false)
98 Ветка препроцессора — #if WITH_EDITOR
100   Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> UVIndicatorObj(TEXT("/nDisplay/LightCard/SM_UVIndicator"));
102   Записывает в UVIndicatorComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("UVIndicator"))
103   Вызывает UVIndicatorComponent->AttachToComponent(LightCardComponent, FAttachmentTransformRules::KeepRelativeTransform)
104   Вызывает UVIndicatorComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
105   Записывает в UVIndicatorComponent->Mobility значение EComponentMobility::Movable
106   Вызывает UVIndicatorComponent->SetStaticMesh(UVIndicatorObj.Object)
108   Вызывает UVIndicatorComponent->SetRelativeLocation(FVector(0, 0, 1))
109   Вызывает UVIndicatorComponent->SetVisibility(false)
112   Если (!IsTemplate() && GEngine)
114     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &ADisplayClusterLightCardActor::OnLevelActorDeleted)
118 Записывает в StageActorComponent значение CreateOptionalDefaultSubobject<UDisplayClusterLightCardStageActorComponent>(LightCardStageActorComponentName)
120 Вызывает UpdateStageActorTransform()
122 Записывает в LabelComponent значение CreateOptionalDefaultSubobject<UDisplayClusterLabelComponent>(TEXT("Label"), true)
123 Вызывает LabelComponent->AttachToComponent(LightCardComponent, FAttachmentTransformRules::KeepRelativeTransform)
125 Вызывает CreateComponentsForExtenders()
```

<a id="sym-798979"></a>

## ADisplayClusterLightCardActor::~ADisplayClusterLightCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 128 · function

```
ADisplayClusterLightCardActor::~ADisplayClusterLightCardActor()
```

AST · строки 128–136

```
130 Ветка препроцессора — #if WITH_EDITOR
131   Если (GEngine)
133     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-798980"></a>

## ADisplayClusterLightCardActor::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 138 · function

```
void ADisplayClusterLightCardActor::PostLoad()
```

AST · строки 138–143

```
140 Вызывает Super::PostLoad()
142 Вызывает CleanUpComponentsForExtenders()
```

<a id="sym-798981"></a>

## ADisplayClusterLightCardActor::OnConstruction

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 145 · function

```
void ADisplayClusterLightCardActor::OnConstruction(const FTransform & Transform)
```

AST · строки 145–190

```
147 Вызывает Super::OnConstruction(Transform)
149 Вызывает UpdatePolygonTexture()
153 Если (!LightCardComponent)
155   Завершает вызов без значения
158 Если (UMaterialInterface* Material = LightCardComponent->GetMaterial(0))
160   Если (UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(Material))
179     Вызывает MaterialInstanceDynamic->ClearParameterValues()
181   Иначе
184     Объявляет — UMaterialInstanceDynamic* LightCardMatInstance = UMaterialInstanceDynamic::Create(Material, LightCardComponent, TEXT("LightCardMID"));
185     Вызывает LightCardComponent->SetMaterial(0, LightCardMatInstance)
188   Вызывает UpdateLightCardMaterialInstance()
```

<a id="sym-798982"></a>

## ADisplayClusterLightCardActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 192 · function

```
void ADisplayClusterLightCardActor::Tick(float DeltaSeconds)
```

AST · строки 192–217

```
194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCLightcard_Tick)
196 Вызывает Super::Tick(DeltaSeconds)
198 Если (!MainSpringArmComponent || !LightCardTransformerComponent || !LightCardComponent)
202   Вызывает UE_LOGF(LogDisplayClusterGame, Error, "Light Card Actor is missing components.")
203   Завершает вызов без значения
206 Вызывает ClampLatitudeAndLongitude(Latitude, Longitude)
208 Вызывает UpdateLightCardPositionToRootActor()
209 Вызывает UpdateStageActorTransform()
210 Вызывает UpdateLightCardMaterialInstance()
211 Вызывает UpdateLightCardVisibility()
212 Вызывает UpdateUVIndicator()
213 Если (LabelComponent->IsVisible())
215   Вызывает LabelComponent->GetWidgetComponent()->SetTranslucentSortPriority(LightCardComponent->TranslucencySortPriority + 1)
```

<a id="sym-798983"></a>

## ADisplayClusterLightCardActor::Destroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 219 · function

```
void ADisplayClusterLightCardActor::Destroyed()
```

Передаёт управление RemoveFromRootActor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает RemoveFromRootActor()
```

<a id="sym-798984"></a>

## ADisplayClusterLightCardActor::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 226 · function

```
void ADisplayClusterLightCardActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 226–279

```
228 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
230 Если (PropertyChangedEvent.Property && ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, DistanceFromCenter) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Longitude) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Latitude) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Spin) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Pitch) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Yaw) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, RadialOffset) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Scale) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, bIsUVLightCard) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, bAlwaysFlushToWall)))
242   Вызывает UpdateStageActorTransform()
244   Если (bAlwaysFlushToWall)
246     Вызывает MakeFlushToWall()
250 Если (PropertyChangedEvent.Property && ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Polygon) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Feathering)))
254   Вызывает UpdatePolygonTexture()
257 Если (PropertyChangedEvent.Property && ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Mask) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Polygon) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Texture) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Color) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Exposure) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Gain) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Opacity) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Feathering) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, AlphaGradient) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Tint) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, Temperature) ))
271   Вызывает UpdateLightCardMaterialInstance()
274 Если (PropertyChangedEvent.Property && ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, bIsUVLightCard)))
277   Вызывает UpdateLightCardVisibility()
```

<a id="sym-798985"></a>

## ADisplayClusterLightCardActor::GetCustomIconName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 281 · function

```
FName ADisplayClusterLightCardActor::GetCustomIconName() const
```

AST · строки 281–294

```
283 Если (bIsUVLightCard)
285   Возвращает TEXT("ClassIcon.DisplayClusterLightCardActor.UVLightCard")
288 Если (bIsLightCardFlag)
290   Возвращает TEXT("ClassIcon.DisplayClusterLightCardActor.Flag")
293 Возвращает Super::GetCustomIconName()
```

<a id="sym-798986"></a>

## ADisplayClusterLightCardActor::GetLightCardMeshComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 298 · function

```
void ADisplayClusterLightCardActor::GetLightCardMeshComponents(TArray<UMeshComponent * > & MeshComponents) const
```

AST · строки 298–308

```
300 Вызывает MeshComponents.Add(LightCardComponent.Get())
302 Ветка препроцессора — #if WITH_EDITOR
303   Если (GIsEditor && bIsUVLightCard)
305     Вызывает MeshComponents.Add(UVIndicatorComponent.Get())
```

<a id="sym-798987"></a>

## ADisplayClusterLightCardActor::GetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 310 · function

```
UStaticMesh * ADisplayClusterLightCardActor::GetStaticMesh() const
```

Возвращает результат LightCardComponent->GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает LightCardComponent->GetStaticMesh()
```

<a id="sym-798988"></a>

## ADisplayClusterLightCardActor::SetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 315 · function

```
void ADisplayClusterLightCardActor::SetStaticMesh(UStaticMesh * InStaticMesh)
```

Передаёт управление LightCardComponent->SetStaticMesh с аргументами InStaticMesh. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает LightCardComponent->SetStaticMesh(InStaticMesh)
```

<a id="sym-798989"></a>

## ADisplayClusterLightCardActor::UpdateLightCardMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 320 · function

```
void ADisplayClusterLightCardActor::UpdateLightCardMaterialInstance()
```

AST · строки 320–401

```
322 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCLightcard_UpdateLightCardMaterialInstance)
324 Если (UMaterialInstanceDynamic* LightCardMaterialInstance = Cast<UMaterialInstanceDynamic>(LightCardComponent->GetMaterial(0)))
327   Объявляет — constexpr float ProxyOpacity = 0;
329   Вызывает LightCardMaterialInstance->SetVectorParameterValue(TEXT("CardColor"), Color)
330   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Temperature"), Temperature)
331   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Tint"), Tint)
332   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Exposure"), Exposure)
333   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Gain"), Gain)
334   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Opacity"), IsProxy() ? ProxyOpacity : Opacity)
339   Если (Texture)
341     Вызывает LightCardMaterialInstance->SetTextureParameterValue(TEXT("Texture"), Texture)
343   Иначе
345     Объявляет — UTexture* DefaultTexture = nullptr;
347     Если (ensure(LightCardMaterialInstance->Parent))
349       Вызывает LightCardMaterialInstance->Parent->GetTextureParameterValue(TEXT("Texture"), DefaultTexture)
350       Вызывает LightCardMaterialInstance->SetTextureParameterValue(TEXT("Texture"), DefaultTexture)
354   Если (PolygonMask)
356     Вызывает LightCardMaterialInstance->SetTextureParameterValue(TEXT("AlphaTexture"), PolygonMask)
358   Иначе
360     Объявляет — UTexture* DefaultTexture = nullptr;
362     Если (ensure(LightCardMaterialInstance->Parent))
364       Вызывает LightCardMaterialInstance->Parent->GetTextureParameterValue(TEXT("AlphaTexture"), DefaultTexture)
365       Вызывает LightCardMaterialInstance->SetTextureParameterValue(TEXT("AlphaTexture"), DefaultTexture)
369   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("AlphaGradient"), AlphaGradient.bEnableAlphaGradient)
370   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("AlphaGradientStartingAlpha"), AlphaGradient.StartingAlpha)
371   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("AlphaGradientEndingAlpha"), AlphaGradient.EndingAlpha)
372   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("AlphaGradientAngle"), AlphaGradient.Angle)
374   Объявляет — bool bUseMask = true;
375   Объявляет — bool bUseTextureAlpha = false;
376   Объявляет — bool bUseAlphaTexture = false;
377   Объявляет — float FeatheringValue = Feathering;
379   Выбор ветви — switch (Mask)
381     Ветка EDisplayClusterLightCardMask::Square
382       Записывает в bUseMask значение false
383       Выходит из ближайшего цикла или switch — break;
385     Ветка EDisplayClusterLightCardMask::UseTextureAlpha
386       Записывает в bUseTextureAlpha значение true
387       Выходит из ближайшего цикла или switch — break;
389     Ветка EDisplayClusterLightCardMask::Polygon
390       Записывает в bUseTextureAlpha значение true
391       Записывает в bUseAlphaTexture значение true
392       Записывает в FeatheringValue значение 0.
393       Выходит из ближайшего цикла или switch — break;
396   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("Feather"), FeatheringValue)
397   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("UseMask"), bUseMask)
398   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("UseTextureAlpha"), bUseTextureAlpha)
399   Вызывает LightCardMaterialInstance->SetScalarParameterValue(TEXT("UseAlphaTexture"), bUseAlphaTexture)
```

<a id="sym-798990"></a>

## ADisplayClusterLightCardActor::UpdatePolygonTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 403 · function

```
void ADisplayClusterLightCardActor::UpdatePolygonTexture()
```

AST · строки 403–489

```
405 Ветка препроцессора — #if WITH_OPENCV
407   Если (Polygon.Num() < 3)
409     Записывает в PolygonMask значение nullptr
410     Завершает вызов без значения
413   Если (GDisplayClusterLightCardPolygonTextureSize < 2)
415     Завершает вызов без значения
418   Объявляет — const int32 TextureWidth = GDisplayClusterLightCardPolygonTextureSize;
419   Объявляет — const int32 TextureHeight = GDisplayClusterLightCardPolygonTextureSize;
421   Объявляет — cv::Mat GrayMat(cv::Size(TextureHeight, TextureWidth), CV_8UC1, cv::Scalar(0));
423   Объявляет — std::vector<cv::Point2i> PolyVec;
424   Вызывает PolyVec.reserve(Polygon.Num())
426   Перебор — for (const FVector2d& PolyPoint : Polygon)
428     Вызывает PolyVec.push_back(cv::Point2i( FMath::RoundToInt(TextureWidth * PolyPoint.X), FMath::RoundToInt(TextureHeight * PolyPoint.Y)) )
435   Вызывает cv::fillPoly(GrayMat, PolyVec, 255, cv::LINE_AA)
438   Если (Feathering > 0)
441     Объявляет — const int32 Overscan = (TextureWidth + TextureHeight) / 16;
442     Объявляет — const cv::Size OverscanMatSize(GrayMat.rows + 2 * Overscan, GrayMat.cols + 2 * Overscan);
443     Объявляет — cv::Mat OverscanMat(OverscanMatSize, GrayMat.type(), cv::Scalar(0));
445     Объявляет — const cv::Rect OverscanActiveRect(Overscan, Overscan, GrayMat.cols, GrayMat.rows);
447     Вызывает GrayMat.copyTo(OverscanMat(OverscanActiveRect))
451     Объявляет — const int32 KernelSize = int32((Feathering * TextureWidth) / 6) * 2 + 1;
453     Объявляет — const cv::Mat ErodeKernel = cv::getStructuringElement( cv::MORPH_ERODE, cv::Size(KernelSize, KernelSize) );
458     Вызывает cv::erode(OverscanMat, OverscanMat, ErodeKernel)
463     Объявляет — const int32 KernelSize = int32((Feathering * TextureWidth) / 2) * 2 + 1;
466     Записывает в OverscanMat значение 255 - OverscanMat
468     Объявляет — const float SigmaX = 0.2 * ((KernelSize - 1) * 0.5 - 1) + 0.8;
469     Объявляет — const float SigmaY = SigmaX;
471     Вызывает cv::GaussianBlur(OverscanMat, OverscanMat, cv::Size(KernelSize, KernelSize), SigmaX, SigmaY)
474     Записывает в OverscanMat значение 255 - OverscanMat
478     Вызывает OverscanMat(OverscanActiveRect).copyTo(GrayMat)
482   Объявляет — cv::Mat RGBAMat(cv::Size(TextureWidth, TextureHeight), CV_8UC4, cv::Scalar::all(255));
483   Вызывает cv::insertChannel(GrayMat, RGBAMat, 3)
486   Записывает в PolygonMask значение FOpenCVHelper::TextureFromCvMat(RGBAMat)
```

<a id="sym-798991"></a>

## ADisplayClusterLightCardActor::UpdateLightCardVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 491 · function

```
void ADisplayClusterLightCardActor::UpdateLightCardVisibility()
```

AST · строки 491–503

```
493 Если (bIsUVLightCard)
496   Объявляет — const bool bShouldBeVisible = IsProxy();
498   Если (LightCardComponent->IsVisible() != bShouldBeVisible)
500     Вызывает LightCardComponent->SetVisibility(bShouldBeVisible)
```

<a id="sym-798992"></a>

## ADisplayClusterLightCardActor::UpdateUVIndicator

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 506 · function

```
void ADisplayClusterLightCardActor::UpdateUVIndicator()
```

AST · строки 506–560

```
508 Ветка препроцессора — #if WITH_EDITOR
509   Если (GIsEditor && bIsUVLightCard && IsProxy())
511     Если (!UVIndicatorComponent->IsVisible())
513       Вызывает UVIndicatorComponent->SetVisibility(true)
516   Иначе
516     Если (UVIndicatorComponent->IsVisible())
518       Вызывает UVIndicatorComponent->SetVisibility(false)
521   Если (GIsEditor && bIsUVLightCard)
524     Записывает в UVIndicatorComponent->TranslucencySortPriority значение LightCardComponent->TranslucencySortPriority
525     Записывает в UVIndicatorComponent->TranslucencySortDistanceOffset значение LightCardComponent->TranslucencySortDistanceOffset - 0.1f
528     Если (const USceneComponent* UVParentComponent = UVIndicatorComponent->GetAttachParent())
530       Объявляет — const FVector ParentWorldScale = UVParentComponent->GetComponentScale();
532       Объявляет — const double ParentScaleAbsX = FMath::Abs(ParentWorldScale.X);
533       Объявляет — const double ParentScaleAbsY = FMath::Abs(ParentWorldScale.Y);
535       Объявляет — const double ParentScaleMin = FMath::Min(ParentScaleAbsX, ParentScaleAbsY);
537       Если (ParentScaleMin > KINDA_SMALL_NUMBER)
539         Объявляет — constexpr double UVScale = 0.25;
540         Объявляет — FVector ScaleFactor(1, 1, 1);
542         Если (ParentScaleAbsX > ParentScaleAbsY)
544           Записывает в ScaleFactor.X значение ParentScaleAbsY / ParentScaleAbsX
546         Иначе
548           Записывает в ScaleFactor.Y значение ParentScaleAbsX / ParentScaleAbsY
552         Объявляет — constexpr double MaxAllowedParentScale = 0.5;
553         Объявляет — const double ClampScaleFactor = FMath::Clamp(MaxAllowedParentScale / ParentScaleMin, 0, 1);
555         Вызывает UVIndicatorComponent->SetRelativeScale3D(UVScale * ClampScaleFactor * ScaleFactor)
```

<a id="sym-798993"></a>

## ADisplayClusterLightCardActor::UpdateLightCardPositionToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 562 · function

```
void ADisplayClusterLightCardActor::UpdateLightCardPositionToRootActor()
```

AST · строки 562–639

```
564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCLightcard_UpdateLightCardPositionToRootActor)
566 Если (!bLockToOwningRootActor || HasAnyFlags(RF_Transient) /* Proxies update from world instance positions instead */)
568   Завершает вызов без значения
571 Если (const ADisplayClusterRootActor* RootActor = GetRootActorOwner())
573   Если (const UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
575     Если (ConfigData->StageSettings.Lightcard.bEnable)
579       Объявляет — const USceneComponent* ViewPointComponent = RootActor->GetRootComponent();
581       Объявляет — TArray<UDisplayClusterCameraComponent*> ViewPointComponents;
582       Вызывает RootActor->GetComponents(ViewPointComponents)
584       Если (ViewPointComponents.Num())
586         Записывает в ViewPointComponent значение ViewPointComponents[0]
589       Объявляет — const FVector Location = ViewPointComponent ? ViewPointComponent->GetComponentLocation() : RootActor->GetActorLocation();
590       Объявляет — const FVector RelativeLocation = RootActor->GetTransform().InverseTransformPosition(Location);
591       Объявляет — const FRotator Rotation = RootActor->GetActorRotation();
593       Объявляет — const bool bRepositionLightCards = RelativeLocation != LastOrbitLocation && !IsUVActor();
595       Объявляет — const FTransform OldLightCardTransform = GetStageActorTransform();
597       Вызывает SetActorLocation(Location)
598       Вызывает SetActorRotation(Rotation)
600       Если (bRepositionLightCards)
602         Объявляет — const FTransform StageActorTransform = GetOrigin();
603         Объявляет — FDisplayClusterPositionalParams PositionalParams = GetPositionalParams();
607         Объявляет — const FVector OrbitLocation = Rotation.UnrotateVector(OldLightCardTransform.GetLocation() - Location);
608         Записывает в PositionalParams.DistanceFromCenter значение OrbitLocation.Length()
609         Если (PositionalParams.DistanceFromCenter > UE_SMALL_NUMBER)
611           Записывает в PositionalParams.Latitude значение FMath::RadiansToDegrees(FMath::Asin(OrbitLocation.Z / PositionalParams.DistanceFromCenter))
612           Записывает в PositionalParams.Longitude значение FMath::RadiansToDegrees(FMath::Atan2(OrbitLocation.Y, OrbitLocation.X)) + 180.0
614         Иначе
616           Записывает в PositionalParams.Latitude значение 0.0
617           Записывает в PositionalParams.Longitude значение 180.0
621         Объявляет — const FVector WorldNormal = OldLightCardTransform.GetRotation().RotateVector(FVector::ForwardVector);
622         Объявляет — const FVector LocalNormal = FRotationMatrix::MakeFromX(OrbitLocation.GetSafeNormal()).InverseTransformVector(StageActorTransform.InverseTransformVectorNoScale(WorldNormal));
623         Объявляет — const FRotator NormalRotation = FRotationMatrix::MakeFromX(-LocalNormal).Rotator();
624         Записывает в PositionalParams.Pitch значение NormalRotation.Pitch
625         Записывает в PositionalParams.Yaw значение NormalRotation.Yaw
628         Объявляет — const FVector WorldSpin = OldLightCardTransform.GetRotation().RotateVector(FVector::UpVector);
629         Объявляет — const FVector LocalSpin = FRotationMatrix::MakeFromX(OrbitLocation.GetSafeNormal()).InverseTransformVector(StageActorTransform.InverseTransformVectorNoScale(WorldSpin));
630         Объявляет — const FVector NormalSpin = FRotationMatrix::MakeFromX(LocalNormal).InverseTransformVector(LocalSpin);
631         Записывает в PositionalParams.Spin значение FMath::RadiansToDegrees(FMath::Atan2(NormalSpin.Y, NormalSpin.Z))
632         Вызывает SetPositionalParams(PositionalParams)
634         Записывает в LastOrbitLocation значение RelativeLocation
```

<a id="sym-798994"></a>

## ADisplayClusterLightCardActor::MakeFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 641 · function

```
void ADisplayClusterLightCardActor::MakeFlushToWall()
```

AST · строки 641–647

```
643 Если (ADisplayClusterRootActor* RootActor = GetRootActorOwner())
645   Вызывает RootActor->MakeStageActorFlushToWall(this)
```

<a id="sym-798995"></a>

## ADisplayClusterLightCardActor::SetIsLightCardFlag

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 649 · function

```
void ADisplayClusterLightCardActor::SetIsLightCardFlag(bool bNewFlagValue)
```

Выполняет присваивание bIsLightCardFlag из bNewFlagValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 649–652

```
651 Записывает в bIsLightCardFlag значение bNewFlagValue
```

<a id="sym-798996"></a>

## ADisplayClusterLightCardActor::SetIsUVActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 654 · function

```
void ADisplayClusterLightCardActor::SetIsUVActor(bool bNewUVValue)
```

Выполняет присваивание bIsUVLightCard из bNewUVValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 654–657

```
656 Записывает в bIsUVLightCard значение bNewUVValue
```

<a id="sym-798997"></a>

## ADisplayClusterLightCardActor::ShowLightCardLabel

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 659 · function

```
void ADisplayClusterLightCardActor::ShowLightCardLabel(const FDisplayClusterLabelConfiguration & InLabelConfiguration)
```

AST · строки 659–672

```
661 Если (IsUVActor())
664   Завершает вызов без значения
667 Ветка препроцессора — #if WITH_EDITOR
668   Вызывает LabelComponent->Modify(false)
669   Вызывает LightCardComponent->Modify(false)
671 Вызывает LabelComponent->SetLabelConfiguration(InLabelConfiguration)
```

<a id="sym-798998"></a>

## ADisplayClusterLightCardActor::ShowLightCardLabel

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 674 · function

```
void ADisplayClusterLightCardActor::ShowLightCardLabel(bool bValue,float ScaleValue,ADisplayClusterRootActor * InRootActor)
```

AST · строки 674–684

```
676 Объявляет — FDisplayClusterLabelConfiguration LabelConfiguration;
678 Записывает в LabelConfiguration.bVisible значение bValue
679 Записывает в LabelConfiguration.Scale значение ScaleValue
680 Записывает в LabelConfiguration.RootActor значение InRootActor
681 Записывает в LabelConfiguration.LabelFlags значение LabelComponent->GetLabelFlags()
683 Вызывает ShowLightCardLabel(MoveTemp(LabelConfiguration))
```

<a id="sym-798999"></a>

## ADisplayClusterLightCardActor::SetWeakRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 686 · function

```
void ADisplayClusterLightCardActor::SetWeakRootActorOwner(ADisplayClusterRootActor * InRootActor)
```

AST · строки 686–730

```
692 Объявляет — const bool bCanSetWeakActorPtr = !StageActorComponent || !StageActorComponent->GetRootActor().IsValid() || InRootActor == StageActorComponent->GetRootActor().Get() || InRootActor == nullptr;
694 Если (!bCanSetWeakActorPtr && !HasAnyFlags(RF_Transient))
696   Ветка препроцессора — #if WITH_EDITOR
697     Вызывает check(InRootActor && StageActorComponent && StageActorComponent->GetRootActor().IsValid())
698     Объявляет — const FText CurrentClassName = GetClass()->GetDisplayNameText();
699     Объявляет — const FText CurrentActorName = FText::FromString(GetActorLabel());
700     Объявляет — const FText CurrentRootActorName = FText::FromString(StageActorComponent->GetRootActor()->GetActorLabel());
701     Объявляет — const FText NewRootActorName = FText::FromString(InRootActor->GetActorLabel());
702     Объявляет — const FText ErrorMessage = FText::Format(NSLOCTEXT("DisplayClusterLightCard", "InvalidRootActorOwner", "The {0} '{1}' belongs to '{2}' but appears in the content for '{3}'. Remove it from the content and only use the {0}'s nDisplay Root Actor property."), CurrentClassName, CurrentActorName, CurrentRootActorName, NewRootActorName);
707     Если (!bHadRootActorMismatch && GIsEditor && FSlateApplication::IsInitialized())
709       Объявляет — FNotificationInfo Info(ErrorMessage);
710       Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Error"))
711       Записывает в Info.bFireAndForget значение true
712       Записывает в Info.bUseSuccessFailIcons значение false
713       Записывает в Info.ExpireDuration значение 10.0f
715       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
716       Вызывает UE_LOGF(LogDisplayClusterGame, Error, "%ls", *ErrorMessage.ToString())
718       Записывает в bHadRootActorMismatch значение true
720     Иначе
722       Вызывает UE_LOGF(LogDisplayClusterGame, Verbose, "%ls", *ErrorMessage.ToString())
726 Иначе
728   Записывает в WeakRootActorOwner значение InRootActor
```

<a id="sym-799000"></a>

## ADisplayClusterLightCardActor::SetRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 732 · function

```
void ADisplayClusterLightCardActor::SetRootActorOwner(ADisplayClusterRootActor * InRootActor)
```

AST · строки 732–738

```
734 Если (StageActorComponent)
736   Вызывает StageActorComponent->SetRootActor(InRootActor)
```

