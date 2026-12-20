# Записи 836001–837000

[По модулям](README.md) · [Предыдущий том](symbols-0836.md) · [Следующий том](symbols-0838.md)

<a id="sym-836001"></a>

## FAvaPlaybackClient::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 604 · function

```
EAvaBroadcastOutputState FAvaPlaybackClient::GetMediaOutputState(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

AST · строки 604–622

```
607 Если (const FBroadcastChannelInfo* ChannelInfo = GetChannelInfo(InServerName, InChannelName))
609   Если (const FAvaBroadcastOutputStatus* MediaOutputStatus = ChannelInfo->MediaOutputStatuses.Find(InOutputGuid))
611     Возвращает MediaOutputStatus->MediaOutputState
613   Иначе
616     Возвращает EAvaBroadcastOutputState::Idle
621 Возвращает EAvaBroadcastOutputState::Offline
```

<a id="sym-836002"></a>

## FAvaPlaybackClient::HasAnyServerOnlineForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 625 · function

```
bool FAvaPlaybackClient::HasAnyServerOnlineForChannel(const FName & InChannelName) const
```

AST · строки 625–664

```
627 Если (InChannelName.IsNone())
629   Возвращает false
632 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannelName);
633 Если (!Channel.IsValidChannel())
635   Возвращает false
638 Объявляет — const TArray<UMediaOutput*>& RemoteOutputs = Channel.GetRemoteMediaOutputs();
640 Перебор — for (const UMediaOutput* RemoteOutput : RemoteOutputs)
642   Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel.GetMediaOutputInfo(RemoteOutput);
643   Если (OutputInfo.IsValid())
645     Если (Servers.Contains(OutputInfo.ServerName))
647       Возвращает true
650   Иначе
652     Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "MediaOutputInfo invalid for channel \"%ls\".", *InChannelName.ToString())
655     Объявляет — const FString ServerName = GetServerNameForMediaOutputFallback(RemoteOutput);
656     Если (!ServerName.IsEmpty())
658       Возвращает true
663 Возвращает false
```

<a id="sym-836003"></a>

## FAvaPlaybackClient::GetOnlineServersForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 666 · function

```
TArray<FString> FAvaPlaybackClient::GetOnlineServersForChannel(const FName & InChannelName) const
```

Возвращает результат GetServerNamesForChannel с аргументами InChannelName, /*bInOnlineOnly*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает GetServerNamesForChannel(InChannelName, /*bInOnlineOnly*/ true)
```

<a id="sym-836004"></a>

## FAvaPlaybackClient::GetRemotePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 671 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::GetRemotePlaybackStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

AST · строки 671–698

```
674 Объявляет — TOptional<EAvaPlaybackStatus> PlaybackStatus;
676 Если (!InServerName.IsEmpty())
678   Записывает в PlaybackStatus значение GetPlaybackStatusForServer(InServerName, InChannelName, InInstanceId, InAssetPath)
680 Иначе
683   Объявляет — TArray<FString> ServerNames = GetServerNamesForChannel(FName(InChannelName));
687   Перебор — for (const FString& ServerName : ServerNames)
689     Записывает в PlaybackStatus значение GetPlaybackStatusForServer(ServerName, InChannelName, InInstanceId, InAssetPath)
690     Если (PlaybackStatus.IsSet())
692       Выходит из ближайшего цикла или switch — break;
697 Возвращает PlaybackStatus
```

<a id="sym-836005"></a>

## FAvaPlaybackClient::GetRemotePlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 700 · function

```
const FString * FAvaPlaybackClient::GetRemotePlaybackUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

AST · строки 700–722

```
703 Если (!InServerName.IsEmpty())
705   Возвращает GetPlaybackUserDataForServer(InServerName, InChannelName, InInstanceId, InAssetPath)
709 Объявляет — TArray<FString> ServerNames = GetServerNamesForChannel(FName(InChannelName));
713 Перебор — for (const FString& ServerName : ServerNames)
715   Если (const FString* FoundUserData = GetPlaybackUserDataForServer(ServerName, InChannelName, InInstanceId, InAssetPath))
717     Возвращает FoundUserData
721 Возвращает nullptr
```

<a id="sym-836006"></a>

## FAvaPlaybackClient::GetRemotePlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 724 · function

```
TOptional<EAvaPlaybackAssetStatus> FAvaPlaybackClient::GetRemotePlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InServerName) const
```

AST · строки 724–732

```
727 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
729   Возвращает ServerInfo->GetPlaybackAssetStatus(InAssetPath)
731 Возвращает TOptional<EAvaPlaybackAssetStatus>()
```

<a id="sym-836007"></a>

## FAvaPlaybackClient::GetPlaybackStatusForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 734 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::GetPlaybackStatusForServer(const FString & InServerName,const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 734–742

```
737 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
739   Возвращает ServerInfo->GetInstanceStatus(InChannelName, InInstanceId, InAssetPath)
741 Возвращает TOptional<EAvaPlaybackStatus>()
```

<a id="sym-836008"></a>

## FAvaPlaybackClient::GetPlaybackUserDataForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 744 · function

```
const FString * FAvaPlaybackClient::GetPlaybackUserDataForServer(const FString & InServerName,const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 744–752

```
747 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
749   Возвращает ServerInfo->GetInstanceUserData(InChannelName, InInstanceId, InAssetPath)
751 Возвращает nullptr
```

<a id="sym-836009"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatusForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 754 · function

```
void FAvaPlaybackClient::RequestPlaybackAssetStatusForServer(const FSoftObjectPath & InAssetPath,const FString & InServerName,bool bInForceRefresh)
```

AST · строки 754–787

```
756 Объявляет — FServerInfo* ServerInfo = GetServerInfo(InServerName);
757 Если (!ServerInfo)
759   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Specified server \"%ls\" not found for Playback Asset Status Request.", *InServerName)
760   Завершает вызов без значения
765 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
766 Если (const FPendingPlaybackAssetStatusRequest* PendingRequest = ServerInfo->PendingPlaybackAssetStatusRequests.Find(InAssetPath))
769   Если (CurrentTime < PendingRequest->ExpirationTime)
772     Если (PendingRequest->bForceRefresh >= bInForceRefresh)
774       Завершает вызов без значения
780 Объявляет — const FDateTime ExpirationTime = CurrentTime + FTimespan::FromSeconds(UAvaMediaSettings::Get().ClientPendingStatusRequestTimeout);
781 Вызывает ServerInfo->PendingPlaybackAssetStatusRequests.Add(InAssetPath, {ExpirationTime, bInForceRefresh} )
783 Объявляет — FAvaPlaybackAssetStatusRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackAssetStatusRequest>();
784 Записывает в Request->AssetPath значение InAssetPath
785 Записывает в Request->bForceRefresh значение bInForceRefresh
786 Вызывает SendRequest(Request, ServerInfo->Address)
```

<a id="sym-836010"></a>

## FAvaPlaybackClient::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 789 · function

```
void FAvaPlaybackClient::Tick()
```

AST · строки 789–802

```
791 Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& Server : Servers)
793   Если (!Server.Value->PendingPlaybackCommands.IsEmpty())
796     Объявляет — FAvaPlaybackRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackRequest>();
797     Записывает в Request->Commands значение MoveTemp(Server.Value->PendingPlaybackCommands)
798     Вызывает Server.Value->PendingPlaybackCommands.Reset()
799     Вызывает SendRequest(Request, Server.Value->Address)
```

<a id="sym-836011"></a>

## FAvaPlaybackClient::HandlePingTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 804 · function

```
bool FAvaPlaybackClient::HandlePingTicker(float InDeltaTime)
```

AST · строки 804–810

```
806 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
807 Вызывает PublishPlaybackPing(CurrentTime, true)
808 Вызывает RemoveDeadServers(CurrentTime)
809 Возвращает true
```

<a id="sym-836012"></a>

## FAvaPlaybackClient::HandlePlaybackPongMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 812 · function

```
void FAvaPlaybackClient::HandlePlaybackPongMessage(const FAvaPlaybackPong & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 812–848

```
819 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
820 Вызывает ServerInfo.ResetPingTimeout()
823 Объявляет — const bool bIsNewServer = ServerInfo.ProcessId == 0 ? true : false;
825 Если (!bIsNewServer && ServerInfo.ProcessId != InMessage.ProcessId)
827   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Received server \"%ls\" process Id has changed from %d to %d.", *InMessage.ServerName, ServerInfo.ProcessId, InMessage.ProcessId)
831 Записывает в ServerInfo.ProcessId значение InMessage.ProcessId
832 Записывает в ServerInfo.ProjectContentPath значение InMessage.ProjectContentPath
836 Если (InMessage.bRequestClientInfo && !bIsNewServer)
838   Вызывает SendClientInfo(InContext->GetSender())
843 Если (bIsNewServer)
845   Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
846   Вызывает GetOnConnectionEvent().Broadcast(*this, {InMessage.ServerName, EConnectionEvent::ServerConnected})
```

<a id="sym-836013"></a>

## FAvaPlaybackClient::HandlePlaybackLogMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 850 · function

```
void FAvaPlaybackClient::HandlePlaybackLogMessage(const FAvaPlaybackLog & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 850–860

```
852 Если (GLog && InMessage.Verbosity != 0)
855   Объявляет — const FString FormattedText = InMessage.ServerName + TEXT(" >> ") + InMessage.Text;
858   Вызывает GLog->Serialize(*FormattedText, static_cast<ELogVerbosity::Type>(InMessage.Verbosity), InMessage.Category, InMessage.Time)
```

<a id="sym-836014"></a>

## FAvaPlaybackClient::HandleUpdateServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 862 · function

```
void FAvaPlaybackClient::HandleUpdateServerUserData(const FAvaPlaybackUpdateServerUserData & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 862–874

```
864 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
865 Вызывает ServerInfo.ResetPingTimeout()
866 Записывает в ServerInfo.UserDataEntries значение InMessage.UserDataEntries
869 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Received new user data for server \"%ls\".", *InMessage.ServerName)
870 Перебор — for (const TPair<FString, FString>& UserData : ServerInfo.UserDataEntries)
872   Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
```

<a id="sym-836015"></a>

## FAvaPlaybackClient::HandleStatStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 876 · function

```
void FAvaPlaybackClient::HandleStatStatus(const FAvaPlaybackStatStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 876–886

```
880 Если (InMessage.bClientStateReliable == false && InMessage.bCommandSucceeded)
882   Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Received reliable enabled runtime stats from server \"%ls\".", *InMessage.ServerName)
884   Вызывает IAvaModule::Get().OverwriteEnabledRuntimeStats(InMessage.EnabledRuntimeStats)
```

<a id="sym-836016"></a>

## FAvaPlaybackClient::HandleDeviceProviderDataListMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 888 · function

```
void FAvaPlaybackClient::HandleDeviceProviderDataListMessage(const FAvaBroadcastDeviceProviderDataList & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 888–938

```
891 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Received Device Provider Data for server \"%ls\".", *InMessage.ServerName)
893 Объявляет — IAvaBroadcastDeviceProviderProxyManager& Manager = ParentModule->GetDeviceProviderProxyManager();
894 Вызывает Manager.Install(InMessage.ServerName, InMessage)
897 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
898 Записывает в ServerInfo.bDeviceProviderInstalled значение true
902 Объявляет — bool bAllDeviceProvidersInstalled = true;
904 Вызывает ForAllServers([&bAllDeviceProvidersInstalled](const FServerInfo& InServerInfo) { if (InServerInfo.bDeviceProviderInstalled == false) { UE_LOGF(LogAvaPlaybackClient, Verbose, "Device Provider Data for server \"%ls\" hasn't been received yet.", *InServerInfo.ServerName); bAllDeviceProvidersInstalled = false; } })
915 Если (bAllDeviceProvidersInstalled)
917   Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "All Device Providers Proxies are installed. Requesting broadcast status update...")
925   Вызывает ForAllServers([this](const FServerInfo& InServerInfo) { UE_LOGF(LogAvaPlaybackClient, Verbose, "Requesting full broadcast status update for server \"%ls\".", *InServerInfo.ServerName); // Also request broadcast channels status to update state of local channels if required. FAvaBroadcastStatusRequest* StatusRequest = FMessageEndpoint::MakeMessage< FAvaBroadcastStatusRequest>(); StatusRequest->bIncludeMediaOutputData = true; // We will want to ensure our local config is the same as the servers. SendRequest(StatusRequest, InServerInfo.Address); })
```

<a id="sym-836017"></a>

## FAvaPlaybackClient::HandleDeviceProviderDataListMessage::__anon5ea2dcc60202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 905 · function

```
FAvaPlaybackClient::HandleDeviceProviderDataListMessage::__anon5ea2dcc60202(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 905–912

```
904 Захват лямбды — [&bAllDeviceProvidersInstalled]
906 Если (InServerInfo.bDeviceProviderInstalled == false)
908   Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Device Provider Data for server \"%ls\" hasn't been received yet.", *InServerInfo.ServerName)
910   Записывает в bAllDeviceProvidersInstalled значение false
```

<a id="sym-836018"></a>

## FAvaPlaybackClient::HandleDeviceProviderDataListMessage::__anon5ea2dcc60302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 926 · function

```
FAvaPlaybackClient::HandleDeviceProviderDataListMessage::__anon5ea2dcc60302(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 926–936

```
925 Захват лямбды — [this]
927 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Requesting full broadcast status update for server \"%ls\".", *InServerInfo.ServerName)
930 Объявляет — FAvaBroadcastStatusRequest* StatusRequest = FMessageEndpoint::MakeMessage< FAvaBroadcastStatusRequest>();
932 Записывает в StatusRequest->bIncludeMediaOutputData значение true
935 Вызывает SendRequest(StatusRequest, InServerInfo.Address)
```

<a id="sym-836019"></a>

## FAvaPlaybackClient::HandleBroadcastStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 940 · function

```
void FAvaPlaybackClient::HandleBroadcastStatusMessage(const FAvaBroadcastStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 940–1069

```
943 Объявляет — using namespace UE::AvaPlayback::Utils;
944 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Received broadcast update from server \"%ls\" for channel \"%ls\": Status: \"%ls\".", *InMessage.ServerName, *InMessage.ChannelName, *StaticEnumToString(InMessage.ChannelState))
950 Перебор — for (const TPair<FGuid, FAvaBroadcastOutputStatus>& OutputStatus : InMessage.MediaOutputStatuses)
952   Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Playback Server: \"%ls\" Channel: \"%ls\" OutputId \"%ls\" Status: \"%ls\" Severity: \"%ls\".", *InMessage.ServerName, *InMessage.ChannelName, *OutputStatus.Key.ToString(), *StaticEnumToString(OutputStatus.Value.MediaOutputState), *StaticEnumToString(OutputStatus.Value.MediaIssueSeverity))
958   Перебор — for (const FString& Message : OutputStatus.Value.MediaIssueMessages)
960     Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "Output Issue Message: \"%ls\".", *Message)
964 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
965 Вызывает ServerInfo.ResetPingTimeout()
967 Объявляет — const FString CurrentProfileName = UAvaBroadcast::Get().GetCurrentProfileName().ToString();
972 Объявляет — FBroadcastChannelInfo& ChannelInfo = ServerInfo.GetOrCreateBroadcastChannelInfo(InMessage.ChannelName);
973 Записывает в ChannelInfo.ChannelState значение InMessage.ChannelState
974 Записывает в ChannelInfo.ChannelIssueSeverity значение InMessage.ChannelIssueSeverity
975 Записывает в ChannelInfo.MediaOutputStatuses значение InMessage.MediaOutputStatuses
979 Объявляет — const FName ChannelName = *InMessage.ChannelName;
980 Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(ChannelName);
981 Если (Channel.IsValidChannel())
990   Объявляет — bool bServerIsMissingOutputs = false;
991   Объявляет — int32 NumOutputsForThisServer = 0;
992   Объявляет — TArray<UMediaOutput*> RemoteOutputs = Channel.GetRemoteMediaOutputs();
993   Перебор — for (const UMediaOutput* RemoteOutput : RemoteOutputs)
995     Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel.GetMediaOutputInfo(RemoteOutput);
996     Если (OutputInfo.IsValid() && OutputInfo.ServerName == InMessage.ServerName)
998       Операция — ++NumOutputsForThisServer
999       Если (!InMessage.MediaOutputStatuses.Contains(OutputInfo.Guid))
1001         Записывает в bServerIsMissingOutputs значение true
1003       Иначе
1003         Если (InMessage.bIncludeMediaOutputData)
1011   Если ((InMessage.bIncludeMediaOutputData && NumOutputsForThisServer > 0 && InMessage.MediaOutputs.Num() == 0) || bServerIsMissingOutputs)
1014     Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Playback Server: \"%ls\" Channel: \"%ls\" is missing outputs. Requesting configuration update.", *InMessage.ServerName, *InMessage.ChannelName)
1018     Вызывает RequestBroadcast(CurrentProfileName, ChannelName, RemoteOutputs, EAvaBroadcastAction::UpdateConfig, InMessage.ServerName)
1023   Вызывает Channel.RefreshState()
1027   Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().Broadcast(Channel, EAvaBroadcastChannelChange::State)
1029 Иначе
1031   Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "Received broadcast update from server \"%ls\" for locally invalid channel \"%ls\".", *InMessage.ServerName, *InMessage.ChannelName)
1036   Вызывает RequestBroadcast(CurrentProfileName, ChannelName, {}, EAvaBroadcastAction::DeleteChannel, InMessage.ServerName)
1041 Если (InMessage.ChannelIndex == InMessage.NumChannels - 1)
1045   Объявляет — const TArray<FAvaBroadcastOutputChannel*>& Channels = UAvaBroadcast::Get().GetCurrentProfile().GetChannels();
1046   Перебор — for (const FAvaBroadcastOutputChannel* Channel : Channels)
1048     Объявляет — bool bHasOutputsForThisServer = false;
1049     Объявляет — TArray<UMediaOutput*> RemoteOutputs = Channel->GetRemoteMediaOutputs();
1050     Перебор — for (const UMediaOutput* RemoteOutput : RemoteOutputs)
1052       Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel->GetMediaOutputInfo(RemoteOutput);
1053       Если (OutputInfo.IsValid() && OutputInfo.ServerName == InMessage.ServerName)
1055         Записывает в bHasOutputsForThisServer значение true
1056         Выходит из ближайшего цикла или switch — break;
1059     Если (bHasOutputsForThisServer)
1061       Если (ServerInfo.GetBroadcastChannelInfo(Channel->GetChannelName().ToString()) == nullptr)
1064         Вызывает RequestBroadcast(CurrentProfileName, Channel->GetChannelName(), RemoteOutputs, EAvaBroadcastAction::UpdateConfig, InMessage.ServerName)
```

<a id="sym-836020"></a>

## FAvaPlaybackClient::HandlePlaybackAssetStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1071 · function

```
void FAvaPlaybackClient::HandlePlaybackAssetStatusMessage(const FAvaPlaybackAssetStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1071–1150

```
1074 Объявляет — using namespace UE::AvaPlayback::Utils;
1075 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
1077 Если (!InMessage.AssetPath.IsValid())
1079   Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "%ls Received Remote Playback Asset \"%ls\" from \"%ls\" Status: %ls. Invalid asset path, can't update status.", *GetBriefFrameInfo(), *InMessage.AssetPath.GetAssetName(), *InMessage.ServerName, *StaticEnumToString(InMessage.Status))
1082   Завершает вызов без значения
1085 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
1086 Вызывает ServerInfo.ResetPingTimeout()
1087 Вызывает ServerInfo.SetPlaybackAssetStatus(InMessage.AssetPath, InMessage.Status)
1090 Вызывает ServerInfo.PendingPlaybackAssetStatusRequests.Remove(InMessage.AssetPath)
1092 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "%ls Received Remote Playback Asset \"%ls\" from \"%ls\" Status Changed: %ls.", *GetBriefFrameInfo(), *InMessage.AssetPath.GetAssetName(), *InMessage.ServerName, *StaticEnumToString(InMessage.Status))
1096 Вызывает GetOnPlaybackAssetStatusChanged().Broadcast(*this,{InMessage.AssetPath, InMessage.ServerName, InMessage.Status})
1101 Объявляет — using namespace UE::AvaPlaybackClient::Private;
1102 Объявляет — const bool bAssetIsMissing = IsAssetMissing(InMessage.Status);
1103 Объявляет — const bool bAssetIsAvailable = IsAssetAvailable(InMessage.Status);
1105 Перебор — for (const TPair<FString, TUniquePtr<FPlaybackChannelInfo>>& ChannelInfo : ServerInfo.PlaybackChannelInfosByName)
1107   Вызывает check(ChannelInfo.Value.IsValid())
1108   Если (FPlaybackAssetInfo* AssetInfo = ChannelInfo.Value->GetAssetInfo(InMessage.AssetPath))
1110     Объявляет — auto SetPlaybackInstanceStatus = [this, AssetInfo, &InMessage, &ChannelInfo](const FGuid& InInstanceId, EAvaPlaybackStatus InNewStatus) { const TOptional<EAvaPlaybackStatus> PreviousStatusOpt = AssetInfo->GetInstanceStatus(InInstanceId); const EAvaPlaybackStatus PreviousStatus = PreviousStatusOpt.IsSet() ? PreviousStatusOpt.GetValue() : EAvaPlaybackStatus::Unknown; AssetInfo->SetInstanceStatus(InInstanceId, InNewStatus); UE_LOGF(LogAvaPlaybackClient, Verbose, "%ls Triggered Remote Playback \"%ls\" (id:%ls) for \"%ls\" (%ls) Status Changed: %ls -> %ls because of asset status change.", *GetBriefFrameInfo(), *InMessage.AssetPath.GetAssetName(), *InInstanceId.ToString(), *InMessage.ServerName, *ChannelInfo.Key, *StaticEnumToString(PreviousStatus), *StaticEnumToString(InNewStatus)); const FPlaybackStatusChangedArgs Args = { InInstanceId, InMessage.AssetPath, ChannelInfo.Key, InMessage.ServerName, PreviousStatus, InNewStatus }; GetOnPlaybackStatusChanged().Broadcast(*this, Args); };
1135     Перебор — for (TPair<FGuid, FPlaybackInstanceInfo>& InstanceInfo : AssetInfo->InstanceByIds)
1138       Если (InstanceInfo.Value.Status == EAvaPlaybackStatus::Available && bAssetIsMissing)
1140         Вызывает SetPlaybackInstanceStatus(InstanceInfo.Key, EAvaPlaybackStatus::Missing)
1143       Иначе
1143         Если (InstanceInfo.Value.Status == EAvaPlaybackStatus::Missing && bAssetIsAvailable)
1145           Вызывает SetPlaybackInstanceStatus(InstanceInfo.Key, EAvaPlaybackStatus::Available)
```

<a id="sym-836021"></a>

## FAvaPlaybackClient::HandlePlaybackAssetStatusMessage::__anon5ea2dcc60402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1111 · function

```
FAvaPlaybackClient::HandlePlaybackAssetStatusMessage::__anon5ea2dcc60402(const FGuid& InInstanceId, EAvaPlaybackStatus InNewStatus)
```

Лямбда AST · строки 1111–1133

```
1110 Захват лямбды — [this, AssetInfo, &InMessage, &ChannelInfo]
1112 Объявляет — const TOptional<EAvaPlaybackStatus> PreviousStatusOpt = AssetInfo->GetInstanceStatus(InInstanceId);
1113 Объявляет — const EAvaPlaybackStatus PreviousStatus = PreviousStatusOpt.IsSet() ? PreviousStatusOpt.GetValue() : EAvaPlaybackStatus::Unknown;
1115 Вызывает AssetInfo->SetInstanceStatus(InInstanceId, InNewStatus)
1117 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "%ls Triggered Remote Playback \"%ls\" (id:%ls) for \"%ls\" (%ls) Status Changed: %ls -> %ls because of asset status change.", *GetBriefFrameInfo(), *InMessage.AssetPath.GetAssetName(), *InInstanceId.ToString(), *InMessage.ServerName, *ChannelInfo.Key, *StaticEnumToString(PreviousStatus), *StaticEnumToString(InNewStatus))
1123 Объявляет — const FPlaybackStatusChangedArgs Args = { InInstanceId, InMessage.AssetPath, ChannelInfo.Key, InMessage.ServerName, PreviousStatus, InNewStatus };
1132 Вызывает GetOnPlaybackStatusChanged().Broadcast(*this, Args)
```

<a id="sym-836022"></a>

## FAvaPlaybackClient::HandlePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1152 · function

```
void FAvaPlaybackClient::HandlePlaybackStatus(FServerInfo & InServerInfo,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackStatus InStatus,const FString & InUserData,bool bInValidUserData)
```

AST · строки 1152–1212

```
1156 Объявляет — using namespace UE::AvaPlayback::Utils;
1158 Если (!InAssetPath.IsValid())
1160   Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "%ls Received Remote Playback \"%ls\" (id:%ls) from \"%ls\" (%ls) Status: %ls. Invalid asset path, can't update status.", *GetBriefFrameInfo(), *InAssetPath.GetAssetName(), *InInstanceId.ToString(), *InServerInfo.ServerName, *InChannelName, *StaticEnumToString(InStatus))
1163   Завершает вызов без значения
1166 Объявляет — TOptional<EAvaPlaybackStatus> PrevPlaybackStatus = InServerInfo.GetInstanceStatus(InChannelName, InInstanceId, InAssetPath);
1167 Если (!PrevPlaybackStatus.IsSet())
1169   Записывает в PrevPlaybackStatus значение EAvaPlaybackStatus::Unknown
1172 Если (InStatus == EAvaPlaybackStatus::Available && InInstanceId.IsValid())
1176   Вызывает InServerInfo.RemoveInstanceInfo(InChannelName, InInstanceId, InAssetPath)
1178 Иначе
1180   Вызывает InServerInfo.SetInstanceStatus(InChannelName, InInstanceId, InAssetPath, InStatus)
1182   Если (bInValidUserData)
1184     Вызывает InServerInfo.SetInstanceUserData(InChannelName, InInstanceId, InAssetPath, InUserData)
1186     Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "%ls Received Remote Playback \"%ls\" (id:%ls) from \"%ls\" (%ls) User Data: %ls.", *GetBriefFrameInfo(), *InAssetPath.GetAssetName(), *InInstanceId.ToString(), *InServerInfo.ServerName, *InChannelName, *InUserData)
1193 Вызывает PendingPlaybackStatusRequests.Remove(GetPlaybackStatusRequestKey(InInstanceId, InAssetPath, InChannelName))
1195 Вызывает UE_LOGF(LogAvaPlaybackClient, Verbose, "%ls Received Remote Playback \"%ls\" (id:%ls) from \"%ls\" (%ls) Status Change: %ls -> %ls.", *GetBriefFrameInfo(), *InAssetPath.GetAssetName(), *InInstanceId.ToString(), *InServerInfo.ServerName, *InChannelName, *StaticEnumToString(PrevPlaybackStatus.GetValue()), *StaticEnumToString(InStatus))
1201 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
1202 Объявляет — const FPlaybackStatusChangedArgs Args = { InInstanceId, InAssetPath, InChannelName, InServerInfo.ServerName, PrevPlaybackStatus.GetValue(), InStatus };
1211 Вызывает GetOnPlaybackStatusChanged().Broadcast(*this, Args)
```

<a id="sym-836023"></a>

## FAvaPlaybackClient::HandlePlaybackStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1214 · function

```
void FAvaPlaybackClient::HandlePlaybackStatusMessage(const FAvaPlaybackStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1214–1221

```
1217 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
1218 Вызывает ServerInfo.ResetPingTimeout()
1220 Вызывает HandlePlaybackStatus(ServerInfo, InMessage.InstanceId, InMessage.AssetPath, InMessage.ChannelName, InMessage.Status, InMessage.UserData, InMessage.bValidUserData)
```

<a id="sym-836024"></a>

## FAvaPlaybackClient::HandlePlaybackStatusesMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1223 · function

```
void FAvaPlaybackClient::HandlePlaybackStatusesMessage(const FAvaPlaybackStatuses & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1223–1237

```
1226 Объявляет — FServerInfo& ServerInfo = GetOrCreateServerInfo(InMessage.ServerName, InContext->GetSender());
1227 Вызывает ServerInfo.ResetPingTimeout()
1229 Объявляет — const int32 NumStatuses = FMath::Max(InMessage.AssetPaths.Num(), InMessage.InstanceIds.Num());
1230 Цикл — for (int32 StatusIndex = 0; StatusIndex < NumStatuses; StatusIndex++)
1232   Объявляет — const FSoftObjectPath AssetPath = InMessage.AssetPaths.IsValidIndex(StatusIndex) ? InMessage.AssetPaths[StatusIndex] : FSoftObjectPath();
1233   Объявляет — const FGuid InstanceId = InMessage.InstanceIds.IsValidIndex(StatusIndex) ? InMessage.InstanceIds[StatusIndex] : FGuid();
1235   Вызывает HandlePlaybackStatus(ServerInfo, InstanceId, AssetPath, InMessage.ChannelName, InMessage.Status)
```

<a id="sym-836025"></a>

## FAvaPlaybackClient::HandlePlaybackSequenceEventMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1239 · function

```
void FAvaPlaybackClient::HandlePlaybackSequenceEventMessage(const FAvaPlaybackSequenceEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1239–1253

```
1241 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
1242 Объявляет — const FPlaybackSequenceEventArgs Args = { InMessage.InstanceId, InMessage.AssetPath, InMessage.ChannelName, InMessage.ServerName, InMessage.SequenceLabel, InMessage.EventType, InMessage.FrameNumber };
1252 Вызывает GetOnPlaybackSequenceEvent().Broadcast(*this, Args)
```

<a id="sym-836026"></a>

## FAvaPlaybackClient::HandlePlaybackTransitionEventMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1255 · function

```
void FAvaPlaybackClient::HandlePlaybackTransitionEventMessage(const FAvaPlaybackTransitionEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1255–1268

```
1257 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
1258 Объявляет — const FPlaybackTransitionEventArgs Args = { InMessage.TransitionId, InMessage.Entry.InstanceId, InMessage.ChannelName, InMessage.ServerName, InMessage.Entry.GetEventFlags(), InMessage.FrameNumber };
1267 Вызывает GetOnPlaybackTransitionEvent().Broadcast(*this, Args)
```

<a id="sym-836027"></a>

## FAvaPlaybackClient::HandlePlaybackTransitionEventMultiMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1270 · function

```
void FAvaPlaybackClient::HandlePlaybackTransitionEventMultiMessage(const FAvaPlaybackTransitionEventMulti & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1270–1286

```
1272 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
1273 Перебор — for (const FAvaPlaybackTransitionEventEntry& Entry : InMessage.Entries)
1275   Объявляет — const FPlaybackTransitionEventArgs Args = { InMessage.TransitionId, Entry.InstanceId, InMessage.ChannelName, InMessage.ServerName, Entry.GetEventFlags(), InMessage.FrameNumber };
1284   Вызывает GetOnPlaybackTransitionEvent().Broadcast(*this, Args)
```

<a id="sym-836028"></a>

## FAvaPlaybackClient::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1288 · function

```
void FAvaPlaybackClient::RegisterCommands()
```

AST · строки 1288–1331

```
1290 Если (ConsoleCommands.Num() != 0)
1292   Завершает вызов без значения
1295 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.PingServers"), TEXT("Requests servers to give their information."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::PingServersCommand), ECVF_Default ))
1301 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.RefreshAssetStatus"), TEXT("Request a refresh of the asset status."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::RequestPlaybackAssetStatusCommand), ECVF_Default ))
1307 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.PlaybackRequest"), TEXT("Request Connected Servers to execute a playback request."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::RequestPlaybackCommand), ECVF_Default ))
1313 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.BroadcastRequest"), TEXT("Request Connected Servers to execute a broadcast request."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::RequestBroadcastCommand), ECVF_Default ))
1319 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.SetUserData"), TEXT("Set Replicated User Data Entry (Key, Value)."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::SetUserDataCommand), ECVF_Default ))
1325 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.Status"), TEXT("Display current status of all server info."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackClient::ShowStatusCommand), ECVF_Default ))
```

<a id="sym-836029"></a>

## UE::AvaPlaybackClient::Private::GetCommaSeparatedList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1335 · function

```
FString UE::AvaPlaybackClient::Private::GetCommaSeparatedList(const UEnum * InEnum)
```

AST · строки 1335–1348

```
1337 Объявляет — FString List;
1338 Объявляет — const int32 NumEnums = InEnum->ContainsExistingMax() ? InEnum->NumEnums() - 1 : InEnum->NumEnums();
1339 Цикл — for (int32 EnumIndex = 0; EnumIndex < NumEnums; ++EnumIndex)
1341   Если (!List.IsEmpty())
1343     Обновляет List операцией += с TEXT(", ")
1345   Обновляет List операцией += с InEnum->GetNameStringByIndex(EnumIndex)
1347 Возвращает List
```

<a id="sym-836030"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1351 · function

```
void FAvaPlaybackClient::RequestPlaybackAssetStatusCommand(const TArray<FString> & InArgs)
```

AST · строки 1351–1402

```
1353 Объявляет — using namespace UE::AvaPlaybackClient::Private;
1354 Если (Servers.Num() == 0)
1356   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "No servers available. Do AvaMediaClient.PingServers.")
1357   Завершает вызов без значения
1360 Если (InArgs.Num() == 0)
1362   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Arguments: [AssetPath] [ChannelOrServer]. Ex: \"/Game/AvaPlayback.AvaPlayback Channel0\"")
1366 Объявляет — FString ChannelOrServerName;
1367 Объявляет — FSoftObjectPath AssetPath;
1369 Если (InArgs.Num() > 0)
1371   Записывает в AssetPath значение FSoftObjectPath(FTopLevelAssetPath(InArgs[0]))
1374 Если (InArgs.Num() > 1)
1376   Записывает в ChannelOrServerName значение InArgs[1]
1378 Иначе
1380   Записывает в ChannelOrServerName значение UAvaBroadcast::Get().GetChannelName(0).ToString()
1381   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "No Channel specified, using \"%ls\".", *ChannelOrServerName)
1384 Если (AssetPath.IsValid())
1386   Вызывает RequestPlaybackAssetStatus(AssetPath, ChannelOrServerName, true)
1388 Иначе
1391   Вызывает ForAllServers([&ChannelOrServerName, this](const FServerInfo& InServerInfo) { if (InServerInfo.ServerName == ChannelOrServerName || InServerInfo.BroadcastChannelInfosByName.Contains(ChannelOrServerName)) { for (const TPair<FSoftObjectPath, EAvaPlaybackAssetStatus>& AssetStatus : InServerInfo.PlaybackAssetStatuses) { RequestPlaybackAssetStatus(AssetStatus.Key, ChannelOrServerName, true); } } })
```

<a id="sym-836031"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatusCommand::__anon5ea2dcc60502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1392 · function

```
FAvaPlaybackClient::RequestPlaybackAssetStatusCommand::__anon5ea2dcc60502(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 1392–1400

```
1391 Захват лямбды — [&ChannelOrServerName, this]
1393 Если (InServerInfo.ServerName == ChannelOrServerName || InServerInfo.BroadcastChannelInfosByName.Contains(ChannelOrServerName))
1395   Перебор — for (const TPair<FSoftObjectPath, EAvaPlaybackAssetStatus>& AssetStatus : InServerInfo.PlaybackAssetStatuses)
1397     Вызывает RequestPlaybackAssetStatus(AssetStatus.Key, ChannelOrServerName, true)
```

<a id="sym-836032"></a>

## FAvaPlaybackClient::RequestPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1404 · function

```
void FAvaPlaybackClient::RequestPlaybackCommand(const TArray<FString> & InArgs)
```

AST · строки 1404–1453

```
1406 Объявляет — using namespace UE::AvaPlaybackClient::Private;
1407 Если (Servers.Num() == 0)
1409   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "No servers available. Do AvaMediaClient.PingServers.")
1410   Завершает вызов без значения
1413 Если (InArgs.Num() == 0)
1415   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Arguments: Action [Package] [AssetName]. Ex: \"Start /Game/AvaPlayback AvaPlayback\"")
1417   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Action: %ls", *GetCommaSeparatedList(StaticEnum<EAvaPlaybackAction>()))
1418   Завершает вызов без значения
1421 Объявляет — const int64 PlaybackActionValue = StaticEnum<EAvaPlaybackAction>()->GetValueByNameString(InArgs[0]);
1422 Если (PlaybackActionValue == INDEX_NONE)
1424   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Action: \"%ls\" is not valid. Possible actions: %ls", *InArgs[0], *GetCommaSeparatedList(StaticEnum<EAvaPlaybackAction>()))
1426   Завершает вызов без значения
1429 Объявляет — const EAvaPlaybackAction PlaybackAction = static_cast<EAvaPlaybackAction>(PlaybackActionValue);
1431 Если (InArgs.Num() >= 3)
1434   Объявляет — FString ConcatenatedCommands;
1435   Цикл — for (int32 Index = 3; Index < InArgs.Num(); ++Index)
1437     Обновляет ConcatenatedCommands операцией += с InArgs[Index] + TEXT(" ")
1440   Объявляет — FString ChannelName;
1441   Вызывает FParse::Value(*ConcatenatedCommands, TEXT("Channel="), ChannelName)
1443   Объявляет — FString InstanceId;
1444   Вызывает FParse::Value(*ConcatenatedCommands, TEXT("InstandId="), InstanceId)
1446   Объявляет — const FSoftObjectPath AssetPath(InArgs[1] + TEXT(".") + InArgs[2]);
1447   Вызывает RequestPlayback(FGuid(InstanceId), AssetPath, ChannelName, PlaybackAction)
1449 Иначе
1451   Вызывает RequestPlayback(FGuid(), FSoftObjectPath(), TEXT(""), PlaybackAction)
```

<a id="sym-836033"></a>

## FAvaPlaybackClient::RequestBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1455 · function

```
void FAvaPlaybackClient::RequestBroadcastCommand(const TArray<FString> & InArgs)
```

AST · строки 1455–1481

```
1457 Объявляет — using namespace UE::AvaPlaybackClient::Private;
1459 Если (Servers.Num() == 0)
1461   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "No servers available.")
1462   Завершает вызов без значения
1465 Если (InArgs.Num() == 0 || InArgs.Num() > 1)
1467   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Arguments: Action.  Possible actions: %ls", *GetCommaSeparatedList(StaticEnum<EAvaBroadcastAction>()))
1469   Завершает вызов без значения
1472 Объявляет — const int64 BroadcastActionValue = StaticEnum<EAvaBroadcastAction>()->GetValueByNameString(InArgs[0]);
1473 Если (BroadcastActionValue == INDEX_NONE)
1475   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Action: \"%ls\" is not valid. Possible actions: %ls", *InArgs[0], *GetCommaSeparatedList(StaticEnum<EAvaBroadcastAction>()))
1477   Завершает вызов без значения
1480 Вызывает RequestBroadcast(TEXT(""), FName(), TArray<UMediaOutput*>(), static_cast<EAvaBroadcastAction>(BroadcastActionValue))
```

<a id="sym-836034"></a>

## FAvaPlaybackClient::SetUserDataCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1483 · function

```
void FAvaPlaybackClient::SetUserDataCommand(const TArray<FString> & InArgs)
```

AST · строки 1483–1503

```
1485 Если (InArgs.Num() >= 2)
1487   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Setting User Data Key \"%ls\" to Value: \"%ls\".", *InArgs[0], *InArgs[1])
1488   Вызывает SetUserData(InArgs[0], InArgs[1])
1490 Иначе
1490   Если (InArgs.Num() == 1)
1493     Если (HasUserData(InArgs[0]))
1495       Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Removing User Data Key \"%ls\".", *InArgs[0])
1496       Вызывает RemoveUserData(InArgs[0])
1498     Иначе
1500       Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "User Data Key \"%ls\" not found.", *InArgs[0])
```

<a id="sym-836035"></a>

## FAvaPlaybackClient::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1505 · function

```
void FAvaPlaybackClient::ShowStatusCommand(const TArray<FString> & InArgs)
```

AST · строки 1505–1585

```
1507 Объявляет — using namespace UE::AvaPlayback::Utils;
1508 Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "Playback Client: \"%ls\"", *ComputerName)
1509 Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "- Endpoint Bus Address: \"%ls\"", MessageEndpoint.IsValid() ? *MessageEndpoint->GetAddress().ToString() : TEXT("Invalid"))
1510 Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "- ProcessId: %d", ProcessId)
1511 Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "- Content Path: \"%ls\"", *ProjectContentPath)
1513 Перебор — for (const TPair<FString, FString>& UserData : UserDataEntries)
1515   Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "- User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
1518 Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& Server : Servers)
1520   Вызывает check(Server.Value.IsValid())
1521   Объявляет — const FServerInfo& ServerInfo = *Server.Value;
1522   Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "Connected Server: \"%ls\"", *ServerInfo.ServerName)
1524   Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Endpoint Bus Address: \"%ls\"", *ServerInfo.Address.ToString())
1525   Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - ProcessId: %d", ServerInfo.ProcessId)
1526   Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Content Path: \"%ls\"", *ServerInfo.ProjectContentPath)
1528   Перебор — for (const TPair<FString, FString>& UserData : ServerInfo.UserDataEntries)
1530     Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
1532   Перебор — for (const TPair<FString, TUniquePtr<FBroadcastChannelInfo>>& ChannelInfo : ServerInfo.BroadcastChannelInfosByName)
1534     Вызывает check(ChannelInfo.Value.IsValid())
1535     Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Channel State: \"%ls\".", *ChannelInfo.Key, *StaticEnumToString(ChannelInfo.Value->ChannelState))
1538     Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Channel Issue Severity: \"%ls\".", *ChannelInfo.Key, *StaticEnumToString(ChannelInfo.Value->ChannelIssueSeverity))
1541     Перебор — for (const TPair<FGuid, FAvaBroadcastOutputStatus>& MediaOutputStatus : ChannelInfo.Value->MediaOutputStatuses)
1543       Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Media Output \"%ls\" State: \"%ls\".", *ChannelInfo.Key, *MediaOutputStatus.Key.ToString(), *StaticEnumToString(MediaOutputStatus.Value.MediaOutputState))
1546       Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Media Output \"%ls\" Issue Severity: \"%ls\".", *ChannelInfo.Key, *MediaOutputStatus.Key.ToString(), *StaticEnumToString(MediaOutputStatus.Value.MediaIssueSeverity))
1549       Перебор — for (const FString& MediaIssueMessage : MediaOutputStatus.Value.MediaIssueMessages)
1551         Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Media Output \"%ls\" Message: \"%ls\".", *ChannelInfo.Key, *MediaOutputStatus.Key.ToString(), *MediaIssueMessage)
1556   Перебор — for (const TPair<FString, TUniquePtr<FPlaybackChannelInfo>>& ChannelInfoEntry : ServerInfo.PlaybackChannelInfosByName)
1558     Вызывает check(ChannelInfoEntry.Value.IsValid())
1559     Объявляет — const FPlaybackChannelInfo& ChannelInfo = *ChannelInfoEntry.Value;
1560     Перебор — for (const TPair<FSoftObjectPath, TUniquePtr<FPlaybackAssetInfo>>& AssetInfo : ChannelInfo.AssetInfoByPaths)
1563       Перебор — for (const TPair<FGuid, FPlaybackInstanceInfo>& InstanceInfo : AssetInfo.Value->InstanceByIds)
1566         Объявляет — FString PrettyPrintUserData = InstanceInfo.Value.UserData.IsSet() ? FString::Printf(TEXT(" - UserData: %s"), *InstanceInfo.Value.UserData.GetValue()) : FString();
1569         Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Channel(\"%ls\") Playback \"%ls\"(instance \"%ls\") Status:\"%ls\"%ls.", *ChannelInfoEntry.Key, *AssetInfo.Key.ToString(), *InstanceInfo.Key.ToString(), *StaticEnumToString(InstanceInfo.Value.Status), *PrettyPrintUserData)
1578   Перебор — for (const TPair<FSoftObjectPath, EAvaPlaybackAssetStatus>& AssetStatus : ServerInfo.PlaybackAssetStatuses)
1580     Вызывает UE_LOGF(LogAvaPlaybackClient, Display, "   - Asset (\"%ls\") Status \"%ls\".", *AssetStatus.Key.ToString(), *StaticEnumToString(AssetStatus.Value))
```

<a id="sym-836036"></a>

## FAvaPlaybackClient::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1587 · function

```
void FAvaPlaybackClient::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

AST · строки 1587–1605

```
1589 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChange::CurrentProfile))
1593   Объявляет — FAvaBroadcastProfile& CurrentProfile = UAvaBroadcast::Get().GetCurrentProfile();
1594   Объявляет — const TArray<FAvaBroadcastOutputChannel*>& Channels = CurrentProfile.GetChannels();
1595   Перебор — for (const FAvaBroadcastOutputChannel* Channel : Channels)
1597     Объявляет — TArray<UMediaOutput*> RemoteOutputs = Channel->GetRemoteMediaOutputs();
1598     Если (!RemoteOutputs.IsEmpty())
1600       Объявляет — const FString ProfileName = CurrentProfile.GetName().ToString();
1601       Вызывает RequestBroadcast(ProfileName, Channel->GetChannelName(), RemoteOutputs, EAvaBroadcastAction::UpdateConfig)
```

<a id="sym-836037"></a>

## FAvaPlaybackClient::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1607 · function

```
void FAvaPlaybackClient::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 1607–1613

```
1609 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::Settings))
1611   Вызывает SendBroadcastChannelSettingsUpdate(GetServerAddressesForChannel(InChannel.GetChannelName()), InChannel)
```

<a id="sym-836038"></a>

## FAvaPlaybackClient::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1615 · function

```
void FAvaPlaybackClient::OnAvaMediaSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

AST · строки 1615–1621

```
1617 Вызывает ApplyAvaMediaSettings()
1618 Вызывает SendBroadcastSettingsUpdate(AllServerAddresses)
1619 Вызывает SendAvaInstanceSettingsUpdate(AllServerAddresses)
1620 Вызывает SendPlayableSettingsUpdate(AllServerAddresses)
```

<a id="sym-836039"></a>

## FAvaPlaybackClient::OnPreSavePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1623 · function

```
void FAvaPlaybackClient::OnPreSavePackage(UPackage * InPackage,FObjectPreSaveContext InObjectSaveContext)
```

AST · строки 1623–1641

```
1626 Если (InObjectSaveContext.IsProceduralSave())
1628   Завершает вызов без значения
1632 Если (Servers.IsEmpty())
1634   Завершает вызов без значения
1640 Вызывает SendPackageEvent(AllServerAddresses, InPackage->GetFName(), EAvaPlaybackPackageEvent::PreSave)
```

<a id="sym-836040"></a>

## FAvaPlaybackClient::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1643 · function

```
void FAvaPlaybackClient::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 1643–1684

```
1646 Если (InObjectSaveContext.IsProceduralSave())
1648   Завершает вызов без значения
1652 Если (Servers.IsEmpty())
1654   Завершает вызов без значения
1658 Вызывает SendPackageEvent(AllServerAddresses, InPackage->GetFName(), EAvaPlaybackPackageEvent::PostSave)
1660 Объявляет — TArray<FAssetData> AssetsInPackage;
1661 Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
1663   Вызывает AssetsInPackage.Reserve(16)
1664   Вызывает AssetRegistry->GetAssetsByPackageName(InPackage->GetFName(), AssetsInPackage)
1666   Если (AssetsInPackage.IsEmpty())
1668     Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Asset Registry returns no asset data for package \"%ls\".", *InPackage->GetName())
1673 Вызывает ForAllServers([&AssetsInPackage, this](const FServerInfo& InServerInfo) { for (const FAssetData& Assets : AssetsInPackage) { if (InServerInfo.PlaybackAssetStatuses.Contains(Assets.ToSoftObjectPath())) { // Note: we force a refresh (i.e. disregard the server's cached value) because the asset has changed on client side. RequestPlaybackAssetStatusForServer(Assets.ToSoftObjectPath(), InServerInfo.ServerName, /*bInForceRefresh*/ true); } } })
```

<a id="sym-836041"></a>

## FAvaPlaybackClient::OnPackageSaved::__anon5ea2dcc60602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1674 · function

```
FAvaPlaybackClient::OnPackageSaved::__anon5ea2dcc60602(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 1674–1683

```
1673 Захват лямбды — [&AssetsInPackage, this]
1675 Перебор — for (const FAssetData& Assets : AssetsInPackage)
1677   Если (InServerInfo.PlaybackAssetStatuses.Contains(Assets.ToSoftObjectPath()))
1680     Вызывает RequestPlaybackAssetStatusForServer(Assets.ToSoftObjectPath(), InServerInfo.ServerName, /*bInForceRefresh*/ true)
```

<a id="sym-836042"></a>

## FAvaPlaybackClient::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1686 · function

```
void FAvaPlaybackClient::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 1686–1696

```
1689 Если (Servers.IsEmpty())
1691   Завершает вызов без значения
1695 Вызывает SendPackageEvent(AllServerAddresses, InAssetData.PackageName, EAvaPlaybackPackageEvent::AssetDeleted)
```

<a id="sym-836043"></a>

## FAvaPlaybackClient::ApplyAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1698 · function

```
void FAvaPlaybackClient::ApplyAvaMediaSettings()
```

AST · строки 1698–1711

```
1700 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
1701 Ветка препроцессора — #if !NO_LOGGING
1702   Если (Settings.bVerbosePlaybackClientLogging)
1704     Вызывает LogAvaPlaybackClient.SetVerbosity(ELogVerbosity::Verbose)
1706   Иначе
1708     Вызывает LogAvaPlaybackClient.SetVerbosity(ELogVerbosity::Log)
```

<a id="sym-836044"></a>

## FAvaPlaybackClient::PublishPlaybackPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1713 · function

```
void FAvaPlaybackClient::PublishPlaybackPing(const FDateTime & InCurrentTime,bool bInAutoPing)
```

AST · строки 1713–1730

```
1715 Если (MessageEndpoint.IsValid())
1717   Объявляет — const UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::Get();
1719   Объявляет — const FDateTime Timeout = InCurrentTime + FTimespan::FromSeconds(AvaMediaSettings.PingTimeoutInterval);
1720   Вызывает ForAllServers([&Timeout](FServerInfo& InServerInfo) { InServerInfo.AddTimeout(Timeout); })
1725   Объявляет — FAvaPlaybackPing* PlaybackPingMessage = FMessageEndpoint::MakeMessage<FAvaPlaybackPing>();
1726   Записывает в PlaybackPingMessage->bAutoPing значение bInAutoPing
1727   Записывает в PlaybackPingMessage->PingIntervalSeconds значение AvaMediaSettings.PingInterval
1728   Вызывает PublishRequest(PlaybackPingMessage)
```

<a id="sym-836045"></a>

## FAvaPlaybackClient::PublishPlaybackPing::__anon5ea2dcc60702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1721 · function

```
FAvaPlaybackClient::PublishPlaybackPing::__anon5ea2dcc60702(FServerInfo& InServerInfo)
```

Лямбда AST · строки 1721–1723

```
1720 Захват лямбды — [&Timeout]
1722 Вызывает InServerInfo.AddTimeout(Timeout)
```

<a id="sym-836046"></a>

## FAvaPlaybackClient::SendUserDataUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1732 · function

```
void FAvaPlaybackClient::SendUserDataUpdate(const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1732–1737

```
1734 Объявляет — FAvaPlaybackUpdateClientUserData* UserDataUpdate = FMessageEndpoint::MakeMessage<FAvaPlaybackUpdateClientUserData>();
1735 Записывает в UserDataUpdate->UserDataEntries значение UserDataEntries
1736 Вызывает SendRequest(UserDataUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836047"></a>

## FAvaPlaybackClient::SendBroadcastSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1739 · function

```
void FAvaPlaybackClient::SendBroadcastSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1739–1749

```
1741 Объявляет — const IAvaBroadcastSettings& BroadcastSettings = IAvaMediaModule::Get().GetBroadcastSettings();
1742 Объявляет — FAvaBroadcastSettingsUpdate* BroadcastSettingsUpdate = FMessageEndpoint::MakeMessage<FAvaBroadcastSettingsUpdate>();
1743 Записывает в BroadcastSettingsUpdate->BroadcastSettings.ChannelClearColor значение BroadcastSettings.GetChannelClearColor()
1744 Записывает в BroadcastSettingsUpdate->BroadcastSettings.ChannelDefaultPixelFormat значение BroadcastSettings.GetDefaultPixelFormat()
1745 Записывает в BroadcastSettingsUpdate->BroadcastSettings.ChannelDefaultResolution значение BroadcastSettings.GetDefaultResolution()
1746 Записывает в BroadcastSettingsUpdate->BroadcastSettings.bDrawPlaceholderWidget значение BroadcastSettings.IsDrawPlaceholderWidget()
1747 Записывает в BroadcastSettingsUpdate->BroadcastSettings.PlaceholderWidgetClass значение BroadcastSettings.GetPlaceholderWidgetClass()
1748 Вызывает SendRequest(BroadcastSettingsUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836048"></a>

## FAvaPlaybackClient::SendAvaInstanceSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1751 · function

```
void FAvaPlaybackClient::SendAvaInstanceSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1751–1756

```
1753 Объявляет — FAvaPlaybackInstanceSettingsUpdate* InstanceSettingsUpdate = FMessageEndpoint::MakeMessage<FAvaPlaybackInstanceSettingsUpdate>();
1754 Записывает в InstanceSettingsUpdate->InstanceSettings значение UAvaMediaSettings::Get().AvaInstanceSettings
1755 Вызывает SendRequest(InstanceSettingsUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836049"></a>

## FAvaPlaybackClient::SendPlayableSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1758 · function

```
void FAvaPlaybackClient::SendPlayableSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1758–1763

```
1760 Объявляет — FAvaPlaybackPlayableSettingsUpdate* PlayableSettingsUpdate = FMessageEndpoint::MakeMessage<FAvaPlaybackPlayableSettingsUpdate>();
1761 Записывает в PlayableSettingsUpdate->PlayableSettings значение UAvaMediaSettings::Get().PlayableSettings
1762 Вызывает SendRequest(PlayableSettingsUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836050"></a>

## FAvaPlaybackClient::SendBroadcastChannelSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1765 · function

```
void FAvaPlaybackClient::SendBroadcastChannelSettingsUpdate(const TArray<FMessageAddress> & InRecipients,const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 1765–1772

```
1767 Объявляет — FAvaBroadcastChannelSettingsUpdate* ChannelSettingsUpdate = FMessageEndpoint::MakeMessage<FAvaBroadcastChannelSettingsUpdate>();
1768 Записывает в ChannelSettingsUpdate->Profile значение InChannel.GetProfileName().ToString()
1769 Записывает в ChannelSettingsUpdate->Channel значение InChannel.GetChannelName().ToString()
1770 Записывает в ChannelSettingsUpdate->QualitySettings значение InChannel.GetViewportQualitySettings()
1771 Вызывает SendRequest(ChannelSettingsUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836051"></a>

## FAvaPlaybackClient::SendPackageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1774 · function

```
void FAvaPlaybackClient::SendPackageEvent(const TArray<FMessageAddress> & InRecipients,const FName & InPackageName,EAvaPlaybackPackageEvent InEvent)
```

AST · строки 1774–1780

```
1776 Объявляет — FAvaPlaybackPackageEvent* PackageEvent = FMessageEndpoint::MakeMessage<FAvaPlaybackPackageEvent>();
1777 Записывает в PackageEvent->PackageName значение InPackageName
1778 Записывает в PackageEvent->Event значение InEvent
1779 Вызывает SendRequest(PackageEvent, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836052"></a>

## FAvaPlaybackClient::SendStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1782 · function

```
void FAvaPlaybackClient::SendStatCommand(const FString & InCommand,bool bInBroadcastLocalState,const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1782–1789

```
1784 Объявляет — FAvaPlaybackStatCommand* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackStatCommand>();
1785 Записывает в Request->Command значение InCommand
1786 Записывает в Request->bClientStateReliable значение bInBroadcastLocalState
1787 Записывает в Request->ClientEnabledRuntimeStats значение IAvaModule::Get().GetEnabledRuntimeStats()
1788 Вызывает SendRequest(Request, InRecipients)
```

<a id="sym-836053"></a>

## FAvaPlaybackClient::SendClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1791 · function

```
void FAvaPlaybackClient::SendClientInfo(const FMessageAddress & InRecipient)
```

AST · строки 1791–1805

```
1793 Объявляет — FAvaPlaybackUpdateClientInfo* ClientInfo = FMessageEndpoint::MakeMessage<FAvaPlaybackUpdateClientInfo>();
1794 Записывает в ClientInfo->ComputerName значение ComputerName
1795 Записывает в ClientInfo->ProcessId значение ProcessId
1796 Записывает в ClientInfo->ProjectContentPath значение ProjectContentPath
1797 Вызывает SendRequest(ClientInfo, InRecipient)
1799 Объявляет — const TArray<FMessageAddress> Recipients = {InRecipient};
1800 Вызывает SendUserDataUpdate(Recipients)
1801 Вызывает SendBroadcastSettingsUpdate(Recipients)
1802 Вызывает SendAvaInstanceSettingsUpdate(Recipients)
1803 Вызывает SendPlayableSettingsUpdate(Recipients)
1804 Вызывает SendStatCommand(FString(), true, Recipients)
```

<a id="sym-836054"></a>

## FAvaPlaybackClient::RemoveDeadServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1807 · function

```
void FAvaPlaybackClient::RemoveDeadServers(const FDateTime & InCurrentTime)
```

AST · строки 1807–1829

```
1809 Объявляет — bool bServerRemoved = false;
1811 Цикл — for (TMap<FString, TSharedPtr<FServerInfo>>::TIterator ServerIter(Servers); ServerIter; ++ServerIter)
1813   Вызывает check(ServerIter.Value().IsValid())
1814   Если (ServerIter.Value()->HasTimedOut(InCurrentTime))
1816     Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Server \"%ls\" is not longer responding to pings. Removing.", *ServerIter.Key())
1818     Объявляет — const TSharedPtr<FServerInfo> RemovedServer = ServerIter.Value();
1819     Вызывает ServerIter.RemoveCurrent()
1820     Вызывает OnServerRemoved(*RemovedServer)
1821     Записывает в bServerRemoved значение true
1825 Если (bServerRemoved)
1827   Вызывает UpdateServerAddresses()
```

<a id="sym-836055"></a>

## FAvaPlaybackClient::UpdateServerAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1831 · function

```
void FAvaPlaybackClient::UpdateServerAddresses()
```

AST · строки 1831–1838

```
1833 Вызывает AllServerAddresses.Empty(Servers.Num())
1834 Вызывает ForAllServers([this](const FServerInfo& InServerInfo) { AllServerAddresses.Add(InServerInfo.Address); })
```

<a id="sym-836056"></a>

## FAvaPlaybackClient::UpdateServerAddresses::__anon5ea2dcc60802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1835 · function

```
FAvaPlaybackClient::UpdateServerAddresses::__anon5ea2dcc60802(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 1835–1837

```
1834 Захват лямбды — [this]
1836 Вызывает AllServerAddresses.Add(InServerInfo.Address)
```

<a id="sym-836057"></a>

## FAvaPlaybackClient::GetServerAddressesForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1840 · function

```
TArray<FMessageAddress> FAvaPlaybackClient::GetServerAddressesForChannel(const FName & InChannelName) const
```

AST · строки 1840–1859

```
1842 Если (!InChannelName.IsNone())
1844   Объявляет — TArray<FString> ServerNames = GetServerNamesForChannel(InChannelName);
1845   Объявляет — TArray<FMessageAddress> ServerAddresses;
1846   Вызывает ServerAddresses.Reserve(ServerNames.Num())
1847   Перебор — for (const FString& ServerName : ServerNames)
1849     Если (const FServerInfo* ServerInfo = GetServerInfo(ServerName))
1851       Вызывает ServerAddresses.Add(ServerInfo->Address)
1854   Возвращает ServerAddresses
1858 Возвращает AllServerAddresses
```

<a id="sym-836058"></a>

## FAvaPlaybackClient::GetServerNamesForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1861 · function

```
TArray<FString> FAvaPlaybackClient::GetServerNamesForChannel(const FName & InChannelName,bool bInOnlineOnly) const
```

AST · строки 1861–1904

```
1863 Если (InChannelName.IsNone())
1866   Возвращает GetServerNames()
1869 Объявляет — TArray<FString> OutServerNames;
1871 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannelName);
1872 Объявляет — const TArray<UMediaOutput*>& RemoteOutputs = Channel.GetRemoteMediaOutputs();
1873 Вызывает OutServerNames.Reserve(RemoteOutputs.Num())
1874 Перебор — for (const UMediaOutput* RemoteOutput : RemoteOutputs)
1876   Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel.GetMediaOutputInfo(RemoteOutput);
1877   Если (OutputInfo.IsValid())
1879     Если (!bInOnlineOnly || Servers.Contains(OutputInfo.ServerName))
1881       Вызывает OutServerNames.AddUnique(OutputInfo.ServerName)
1884   Иначе
1886     Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "MediaOutputInfo invalid for channel \"%ls\".", *InChannelName.ToString())
1890     Объявляет — const FString ServerName = GetServerNameForMediaOutputFallback(RemoteOutput);
1891     Если (!ServerName.IsEmpty())
1893       Вызывает OutServerNames.AddUnique(ServerName)
1895     Иначе
1897       Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "Unable to find server name for remote MediaOutput for channel \"%ls\".", *InChannelName.ToString())
1903 Возвращает OutServerNames
```

<a id="sym-836059"></a>

## FAvaPlaybackClient::GetServerNameForMediaOutputFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1906 · function

```
FString FAvaPlaybackClient::GetServerNameForMediaOutputFallback(const UMediaOutput * InMediaOutput) const
```

AST · строки 1906–1923

```
1908 Объявляет — const FString DeviceName = UE::AvaBroadcastOutputUtils::GetDeviceName(InMediaOutput);
1909 Если (!DeviceName.IsEmpty())
1914   Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& Server : Servers)
1916     Если (DeviceName.StartsWith(Server.Key))
1918       Возвращает Server.Key
1922 Возвращает FString()
```

<a id="sym-836060"></a>

## FAvaPlaybackClient::GetOrCreateServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1925 · function

```
FAvaPlaybackClient::FServerInfo & FAvaPlaybackClient::GetOrCreateServerInfo(const FString & InServerName,const FMessageAddress & InSenderAddress,bool * bOutCreated)
```

Границы Ctags · строки 1925–1953

```
1928 Если (FServerInfo* ServerInfo = GetServerInfo(InServerName))
1930   Если (ServerInfo->Address != InSenderAddress)
1934     Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Server \"%ls\" Address changed.", *InServerName)
1935     Записывает в ServerInfo->Address значение InSenderAddress
1937   Возвращает *ServerInfo
1940 Объявляет — const TSharedPtr<FServerInfo> ServerInfo = MakeShared<FServerInfo>();
1941 Записывает в ServerInfo->Address значение InSenderAddress
1942 Записывает в ServerInfo->ServerName значение InServerName
1943 Вызывает Servers.Add(InServerName, ServerInfo)
1945 Вызывает UpdateServerAddresses()
1946 Вызывает OnServerAdded(*ServerInfo)
1948 Если (bOutCreated)
1950   Записывает в *bOutCreated значение true
1952 Возвращает *ServerInfo
```

<a id="sym-836061"></a>

## FAvaPlaybackClient::ForAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1955 · function

```
void FAvaPlaybackClient::ForAllServers(TFunctionRef<void (FServerInfo &)> InFunction)
```

AST · строки 1955–1962

```
1957 Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& ServerInfo : Servers)
1959   Вызывает check(ServerInfo.Value.IsValid())
1960   Вызывает InFunction(*ServerInfo.Value)
```

<a id="sym-836062"></a>

## FAvaPlaybackClient::ForAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1964 · function

```
void FAvaPlaybackClient::ForAllServers(TFunctionRef<void (const FServerInfo &)> InFunction) const
```

AST · строки 1964–1971

```
1966 Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& ServerInfo : Servers)
1968   Вызывает check(ServerInfo.Value.IsValid())
1969   Вызывает InFunction(*ServerInfo.Value)
```

<a id="sym-836063"></a>

## FAvaPlaybackClient::OnServerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1973 · function

```
void FAvaPlaybackClient::OnServerAdded(const FServerInfo & InServerInfo)
```

AST · строки 1973–1981

```
1975 Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Registering new playback server \"%ls\".", *InServerInfo.ServerName)
1977 Объявляет — FAvaPlaybackDeviceProviderDataRequest* DataRequest = FMessageEndpoint::MakeMessage<FAvaPlaybackDeviceProviderDataRequest>();
1978 Вызывает SendRequest(DataRequest, InServerInfo.Address)
1980 Вызывает SendClientInfo(InServerInfo.Address)
```

<a id="sym-836064"></a>

## FAvaPlaybackClient::OnServerRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 1983 · function

```
void FAvaPlaybackClient::OnServerRemoved(const FServerInfo & InRemovedServer)
```

AST · строки 1983–2015

```
1985 Если (ParentModule)
1987   Объявляет — IAvaBroadcastDeviceProviderProxyManager& Manager = ParentModule->GetDeviceProviderProxyManager();
1988   Вызывает Manager.Uninstall(InRemovedServer.ServerName)
1992 Объявляет — TArray<FString> AffectedChannelNames;
1993 Перебор — for (const TPair<FString, TUniquePtr<FBroadcastChannelInfo>>& ChannelInfo : InRemovedServer.BroadcastChannelInfosByName)
1995   Вызывает check(ChannelInfo.Value.IsValid())
1996   Вызывает AffectedChannelNames.Add(ChannelInfo.Key)
1999 Объявляет — FAvaBroadcastProfile& CurrentProfile = UAvaBroadcast::Get().GetCurrentProfile();
2002 Перебор — for (const FString& AffectedChannelName : AffectedChannelNames)
2004   Объявляет — FAvaBroadcastOutputChannel& Channel = CurrentProfile.GetChannelMutable(FName(AffectedChannelName));
2005   Если (Channel.IsValidChannel())
2009     Вызывает Channel.RefreshState()
2013 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
2014 Вызывает GetOnConnectionEvent().Broadcast(*this, {InRemovedServer.ServerName, EConnectionEvent::ServerDisconnected})
```

<a id="sym-836065"></a>

## FAvaPlaybackClient::GetChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 2017 · function

```
const FAvaPlaybackClient::FBroadcastChannelInfo * FAvaPlaybackClient::GetChannelInfo(const FString & InServerName,const FString & InChannelName) const
```

AST · строки 2017–2042

```
2020 Если (!InServerName.IsEmpty())
2022   Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
2024     Возвращает ServerInfo->GetBroadcastChannelInfo(InChannelName)
2027 Иначе
2032   Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& Server : Servers)
2034     Вызывает check(Server.Value.IsValid())
2035     Если (const FBroadcastChannelInfo* ChannelInfo = Server.Value->GetBroadcastChannelInfo(InChannelName))
2037       Возвращает ChannelInfo
2041 Возвращает nullptr
```

<a id="sym-836066"></a>

## FAvaPlaybackClient::FAvaPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 19 · prototype

```
FAvaPlaybackClient::FAvaPlaybackClient(IAvaMediaModule * InParentModule)
```

[Разбор связанной реализации](symbols-0836.md#sym-835974)

<a id="sym-836067"></a>

## FAvaPlaybackClient::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 22 · prototype

```
void FAvaPlaybackClient::Init()
```

[Разбор связанной реализации](symbols-0836.md#sym-835976)

<a id="sym-836068"></a>

## FAvaPlaybackClient::GetNumConnectedServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 25 · prototype

```
int32 FAvaPlaybackClient::GetNumConnectedServers() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835977)

Комментарий исходника

```
IAvaPlaybackClient
```

<a id="sym-836069"></a>

## FAvaPlaybackClient::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 26 · prototype

```
TArray<FString> FAvaPlaybackClient::GetServerNames() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835978)

<a id="sym-836070"></a>

## FAvaPlaybackClient::GetServerAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 27 · prototype

```
FMessageAddress FAvaPlaybackClient::GetServerAddress(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835980)

<a id="sym-836071"></a>

## FAvaPlaybackClient::HasServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 28 · prototype

```
bool FAvaPlaybackClient::HasServerUserData(const FString & InServerName,const FString & InKey) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835983)

<a id="sym-836072"></a>

## FAvaPlaybackClient::GetServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 29 · prototype

```
const FString & FAvaPlaybackClient::GetServerUserData(const FString & InServerName,const FString & InKey) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835984)

<a id="sym-836073"></a>

## FAvaPlaybackClient::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 30 · prototype

```
bool FAvaPlaybackClient::HasUserData(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835985)

<a id="sym-836074"></a>

## FAvaPlaybackClient::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 31 · prototype

```
const FString & FAvaPlaybackClient::GetUserData(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835986)

<a id="sym-836075"></a>

## FAvaPlaybackClient::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 32 · prototype

```
void FAvaPlaybackClient::SetUserData(const FString & InKey,const FString & InData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835987)

<a id="sym-836076"></a>

## FAvaPlaybackClient::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 33 · prototype

```
void FAvaPlaybackClient::RemoveUserData(const FString & InKey)
```

[Разбор связанной реализации](symbols-0836.md#sym-835988)

<a id="sym-836077"></a>

## FAvaPlaybackClient::BroadcastStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 34 · prototype

```
void FAvaPlaybackClient::BroadcastStatCommand(const FString & InCommand,bool bInBroadcastLocalState)
```

[Разбор связанной реализации](symbols-0836.md#sym-835989)

<a id="sym-836078"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 35 · prototype

```
void FAvaPlaybackClient::RequestPlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InChannelOrServerName,bool bInForceRefresh)
```

[Разбор связанной реализации](symbols-0836.md#sym-835990)

<a id="sym-836079"></a>

## FAvaPlaybackClient::RequestPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 36 · prototype

```
void FAvaPlaybackClient::RequestPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackAction InAction,const FString & InArguments=FString ())
```

[Разбор связанной реализации](symbols-0836.md#sym-835991)

<a id="sym-836080"></a>

## FAvaPlaybackClient::RequestAnimPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 37 · prototype

```
void FAvaPlaybackClient::RequestAnimPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835992)

<a id="sym-836081"></a>

## FAvaPlaybackClient::RequestAnimAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 38 · prototype

```
void FAvaPlaybackClient::RequestAnimAction(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InAnimationName,EAvaPlaybackAnimAction InAction)
```

[Разбор связанной реализации](symbols-0836.md#sym-835993)

<a id="sym-836082"></a>

## FAvaPlaybackClient::RequestRemoteControlUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 39 · prototype

```
void FAvaPlaybackClient::RequestRemoteControlUpdate(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlayableRemoteControlValues & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

[Разбор связанной реализации](symbols-0836.md#sym-835994)

<a id="sym-836083"></a>

## FAvaPlaybackClient::RequestPlayableTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 40 · prototype

```
void FAvaPlaybackClient::RequestPlayableTransitionStart(const FGuid & InTransitionId,TArray<FGuid> && InEnterInstanceIds,TArray<FGuid> && InPlayingInstanceIds,TArray<FGuid> && InExitInstanceIds,TArray<FAvaPlayableRemoteControlValues> && InEnterValues,const FName & InChannelName,EAvaPlayableTransitionFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0836.md#sym-835995)

<a id="sym-836084"></a>

## FAvaPlaybackClient::RequestPlayableTransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 41 · prototype

```
void FAvaPlaybackClient::RequestPlayableTransitionStop(const FGuid & InTransitionId,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835996)

<a id="sym-836085"></a>

## FAvaPlaybackClient::RequestBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 42 · prototype

```
void FAvaPlaybackClient::RequestBroadcast(const FString & InProfile,const FName & InChannel,const TArray<UMediaOutput * > & InRemoteMediaOutputs,EAvaBroadcastAction InAction,const FString & InServerName=FString ())
```

[Разбор связанной реализации](symbols-0836.md#sym-835997)

<a id="sym-836086"></a>

## FAvaPlaybackClient::IsMediaOutputRemoteFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 43 · prototype

```
bool FAvaPlaybackClient::IsMediaOutputRemoteFallback(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835998)

<a id="sym-836087"></a>

## FAvaPlaybackClient::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 44 · prototype

```
EAvaBroadcastIssueSeverity FAvaPlaybackClient::GetMediaOutputIssueSeverity(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835999)

<a id="sym-836088"></a>

## FAvaPlaybackClient::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 45 · prototype

```
const TArray<FString> & FAvaPlaybackClient::GetMediaOutputIssueMessages(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

[Разбор связанной реализации](symbols-0836.md#sym-836000)

<a id="sym-836089"></a>

## FAvaPlaybackClient::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 46 · prototype

```
EAvaBroadcastOutputState FAvaPlaybackClient::GetMediaOutputState(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836001)

<a id="sym-836090"></a>

## FAvaPlaybackClient::HasAnyServerOnlineForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 47 · prototype

```
bool FAvaPlaybackClient::HasAnyServerOnlineForChannel(const FName & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836002)

<a id="sym-836091"></a>

## FAvaPlaybackClient::GetOnlineServersForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 48 · prototype

```
TArray<FString> FAvaPlaybackClient::GetOnlineServersForChannel(const FName & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836003)

<a id="sym-836092"></a>

## FAvaPlaybackClient::GetRemotePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 49 · prototype

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::GetRemotePlaybackStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836004)

<a id="sym-836093"></a>

## FAvaPlaybackClient::GetRemotePlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 50 · prototype

```
const FString * FAvaPlaybackClient::GetRemotePlaybackUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836005)

<a id="sym-836094"></a>

## FAvaPlaybackClient::GetRemotePlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 51 · prototype

```
TOptional<EAvaPlaybackAssetStatus> FAvaPlaybackClient::GetRemotePlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836006)

<a id="sym-836095"></a>

## FAvaPlaybackClient::GetServerProjectContentPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 54 · prototype

```
FString FAvaPlaybackClient::GetServerProjectContentPath(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835981)

<a id="sym-836096"></a>

## FAvaPlaybackClient::GetServerProcessId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 55 · prototype

```
uint32 FAvaPlaybackClient::GetServerProcessId(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835982)

<a id="sym-836097"></a>

## FAvaPlaybackClient::GetProjectContentPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 57 · function

```
FString FAvaPlaybackClient::GetProjectContentPath() const
```

AST · строки 57–57

```
57 Возвращает ProjectContentPath
```

<a id="sym-836098"></a>

## FAvaPlaybackClient::GetPlaybackStatusForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 60 · prototype

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::GetPlaybackStatusForServer(const FString & InServerName,const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836007)

<a id="sym-836099"></a>

## FAvaPlaybackClient::GetPlaybackUserDataForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 61 · prototype

```
const FString * FAvaPlaybackClient::GetPlaybackUserDataForServer(const FString & InServerName,const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836008)

<a id="sym-836100"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatusForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 62 · prototype

```
void FAvaPlaybackClient::RequestPlaybackAssetStatusForServer(const FSoftObjectPath & InAssetPath,const FString & InServerName,bool bInForceRefresh)
```

[Разбор связанной реализации](symbols-0837.md#sym-836009)

<a id="sym-836101"></a>

## FAvaPlaybackClient::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 64 · prototype

```
void FAvaPlaybackClient::Tick()
```

[Разбор связанной реализации](symbols-0837.md#sym-836010)

<a id="sym-836102"></a>

## FAvaPlaybackClient::HandlePingTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 66 · prototype

```
bool FAvaPlaybackClient::HandlePingTicker(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836011)

<a id="sym-836103"></a>

## FAvaPlaybackClient::HandlePlaybackPongMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 69 · prototype

```
void FAvaPlaybackClient::HandlePlaybackPongMessage(const FAvaPlaybackPong & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836012)

Комментарий исходника

```
Message handlers
```

<a id="sym-836104"></a>

## FAvaPlaybackClient::HandlePlaybackLogMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 70 · prototype

```
void FAvaPlaybackClient::HandlePlaybackLogMessage(const FAvaPlaybackLog & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836013)

<a id="sym-836105"></a>

## FAvaPlaybackClient::HandleUpdateServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 71 · prototype

```
void FAvaPlaybackClient::HandleUpdateServerUserData(const FAvaPlaybackUpdateServerUserData & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836014)

<a id="sym-836106"></a>

## FAvaPlaybackClient::HandleStatStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 72 · prototype

```
void FAvaPlaybackClient::HandleStatStatus(const FAvaPlaybackStatStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836015)

<a id="sym-836107"></a>

## FAvaPlaybackClient::HandleDeviceProviderDataListMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 73 · prototype

```
void FAvaPlaybackClient::HandleDeviceProviderDataListMessage(const FAvaBroadcastDeviceProviderDataList & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836016)

<a id="sym-836108"></a>

## FAvaPlaybackClient::HandleBroadcastStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 74 · prototype

```
void FAvaPlaybackClient::HandleBroadcastStatusMessage(const FAvaBroadcastStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836019)

<a id="sym-836109"></a>

## FAvaPlaybackClient::HandlePlaybackAssetStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 75 · prototype

```
void FAvaPlaybackClient::HandlePlaybackAssetStatusMessage(const FAvaPlaybackAssetStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836020)

<a id="sym-836110"></a>

## FAvaPlaybackClient::HandlePlaybackStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 76 · prototype

```
void FAvaPlaybackClient::HandlePlaybackStatusMessage(const FAvaPlaybackStatus & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836023)

<a id="sym-836111"></a>

## FAvaPlaybackClient::HandlePlaybackStatusesMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 77 · prototype

```
void FAvaPlaybackClient::HandlePlaybackStatusesMessage(const FAvaPlaybackStatuses & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836024)

<a id="sym-836112"></a>

## FAvaPlaybackClient::HandlePlaybackSequenceEventMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 78 · prototype

```
void FAvaPlaybackClient::HandlePlaybackSequenceEventMessage(const FAvaPlaybackSequenceEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836025)

<a id="sym-836113"></a>

## FAvaPlaybackClient::HandlePlaybackTransitionEventMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 79 · prototype

```
void FAvaPlaybackClient::HandlePlaybackTransitionEventMessage(const FAvaPlaybackTransitionEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836026)

<a id="sym-836114"></a>

## FAvaPlaybackClient::HandlePlaybackTransitionEventMultiMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 80 · prototype

```
void FAvaPlaybackClient::HandlePlaybackTransitionEventMultiMessage(const FAvaPlaybackTransitionEventMulti & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836027)

<a id="sym-836115"></a>

## FAvaPlaybackClient::HandlePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 85 · prototype

```
void FAvaPlaybackClient::HandlePlaybackStatus(FServerInfo & InServerInfo,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackStatus InStatus,const FString & InUserData=FString (),bool bInValidUserData=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836022)

<a id="sym-836116"></a>

## FAvaPlaybackClient::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 90 · prototype

```
void FAvaPlaybackClient::RegisterCommands()
```

[Разбор связанной реализации](symbols-0837.md#sym-836028)

<a id="sym-836117"></a>

## FAvaPlaybackClient::PingServersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 93 · function

```
void FAvaPlaybackClient::PingServersCommand(const TArray<FString> & InArgs)
```

AST · строки 93–93

```
93 Вызывает PublishPlaybackPing(FDateTime::UtcNow(), false)
```

<a id="sym-836118"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 94 · prototype

```
void FAvaPlaybackClient::RequestPlaybackAssetStatusCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836030)

<a id="sym-836119"></a>

## FAvaPlaybackClient::RequestPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 95 · prototype

```
void FAvaPlaybackClient::RequestPlaybackCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836032)

<a id="sym-836120"></a>

## FAvaPlaybackClient::RequestBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 96 · prototype

```
void FAvaPlaybackClient::RequestBroadcastCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836033)

<a id="sym-836121"></a>

## FAvaPlaybackClient::SetUserDataCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 97 · prototype

```
void FAvaPlaybackClient::SetUserDataCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836034)

<a id="sym-836122"></a>

## FAvaPlaybackClient::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 98 · prototype

```
void FAvaPlaybackClient::ShowStatusCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836035)

<a id="sym-836123"></a>

## FAvaPlaybackClient::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 101 · prototype

```
void FAvaPlaybackClient::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836036)

Комментарий исходника

```
Event handlers
```

<a id="sym-836124"></a>

## FAvaPlaybackClient::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 102 · prototype

```
void FAvaPlaybackClient::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836037)

<a id="sym-836125"></a>

## FAvaPlaybackClient::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 103 · prototype

```
void FAvaPlaybackClient::OnAvaMediaSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0837.md#sym-836038)

<a id="sym-836126"></a>

## FAvaPlaybackClient::OnPreSavePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 104 · prototype

```
void FAvaPlaybackClient::OnPreSavePackage(UPackage * InPackage,FObjectPreSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836039)

<a id="sym-836127"></a>

## FAvaPlaybackClient::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 105 · prototype

```
void FAvaPlaybackClient::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836040)

<a id="sym-836128"></a>

## FAvaPlaybackClient::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 106 · prototype

```
void FAvaPlaybackClient::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836042)

<a id="sym-836129"></a>

## FAvaPlaybackClient::ApplyAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 108 · prototype

```
void FAvaPlaybackClient::ApplyAvaMediaSettings()
```

[Разбор связанной реализации](symbols-0837.md#sym-836043)

<a id="sym-836130"></a>

## FAvaPlaybackClient::FillClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 111 · function

```
void FAvaPlaybackClient::FillClientInfo(FAvaPlaybackClientMessageBase & InMessage)
```

Выполняет присваивание InMessage.ClientName из ComputerName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–116

```
115 Записывает в InMessage.ClientName значение ComputerName
```

<a id="sym-836131"></a>

## FAvaPlaybackClient::PublishRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 119 · function

```
void FAvaPlaybackClient::PublishRequest(MessageType * InMessage)
```

AST · строки 119–123

```
121 Вызывает FillClientInfo(*InMessage)
122 Вызывает MessageEndpoint->Publish(InMessage)
```

<a id="sym-836132"></a>

## FAvaPlaybackClient::SendRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 126 · function

```
void FAvaPlaybackClient::SendRequest(MessageType * InMessage,const FMessageAddress & InRecipient,EMessageFlags flags=EMessageFlags::None)
```

AST · строки 126–131

```
128 Вызывает FillClientInfo(*InMessage)
129 Вызывает MessageEndpoint->Send(InMessage, MessageType::StaticStruct(), flags, nullptr, TArrayBuilder<FMessageAddress>().Add(InRecipient), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-836133"></a>

## FAvaPlaybackClient::SendRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 134 · function

```
void FAvaPlaybackClient::SendRequest(MessageType * InMessage,const TArray<FMessageAddress> & InRecipients,EMessageFlags flags=EMessageFlags::None)
```

AST · строки 134–139

```
136 Вызывает FillClientInfo(*InMessage)
137 Вызывает MessageEndpoint->Send(InMessage, MessageType::StaticStruct(), flags, nullptr, InRecipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-836134"></a>

## FAvaPlaybackClient::PublishPlaybackPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 141 · prototype

```
void FAvaPlaybackClient::PublishPlaybackPing(const FDateTime & InCurrentTime,bool bInAutoPing)
```

[Разбор связанной реализации](symbols-0837.md#sym-836044)

<a id="sym-836135"></a>

## FAvaPlaybackClient::SendUserDataUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 142 · prototype

```
void FAvaPlaybackClient::SendUserDataUpdate(const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836046)

<a id="sym-836136"></a>

## FAvaPlaybackClient::SendBroadcastSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 143 · prototype

```
void FAvaPlaybackClient::SendBroadcastSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836047)

<a id="sym-836137"></a>

## FAvaPlaybackClient::SendAvaInstanceSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 144 · prototype

```
void FAvaPlaybackClient::SendAvaInstanceSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836048)

<a id="sym-836138"></a>

## FAvaPlaybackClient::SendPlayableSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 145 · prototype

```
void FAvaPlaybackClient::SendPlayableSettingsUpdate(const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836049)

<a id="sym-836139"></a>

## FAvaPlaybackClient::SendBroadcastChannelSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 146 · prototype

```
void FAvaPlaybackClient::SendBroadcastChannelSettingsUpdate(const TArray<FMessageAddress> & InRecipients,const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0837.md#sym-836050)

<a id="sym-836140"></a>

## FAvaPlaybackClient::SendPackageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 147 · prototype

```
void FAvaPlaybackClient::SendPackageEvent(const TArray<FMessageAddress> & InRecipients,const FName & InPackageName,EAvaPlaybackPackageEvent InEvent)
```

[Разбор связанной реализации](symbols-0837.md#sym-836051)

<a id="sym-836141"></a>

## FAvaPlaybackClient::SendStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 148 · prototype

```
void FAvaPlaybackClient::SendStatCommand(const FString & InCommand,bool bInBroadcastLocalState,const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836052)

<a id="sym-836142"></a>

## FAvaPlaybackClient::SendClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 149 · prototype

```
void FAvaPlaybackClient::SendClientInfo(const FMessageAddress & InRecipient)
```

[Разбор связанной реализации](symbols-0837.md#sym-836053)

<a id="sym-836143"></a>

## FAvaPlaybackClient::RemoveDeadServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 150 · prototype

```
void FAvaPlaybackClient::RemoveDeadServers(const FDateTime & InCurrentTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836054)

<a id="sym-836144"></a>

## FAvaPlaybackClient::UpdateServerAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 151 · prototype

```
void FAvaPlaybackClient::UpdateServerAddresses()
```

[Разбор связанной реализации](symbols-0837.md#sym-836055)

<a id="sym-836145"></a>

## FAvaPlaybackClient::GetServerAddressesForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 158 · prototype

```
TArray<FMessageAddress> FAvaPlaybackClient::GetServerAddressesForChannel(const FName & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836057)

Комментарий исходника

```
Get the server addresses for the given channel in the current broadcast profile.
This is based on the channel's MediaOutputInfos. It will properly work even
if the channel is idle (but not offline).
```

<a id="sym-836146"></a>

## FAvaPlaybackClient::GetServerAddressesForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 159 · function

```
TArray<FMessageAddress> FAvaPlaybackClient::GetServerAddressesForChannel(const FString & InChannelName) const
```

AST · строки 159–162

```
161 Возвращает GetServerAddressesForChannel(FName(InChannelName))
```

<a id="sym-836147"></a>

## FAvaPlaybackClient::GetServerNamesForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 169 · prototype

```
TArray<FString> FAvaPlaybackClient::GetServerNamesForChannel(const FName & InChannelName,bool bInOnlineOnly=false) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836058)

Комментарий исходника

```
Get the server names for the given channel in the current broadcast profile.
This is based on the channel's MediaOutputInfos. It will properly work
regardless of the channel's status (idle or even offline).
```

<a id="sym-836148"></a>

## FAvaPlaybackClient::GetServerNameForMediaOutputFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 171 · prototype

```
FString FAvaPlaybackClient::GetServerNameForMediaOutputFallback(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836059)

<a id="sym-836149"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 221 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceStatus(const FGuid & InInstanceId) const
```

AST · строки 221–225

```
223 Объявляет — const FPlaybackInstanceInfo* Instance = InstanceByIds.Find(InInstanceId);
224 Возвращает Instance ? TOptional(Instance->Status) : TOptional<EAvaPlaybackStatus>()
```

<a id="sym-836150"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 227 · function

```
const FPlaybackInstanceInfo * FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceInfo(const FGuid & InInstanceId) const
```

AST · строки 227–230

```
229 Возвращает InInstanceId.IsValid() ? InstanceByIds.Find(InInstanceId) : nullptr
```

<a id="sym-836151"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::RemoveInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 232 · function

```
void FAvaPlaybackClient::FPlaybackAssetInfo::RemoveInstanceInfo(const FGuid & InInstanceId)
```

Передаёт управление InstanceByIds.Remove с аргументами InInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает InstanceByIds.Remove(InInstanceId)
```

<a id="sym-836152"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::GetOrAddInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 237 · function

```
FPlaybackInstanceInfo * FAvaPlaybackClient::FPlaybackAssetInfo::GetOrAddInstanceInfo(const FGuid & InInstanceId)
```

AST · строки 237–241

```
239 Объявляет — FPlaybackInstanceInfo* Instance = InstanceByIds.Find(InInstanceId);
240 Возвращает Instance ? Instance : &InstanceByIds.Emplace(InInstanceId)
```

<a id="sym-836153"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::SetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 243 · function

```
void FAvaPlaybackClient::FPlaybackAssetInfo::SetInstanceStatus(const FGuid & InInstanceId,EAvaPlaybackStatus InStatus)
```

AST · строки 243–249

```
245 Если (FPlaybackInstanceInfo* Instance = GetOrAddInstanceInfo(InInstanceId))
247   Записывает в Instance->Status значение InStatus
```

<a id="sym-836154"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 251 · function

```
const FString * FAvaPlaybackClient::FPlaybackAssetInfo::GetInstanceUserData(const FGuid & InInstanceId) const
```

AST · строки 251–259

```
254 Если (const FPlaybackInstanceInfo* Instance = GetInstanceInfo(InInstanceId))
256   Возвращает Instance->UserData.IsSet() ? &Instance->UserData.GetValue() : nullptr
258 Возвращает nullptr
```

<a id="sym-836155"></a>

## FAvaPlaybackClient::FPlaybackAssetInfo::SetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 261 · function

```
void FAvaPlaybackClient::FPlaybackAssetInfo::SetInstanceUserData(const FGuid & InInstanceId,const FString & InUserData)
```

AST · строки 261–267

```
263 Если (FPlaybackInstanceInfo* Instance = GetOrAddInstanceInfo(InInstanceId))
265   Записывает в Instance->UserData значение InUserData
```

<a id="sym-836156"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::GetAssetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 275 · function

```
FPlaybackAssetInfo * FAvaPlaybackClient::FPlaybackChannelInfo::GetAssetInfo(const FSoftObjectPath & InAssetPath) const
```

AST · строки 275–279

```
277 Объявляет — const TUniquePtr<FPlaybackAssetInfo>* AssetInfo = AssetInfoByPaths.Find(InAssetPath);
278 Возвращает AssetInfo ? (*AssetInfo).Get() : nullptr
```

<a id="sym-836157"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::GetOrAddAssetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 281 · function

```
FPlaybackAssetInfo * FAvaPlaybackClient::FPlaybackChannelInfo::GetOrAddAssetInfo(const FSoftObjectPath & InAssetPath)
```

AST · строки 281–288

```
283 Если (const TUniquePtr<FPlaybackAssetInfo>* AssetInfo = AssetInfoByPaths.Find(InAssetPath))
285   Возвращает (*AssetInfo).Get()
287 Возвращает AssetInfoByPaths.Add(InAssetPath, MakeUnique<FPlaybackAssetInfo>()).Get()
```

<a id="sym-836158"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::RemoveInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 290 · function

```
void FAvaPlaybackClient::FPlaybackChannelInfo::RemoveInstanceInfo(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath)
```

AST · строки 290–296

```
292 Если (FPlaybackAssetInfo* AssetInfo = GetAssetInfo(InAssetPath))
294   Вызывает AssetInfo->RemoveInstanceInfo(InInstanceId)
```

<a id="sym-836159"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::GetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 298 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::FPlaybackChannelInfo::GetInstanceStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 298–302

```
300 Объявляет — const FPlaybackAssetInfo* AssetInfo = GetAssetInfo(InAssetPath);
301 Возвращает AssetInfo ? AssetInfo->GetInstanceStatus(InInstanceId) : TOptional<EAvaPlaybackStatus>()
```

<a id="sym-836160"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::SetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 304 · function

```
void FAvaPlaybackClient::FPlaybackChannelInfo::SetInstanceStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

AST · строки 304–310

```
306 Если (FPlaybackAssetInfo* AssetInfo = GetOrAddAssetInfo(InAssetPath))
308   Вызывает AssetInfo->SetInstanceStatus(InInstanceId, InStatus)
```

<a id="sym-836161"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::GetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 312 · function

```
const FString * FAvaPlaybackClient::FPlaybackChannelInfo::GetInstanceUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 312–316

```
314 Объявляет — const FPlaybackAssetInfo* AssetInfo = GetAssetInfo(InAssetPath);
315 Возвращает AssetInfo ? AssetInfo->GetInstanceUserData(InInstanceId) : nullptr
```

<a id="sym-836162"></a>

## FAvaPlaybackClient::FPlaybackChannelInfo::SetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 318 · function

```
void FAvaPlaybackClient::FPlaybackChannelInfo::SetInstanceUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InUserData)
```

AST · строки 318–324

```
320 Если (FPlaybackAssetInfo* PlaybackInfos = GetOrAddAssetInfo(InAssetPath))
322   Вызывает PlaybackInfos->SetInstanceUserData(InInstanceId, InUserData)
```

<a id="sym-836163"></a>

## FAvaPlaybackClient::FServerInfo::GetOrCreateBroadcastChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 352 · function

```
FBroadcastChannelInfo & FAvaPlaybackClient::FServerInfo::GetOrCreateBroadcastChannelInfo(const FString & InChannelName)
```

Границы Ctags · строки 352–356

```
354 Объявляет — const TUniquePtr<FBroadcastChannelInfo>* ChannelInfo = BroadcastChannelInfosByName.Find(InChannelName);
355 Возвращает ChannelInfo ? *(*ChannelInfo).Get() : *BroadcastChannelInfosByName.Add(InChannelName, MakeUnique<FBroadcastChannelInfo>()).Get()
```

<a id="sym-836164"></a>

## FAvaPlaybackClient::FServerInfo::GetBroadcastChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 358 · function

```
const FBroadcastChannelInfo * FAvaPlaybackClient::FServerInfo::GetBroadcastChannelInfo(const FString & InChannelName) const
```

AST · строки 358–362

```
360 Объявляет — const TUniquePtr<FBroadcastChannelInfo>* ChannelInfo = BroadcastChannelInfosByName.Find(InChannelName);
361 Возвращает ChannelInfo ? ChannelInfo->Get() : nullptr
```

<a id="sym-836165"></a>

## FAvaPlaybackClient::FServerInfo::GetOrCreatePlaybackChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 364 · function

```
FPlaybackChannelInfo * FAvaPlaybackClient::FServerInfo::GetOrCreatePlaybackChannelInfo(const FString & InChannelName)
```

AST · строки 364–368

```
366 Объявляет — const TUniquePtr<FPlaybackChannelInfo>* ChannelInfo = PlaybackChannelInfosByName.Find(InChannelName);
367 Возвращает ChannelInfo ? (*ChannelInfo).Get() : PlaybackChannelInfosByName.Add(InChannelName, MakeUnique<FPlaybackChannelInfo>()).Get()
```

<a id="sym-836166"></a>

## FAvaPlaybackClient::FServerInfo::GetPlaybackChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 370 · function

```
const FPlaybackChannelInfo * FAvaPlaybackClient::FServerInfo::GetPlaybackChannelInfo(const FString & InChannelName) const
```

AST · строки 370–374

```
372 Объявляет — const TUniquePtr<FPlaybackChannelInfo>* ChannelInfo = PlaybackChannelInfosByName.Find(InChannelName);
373 Возвращает ChannelInfo ? (*ChannelInfo).Get() : nullptr
```

<a id="sym-836167"></a>

## FAvaPlaybackClient::FServerInfo::GetPlaybackChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 376 · function

```
FPlaybackChannelInfo * FAvaPlaybackClient::FServerInfo::GetPlaybackChannelInfo(const FString & InChannelName)
```

AST · строки 376–380

```
378 Объявляет — const TUniquePtr<FPlaybackChannelInfo>* ChannelInfo = PlaybackChannelInfosByName.Find(InChannelName);
379 Возвращает ChannelInfo ? (*ChannelInfo).Get() : nullptr
```

<a id="sym-836168"></a>

## FAvaPlaybackClient::FServerInfo::GetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 383 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClient::FServerInfo::GetInstanceStatus(const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 383–388

```
386 Объявляет — const FPlaybackChannelInfo* ChannelInfo = GetPlaybackChannelInfo(InChannelName);
387 Возвращает ChannelInfo ? ChannelInfo->GetInstanceStatus(InInstanceId, InAssetPath) : TOptional<EAvaPlaybackStatus>()
```

<a id="sym-836169"></a>

## FAvaPlaybackClient::FServerInfo::RemoveInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 390 · function

```
void FAvaPlaybackClient::FServerInfo::RemoveInstanceInfo(const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath)
```

AST · строки 390–396

```
392 Если (FPlaybackChannelInfo* ChannelInfo = GetPlaybackChannelInfo(InChannelName))
394   Вызывает ChannelInfo->RemoveInstanceInfo(InInstanceId, InAssetPath)
```

<a id="sym-836170"></a>

## FAvaPlaybackClient::FServerInfo::SetInstanceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 398 · function

```
void FAvaPlaybackClient::FServerInfo::SetInstanceStatus(const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

AST · строки 398–405

```
401 Если (FPlaybackChannelInfo* ChannelInfo = GetOrCreatePlaybackChannelInfo(InChannelName))
403   Вызывает ChannelInfo->SetInstanceStatus(InInstanceId, InAssetPath, InStatus)
```

<a id="sym-836171"></a>

## FAvaPlaybackClient::FServerInfo::GetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 407 · function

```
const FString * FAvaPlaybackClient::FServerInfo::GetInstanceUserData(const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath) const
```

AST · строки 407–411

```
409 Объявляет — const FPlaybackChannelInfo* ChannelInfo = GetPlaybackChannelInfo(InChannelName);
410 Возвращает ChannelInfo ? ChannelInfo->GetInstanceUserData(InInstanceId, InAssetPath) : nullptr
```

<a id="sym-836172"></a>

## FAvaPlaybackClient::FServerInfo::SetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 413 · function

```
void FAvaPlaybackClient::FServerInfo::SetInstanceUserData(const FString & InChannelName,const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InUserData)
```

AST · строки 413–419

```
415 Если (FPlaybackChannelInfo* ChannelInfo = GetOrCreatePlaybackChannelInfo(InChannelName))
417   Вызывает ChannelInfo->SetInstanceUserData(InInstanceId, InAssetPath, InUserData)
```

<a id="sym-836173"></a>

## FAvaPlaybackClient::FServerInfo::GetPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 421 · function

```
TOptional<EAvaPlaybackAssetStatus> FAvaPlaybackClient::FServerInfo::GetPlaybackAssetStatus(const FSoftObjectPath & InAssetPath) const
```

AST · строки 421–425

```
423 Объявляет — const EAvaPlaybackAssetStatus* FoundStatus = PlaybackAssetStatuses.Find(InAssetPath);
424 Возвращает FoundStatus ? TOptional(*FoundStatus) : TOptional<EAvaPlaybackAssetStatus>()
```

<a id="sym-836174"></a>

## FAvaPlaybackClient::FServerInfo::SetPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 427 · function

```
void FAvaPlaybackClient::FServerInfo::SetPlaybackAssetStatus(const FSoftObjectPath & InAssetPath,EAvaPlaybackAssetStatus InStatus)
```

Передаёт управление PlaybackAssetStatuses.Add с аргументами InAssetPath, InStatus. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает PlaybackAssetStatuses.Add(InAssetPath, InStatus)
```

<a id="sym-836175"></a>

## FAvaPlaybackClient::FServerInfo::AddTimeout

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 435 · function

```
void FAvaPlaybackClient::FServerInfo::AddTimeout(const FDateTime & InNewTimeout)
```

AST · строки 435–441

```
437 Если (!PingTimeout || InNewTimeout < PingTimeout.GetValue())
439   Записывает в PingTimeout значение InNewTimeout
```

<a id="sym-836176"></a>

## FAvaPlaybackClient::FServerInfo::HasTimedOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 446 · function

```
bool FAvaPlaybackClient::FServerInfo::HasTimedOut(const FDateTime & InNow) const
```

AST · строки 446–449

```
448 Возвращает PingTimeout && InNow > PingTimeout.GetValue()
```

<a id="sym-836177"></a>

## FAvaPlaybackClient::FServerInfo::ResetPingTimeout

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 455 · function

```
void FAvaPlaybackClient::FServerInfo::ResetPingTimeout()
```

Передаёт управление PingTimeout.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает PingTimeout.Reset()
```

<a id="sym-836178"></a>

## FAvaPlaybackClient::GetOrCreateServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 463 · prototype

```
FServerInfo & FAvaPlaybackClient::GetOrCreateServerInfo(const FString & InServerName,const FMessageAddress & InSenderAddress,bool * bOutCreated=nullptr)
```

[Разбор связанной реализации](symbols-0837.md#sym-836060)

<a id="sym-836179"></a>

## FAvaPlaybackClient::GetServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 464 · function

```
FServerInfo * FAvaPlaybackClient::GetServerInfo(const FString & InServerName)
```

AST · строки 464–468

```
466 Объявляет — const TSharedPtr<FServerInfo>* ServerInfo = Servers.Find(InServerName);
467 Возвращает ServerInfo ? (*ServerInfo).Get() : nullptr
```

<a id="sym-836180"></a>

## FAvaPlaybackClient::GetServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 469 · function

```
const FServerInfo * FAvaPlaybackClient::GetServerInfo(const FString & InServerName) const
```

AST · строки 469–473

```
471 Объявляет — const TSharedPtr<FServerInfo>* ServerInfo = Servers.Find(InServerName);
472 Возвращает ServerInfo ? (*ServerInfo).Get() : nullptr
```

<a id="sym-836181"></a>

## FAvaPlaybackClient::ForAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 475 · prototype

```
void FAvaPlaybackClient::ForAllServers(TFunctionRef<void (FServerInfo &)> InFunction)
```

[Разбор связанной реализации](symbols-0837.md#sym-836061)

<a id="sym-836182"></a>

## FAvaPlaybackClient::ForAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 476 · prototype

```
void FAvaPlaybackClient::ForAllServers(TFunctionRef<void (const FServerInfo &)> InFunction) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836062)

<a id="sym-836183"></a>

## FAvaPlaybackClient::OnServerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 477 · prototype

```
void FAvaPlaybackClient::OnServerAdded(const FServerInfo & InServerInfo)
```

[Разбор связанной реализации](symbols-0837.md#sym-836063)

<a id="sym-836184"></a>

## FAvaPlaybackClient::OnServerRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 478 · prototype

```
void FAvaPlaybackClient::OnServerRemoved(const FServerInfo & InRemovedServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836064)

<a id="sym-836185"></a>

## FAvaPlaybackClient::GetChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 479 · prototype

```
const FBroadcastChannelInfo * FAvaPlaybackClient::GetChannelInfo(const FString & InServerName,const FString & InChannelName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-836186"></a>

## FAvaPlaybackClient::GetPlaybackStatusRequestKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.h, строка 484 · function

```
FString FAvaPlaybackClient::GetPlaybackStatusRequestKey(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName)
```

AST · строки 484–487

```
486 Возвращает InChannelName + InInstanceId.ToString() + InAssetPath.ToString()
```

<a id="sym-836187"></a>

## UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDelegates.cpp, строка 16 · function

```
FOnConnectionEvent & UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent()
```

Границы Ctags · строки 16–19

```
18 Возвращает Private::OnConnectionEvent
```

<a id="sym-836188"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDelegates.cpp, строка 21 · function

```
FOnPlaybackStatusChanged & UE::AvaPlaybackClient::Delegates::GetOnPlaybackStatusChanged()
```

Границы Ctags · строки 21–24

```
23 Возвращает Private::OnPlaybackStatusChanged
```

<a id="sym-836189"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackAssetStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDelegates.cpp, строка 26 · function

```
FOnPlaybackAssetStatusChanged & UE::AvaPlaybackClient::Delegates::GetOnPlaybackAssetStatusChanged()
```

Границы Ctags · строки 26–29

```
28 Возвращает Private::OnPlaybackAssetStatusChanged
```

<a id="sym-836190"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDelegates.cpp, строка 31 · function

```
FOnPlaybackSequenceEvent & UE::AvaPlaybackClient::Delegates::GetOnPlaybackSequenceEvent()
```

Границы Ctags · строки 31–34

```
33 Возвращает Private::OnPlaybackSequenceEvent
```

<a id="sym-836191"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDelegates.cpp, строка 36 · function

```
FOnPlaybackTransitionEvent & UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent()
```

Границы Ctags · строки 36–39

```
38 Возвращает Private::OnPlaybackTransitionEvent
```

<a id="sym-836192"></a>

## FAvaPlaybackClientDummy::GetNumConnectedServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 14 · function

```
int32 FAvaPlaybackClientDummy::GetNumConnectedServers() const
```

AST · строки 14–14

```
14 Возвращает 0
```

<a id="sym-836193"></a>

## FAvaPlaybackClientDummy::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 15 · function

```
TArray<FString> FAvaPlaybackClientDummy::GetServerNames() const
```

AST · строки 15–15

```
15 Возвращает TArray<FString>()
```

<a id="sym-836194"></a>

## FAvaPlaybackClientDummy::GetServerAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 16 · function

```
FMessageAddress FAvaPlaybackClientDummy::GetServerAddress(const FString & InServerName) const
```

AST · строки 16–21

```
18 Объявляет — FMessageAddress InvalidAddress;
19 Вызывает InvalidAddress.Invalidate()
20 Возвращает InvalidAddress
```

<a id="sym-836195"></a>

## FAvaPlaybackClientDummy::HasServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 22 · function

```
bool FAvaPlaybackClientDummy::HasServerUserData(const FString & InServerName,const FString & InKey) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-836196"></a>

## FAvaPlaybackClientDummy::GetServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 23 · function

```
const FString & FAvaPlaybackClientDummy::GetServerUserData(const FString & InServerName,const FString & InKey) const
```

Границы Ctags · строки 23–23

```
23 Возвращает EmptyString
```

<a id="sym-836197"></a>

## FAvaPlaybackClientDummy::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 24 · function

```
bool FAvaPlaybackClientDummy::HasUserData(const FString & InKey) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-836198"></a>

## FAvaPlaybackClientDummy::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 25 · function

```
const FString & FAvaPlaybackClientDummy::GetUserData(const FString & InKey) const
```

Границы Ctags · строки 25–25

```
25 Возвращает EmptyString
```

<a id="sym-836199"></a>

## FAvaPlaybackClientDummy::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 26 · function

```
void FAvaPlaybackClientDummy::SetUserData(const FString & InKey,const FString & InData)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-836200"></a>

## FAvaPlaybackClientDummy::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 27 · function

```
void FAvaPlaybackClientDummy::RemoveUserData(const FString & InKey)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-836201"></a>

## FAvaPlaybackClientDummy::BroadcastStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 28 · function

```
void FAvaPlaybackClientDummy::BroadcastStatCommand(const FString & InCommand,bool bInBroadcastLocalState)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-836202"></a>

## FAvaPlaybackClientDummy::RequestPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 29 · function

```
void FAvaPlaybackClientDummy::RequestPlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InChannelOrServerName,bool bInForceRefresh)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-836203"></a>

## FAvaPlaybackClientDummy::RequestPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 30 · function

```
void FAvaPlaybackClientDummy::RequestPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackAction InAction,const FString & InArguments)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-836204"></a>

## FAvaPlaybackClientDummy::RequestAnimPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 31 · function

```
void FAvaPlaybackClientDummy::RequestAnimPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-836205"></a>

## FAvaPlaybackClientDummy::RequestAnimAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 32 · function

```
void FAvaPlaybackClientDummy::RequestAnimAction(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InAnimationName,EAvaPlaybackAnimAction InAction)
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-836206"></a>

## FAvaPlaybackClientDummy::RequestRemoteControlUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 33 · function

```
void FAvaPlaybackClientDummy::RequestRemoteControlUpdate(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlayableRemoteControlValues & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-836207"></a>

## FAvaPlaybackClientDummy::RequestPlayableTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 34 · function

```
void FAvaPlaybackClientDummy::RequestPlayableTransitionStart(const FGuid & InTransitionId,TArray<FGuid> && InEnterInstanceIds,TArray<FGuid> && InPlayingInstanceIds,TArray<FGuid> && InExitInstanceIds,TArray<FAvaPlayableRemoteControlValues> && InEnterValues,const FName & InChannelName,EAvaPlayableTransitionFlags InTransitionFlags)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-836208"></a>

## FAvaPlaybackClientDummy::RequestPlayableTransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 35 · function

```
void FAvaPlaybackClientDummy::RequestPlayableTransitionStop(const FGuid & InTransitionId,const FName & InChannelName)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-836209"></a>

## FAvaPlaybackClientDummy::RequestBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 36 · function

```
void FAvaPlaybackClientDummy::RequestBroadcast(const FString & InProfile,const FName & InChannel,const TArray<UMediaOutput * > & InRemoteMediaOutputs,EAvaBroadcastAction InAction,const FString & InServerName)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-836210"></a>

## FAvaPlaybackClientDummy::IsMediaOutputRemoteFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 37 · function

```
bool FAvaPlaybackClientDummy::IsMediaOutputRemoteFallback(const UMediaOutput * InMediaOutput)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-836211"></a>

## FAvaPlaybackClientDummy::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 38 · function

```
EAvaBroadcastIssueSeverity FAvaPlaybackClientDummy::GetMediaOutputIssueSeverity(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

AST · строки 38–38

```
38 Возвращает EAvaBroadcastIssueSeverity::None
```

<a id="sym-836212"></a>

## FAvaPlaybackClientDummy::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 39 · function

```
const TArray<FString> & FAvaPlaybackClientDummy::GetMediaOutputIssueMessages(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

Границы Ctags · строки 39–39

```
39 Возвращает EmptyStringArray
```

<a id="sym-836213"></a>

## FAvaPlaybackClientDummy::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 40 · function

```
EAvaBroadcastOutputState FAvaPlaybackClientDummy::GetMediaOutputState(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

AST · строки 40–40

```
40 Возвращает EAvaBroadcastOutputState::Error
```

<a id="sym-836214"></a>

## FAvaPlaybackClientDummy::HasAnyServerOnlineForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 41 · function

```
bool FAvaPlaybackClientDummy::HasAnyServerOnlineForChannel(const FName & InChannelName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-836215"></a>

## FAvaPlaybackClientDummy::GetOnlineServersForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 42 · function

```
TArray<FString> FAvaPlaybackClientDummy::GetOnlineServersForChannel(const FName & InChannelName) const
```

AST · строки 42–42

```
42 Возвращает TArray<FString>()
```

<a id="sym-836216"></a>

## FAvaPlaybackClientDummy::GetRemotePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 43 · function

```
TOptional<EAvaPlaybackStatus> FAvaPlaybackClientDummy::GetRemotePlaybackStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

AST · строки 43–46

```
45 Возвращает EAvaPlaybackStatus::Unknown
```

<a id="sym-836217"></a>

## FAvaPlaybackClientDummy::GetRemotePlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 47 · function

```
const FString * FAvaPlaybackClientDummy::GetRemotePlaybackUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–50

```
49 Возвращает nullptr
```

<a id="sym-836218"></a>

## FAvaPlaybackClientDummy::GetRemotePlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClientDummy.h, строка 51 · function

```
TOptional<EAvaPlaybackAssetStatus> FAvaPlaybackClientDummy::GetRemotePlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InServerName) const
```

AST · строки 51–54

```
53 Возвращает EAvaPlaybackAssetStatus::Unknown
```

<a id="sym-836219"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaPlayback)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-836220"></a>

## UE::AvaPlaybackGraph::Private::GetLoadOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 30 · function

```
const FString & UE::AvaPlaybackGraph::Private::GetLoadOptions(UAvaPlaybackNode * InPlaybackNode)
```

Границы Ctags · строки 30–38

```
32 Если (UAvaPlaybackNodePlayer* PlayerNode = Cast<UAvaPlaybackNodePlayer>(InPlaybackNode))
34   Возвращает PlayerNode->GetLoadOptions()
36 Объявляет — static FString Empty;
37 Возвращает Empty
```

<a id="sym-836221"></a>

## UAvaPlaybackGraph::~UAvaPlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 41 · function

```
UAvaPlaybackGraph::~UAvaPlaybackGraph()
```

AST · строки 41–44

```
43 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
```

<a id="sym-836222"></a>

## UAvaPlaybackGraph::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 46 · function

```
void UAvaPlaybackGraph::Play()
```

AST · строки 46–57

```
48 Если (!FAvaBroadcastOutputChannel::GetOnChannelChanged().IsBoundToObject(this))
50   Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddUObject(this, &UAvaPlaybackGraph::OnChannelChanged)
53 Если (!IsPlaying())
55   Вызывает SetIsPlaying(true)
```

<a id="sym-836223"></a>

## UAvaPlaybackGraph::LoadInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 59 · function

```
void UAvaPlaybackGraph::LoadInstances()
```

AST · строки 59–72

```
62 Вызывает ConditionalResolvePlaybackSettings()
64 Перебор — for (TPair<FName, FAvaPlaybackChannelParameters>& Playback : PlaybackSettings)
67   Перебор — for (const FAvaPlaybackPlayerParameters& Player : Playback.Value.Players)
69     Вызывает FindOrLoadPlayable(Player.Asset, ResolveChannelName(Playback.Key), UE::AvaPlaybackGraph::Private::GetLoadOptions(Player.Node.Get()))
```

<a id="sym-836224"></a>

## UAvaPlaybackGraph::UnloadInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 75 · function

```
void UAvaPlaybackGraph::UnloadInstances(EAvaPlaybackUnloadOptions InUnloadOptions)
```

AST · строки 75–94

```
81 Объявляет — const bool bIsForceImmediate = EnumHasAnyFlags(InUnloadOptions, EAvaPlaybackUnloadOptions::ForceImmediate);
83 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
85   Объявляет — TArray<UAvaPlayable*> Playables;
86   Вызывает ChannelPlayableGroup.Value.GetAllPlayables(Playables)
88   Перебор — for (UAvaPlayable* Playable : Playables)
90     Объявляет — FSoftObjectPath SourceAsset = Playable->GetSourceAssetPath();
91     Вызывает UnloadAndRemovePlayable(Playable, SourceAsset, ChannelPlayableGroup.Key, bIsForceImmediate)
```

<a id="sym-836225"></a>

## UAvaPlaybackGraph::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 96 · function

```
void UAvaPlaybackGraph::Stop(EAvaPlaybackStopOptions InStopOptions)
```

AST · строки 96–133

```
98 Объявляет — const bool bIsForceImmediate = EnumHasAnyFlags(InStopOptions, EAvaPlaybackStopOptions::ForceImmediate);
99 Объявляет — const bool bIsUnload = EnumHasAnyFlags(InStopOptions, EAvaPlaybackStopOptions::Unload);
100 Объявляет — bool bIsShuttingDown = false;
101 Если (const TSharedPtr<FAvaPlaybackManager> PlaybackManager = PlaybackManagerWeak.Pin())
103   Записывает в bIsShuttingDown значение PlaybackManager->IsShuttingDown()
110 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
112   Объявляет — TArray<UAvaPlayable*> Playables;
113   Вызывает ChannelPlayableGroup.Value.GetAllPlayables(Playables)
115   Перебор — for (UAvaPlayable* Playable : Playables)
120     Вызывает Playable->EndPlay(EAvaPlayableEndPlayOptions::None)
122     Если (bIsUnload)
124       Объявляет — FSoftObjectPath SourceAsset = Playable->GetSourceAssetPath();
125       Вызывает UnloadAndRemovePlayable(Playable, SourceAsset, ChannelPlayableGroup.Key, bIsForceImmediate)
130 Вызывает PlaybackSettings.Reset()
131 Вызывает PreviousPlaybackSettings.Reset()
132 Вызывает SetIsPlaying(false)
```

<a id="sym-836226"></a>

## UAvaPlaybackGraph::SetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 135 · function

```
void UAvaPlaybackGraph::SetPlaybackManager(const TSharedPtr<FAvaPlaybackManager> & InPlaybackManager)
```

AST · строки 135–149

```
137 Записывает в PlaybackManagerWeak значение InPlaybackManager
139 Если (IsManaged())
143   Вызывает UnregisterTickDelegate()
145 Иначе
145   Если (IsPlaying() && !TickDelegateHandle.IsValid())
147     Вызывает RegisterTickDelegate()
```

<a id="sym-836227"></a>

## UAvaPlaybackGraph::GetFirstPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 151 · function

```
UAvaPlayable * UAvaPlaybackGraph::GetFirstPlayable() const
```

AST · строки 151–161

```
153 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
155   Если (UAvaPlayable* Playable = ChannelPlayableGroup.Value.GetFirstPlayable())
157     Возвращает Playable
160 Возвращает nullptr
```

<a id="sym-836228"></a>

## UAvaPlaybackGraph::GetAllPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 163 · function

```
void UAvaPlaybackGraph::GetAllPlayables(TArray<UAvaPlayable * > & OutPlayables) const
```

AST · строки 163–169

```
165 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
167   Вызывает ChannelPlayableGroup.Value.GetAllPlayables(OutPlayables)
```

<a id="sym-836229"></a>

## UAvaPlaybackGraph::ForEachPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 171 · function

```
void UAvaPlaybackGraph::ForEachPlayable(TFunctionRef<void (const UAvaPlayable *)> InFunction) const
```

AST · строки 171–177

```
173 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
175   Вызывает ChannelPlayableGroup.Value.ForEachPlayable(InFunction)
```

<a id="sym-836230"></a>

## UAvaPlaybackGraph::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 179 · function

```
bool UAvaPlaybackGraph::HasPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 179–189

```
181 Перебор — for (const TPair<FName, FAvaPlaybackPlayableGroup>& ChannelPlayableGroup : ChannelPlayableGroups)
183   Если (ChannelPlayableGroup.Value.HasPlayable(InPlayable))
185     Возвращает true
188 Возвращает false
```

<a id="sym-836231"></a>

## UAvaPlaybackGraph::FindPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 191 · function

```
UAvaPlayable * UAvaPlaybackGraph::FindPlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName) const
```

AST · строки 191–195

```
193 Объявляет — const FAvaPlaybackPlayableGroup* ChannelPlayableGroup = ChannelPlayableGroups.Find(InChannelName);
194 Возвращает ChannelPlayableGroup ? ChannelPlayableGroup->FindPlayable(InSourceAssetPath) : nullptr
```

<a id="sym-836232"></a>

## UAvaPlaybackGraph::FindOrLoadPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 197 · function

```
UAvaPlayable * UAvaPlaybackGraph::FindOrLoadPlayable(const FAvaSoftAssetPtr & InSourceAsset,const FName & InChannelName,const FString & InLoadOptions)
```

AST · строки 197–219

```
199 Объявляет — FAvaPlaybackPlayableGroup* ChannelPlayableGroup = ChannelPlayableGroups.Find(InChannelName);
200 Если (!ChannelPlayableGroup)
202   Записывает в ChannelPlayableGroup значение &ChannelPlayableGroups.Add(InChannelName, FAvaPlaybackPlayableGroup())
205 Если (const TObjectPtr<UAvaPlayable>* FoundPlayable = ChannelPlayableGroup->Playables.Find(InSourceAsset.ToSoftObjectPath()))
207   Возвращает *FoundPlayable
211 Объявляет — UAvaPlayable* NewPlayable = UAvaPlayable::Create(this, {GetPlayableGroupManager(), InSourceAsset, InChannelName});
212 Если (NewPlayable)
214   Вызывает ChannelPlayableGroup->Playables.Add(InSourceAsset.ToSoftObjectPath(), NewPlayable)
215   Вызывает OnPlayableCreated.Broadcast(this, NewPlayable)
216   Вызывает NewPlayable->LoadAsset(InSourceAsset, false, InLoadOptions)
218 Возвращает NewPlayable
```

<a id="sym-836233"></a>

## UAvaPlaybackGraph::RemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 221 · function

```
void UAvaPlaybackGraph::RemovePlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName)
```

AST · строки 221–227

```
223 Если (FAvaPlaybackPlayableGroup* ChannelPlayableGroup = ChannelPlayableGroups.Find(InChannelName))
225   Вызывает ChannelPlayableGroup->Playables.Remove(InSourceAssetPath)
```

<a id="sym-836234"></a>

## UAvaPlaybackGraph::UnloadAndRemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 229 · function

```
bool UAvaPlaybackGraph::UnloadAndRemovePlayable(UAvaPlayable * InPlayable,const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName,bool bInForceImmediate)
```

AST · строки 229–241

```
231 Объявляет — bool bWorldUnloaded = false;
232 Если (InPlayable)
234   Вызывает InPlayable->UnloadAsset()
235   Вызывает InPlayable->GetPlayableGroup()->UnregisterPlayable(InPlayable)
237   Записывает в bWorldUnloaded значение InPlayable->GetPlayableGroup()->ConditionalRequestUnloadWorld(bInForceImmediate)
239 Вызывает RemovePlayable(InSourceAssetPath, InChannelName)
240 Возвращает bWorldUnloaded
```

<a id="sym-836235"></a>

## UAvaPlaybackGraph::UnloadAndRemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 243 · function

```
bool UAvaPlaybackGraph::UnloadAndRemovePlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName,bool bInForceImmediate)
```

AST · строки 243–246

```
245 Возвращает UnloadAndRemovePlayable(FindPlayable(InSourceAssetPath, InChannelName), InSourceAssetPath, InChannelName, bInForceImmediate)
```

<a id="sym-836236"></a>

## UAvaPlaybackGraph::GetActiveGameInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 248 · function

```
TArray<UAvaGameInstance * > UAvaPlaybackGraph::GetActiveGameInstances() const
```

AST · строки 248–272

```
250 Объявляет — TArray<UAvaGameInstance*> OutGameInstances;
252 Если (IsPlaying())
255   Перебор — for (const TPair<FName, FAvaPlaybackChannelParameters>& Playback : PlaybackSettings)
257     Объявляет — FName ChannelName = ResolveChannelName(Playback.Key);
258     Перебор — for (const FAvaPlaybackPlayerParameters& Player : Playback.Value.Players)
260       Объявляет — const UAvaPlayable* Playable = FindPlayable(Player.Asset.ToSoftObjectPath(), ChannelName);
261       Если (Playable && Playable->GetPlayableGroup())
263         Если (UAvaGameInstance* AvaGameInstance = Cast<UAvaGameInstance>(Playable->GetPlayableGroup()->GetGameInstance()))
265           Вызывает OutGameInstances.AddUnique(AvaGameInstance)
271 Возвращает OutGameInstances
```

<a id="sym-836237"></a>

## UAvaPlaybackGraph::HasPlayerNodeForSourceAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 274 · function

```
bool UAvaPlaybackGraph::HasPlayerNodeForSourceAsset(const FSoftObjectPath & InSourceAssetPath) const
```

AST · строки 274–284

```
276 Перебор — for (const TObjectPtr<UAvaPlaybackNodePlayer>& PlayerNode : PlayerNodes)
278   Если (PlayerNode && PlayerNode->GetAssetPath() == InSourceAssetPath)
280     Возвращает true
283 Возвращает false
```

<a id="sym-836238"></a>

## UAvaPlaybackGraph::SetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 286 · function

```
void UAvaPlaybackGraph::SetPlayableGroupManager(UAvaPlayableGroupManager * InPlayableGroupManager)
```

Выполняет присваивание PlayableGroupManager из InPlayableGroupManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в PlayableGroupManager значение InPlayableGroupManager
```

<a id="sym-836239"></a>

## UAvaPlaybackGraph::GetGlobalPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 291 · function

```
UAvaPlayableGroupManager * UAvaPlaybackGraph::GetGlobalPlayableGroupManager()
```

AST · строки 291–294

```
293 Возвращает IAvaMediaModule::Get().GetLocalPlaybackManager().GetPlayableGroupManager()
```

<a id="sym-836240"></a>

## UAvaPlaybackGraph::DryRunGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 296 · function

```
void UAvaPlaybackGraph::DryRunGraph(bool bDeferredExecution)
```

AST · строки 296–319

```
298 Если (bDeferredExecution)
301   Если (!bAsyncDryRunRequested && !bIsDryRunningGraph)
303     Записывает в bAsyncDryRunRequested значение true
305     Объявляет — TWeakObjectPtr<UAvaPlaybackGraph> ThisWeak(this);
306     Вызывает AsyncTask(ENamedThreads::GameThread, [ThisWeak]() { if (ThisWeak.IsValid()) { ThisWeak->DryRunGraphInternal(); } })
315 Иначе
317   Вызывает DryRunGraphInternal()
```

<a id="sym-836241"></a>

## UAvaPlaybackGraph::DryRunGraph::__anon4daf31590102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 307 · function

```
UAvaPlaybackGraph::DryRunGraph::__anon4daf31590102()
```

Лямбда AST · строки 307–312

```
306 Захват лямбды — [ThisWeak]
308 Если (ThisWeak.IsValid())
310   Вызывает ThisWeak->DryRunGraphInternal()
```

<a id="sym-836242"></a>

## UAvaPlaybackGraph::GetChannelNamesForIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 321 · function

```
TArray<FName> UAvaPlaybackGraph::GetChannelNamesForIndices(const TArray<int32> & InChannelIndices) const
```

AST · строки 321–343

```
323 Объявляет — TArray<FName> OutChannelNames;
324 Если (IsPreviewOnly())
326   Вызывает OutChannelNames.Reserve(1)
327   Вызывает OutChannelNames.Add(PreviewChannelName)
329 Иначе
329   Если (InChannelIndices.Num() > 0)
331     Объявляет — const UAvaBroadcast& AvaBroadcast = UAvaBroadcast::Get();
332     Вызывает OutChannelNames.Reserve(InChannelIndices.Num())
333     Перебор — for (const int32 ChannelIndex : InChannelIndices)
335       Объявляет — const FName ChannelFName = AvaBroadcast.GetChannelName(ChannelIndex);
336       Если (!ChannelFName.IsNone())
338         Вызывает OutChannelNames.Add(ChannelFName)
342 Возвращает OutChannelNames
```

<a id="sym-836243"></a>

## UAvaPlaybackGraph::DryRunGraphInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 345 · function

```
void UAvaPlaybackGraph::DryRunGraphInternal()
```

AST · строки 345–385

```
348 Записывает в bAsyncDryRunRequested значение false
350 Если (!bIsDryRunningGraph)
352   Объявляет — TGuardValue<bool> Guard(bIsDryRunningGraph, true);
353   Если (RootNode)
355     Объявляет — TSet<UAvaPlaybackNode*> SeenNodes;
356     Объявляет — TArray<UAvaPlaybackNode*> RemainingNodes;
358     Объявляет — auto NotifyDryRun = [this, &SeenNodes, &RemainingNodes](void(UAvaPlaybackNode::*ExecFunc)()) { //Reset but not deallocate the Memory that was used when previous NotifyDryRuns were called RemainingNodes.Reset(); SeenNodes.Reset(); RemainingNodes.Add(RootNode); while (RemainingNodes.Num() > 0) { UAvaPlaybackNode* const Node = RemainingNodes.Pop(); if (Node && !SeenNodes.Contains(Node)) { SeenNodes.Add(Node); (*Node.*ExecFunc)(); RemainingNodes.Append(Node->GetChildNodes()); } } };
378     Объявляет — TArray<UAvaPlaybackNode*> Ancestors;
380     Вызывает NotifyDryRun(&UAvaPlaybackNode::PreDryRun)
381     Вызывает RootNode->DryRunNode(Ancestors)
382     Вызывает NotifyDryRun(&UAvaPlaybackNode::PostDryRun)
```

<a id="sym-836244"></a>

## UAvaPlaybackGraph::DryRunGraphInternal::__anon4daf31590202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 359 · function

```
UAvaPlaybackGraph::DryRunGraphInternal::__anon4daf31590202(void(UAvaPlaybackNode::*ExecFunc)())
```

Лямбда AST · строки 359–376

```
358 Захват лямбды — [this, &SeenNodes, &RemainingNodes]
361 Вызывает RemainingNodes.Reset()
362 Вызывает SeenNodes.Reset()
364 Вызывает RemainingNodes.Add(RootNode)
366 Цикл с условием — while (RemainingNodes.Num() > 0)
368   Объявляет — UAvaPlaybackNode* const Node = RemainingNodes.Pop();
369   Если (Node && !SeenNodes.Contains(Node))
371     Вызывает SeenNodes.Add(Node)
372     Вызывает (*Node.*ExecFunc)()
373     Вызывает RemainingNodes.Append(Node->GetChildNodes())
```

<a id="sym-836245"></a>

## UAvaPlaybackGraph::RegisterTickDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 387 · function

```
void UAvaPlaybackGraph::RegisterTickDelegate()
```

AST · строки 387–393

```
389 Если (ensure(!TickDelegateHandle.IsValid()))
391   Записывает в TickDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &UAvaPlaybackGraph::OnEndFrameTick)
```

<a id="sym-836246"></a>

## UAvaPlaybackGraph::UnregisterTickDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 395 · function

```
void UAvaPlaybackGraph::UnregisterTickDelegate()
```

AST · строки 395–402

```
397 Если (TickDelegateHandle.IsValid())
399   Вызывает FCoreDelegates::OnEndFrame.Remove(TickDelegateHandle)
400   Вызывает TickDelegateHandle.Reset()
```

<a id="sym-836247"></a>

## UAvaPlaybackGraph::OnEndFrameTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 404 · function

```
void UAvaPlaybackGraph::OnEndFrameTick()
```

AST · строки 404–407

```
406 Вызывает Tick(FApp::GetDeltaTime())
```

<a id="sym-836248"></a>

## UAvaPlaybackGraph::ConditionalResolvePlaybackSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 409 · function

```
void UAvaPlaybackGraph::ConditionalResolvePlaybackSettings()
```

AST · строки 409–415

```
411 Если (PlaybackSettings.IsEmpty() && IsValid(RootNode))
413   Вызывает RootNode->TickRoot(0.016f, PlaybackSettings)
```

<a id="sym-836249"></a>

## UAvaPlaybackGraph::SetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 417 · function

```
void UAvaPlaybackGraph::SetRootNode(UAvaPlaybackNodeRoot * InRoot)
```

AST · строки 417–423

```
419 Если (IsValid(InRoot) && !IsValid(RootNode))
421   Записывает в RootNode значение InRoot
```

<a id="sym-836250"></a>

## UAvaPlaybackGraph::AddPlayerNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 425 · function

```
void UAvaPlaybackGraph::AddPlayerNode(UAvaPlaybackNodePlayer * InPlayer)
```

AST · строки 425–431

```
427 Если (IsValid(InPlayer))
429   Вызывает PlayerNodes.AddUnique(InPlayer)
```

<a id="sym-836251"></a>

## UAvaPlaybackGraph::GetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 433 · function

```
UAvaPlaybackNodeRoot * UAvaPlaybackGraph::GetRootNode() const
```

AST · строки 433–436

```
435 Возвращает RootNode
```

<a id="sym-836252"></a>

## UAvaPlaybackGraph::AddPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 438 · function

```
void UAvaPlaybackGraph::AddPlaybackNode(UAvaPlaybackNode * Node)
```

AST · строки 438–446

```
441 Вызывает Node->Rename(nullptr, this)
443 Ветка препроцессора — #if WITH_EDITORONLY_DATA
444   Вызывает PlaybackNodes.Add(Node)
```

<a id="sym-836253"></a>

## UAvaPlaybackGraph::RemovePlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 448 · function

```
void UAvaPlaybackGraph::RemovePlaybackNode(UAvaPlaybackNode * Node)
```

AST · строки 448–453

```
450 Ветка препроцессора — #if WITH_EDITORONLY_DATA
451   Вызывает PlaybackNodes.Remove(Node)
```

<a id="sym-836254"></a>

## UAvaPlaybackGraph::StopPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 455 · function

```
void UAvaPlaybackGraph::StopPlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName)
```

AST · строки 455–461

```
457 Если (UAvaPlayable* const Playable = FindPlayable(InSourceAssetPath, InChannelName))
459   Вызывает Playable->EndPlay(EAvaPlayableEndPlayOptions::None)
```

<a id="sym-836255"></a>

## UAvaPlaybackGraph::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 463 · function

```
void UAvaPlaybackGraph::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,const FName & InChannelName,const FString & InLoadOptions)
```

Передаёт управление FindOrLoadPlayable с аргументами InSourceAsset, InChannelName, InLoadOptions. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает FindOrLoadPlayable(InSourceAsset, InChannelName, InLoadOptions)
```

<a id="sym-836256"></a>

## UAvaPlaybackGraph::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 468 · function

```
void UAvaPlaybackGraph::Tick(float DeltaTime)
```

AST · строки 468–555

```
470 Если (bIsTicking)
472   Завершает вызов без значения
474 Объявляет — TGuardValue TickGuard(bIsTicking, true);
476 Если (!IsValid(RootNode))
478   Завершает вызов без значения
482 Записывает в PreviousPlaybackSettings значение PlaybackSettings
485 Перебор — for (TPair<FName, FAvaPlaybackChannelParameters>& Playback : PlaybackSettings)
487   Вызывает Playback.Value.Players.Reset()
489 Вызывает RootNode->TickRoot(DeltaTime, PlaybackSettings)
492 Перебор — for (const TPair<FName, FAvaPlaybackChannelParameters>& Playback : PlaybackSettings)
494   Объявляет — const FName ChannelName = ResolveChannelName(Playback.Key);
495   Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(ChannelName);
497   Перебор — for (const FAvaPlaybackPlayerParameters& Player : Playback.Value.Players)
499     Если (IsPreviewOnly())
501       Вызывает RefreshPreview(Player.Asset, UE::AvaPlaybackGraph::Private::GetLoadOptions(Player.Node.Get()), Channel, ChannelName)
503     Иначе
503       Если (Channel.IsValidChannel())
505         Вызывает RefreshPlayback(Player.Asset, UE::AvaPlaybackGraph::Private::GetLoadOptions(Player.Node.Get()), Channel, ChannelName)
510   Если (const FAvaPlaybackChannelParameters* PreviousParameters = PreviousPlaybackSettings.Find(Playback.Key))
512     Перебор — for (const FAvaPlaybackPlayerParameters& PreviousPlayer : PreviousParameters->Players)
515       Объявляет — auto IsSameAsset = [&PreviousPlayer](const FAvaPlaybackPlayerParameters& InPlayer) { return PreviousPlayer.Asset == InPlayer.Asset; };
520       Если (!Playback.Value.Players.FindByPredicate(IsSameAsset))
522         Вызывает StopPlayable(PreviousPlayer.Asset.ToSoftObjectPath(), ChannelName)
528 Вызывает PreviousPlaybackSettings.Reset()
531 Цикл — for (TArray<TObjectPtr<UAvaPlaybackNodePlayer>>::TIterator Iter(PlayerNodes); Iter; ++Iter)
533   Объявляет — TObjectPtr<UAvaPlaybackNodePlayer> PlayerNode = *Iter;
534   Если (IsValid(PlayerNode))
536     Вызывает PlayerNode->TickEventFeed(DeltaTime)
538   Иначе
540     Вызывает Iter.RemoveCurrent()
545 Перебор — for (UAvaPlaybackNodePlayer* PlayerNode : PlayerNodes)
547   Если (IsValid(PlayerNode))
549     Вызывает PlayerNode->ResetEvents()
553 Вызывает ExecutePendingAnimationCommands()
554 Вызывает ExecutePendingRemoteControlCommands()
```

<a id="sym-836257"></a>

## UAvaPlaybackGraph::Tick::__anon4daf31590302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 516 · function

```
UAvaPlaybackGraph::Tick::__anon4daf31590302(const FAvaPlaybackPlayerParameters& InPlayer)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [&PreviousPlayer]
517 Возвращает PreviousPlayer.Asset == InPlayer.Asset
```

<a id="sym-836258"></a>

## UAvaPlaybackGraph::PushAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 557 · function

```
void UAvaPlaybackGraph::PushAnimationCommand(const FSoftObjectPath & InSourceAssetPath,const FString & InChannelName,EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

AST · строки 557–561

```
559 Объявляет — const FDateTime Timeout = FDateTime::UtcNow() + FTimespan::FromSeconds(10);
560 Вызывает PendingAnimationCommands.Add({{Timeout, InSourceAssetPath, InChannelName, FName(InChannelName)}, InAnimAction, InAnimSettings})
```

<a id="sym-836259"></a>

## UAvaPlaybackGraph::PushRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 563 · function

```
void UAvaPlaybackGraph::PushRemoteControlValues(const FSoftObjectPath & InSourceAssetPath,const FString & InChannelName,const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

AST · строки 563–567

```
565 Объявляет — const FDateTime Timeout = FDateTime::UtcNow() + FTimespan::FromSeconds(10);
566 Вызывает PendingRemoteControlCommands.Add({{Timeout, InSourceAssetPath, InChannelName, FName(InChannelName)}, InRemoteControlValues, InFlags})
```

<a id="sym-836260"></a>

## UAvaPlaybackGraph::SetupPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 569 · function

```
void UAvaPlaybackGraph::SetupPlaybackNode(UAvaPlaybackNode * InPlaybackNode,bool bSelectNewNode)
```

AST · строки 569–583

```
571 Вызывает check(InPlaybackNode)
573 Вызывает InPlaybackNode->CreateStartingConnectors()
575 Ветка препроцессора — #if WITH_EDITOR
577   Вызывает check(InPlaybackNode->GetGraphNode() == nullptr)
578   Если (TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = GetGraphEditor())
580     Вызывает GraphEditor->SetupPlaybackNode(EdGraph, InPlaybackNode, bSelectNewNode)
```

<a id="sym-836261"></a>

## UAvaPlaybackGraph::GetPlaybackNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 586 · function

```
const TArray<TObjectPtr<UAvaPlaybackNode>> & UAvaPlaybackGraph::GetPlaybackNodes() const
```

Границы Ctags · строки 586–589

```
588 Возвращает PlaybackNodes
```

<a id="sym-836262"></a>

## UAvaPlaybackGraph::CreateGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 591 · function

```
void UAvaPlaybackGraph::CreateGraph()
```

AST · строки 591–603

```
593 Объявляет — TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = GetGraphEditor();
594 Если (EdGraph == nullptr && GraphEditor.IsValid())
596   Записывает в EdGraph значение GraphEditor->CreatePlaybackGraph(this)
597   Записывает в EdGraph->bAllowDeletion значение false
600   Объявляет — const UEdGraphSchema* const Schema = EdGraph->GetSchema();
601   Вызывает Schema->CreateDefaultNodesForGraph(*EdGraph)
```

<a id="sym-836263"></a>

## UAvaPlaybackGraph::ClearGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 605 · function

```
void UAvaPlaybackGraph::ClearGraph()
```

AST · строки 605–615

```
607 Если (EdGraph)
609   Вызывает EdGraph->Nodes.Empty()
612   Объявляет — const UEdGraphSchema* const Schema = EdGraph->GetSchema();
613   Вызывает Schema->CreateDefaultNodesForGraph(*EdGraph)
```

<a id="sym-836264"></a>

## UAvaPlaybackGraph::RefreshPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 617 · function

```
void UAvaPlaybackGraph::RefreshPlaybackNode(UAvaPlaybackNode * InPlaybackNode)
```

AST · строки 617–626

```
619 Если (TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = GetGraphEditor())
621   Если (InPlaybackNode && InPlaybackNode->GetGraphNode())
623     Вызывает GraphEditor->RefreshNode(*InPlaybackNode->GetGraphNode())
```

<a id="sym-836265"></a>

## UAvaPlaybackGraph::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 628 · function

```
void UAvaPlaybackGraph::CompilePlaybackNodesFromGraphNodes()
```

AST · строки 628–634

```
630 Если (TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = GetGraphEditor())
632   Вызывает GraphEditor->CompilePlaybackNodesFromGraphNodes(this)
```

<a id="sym-836266"></a>

## UAvaPlaybackGraph::GetGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 636 · function

```
UEdGraph * UAvaPlaybackGraph::GetGraph()
```

AST · строки 636–639

```
638 Возвращает EdGraph
```

<a id="sym-836267"></a>

## UAvaPlaybackGraph::ResetGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 641 · function

```
void UAvaPlaybackGraph::ResetGraph()
```

AST · строки 641–649

```
643 Перебор — for (const UAvaPlaybackNode* const PlaybackNode : PlaybackNodes)
645   Вызывает EdGraph->RemoveNode(PlaybackNode->GetGraphNode())
648 Вызывает PlaybackNodes.Reset()
```

<a id="sym-836268"></a>

## UAvaPlaybackGraph::SetGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 651 · function

```
void UAvaPlaybackGraph::SetGraphEditor(TSharedPtr<IAvaPlaybackGraphEditor> InGraphEditor)
```

Выполняет присваивание GraphEditorWeak из InGraphEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 651–654

```
653 Записывает в GraphEditorWeak значение InGraphEditor
```

<a id="sym-836269"></a>

## UAvaPlaybackGraph::GetGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 656 · function

```
TSharedPtr<IAvaPlaybackGraphEditor> UAvaPlaybackGraph::GetGraphEditor() const
```

Возвращает результат GraphEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает GraphEditorWeak.Pin()
```

<a id="sym-836270"></a>

## UAvaPlaybackGraph::ExecutePendingAnimationCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 662 · function

```
void UAvaPlaybackGraph::ExecutePendingAnimationCommands()
```

AST · строки 662–704

```
664 Если (PendingAnimationCommands.IsEmpty())
666   Завершает вызов без значения
669 Объявляет — const UAvaBroadcast& AvaBroadcast = UAvaBroadcast::Get();
674 Объявляет — TArray<FAnimationCommand> StillPendingAnimationCommands;
676 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
678 Перебор — for (FAnimationCommand& AnimCommand : PendingAnimationCommands)
680   Если (AnimCommand.HasTimedOut(CurrentTime))
682     Вызывает UE_LOGF(LogAvaPlayback, Warning, "%ls Animation command for asset \"%ls\" on channel \"%ls\" timed out and is discarded.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *AnimCommand.SourcePath.ToString(), *AnimCommand.ChannelName)
685     Переходит к следующей итерации — continue;
688   Объявляет — FAvaPlaybackAnimPlaySettings& AnimSettings = AnimCommand.AnimPlaySettings;
689   Записывает в AnimSettings.Action значение AnimCommand.AnimAction
691   Объявляет — UAvaPlayable* Playable = FindPlayable(AnimCommand.SourcePath, AnimCommand.ChannelFName);
692   Если (!Playable)
694     Переходит к следующей итерации — continue;
697   Объявляет — const EAvaPlayableCommandResult Result = Playable->ExecuteAnimationCommand(AnimCommand.AnimAction, AnimCommand.AnimPlaySettings);
698   Если (Result == EAvaPlayableCommandResult::KeepPending)
700     Вызывает StillPendingAnimationCommands.Add(AnimCommand)
703 Записывает в PendingAnimationCommands значение StillPendingAnimationCommands
```

<a id="sym-836271"></a>

## UAvaPlaybackGraph::ExecutePendingRemoteControlCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 706 · function

```
void UAvaPlaybackGraph::ExecutePendingRemoteControlCommands()
```

AST · строки 706–743

```
708 Если (PendingRemoteControlCommands.IsEmpty())
710   Завершает вызов без значения
716 Объявляет — TArray<FRemoteControlCommand> StillPendingRemoteControlCommands;
718 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
720 Перебор — for (const FRemoteControlCommand& RemoteControlCommand : PendingRemoteControlCommands)
722   Если (RemoteControlCommand.HasTimedOut(CurrentTime))
724     Вызывает UE_LOGF(LogAvaPlayback, Warning, "%ls Remote Control command for asset \"%ls\" on channel \"%ls\" timed out and is discarded.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *RemoteControlCommand.SourcePath.ToString(), *RemoteControlCommand.ChannelName)
727     Переходит к следующей итерации — continue;
730   Объявляет — UAvaPlayable* Playable = FindPlayable(RemoteControlCommand.SourcePath, RemoteControlCommand.ChannelFName);
731   Если (!Playable)
733     Переходит к следующей итерации — continue;
736   Объявляет — const EAvaPlayableCommandResult Result = Playable->UpdateRemoteControlCommand(RemoteControlCommand.Values, RemoteControlCommand.Flags);
737   Если (Result == EAvaPlayableCommandResult::KeepPending)
739     Вызывает StillPendingRemoteControlCommands.Add(RemoteControlCommand)
742 Записывает в PendingRemoteControlCommands значение StillPendingRemoteControlCommands
```

<a id="sym-836272"></a>

## UAvaPlaybackGraph::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 745 · function

```
void UAvaPlaybackGraph::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 745–778

```
747 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State))
749   Вызывает OnChannelBroadcastStateChanged(InChannel)
752 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::Settings))
755   Если (const FAvaPlaybackPlayableGroup* ChannelPlayableGroup = ChannelPlayableGroups.Find(InChannel.GetChannelName()))
757     Объявляет — TSet<const UAvaPlayableGroup*> PlayableGroups;
758     Вызывает ChannelPlayableGroup->ForEachPlayable([&PlayableGroups](const UAvaPlayable* InPlayable) { if (const UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup()) { PlayableGroups.Add(PlayableGroup); } })
765     Перебор — for (const UAvaPlayableGroup* PlayableGroup : PlayableGroups)
767       Если (const UAvaGameInstance* GameInstance = Cast<UAvaGameInstance>(PlayableGroup->GetGameInstance()))
769         Если (UAvaGameViewportClient* ViewportClient = GameInstance->GetAvaGameViewportClient())
771           Объявляет — FAvaViewportQualitySettings QualitySettingsMutable = InChannel.GetViewportQualitySettings();
772           Вызывает QualitySettingsMutable.Apply(ViewportClient->EngineShowFlags)
```

<a id="sym-836273"></a>

## UAvaPlaybackGraph::OnChannelChanged::__anon4daf31590402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 759 · function

```
UAvaPlaybackGraph::OnChannelChanged::__anon4daf31590402(const UAvaPlayable* InPlayable)
```

Лямбда AST · строки 759–764

```
758 Захват лямбды — [&PlayableGroups]
760 Если (const UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup())
762   Вызывает PlayableGroups.Add(PlayableGroup)
```

<a id="sym-836274"></a>

## UAvaPlaybackGraph::OnChannelBroadcastStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 780 · function

```
void UAvaPlaybackGraph::OnChannelBroadcastStateChanged(const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 780–802

```
782 Если (IsPlaying() && InChannel.IsValidChannel() && InChannel.GetState() == EAvaBroadcastChannelState::Live)
784   Объявляет — const FName ChangedChannelName = InChannel.GetChannelName();
785   Объявляет — FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
786   Перебор — for (const TPair<FName, FAvaPlaybackChannelParameters>& Playback : PlaybackSettings)
788     Объявляет — const FName ChannelName = ResolveChannelName(Playback.Key);
792     Если (ChannelName == ChangedChannelName)
794       Объявляет — FAvaBroadcastOutputChannel& Channel = Profile.GetChannelMutable(ChannelName);
795       Перебор — for (const FAvaPlaybackPlayerParameters& Player : Playback.Value.Players)
797         Вызывает RefreshPlayback(Player.Asset, UE::AvaPlaybackGraph::Private::GetLoadOptions(Player.Node.Get()), Channel, ChannelName)
```

<a id="sym-836275"></a>

## UAvaPlaybackGraph::SetIsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 804 · function

```
void UAvaPlaybackGraph::SetIsPlaying(bool bInIsPlaying)
```

AST · строки 804–832

```
806 Если (bIsPlaying != bInIsPlaying)
808   Записывает в bIsPlaying значение bInIsPlaying
809   Если (bInIsPlaying && !IsManaged())
811     Вызывает RegisterTickDelegate()
813   Ветка препроцессора — #if WITH_EDITOR
814     Перебор — for (const TObjectPtr<UAvaPlaybackNode>& Node : PlaybackNodes)
816       Если (Node)
818         Вызывает Node->NotifyPlaybackStateChanged(bInIsPlaying)
821     Ветка препроцессора — #else
822       Вызывает RootNode->NotifyPlaybackStateChanged(bInIsPlaying)
825   Вызывает OnPlaybackStateChanged.Broadcast(bInIsPlaying)
828 Если (!bInIsPlaying)
830   Вызывает UnregisterTickDelegate()
```

<a id="sym-836276"></a>

## UAvaPlaybackGraph::CanRefreshPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 835 · function

```
bool UAvaPlaybackGraph::CanRefreshPlayback(const FAvaSoftAssetPtr & InSourceAsset,const FAvaBroadcastOutputChannel & InChannel) const
```

AST · строки 835–838

```
837 Возвращает IsPlaying() && InChannel.IsValidChannel() && !InSourceAsset.IsNull()
```

<a id="sym-836277"></a>

## UAvaPlaybackGraph::RefreshPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 840 · function

```
bool UAvaPlaybackGraph::RefreshPlayback(const FAvaSoftAssetPtr & InSourceAsset,const FString & InLoadOptions,FAvaBroadcastOutputChannel & InChannel,const FName & InChannelName)
```

AST · строки 840–872

```
842 Если (!CanRefreshPlayback(InSourceAsset, InChannel))
844   Вызывает InChannel.UpdateRenderTarget(nullptr, nullptr)
845   Вызывает InChannel.UpdateAudioDevice(FAudioDeviceHandle())
846   Возвращает false
849 Если (UAvaPlayable* const Playable = FindOrLoadPlayable(InSourceAsset, InChannelName, InLoadOptions))
851   Объявляет — UTextureRenderTarget2D* const RenderTarget = UpdatePlaybackRenderTarget(Playable, InChannel);
853   Объявляет — const FIntPoint ViewportSize = RenderTarget ? UE::AvaMediaRenderTargetUtils::GetRenderTargetSize(RenderTarget) : InChannel.DetermineRenderTargetSize();
857   Объявляет — const FAvaInstancePlaySettings WorldPlaySettings = { IAvaMediaModule::Get().GetAvaInstanceSettings(), InChannelName, RenderTarget, ViewportSize, InChannel.GetViewportQualitySettings() };
860   Вызывает Playable->BeginPlay(WorldPlaySettings)
862   Вызывает InChannel.UpdateAudioDevice(Playable->GetPlayWorld() ? Playable->GetPlayWorld()->GetAudioDevice() : FAudioDeviceHandle())
863   Вызывает InChannel.UpdateRenderTarget(Playable->GetPlayableGroup(), RenderTarget)
865   Возвращает Playable->IsPlaying()
869 Вызывает InChannel.UpdateRenderTarget(nullptr, nullptr)
870 Вызывает InChannel.UpdateAudioDevice(FAudioDeviceHandle())
871 Возвращает false
```

<a id="sym-836278"></a>

## UAvaPlaybackGraph::CanRefreshPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 874 · function

```
bool UAvaPlaybackGraph::CanRefreshPreview(const FAvaSoftAssetPtr & InSourceAsset) const
```

AST · строки 874–877

```
876 Возвращает IsPlaying() && !InSourceAsset.IsNull()
```

<a id="sym-836279"></a>

## UAvaPlaybackGraph::RefreshPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 879 · function

```
bool UAvaPlaybackGraph::RefreshPreview(const FAvaSoftAssetPtr & InSourceAsset,const FString & InLoadOptions,FAvaBroadcastOutputChannel & InChannel,const FName & InChannelName)
```

AST · строки 879–924

```
882 Если (InChannel.IsValidChannel())
884   Возвращает RefreshPlayback(InSourceAsset, InLoadOptions, InChannel, InChannelName)
887 Если (!CanRefreshPreview(InSourceAsset))
889   Возвращает false
892 Объявляет — UAvaPlayable* const Playable = FindOrLoadPlayable(InSourceAsset, InChannelName, InLoadOptions);
894 Если (!Playable || !Playable->GetPlayableGroup())
896   Возвращает false
899 Объявляет — UTextureRenderTarget2D* RenderTarget = Playable->GetPlayableGroup()->GetManagedRenderTarget();
901 Если (!RenderTarget)
905   Объявляет — static const FName PreviewRenderTargetBaseName = TEXT("AvaPlayback_PreviewRenderTarget");
906   Записывает в RenderTarget значение UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(PreviewRenderTargetBaseName)
907   Вызывает UE::AvaMediaRenderTargetUtils::UpdateRenderTarget(RenderTarget, UAvaMediaSettings::Get().PreviewDefaultResolution, FAvaBroadcastOutputChannel::GetDefaultMediaOutputFormat(), IAvaMediaModule::Get().GetBroadcastSettings().GetChannelClearColor())
912   Вызывает Playable->GetPlayableGroup()->SetManagedRenderTarget(RenderTarget)
915 Объявляет — const FIntPoint ViewportSize = UE::AvaMediaRenderTargetUtils::GetRenderTargetSize(RenderTarget);
917 Объявляет — static const FAvaViewportQualitySettings DefaultPreviewQualitySettings;
918 Объявляет — const FAvaInstancePlaySettings WorldPlaySettings = { IAvaMediaModule::Get().GetAvaInstanceSettings(), InChannelName, RenderTarget, ViewportSize, DefaultPreviewQualitySettings };
921 Вызывает Playable->BeginPlay(WorldPlaySettings)
923 Возвращает Playable->IsPlaying()
```

<a id="sym-836280"></a>

## UAvaPlaybackGraph::UpdatePlaybackRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 926 · function

```
UTextureRenderTarget2D * UAvaPlaybackGraph::UpdatePlaybackRenderTarget(const UAvaPlayable * InPlayable,const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 926–964

```
929 Объявляет — UTextureRenderTarget2D* RenderTarget = nullptr;
931 Если (InChannel.IsValidChannel())
935   Записывает в RenderTarget значение InChannel.GetPlaceholderRenderTarget()
938   Если (!IsValid(RenderTarget))
940     Объявляет — const FName ChannelName = InChannel.GetChannelName();
943     Записывает в RenderTarget значение InPlayable->GetPlayableGroup()->GetManagedRenderTarget()
945     Если (!IsValid(RenderTarget))
947       Объявляет — static const FName PlaybackRenderTargetBaseName = TEXT("AvaPlayback_RenderTarget");
948       Записывает в RenderTarget значение UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(PlaybackRenderTargetBaseName)
951       Вызывает InPlayable->GetPlayableGroup()->SetManagedRenderTarget(RenderTarget)
955   Вызывает check(RenderTarget)
957   Вызывает UE::AvaMediaRenderTargetUtils::UpdateRenderTarget(RenderTarget, InChannel.DetermineRenderTargetSize(), InChannel.DetermineRenderTargetFormat(), IAvaMediaModule::Get().GetBroadcastSettings().GetChannelClearColor())
963 Возвращает RenderTarget
```

<a id="sym-836281"></a>

## FAvaPlaybackGraphBuilder::FAvaPlaybackGraphBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 966 · function

```
FAvaPlaybackGraphBuilder::FAvaPlaybackGraphBuilder(UAvaPlayableGroupManager * InPlayableGroupManager)
```

AST · строки 966–973

```
968 Записывает в Playback значение NewObject<UAvaPlaybackGraph>()
969 Вызывает Playback->SetPlayableGroupManager(InPlayableGroupManager)
972 Записывает в RootNode значение Playback->ConstructPlaybackNode<UAvaPlaybackNodeRoot>()
```

<a id="sym-836282"></a>

## FAvaPlaybackGraphBuilder::~FAvaPlaybackGraphBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 975 · function

```
FAvaPlaybackGraphBuilder::~FAvaPlaybackGraphBuilder()
```

Передаёт управление FinishBuilding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 975–978

```
977 Вызывает FinishBuilding()
```

<a id="sym-836283"></a>

## FAvaPlaybackGraphBuilder::ConnectToRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 980 · function

```
bool FAvaPlaybackGraphBuilder::ConnectToRoot(const FString & InChannelName,UAvaPlaybackNode * InNodeToConnect)
```

AST · строки 980–1020

```
982 Если (!InNodeToConnect)
984   Возвращает false
988 Объявляет — TArray<UAvaPlaybackNode*> NewRootChildNodes;
989 Вызывает NewRootChildNodes.AddZeroed(RootNode->GetMaxChildNodes())
992 Объявляет — const TArray<TObjectPtr<UAvaPlaybackNode>>& ExistingChildren = RootNode->GetChildNodes();
993 Цикл — for (int32 PinIndex = 0; PinIndex < ExistingChildren.Num(); ++PinIndex)
995   Если (NewRootChildNodes.IsValidIndex(PinIndex))
997     Записывает в NewRootChildNodes[PinIndex] значение ExistingChildren[PinIndex]
1002 Объявляет — const int32 ConnectionPinIndex = GetPinIndexForChannel(InChannelName);
1006 Если (NewRootChildNodes.IsValidIndex(ConnectionPinIndex))
1008   Записывает в NewRootChildNodes[ConnectionPinIndex] значение InNodeToConnect
1009   Вызывает RootNode->SetChildNodes(MoveTemp(NewRootChildNodes))
1010   Записывает в bFinished значение false
1011   Возвращает true
1013 Иначе
1015   Вызывает UE_LOGF(LogAvaPlayback, Error , "Using index %d for channel \"%ls\" is invalid. Root node has %d children. The node \"%ls\" could not be added." , ConnectionPinIndex, *InChannelName, NewRootChildNodes.Num(), *InNodeToConnect->GetNodeDisplayNameText().ToString())
1019 Возвращает false
```

<a id="sym-836284"></a>

## FAvaPlaybackGraphBuilder::GetPinIndexForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 1022 · function

```
int32 FAvaPlaybackGraphBuilder::GetPinIndexForChannel(const FString & InChannelName) const
```

AST · строки 1022–1040

```
1024 Объявляет — int32 ConnectionPinIndex = UAvaBroadcast::Get().GetChannelIndex(*InChannelName);
1028 Если (ConnectionPinIndex == INDEX_NONE)
1031   Если (InChannelName != UE::AvaMedia::Playback::DefaultPreviewChannelName.ToString())
1033     Вызывает UE_LOGF(LogAvaPlayback, Warning , "No channel with name (%ls) was found. Connecting player node to first channel available" , *InChannelName)
1037   Записывает в ConnectionPinIndex значение 0
1039 Возвращает ConnectionPinIndex
```

<a id="sym-836285"></a>

## FAvaPlaybackGraphBuilder::FinishBuilding

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackGraph.cpp, строка 1042 · function

```
UAvaPlaybackGraph * FAvaPlaybackGraphBuilder::FinishBuilding()
```

AST · строки 1042–1050

```
1044 Если (Playback && !bFinished)
1046   Вызывает Playback->DryRunGraph()
1047   Записывает в bFinished значение true
1049 Возвращает Playback
```

<a id="sym-836286"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaPlaybackManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-836287"></a>

## UE::AvaPlaybackManager::Private::ShouldForcePurgePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 26 · function

```
bool UE::AvaPlaybackManager::Private::ShouldForcePurgePackage(EAvaPlaybackPackageEventFlags InEventFlags)
```

AST · строки 26–34

```
32 Возвращает EnumHasAnyFlags(InEventFlags, EAvaPlaybackPackageEventFlags::AssetDeleted) && !EnumHasAnyFlags(InEventFlags, EAvaPlaybackPackageEventFlags::Saved)
```

<a id="sym-836288"></a>

## UE::AvaPlaybackManager::Private::IsPlaybackValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 38 · function

```
bool UE::AvaPlaybackManager::Private::IsPlaybackValid(const TObjectPtr<UAvaPlaybackGraph> & InPlayback)
```

AST · строки 38–42

```
40 Возвращает IsValid(InPlayback.Get()) && InPlayback->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) == false
```

<a id="sym-836289"></a>

## UE::AvaPlaybackManager::Private::IsPackageIgnored

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 44 · function

```
bool UE::AvaPlaybackManager::Private::IsPackageIgnored(const FString & InPackageName)
```

AST · строки 44–48

```
47 Возвращает !InPackageName.StartsWith(TEXT("/Game"))
```

<a id="sym-836290"></a>

## UE::AvaPlaybackManager::Private::FPackageDependencyWalker::FPackageDependencyWalker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 58 · function

```
UE::AvaPlaybackManager::Private::FPackageDependencyWalker::FPackageDependencyWalker(int InMaxRecursion,bool bInTrackMissingDependencies)
```

AST · строки 58–67

```
59 Инициализирует — : MaxRecursion(InMaxRecursion) , bTrackMissingDependencies(bInTrackMissingDependencies)
62 Вызывает AllDependencies.Reserve(64)
63 Если (bInTrackMissingDependencies)
65   Вызывает MissingDependencies.Reserve(8)
```

<a id="sym-836291"></a>

## UE::AvaPlaybackManager::Private::FPackageDependencyWalker::CheckDependencies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 70 · function

```
bool UE::AvaPlaybackManager::Private::FPackageDependencyWalker::CheckDependencies(const IAssetRegistry & InAssetRegistry,const FName & InPackageName)
```

AST · строки 70–75

```
72 Вызывает AllDependencies.Reset()
73 Вызывает MissingDependencies.Reset()
74 Возвращает CheckDependencies(InAssetRegistry, InPackageName, 0)
```

<a id="sym-836292"></a>

## UE::AvaPlaybackManager::Private::FPackageDependencyWalker::CheckDependencies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 79 · function

```
bool UE::AvaPlaybackManager::Private::FPackageDependencyWalker::CheckDependencies(const IAssetRegistry & InAssetRegistry,const FName & InPackageName,int InRecursion)
```

AST · строки 79–129

```
81 Объявляет — TArray<FName> Dependencies;
82 Вызывает InAssetRegistry.GetDependencies(InPackageName, Dependencies)
85 Перебор — for (const FName& Dependency : Dependencies)
87   Если (!IsPackageIgnored(Dependency.ToString()) && !FPackageName::DoesPackageExist(Dependency.ToString()))
89     Если (bTrackMissingDependencies)
91       Вызывает MissingDependencies.AddUnique(Dependency)
94     Вызывает UE_LOGF(LogAvaPlaybackManager, Verbose, "Package \"%ls\" doesn't exist (dependency of \"%ls\").", *Dependency.ToString(), *InPackageName.ToString())
97     Возвращает false
101 Если (InRecursion < MaxRecursion)
104   Перебор — for (const FName& Dependency : Dependencies)
108     Если (!IsPackageIgnored(Dependency.ToString()) && !AllDependencies.Contains(Dependency))
110       Вызывает AllDependencies.Add(Dependency)
111       Если (!CheckDependencies(InAssetRegistry, Dependency, InRecursion + 1))
113         Вызывает UE_LOGF(LogAvaPlaybackManager, Verbose, "Package \"%ls\" (dependency of \"%ls\") has missing dependencies.", *Dependency.ToString(), *InPackageName.ToString())
115         Возвращает false
120 Иначе
122   Если (MaxRecursion != 0)
124     Вызывает UE_LOGF(LogAvaPlaybackManager, Warning, "Reached maximum recursion (%d) while evaluating dependencies on package \"%ls\".", InRecursion, *InPackageName.ToString())
128 Возвращает true
```

<a id="sym-836293"></a>

## UE::AvaPlaybackManager::Private::GetPrettyPlaybackInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 132 · function

```
FString UE::AvaPlaybackManager::Private::GetPrettyPlaybackInstanceInfo(const FAvaPlaybackInstance * InPlaybackInstance)
```

AST · строки 132–143

```
134 Если (InPlaybackInstance)
136   Возвращает FString::Printf(TEXT("Id:%s, Asset:%s, Channel:%s, UserData:\"%s\""), *InPlaybackInstance->GetInstanceId().ToString(), *InPlaybackInstance->GetSourcePath().GetAssetName(), *InPlaybackInstance->GetChannelName(), *InPlaybackInstance->GetInstanceUserData())
142 Возвращает TEXT("")
```

<a id="sym-836294"></a>

## FAvaPlaybackManager::FAvaPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 146 · function

```
FAvaPlaybackManager::FAvaPlaybackManager()
```

AST · строки 146–157

```
147 Инициализирует — : PlayableGroupManager(NewObject<UAvaPlayableGroupManager>())
149 Вызывает PlayableGroupManager->Init()
150 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FAvaPlaybackManager::OnPackageSaved)
151 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
153   Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FAvaPlaybackManager::OnAssetRemoved)
155 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().AddRaw(this, &FAvaPlaybackManager::OnAvaSyncPackageModified)
156 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FAvaPlaybackManager::Tick)
```

<a id="sym-836295"></a>

## FAvaPlaybackManager::~FAvaPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 159 · function

```
FAvaPlaybackManager::~FAvaPlaybackManager()
```

AST · строки 159–172

```
161 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
163 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
165   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
167 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().RemoveAll(this)
168 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
170 Вызывает StopAllPlaybacks(true)
171 Вызывает PlayableGroupManager->Shutdown()
```

<a id="sym-836296"></a>

## FAvaPlaybackManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 174 · function

```
void FAvaPlaybackManager::Tick()
```

AST · строки 174–223

```
176 Объявляет — double DeltaSeconds = FApp::GetDeltaTime();
178 Вызывает OnBeginTick.Broadcast(DeltaSeconds)
181 Вызывает ForAllPlaybackInstances([DeltaSeconds, this](FAvaPlaybackInstance& InPlaybackInstance) { if (InPlaybackInstance.IsPlaying()) { InPlaybackInstance.GetPlayback()->Tick(DeltaSeconds); } if (InPlaybackInstance.UpdateStatus()) { OnPlaybackInstanceStatusChanged.Broadcast(InPlaybackInstance); } })
195 Если (GetPlayableGroupManager())
197   Вызывает GetPlayableGroupManager()->Tick(DeltaSeconds)
200 Если (PendingStartTransitions.Num())
202   Объявляет — TArray<TWeakObjectPtr<UAvaPlaybackTransition>> StillPendingStartTransitions;
203   Вызывает StillPendingStartTransitions.Reserve(PendingStartTransitions.Num())
205   Перебор — for (TWeakObjectPtr<UAvaPlaybackTransition>& TransitionToStart : PendingStartTransitions)
207     Если (TransitionToStart.IsValid())
209       Объявляет — bool bShouldDiscard = false;
210       Если (TransitionToStart->CanStart(bShouldDiscard))
212         Вызывает TransitionToStart->Start()
214       Иначе
214         Если (!bShouldDiscard)
216           Вызывает StillPendingStartTransitions.Add(TransitionToStart)
220   Записывает в PendingStartTransitions значение StillPendingStartTransitions
```

<a id="sym-836297"></a>

## FAvaPlaybackManager::Tick::__anon986c5fc20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 182 · function

```
FAvaPlaybackManager::Tick::__anon986c5fc20102(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 182–192

```
181 Захват лямбды — [DeltaSeconds, this]
183 Если (InPlaybackInstance.IsPlaying())
185   Вызывает InPlaybackInstance.GetPlayback()->Tick(DeltaSeconds)
188 Если (InPlaybackInstance.UpdateStatus())
190   Вызывает OnPlaybackInstanceStatusChanged.Broadcast(InPlaybackInstance)
```

<a id="sym-836298"></a>

## FAvaPlaybackManager::AcquirePlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 225 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::AcquirePlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

AST · строки 225–233

```
227 Объявляет — const TSharedPtr<FAvaPlaybackSourceAssetEntry>* AssetEntry = PlaybackAssetEntries.Find(InAssetPath);
228 Если (AssetEntry && *AssetEntry)
230   Возвращает (*AssetEntry)->AcquirePlaybackInstance(InChannelName)
232 Возвращает TSharedPtr<FAvaPlaybackInstance>()
```

<a id="sym-836299"></a>

## FAvaPlaybackManager::LoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 235 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::LoadPlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions)
```

AST · строки 235–252

```
237 Объявляет — TSharedPtr<FAvaPlaybackInstance> PlaybackInstance;
239 Если (UAvaPlaybackGraph* Playback = LoadPlaybackObject(InAssetPath, InChannelName, InLoadOptions))
241   Объявляет — FGuid NewInstanceId = FGuid::NewGuid();
243   Записывает в PlaybackInstance значение MakeShared<FAvaPlaybackInstance>(NewInstanceId, InAssetPath, InChannelName, Playback)
244   Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = GetPlaybackAssetEntry(InAssetPath))
246     Вызывает Playback->SetPlaybackManager(SharedThis(this))
247     Записывает в PlaybackInstance->AssetEntryWeak значение AssetEntry.ToWeakPtr()
248     Вызывает AssetEntry->UsedInstances.Add(PlaybackInstance)
251 Возвращает PlaybackInstance
```

<a id="sym-836300"></a>

## FAvaPlaybackManager::AcquireOrLoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 254 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::AcquireOrLoadPlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions)
```

AST · строки 254–262

```
256 Объявляет — TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = AcquirePlaybackInstance(InAssetPath, InChannelName);
257 Если (!PlaybackInstance)
259   Записывает в PlaybackInstance значение LoadPlaybackInstance(InAssetPath, InChannelName, InLoadOptions)
261 Возвращает PlaybackInstance
```

<a id="sym-836301"></a>

## FAvaPlaybackManager::FindPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 264 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::FindPlaybackInstance(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

AST · строки 264–276

```
266 Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = FindPlaybackAssetEntry(InAssetPath))
268   Если (InInstanceId.IsValid())
270     Возвращает AssetEntry->FindPlaybackInstance(InInstanceId)
273   Возвращает AssetEntry->FindPlaybackInstanceForChannel(InChannelName)
275 Возвращает TSharedPtr<FAvaPlaybackInstance>()
```

<a id="sym-836302"></a>

## FAvaPlaybackManager::UnloadPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 278 · function

```
bool FAvaPlaybackManager::UnloadPlaybackInstances(const FSoftObjectPath & InAssetPath,const FString & InChannelName)
```

AST · строки 278–295

```
280 Объявляет — bool bFoundInstance = false;
281 Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = FindPlaybackAssetEntry(InAssetPath))
283   Цикл — for (TArray<TSharedPtr<FAvaPlaybackInstance>>::TIterator InstanceIt(AssetEntry->AvailableInstances); InstanceIt; ++InstanceIt)
285     Если ( (*InstanceIt)->GetChannelName() == InChannelName || InChannelName.IsEmpty())
287       Вызывает (*InstanceIt)->AssetEntryWeak.Reset()
288       Вызывает (*InstanceIt)->Unload()
289       Вызывает InstanceIt.RemoveCurrent()
290       Записывает в bFoundInstance значение true
294 Возвращает bFoundInstance
```

<a id="sym-836303"></a>

## FAvaPlaybackManager::ForAllPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 297 · function

```
void FAvaPlaybackManager::ForAllPlaybackInstances(TFunctionRef<void (FAvaPlaybackInstance &)> InFunction)
```

AST · строки 297–307

```
299 Объявляет — using namespace UE::AvaPlaybackManager::Private;
300 Перебор — for (TPair<FSoftObjectPath, TSharedPtr<FAvaPlaybackSourceAssetEntry>>& AssetEntry : PlaybackAssetEntries)
302   Если (AssetEntry.Value)
304     Вызывает AssetEntry.Value->ForAllPlaybackInstances(InFunction)
```

<a id="sym-836304"></a>

## FAvaPlaybackManager::GetLocalAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 309 · function

```
EAvaPlaybackAssetStatus FAvaPlaybackManager::GetLocalAssetStatus(const FName & InPackageName)
```

AST · строки 309–338

```
312 Если (const EAvaPlaybackAssetStatus* CachedStatusEntry = CachedAssetStatus.Find(InPackageName))
314   Возвращает (*CachedStatusEntry)
317 Объявляет — EAvaPlaybackAssetStatus AssetStatus = EAvaPlaybackAssetStatus::Missing;
319 Если (FPackageName::DoesPackageExist(InPackageName.ToString()))
322   Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
324     Объявляет — constexpr int MaxRecursion = 4;
325     Объявляет — constexpr bool bTrackMissingDependencies = false;
326     Объявляет — UE::AvaPlaybackManager::Private::FPackageDependencyWalker DependencyWalker(MaxRecursion, bTrackMissingDependencies);
327     Объявляет — const bool bHasAllDependencies = DependencyWalker.CheckDependencies(*AssetRegistry, InPackageName);
328     Записывает в AssetStatus значение bHasAllDependencies ? EAvaPlaybackAssetStatus::Available : EAvaPlaybackAssetStatus::MissingDependencies
330   Иначе
332     Записывает в AssetStatus значение EAvaPlaybackAssetStatus::Available
336 Вызывает CachedAssetStatus.Add(InPackageName, AssetStatus)
337 Возвращает AssetStatus
```

<a id="sym-836305"></a>

## FAvaPlaybackManager::InvalidateCachedLocalAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 340 · function

```
void FAvaPlaybackManager::InvalidateCachedLocalAssetStatus(const FName & InPackageName)
```

Передаёт управление CachedAssetStatus.Remove с аргументами InPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает CachedAssetStatus.Remove(InPackageName)
```

<a id="sym-836306"></a>

## FAvaPlaybackManager::InvalidatePlaybackAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 345 · function

```
void FAvaPlaybackManager::InvalidatePlaybackAssetEntry(const FSoftObjectPath & InAssetPath)
```

AST · строки 345–355

```
347 Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = GetPlaybackAssetEntry(InAssetPath))
349   Вызывает AssetEntry->ForAllPlaybackInstances([this](FAvaPlaybackInstance& InPlaybackInstance) { OnPlaybackInstanceInvalidated.Broadcast(InPlaybackInstance); })
354 Вызывает PlaybackAssetEntries.Remove(InAssetPath)
```

<a id="sym-836307"></a>

## FAvaPlaybackManager::InvalidatePlaybackAssetEntry::__anon986c5fc20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 350 · function

```
FAvaPlaybackManager::InvalidatePlaybackAssetEntry::__anon986c5fc20202(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [this]
351 Вызывает OnPlaybackInstanceInvalidated.Broadcast(InPlaybackInstance)
```

<a id="sym-836308"></a>

## FAvaPlaybackManager::LoadPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 357 · function

```
UAvaPlaybackGraph * FAvaPlaybackManager::LoadPlaybackObject(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions) const
```

AST · строки 357–402

```
359 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaPlaybackManager::LoadPlaybackObject)
361 Объявляет — const FString PackageName = InAssetPath.GetLongPackageName();
365 Если (FAvaPlaybackUtils::IsMapAsset(PackageName))
367   Объявляет — UAvaPlaybackGraph* const AvaPlayback = BuildPlaybackFromWorld(TSoftObjectPtr<UWorld>(InAssetPath), InChannelName, InLoadOptions);
368   Вызывает check(AvaPlayback)
369   Возвращает AvaPlayback
372 Объявляет — UObject* LoadedAsset = InAssetPath.ResolveObject();
373 Если (!LoadedAsset)
375   Записывает в LoadedAsset значение InAssetPath.TryLoad()
376   Если (!LoadedAsset)
378     Вызывает UE_LOGF(LogAvaPlaybackManager, Error, "Failed to load asset \"%ls\"", *InAssetPath.ToString())
379     Возвращает nullptr
385 Если (UAvaPlaybackGraph* const AvaPlayback = Cast<UAvaPlaybackGraph>(LoadedAsset))
387   Возвращает AvaPlayback
390 Если (UWorld* const World = Cast<UWorld>(LoadedAsset))
392   Объявляет — UAvaPlaybackGraph* const AvaPlayback = BuildPlaybackFromWorld(World, InChannelName, InLoadOptions);
393   Вызывает check(AvaPlayback)
394   Возвращает AvaPlayback
397 Вызывает UE_LOGF(LogAvaPlaybackManager, Error, "Asset \"%ls\" is not a supported Motion Design playback asset (\"%ls\").", *InAssetPath.ToString(), *LoadedAsset->GetClass()->GetFullName())
401 Возвращает nullptr
```

<a id="sym-836309"></a>

## FAvaPlaybackManager::BuildPlaybackFromWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 404 · function

```
UAvaPlaybackGraph * FAvaPlaybackManager::BuildPlaybackFromWorld(const TSoftObjectPtr<UWorld> & InWorld,const FString & InChannelName,const FString & InLoadOptions) const
```

AST · строки 404–416

```
406 Объявляет — using namespace UE::AvaPlaybackManager::Private;
407 Объявляет — FAvaPlaybackGraphBuilder GraphBuilder(GetPlayableGroupManager());
410 Объявляет — UAvaPlaybackNodeLevelPlayer* const PlayerNode = GraphBuilder.ConstructPlaybackNode<UAvaPlaybackNodeLevelPlayer>();
411 Вызывает PlayerNode->SetAsset(InWorld)
412 Вызывает PlayerNode->SetLoadOptions(InLoadOptions)
414 Вызывает GraphBuilder.ConnectToRoot(InChannelName, PlayerNode)
415 Возвращает GraphBuilder.FinishBuilding()
```

<a id="sym-836310"></a>

## FAvaPlaybackManager::StopAllPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 418 · function

```
TArray<FSoftObjectPath> FAvaPlaybackManager::StopAllPlaybacks(bool bInUnload)
```

AST · строки 418–454

```
420 Объявляет — using namespace UE::AvaPlaybackManager::Private;
421 Объявляет — TArray<FSoftObjectPath> StoppedPlaybackObjectPaths;
423 Если (UObjectInitialized())
425   Объявляет — const EAvaPlaybackStopOptions PlaybackStopOptions = GetPlaybackStopOptions(bInUnload);
426   Объявляет — const EAvaPlaybackUnloadOptions PlaybackUnloadOptions = GetPlaybackUnloadOptions();
427   Перебор — for (TPair<FSoftObjectPath, TSharedPtr<FAvaPlaybackSourceAssetEntry>> AssetEntry : PlaybackAssetEntries)
429     Если (AssetEntry.Value)
431       Вызывает StoppedPlaybackObjectPaths.Add(AssetEntry.Key)
432       Вызывает AssetEntry.Value->ForAllPlaybackInstances([PlaybackStopOptions, PlaybackUnloadOptions, bInUnload](FAvaPlaybackInstance& InPlaybackInstance) { if (InPlaybackInstance.IsPlaying()) { InPlaybackInstance.Playback->Stop(PlaybackStopOptions); InPlaybackInstance.Status = EAvaPlaybackStatus::Loaded; } else if (bInUnload) { InPlaybackInstance.Playback->UnloadInstances(PlaybackUnloadOptions); InPlaybackInstance.Status = EAvaPlaybackStatus::Available; } })
449 Если (bInUnload)
451   Вызывает PlaybackAssetEntries.Empty()
453 Возвращает StoppedPlaybackObjectPaths
```

<a id="sym-836311"></a>

## FAvaPlaybackManager::StopAllPlaybacks::__anon986c5fc20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 433 · function

```
FAvaPlaybackManager::StopAllPlaybacks::__anon986c5fc20302(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 433–444

```
432 Захват лямбды — [PlaybackStopOptions, PlaybackUnloadOptions, bInUnload]
434 Если (InPlaybackInstance.IsPlaying())
436   Вызывает InPlaybackInstance.Playback->Stop(PlaybackStopOptions)
437   Записывает в InPlaybackInstance.Status значение EAvaPlaybackStatus::Loaded
439 Иначе
439   Если (bInUnload)
441     Вызывает InPlaybackInstance.Playback->UnloadInstances(PlaybackUnloadOptions)
442     Записывает в InPlaybackInstance.Status значение EAvaPlaybackStatus::Available
```

<a id="sym-836312"></a>

## FAvaPlaybackManager::PushAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 456 · function

```
bool FAvaPlaybackManager::PushAnimationCommand(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,EAvaPlaybackAnimAction InAction,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

AST · строки 456–487

```
458 Объявляет — bool bAnimationCommandPushed = false;
459 Если (InInstanceId.IsValid())
462   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindPlaybackInstance(InInstanceId, InSourcePath, InChannelName))
464     Вызывает PlaybackInstance->GetPlayback()->PushAnimationCommand(InSourcePath, InChannelName, InAction, InAnimSettings)
465     Записывает в bAnimationCommandPushed значение true
468 Иначе
471   Вызывает ForAllPlaybackInstances([InSourcePath, InChannelName, InAction, InAnimSettings, &bAnimationCommandPushed](FAvaPlaybackInstance& InPlaybackInstance) { if (InPlaybackInstance.GetPlayback()->HasPlayerNodeForSourceAsset(InSourcePath)) { InPlaybackInstance.GetPlayback()->PushAnimationCommand(InSourcePath, InChannelName, InAction, InAnimSettings); bAnimationCommandPushed = true; } })
481 Если (!bAnimationCommandPushed && bEnablePlaybackCommandsBuffering)
483   Объявляет — FString CommandBufferKey = MakeCommandBufferKey(InInstanceId, InSourcePath, InChannelName);
484   Вызывает GetOrCreatePlaybackCommandBuffers(MoveTemp(CommandBufferKey)).AnimationCommands.Add({InAction, InAnimSettings})
486 Возвращает bAnimationCommandPushed
```

<a id="sym-836313"></a>

## FAvaPlaybackManager::PushAnimationCommand::__anon986c5fc20402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 472 · function

```
FAvaPlaybackManager::PushAnimationCommand::__anon986c5fc20402(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 472–478

```
471 Захват лямбды — [InSourcePath, InChannelName, InAction, InAnimSettings, &bAnimationCommandPushed]
473 Если (InPlaybackInstance.GetPlayback()->HasPlayerNodeForSourceAsset(InSourcePath))
475   Вызывает InPlaybackInstance.GetPlayback()->PushAnimationCommand(InSourcePath, InChannelName, InAction, InAnimSettings)
476   Записывает в bAnimationCommandPushed значение true
```

<a id="sym-836314"></a>

## FAvaPlaybackManager::PushRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 489 · function

```
bool FAvaPlaybackManager::PushRemoteControlCommand(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

AST · строки 489–520

```
491 Объявляет — bool bRemoteControlValuesPushed = false;
492 Если (InInstanceId.IsValid())
495   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindPlaybackInstance(InInstanceId, InSourcePath, InChannelName))
497     Вызывает PlaybackInstance->GetPlayback()->PushRemoteControlValues(InSourcePath, InChannelName, InRemoteControlValues, InFlags)
498     Записывает в bRemoteControlValuesPushed значение true
501 Иначе
504   Вызывает ForAllPlaybackInstances([InSourcePath, InChannelName, InRemoteControlValues, &bRemoteControlValuesPushed, InFlags](FAvaPlaybackInstance& InPlaybackInstance) { if (InPlaybackInstance.GetPlayback()->HasPlayerNodeForSourceAsset(InSourcePath)) { InPlaybackInstance.GetPlayback()->PushRemoteControlValues(InSourcePath, InChannelName, InRemoteControlValues, InFlags); bRemoteControlValuesPushed = true; } })
514 Если (!bRemoteControlValuesPushed && bEnablePlaybackCommandsBuffering)
516   Объявляет — FString CommandBufferKey = MakeCommandBufferKey(InInstanceId, InSourcePath, InChannelName);
517   Вызывает GetOrCreatePlaybackCommandBuffers(MoveTemp(CommandBufferKey)).RemoteControlCommands.Add({InRemoteControlValues, InFlags})
519 Возвращает bRemoteControlValuesPushed
```

<a id="sym-836315"></a>

## FAvaPlaybackManager::PushRemoteControlCommand::__anon986c5fc20502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 505 · function

```
FAvaPlaybackManager::PushRemoteControlCommand::__anon986c5fc20502(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 505–511

```
504 Захват лямбды — [InSourcePath, InChannelName, InRemoteControlValues, &bRemoteControlValuesPushed, InFlags]
506 Если (InPlaybackInstance.GetPlayback()->HasPlayerNodeForSourceAsset(InSourcePath))
508   Вызывает InPlaybackInstance.GetPlayback()->PushRemoteControlValues(InSourcePath, InChannelName, InRemoteControlValues, InFlags)
509   Записывает в bRemoteControlValuesPushed значение true
```

<a id="sym-836316"></a>

## FAvaPlaybackManager::PushPlaybackTransitionStartCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 522 · function

```
bool FAvaPlaybackManager::PushPlaybackTransitionStartCommand(UAvaPlaybackTransition * InTransitionToStart)
```

AST · строки 522–526

```
524 Вызывает PendingStartTransitions.AddUnique(InTransitionToStart)
525 Возвращает true
```

<a id="sym-836317"></a>

## FAvaPlaybackManager::ApplyPendingCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 528 · function

```
void FAvaPlaybackManager::ApplyPendingCommands(UAvaPlaybackGraph * InPlaybackObject,const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName)
```

AST · строки 528–549

```
530 Если (!InPlaybackObject || PlaybackObjectCommandBuffers.IsEmpty())
532   Завершает вызов без значения
535 Объявляет — const FString CommandBufferKey = MakeCommandBufferKey(InInstanceId, InSourcePath, InChannelName);
537 Если (const FPlaybackObjectCommandBuffers* Commands = GetPlaybackCommandBuffers(CommandBufferKey))
539   Перебор — for (const FPlaybackObjectCommandBuffers::FAnimationCommand& AnimCommand : Commands->AnimationCommands)
541     Вызывает InPlaybackObject->PushAnimationCommand(InSourcePath, InChannelName, AnimCommand.AnimAction, AnimCommand.AnimPlaySettings)
543   Перебор — for (const FPlaybackObjectCommandBuffers::FRemoteControlCommand& RCCommand : Commands->RemoteControlCommands)
545     Вызывает InPlaybackObject->PushRemoteControlValues(InSourcePath, InChannelName, RCCommand.Values, RCCommand.UpdateFlags)
547   Вызывает PlaybackObjectCommandBuffers.Remove(CommandBufferKey)
```

<a id="sym-836318"></a>

## FAvaPlaybackManager::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 551 · function

```
void FAvaPlaybackManager::OnPackageModified(const FName & InPackageName,EAvaPlaybackPackageEventFlags InFlags)
```

AST · строки 551–637

```
553 Вызывает InvalidateCachedLocalAssetStatus(InPackageName)
555 Объявляет — TArray<UAvaPlayableGroup*> PlayableGroupsToFlush;
558 Перебор — for (TPair<FSoftObjectPath, TSharedPtr<FAvaPlaybackSourceAssetEntry>>& AssetEntry : PlaybackAssetEntries)
560   Если (AssetEntry.Value)
562     Объявляет — const FName SourcePackageFName = AssetEntry.Key.GetLongPackageFName();
563     Если (SourcePackageFName == InPackageName)
565       Вызывает AssetEntry.Value->ForAllPlaybackInstances([this, SourcePackageFName](FAvaPlaybackInstance& InPlaybackInstance) { OnPlaybackInstanceInvalidated.Broadcast(InPlaybackInstance); UE_LOGF(LogAvaPlaybackManager, Log, "Package \"%ls\" being touched caused asset \"%ls\" to be invalidated.", *SourcePackageFName.ToString(), *InPlaybackInstance.SourcePath.ToString()); // Disconnect from the cache so it doesn't get recycled. InPlaybackInstance.AssetEntryWeak.Reset(); })
577       Вызывает AssetEntry.Value->ForAllPlaybackInstances([this, SourcePackageFName, &PlayableGroupsToFlush](FAvaPlaybackInstance& InPlaybackInstance) { InPlaybackInstance.AssetEntryWeak.Reset(); if (InPlaybackInstance.GetPlayback()) { TArray<UAvaPlayable*> Playables; InPlaybackInstance.GetPlayback()->GetAllPlayables(Playables); for (const UAvaPlayable* Playable : Playables) { PlayableGroupsToFlush.AddUnique(Playable->GetPlayableGroup()); } } InPlaybackInstance.Unload(); // this should lead to calling UnloadAsset(). }, true, false)
591       Вызывает AssetEntry.Value->AvailableInstances.Reset()
599 Перебор — for (const UAvaPlayableGroup* PlayableGroup : PlayableGroupsToFlush)
603   Если (PlayableGroup->GetPlayWorld())
605     Вызывает PlayableGroup->GetPlayWorld()->UpdateLevelStreaming()
609 Если (PlayableGroupsToFlush.Num() > 0)
612   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
616 Если (EnumHasAnyFlags(InFlags, EAvaPlaybackPackageEventFlags::External))
618   Если (UPackage* ExistingPackage = FindPackage(nullptr, *InPackageName.ToString()))
622     Объявляет — using namespace UE::AvaPlaybackManager::Private;
625     Если (FAvaPlaybackUtils::IsPackageDeleted(ExistingPackage) || ShouldForcePurgePackage(InFlags))
627       Вызывает UE_LOGF(LogAvaPlaybackManager, Log, "Loaded package \"%ls\" being deleted on an external process requires a purge.", *InPackageName.ToString())
628       Вызывает FAvaPlaybackUtils::PurgePackages({ExistingPackage})
630     Иначе
632       Вызывает UE_LOGF(LogAvaPlaybackManager, Log, "Loaded package \"%ls\" being touched on an external process requires a reload.", *InPackageName.ToString())
633       Вызывает FAvaPlaybackUtils::ReloadPackages({ExistingPackage})
```

<a id="sym-836319"></a>

## FAvaPlaybackManager::OnPackageModified::__anon986c5fc20602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 566 · function

```
FAvaPlaybackManager::OnPackageModified::__anon986c5fc20602(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 566–574

```
565 Захват лямбды — [this, SourcePackageFName]
567 Вызывает OnPlaybackInstanceInvalidated.Broadcast(InPlaybackInstance)
568 Вызывает UE_LOGF(LogAvaPlaybackManager, Log, "Package \"%ls\" being touched caused asset \"%ls\" to be invalidated.", *SourcePackageFName.ToString(), *InPlaybackInstance.SourcePath.ToString())
573 Вызывает InPlaybackInstance.AssetEntryWeak.Reset()
```

<a id="sym-836320"></a>

## FAvaPlaybackManager::OnPackageModified::__anon986c5fc20702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 578 · function

```
FAvaPlaybackManager::OnPackageModified::__anon986c5fc20702(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 578–590

```
577 Захват лямбды — [this, SourcePackageFName, &PlayableGroupsToFlush]
579 Вызывает InPlaybackInstance.AssetEntryWeak.Reset()
580 Если (InPlaybackInstance.GetPlayback())
582   Объявляет — TArray<UAvaPlayable*> Playables;
583   Вызывает InPlaybackInstance.GetPlayback()->GetAllPlayables(Playables)
584   Перебор — for (const UAvaPlayable* Playable : Playables)
586     Вызывает PlayableGroupsToFlush.AddUnique(Playable->GetPlayableGroup())
589 Вызывает InPlaybackInstance.Unload()
```

<a id="sym-836321"></a>

## FAvaPlaybackManager::OnParentWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 639 · function

```
void FAvaPlaybackManager::OnParentWorldBeginTearDown()
```

AST · строки 639–656

```
641 Вызывает ForAllPlaybackInstances([](FAvaPlaybackInstance& InPlaybackInstance) { if (InPlaybackInstance.Playback->IsPlaying()) { InPlaybackInstance.Playback->Stop(EAvaPlaybackStopOptions::ForceImmediate | EAvaPlaybackStopOptions::Unload); } else { InPlaybackInstance.Playback->UnloadInstances(EAvaPlaybackUnloadOptions::ForceImmediate); } })
653 Вызывает PlaybackAssetEntries.Empty()
654 Вызывает PlaybackObjectCommandBuffers.Empty()
655 Вызывает PlayableGroupManager->Shutdown()
```

<a id="sym-836322"></a>

## FAvaPlaybackManager::OnParentWorldBeginTearDown::__anon986c5fc20802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 642 · function

```
FAvaPlaybackManager::OnParentWorldBeginTearDown::__anon986c5fc20802(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 642–651

```
641 Захват лямбды — []
643 Если (InPlaybackInstance.Playback->IsPlaying())
645   Вызывает InPlaybackInstance.Playback->Stop(EAvaPlaybackStopOptions::ForceImmediate | EAvaPlaybackStopOptions::Unload)
647 Иначе
649   Вызывает InPlaybackInstance.Playback->UnloadInstances(EAvaPlaybackUnloadOptions::ForceImmediate)
```

<a id="sym-836323"></a>

## FAvaPlaybackManager::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 658 · function

```
bool FAvaPlaybackManager::HandleStatCommand(const TArray<FString> & InArgs)
```

AST · строки 658–726

```
660 Вызывает check(!InArgs.IsEmpty())
663 Объявляет — FCommonViewportClient* ViewportClient = GStatProcessingViewportClient ? GStatProcessingViewportClient : GEngine->GameViewport.Get();
665 Вызывает IAvaMediaModule::Get().GetEditorViewportClientDelegate().ExecuteIfBound(&ViewportClient)
667 Объявляет — bool bPreviousAvaModuleRuntimeStatProcessingEnabled = false;
670 Если (!ViewportClient)
672   Объявляет — bool bFound = false;
674   Перебор — for (TPair<FSoftObjectPath, TSharedPtr<FAvaPlaybackSourceAssetEntry>>& AssetEntry : PlaybackAssetEntries)
676     Вызывает ForAllPlaybackInstances([&ViewportClient](FAvaPlaybackInstance& InPlaybackInstance) { const TArray<UAvaGameInstance*> ActiveGameInstances = InPlaybackInstance.Playback->GetActiveGameInstances(); for (const UAvaGameInstance* GameInstance : ActiveGameInstances) { if (IsValid(GameInstance->GetWorld()) && IsValid(GameInstance->GetAvaGameViewportClient())) { ViewportClient = GameInstance->GetAvaGameViewportClient(); break; } } })
688     Если (ViewportClient)
691       Записывает в bPreviousAvaModuleRuntimeStatProcessingEnabled значение IAvaModule::Get().SetRuntimeStatProcessingEnabled(true)
692       Записывает в bFound значение true
693       Выходит из ближайшего цикла или switch — break;
696   Если (!bFound)
698     Вызывает UE_LOGF(LogAvaPlaybackManager, Warning, "No Active Motion Design Game Instances found to apply the stat '%ls' command on.", *InArgs[0])
702 Если (ViewportClient)
704   Объявляет — FCommonViewportClient* PreviousStatProcessingViewportClient = GStatProcessingViewportClient;
705   Записывает в GStatProcessingViewportClient значение ViewportClient
707   Объявляет — FString StatCommand = TEXT("STAT ");
708   Обновляет StatCommand операцией += с InArgs[0]
709   Вызывает GEngine->Exec(ViewportClient->GetWorld(), *StatCommand, *GLog)
711   Записывает в GStatProcessingViewportClient значение PreviousStatProcessingViewportClient
712   Вызывает IAvaModule::Get().SetRuntimeStatProcessingEnabled(bPreviousAvaModuleRuntimeStatProcessingEnabled)
713   Возвращает true
717 Объявляет — IAvaModule& AvaModule = IAvaModule::Get();
718 Вызывает AvaModule.SetRuntimeStatEnabled(*InArgs[0], !AvaModule.IsRuntimeStatEnabled(InArgs[0]))
725 Возвращает false
```

<a id="sym-836324"></a>

## FAvaPlaybackManager::HandleStatCommand::__anon986c5fc20902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 677 · function

```
FAvaPlaybackManager::HandleStatCommand::__anon986c5fc20902(FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 677–687

```
676 Захват лямбды — [&ViewportClient]
678 Объявляет — const TArray<UAvaGameInstance*> ActiveGameInstances = InPlaybackInstance.Playback->GetActiveGameInstances();
679 Перебор — for (const UAvaGameInstance* GameInstance : ActiveGameInstances)
681   Если (IsValid(GameInstance->GetWorld()) && IsValid(GameInstance->GetAvaGameViewportClient()))
683     Записывает в ViewportClient значение GameInstance->GetAvaGameViewportClient()
684     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-836325"></a>

## FAvaPlaybackManager::IsPlaybackAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 728 · function

```
bool FAvaPlaybackManager::IsPlaybackAsset(const FAssetData & InAssetData)
```

AST · строки 728–731

```
730 Возвращает FAvaPlaybackUtils::IsPlayableAsset(InAssetData) || InAssetData.IsInstanceOf(StaticClass<UAvaPlaybackGraph>())
```

<a id="sym-836326"></a>

## FAvaPlaybackManager::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 733 · function

```
void FAvaPlaybackManager::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 733–742

```
736 Если (InObjectSaveContext.IsProceduralSave())
738   Завершает вызов без значения
741 Вызывает OnPackageModified(InPackage->GetFName())
```

<a id="sym-836327"></a>

## FAvaPlaybackManager::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 744 · function

```
void FAvaPlaybackManager::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

AST · строки 744–751

```
746 Вызывает UE_LOGF(LogAvaPlaybackManager, Verbose, "A sync operation has touched the package \"%ls\" on disk. Playback manager notified.", *InPackageName.ToString())
750 Вызывает OnPackageModified(InPackageName)
```

<a id="sym-836328"></a>

## FAvaPlaybackManager::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 753 · function

```
void FAvaPlaybackManager::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 753–763

```
756 Вызывает OnPackageModified(InAssetData.PackageName)
759 Если (IsPlaybackAsset(InAssetData))
761   Вызывает OnLocalPlaybackAssetRemoved.Broadcast(InAssetData.ToSoftObjectPath())
```

<a id="sym-836329"></a>

## FAvaPlaybackManager::GetOrCreatePlaybackCommandBuffers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 765 · function

```
FAvaPlaybackManager::FPlaybackObjectCommandBuffers & FAvaPlaybackManager::GetOrCreatePlaybackCommandBuffers(FString && InPlaybackKey)
```

Границы Ctags · строки 765–772

```
767 Если (FPlaybackObjectCommandBuffers* ObjectCommands = PlaybackObjectCommandBuffers.Find(InPlaybackKey))
769   Возвращает *ObjectCommands
771 Возвращает PlaybackObjectCommandBuffers.Emplace(MoveTemp(InPlaybackKey))
```

<a id="sym-836330"></a>

## FAvaPlaybackManager::GetPlaybackCommandBuffers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 774 · function

```
const FAvaPlaybackManager::FPlaybackObjectCommandBuffers * FAvaPlaybackManager::GetPlaybackCommandBuffers(const FString & InPlaybackKey) const
```

Возвращает результат PlaybackObjectCommandBuffers.Find с аргументами InPlaybackKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает PlaybackObjectCommandBuffers.Find(InPlaybackKey)
```

<a id="sym-836331"></a>

## FAvaPlaybackInstance::FAvaPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 779 · function

```
FAvaPlaybackInstance::FAvaPlaybackInstance(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,UAvaPlaybackGraph * InPlayback)
```

AST · строки 779–796

```
780 Инициализирует — : InstanceId(InInstanceId) , ChannelName(InChannelName) , ChannelFName(InChannelName) , SourcePath(InSourcePath) , Playback(InPlayback) , Status(EAvaPlaybackStatus::Loaded)
787 Если (Playback)
790   Если (UAvaPlayable* Playable = Playback->FindPlayable(SourcePath, ChannelFName))
792     Вызывает Playable->SetInstanceId(InstanceId)
794   Вызывает Playback->OnPlayableCreated.AddRaw(this, &FAvaPlaybackInstance::OnPlayableCreated)
```

<a id="sym-836332"></a>

## FAvaPlaybackInstance::~FAvaPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 798 · function

```
FAvaPlaybackInstance::~FAvaPlaybackInstance()
```

AST · строки 798–804

```
800 Если (Playback)
802   Вызывает Playback->OnPlayableCreated.RemoveAll(this)
```

<a id="sym-836333"></a>

## FAvaPlaybackInstance::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 806 · function

```
void FAvaPlaybackInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Playback . Сам вызов записан как отдельная инструкция.

AST · строки 806–809

```
808 Вызывает Collector.AddReferencedObject( Playback )
```

<a id="sym-836334"></a>

## FAvaPlaybackInstance::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 811 · function

```
FString FAvaPlaybackInstance::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAvaPlaybackInstance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает TEXT("FAvaPlaybackInstance")
```

<a id="sym-836335"></a>

## FAvaPlaybackInstance::SetInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 816 · function

```
void FAvaPlaybackInstance::SetInstanceId(const FGuid & InInstanceId)
```

AST · строки 816–827

```
818 Записывает в InstanceId значение InInstanceId
819 Если (Playback)
822   Если (UAvaPlayable* Playable = Playback->FindPlayable(SourcePath, ChannelFName))
824     Вызывает Playable->SetInstanceId(InstanceId)
```

<a id="sym-836336"></a>

## FAvaPlaybackInstance::SetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 829 · function

```
void FAvaPlaybackInstance::SetInstanceUserData(const FString & InUserData)
```

AST · строки 829–840

```
831 Записывает в InstanceUserData значение InUserData
832 Если (Playback)
835   Если (UAvaPlayable* Playable = Playback->FindPlayable(SourcePath, ChannelFName))
837     Вызывает Playable->SetUserData(InUserData)
```

<a id="sym-836337"></a>

## FAvaPlaybackInstance::UpdateStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 842 · function

```
bool FAvaPlaybackInstance::UpdateStatus()
```

AST · строки 842–930

```
844 Объявляет — using namespace UE::AvaPlaybackManager::Private;
845 Объявляет — using namespace UE::AvaPlayback::Utils;
847 Если (!IsPlaybackValid(Playback))
849   Возвращает false
852 Объявляет — EAvaPlaybackStatus NewStatus = Status;
854 Если (Playback->IsPlaying())
856   Если (const UAvaPlayable* Playable = Playback->FindPlayable(SourcePath, ChannelFName))
858     Выбор ветви — switch (Playable->GetPlayableStatus())
860       Ветка EAvaPlayableStatus::Unloaded
861         Записывает в NewStatus значение EAvaPlaybackStatus::Available
862         Выходит из ближайшего цикла или switch — break;
863       Ветка EAvaPlayableStatus::Loading
864         Записывает в NewStatus значение EAvaPlaybackStatus::Loading
865         Выходит из ближайшего цикла или switch — break;
866       Ветка EAvaPlayableStatus::Loaded
867         Записывает в NewStatus значение EAvaPlaybackStatus::Loaded
868         Выходит из ближайшего цикла или switch — break;
869       Ветка EAvaPlayableStatus::Visible
870         Записывает в NewStatus значение Playable->GetPlayableGroup()->IsRenderTargetReady() ? EAvaPlaybackStatus::Started : EAvaPlaybackStatus::Starting
871         Выходит из ближайшего цикла или switch — break;
874   Иначе
877     Записывает в NewStatus значение EAvaPlaybackStatus::Loading
880     Если (Status != NewStatus)
882       Вызывает UE_LOGF(LogAvaPlaybackManager, Verbose, "%ls Playback Instance {%ls} Status Changed: %ls -> %ls because Playable \"%ls\" (%ls) was not found in PLAYING instance.", *GetBriefFrameInfo(), *GetPrettyPlaybackInstanceInfo(this), *StaticEnumToString(Status), *StaticEnumToString(NewStatus), *SourcePath.GetAssetName(), *ChannelName)
889 Иначе
892   Если (const UAvaPlayable* Playable = Playback->FindPlayable(SourcePath, ChannelFName))
894     Выбор ветви — switch (Playable->GetPlayableStatus())
896       Ветка EAvaPlayableStatus::Unloaded
897         Записывает в NewStatus значение EAvaPlaybackStatus::Available
898         Выходит из ближайшего цикла или switch — break;
899       Ветка EAvaPlayableStatus::Loading
900         Записывает в NewStatus значение EAvaPlaybackStatus::Loading
901         Выходит из ближайшего цикла или switch — break;
902       Ветка EAvaPlayableStatus::Loaded
903       Ветка EAvaPlayableStatus::Visible
904         Записывает в NewStatus значение EAvaPlaybackStatus::Loaded
905         Выходит из ближайшего цикла или switch — break;
908   Иначе
910     Записывает в NewStatus значение EAvaPlaybackStatus::Loading
913     Если (Status != NewStatus)
915       Вызывает UE_LOGF(LogAvaPlaybackManager, Verbose, "%ls Playback Instance {%ls} Status Changed: %ls -> %ls because Playable \"%ls\" (%ls) was not found in instance.", *GetBriefFrameInfo(), *GetPrettyPlaybackInstanceInfo(this), *StaticEnumToString(Status), *StaticEnumToString(NewStatus), *SourcePath.GetAssetName(), *ChannelName)
923 Если (NewStatus != Status)
925   Записывает в Status значение NewStatus
926   Возвращает true
929 Возвращает false
```

<a id="sym-836338"></a>

## FAvaPlaybackInstance::Unload

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 932 · function

```
void FAvaPlaybackInstance::Unload()
```

AST · строки 932–950

```
934 Объявляет — const TSharedPtr<FAvaPlaybackManager> Manager = GetManager();
936 Если (Playback->IsPlaying())
938   Вызывает Playback->Stop(Manager ? Manager->GetPlaybackStopOptions(true) : EAvaPlaybackStopOptions::Unload)
940 Иначе
942   Вызывает Playback->UnloadInstances(Manager ? Manager->GetPlaybackUnloadOptions() : EAvaPlaybackUnloadOptions::None)
946 Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = AssetEntryWeak.Pin())
948   Вызывает AssetEntry->DiscardInstance(this)
```

<a id="sym-836339"></a>

## FAvaPlaybackInstance::Recycle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 952 · function

```
void FAvaPlaybackInstance::Recycle()
```

AST · строки 952–958

```
954 Если (const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = AssetEntryWeak.Pin())
956   Вызывает AssetEntry->RecycleInstance(this)
```

<a id="sym-836340"></a>

## FAvaPlaybackInstance::GetManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 961 · function

```
TSharedPtr<FAvaPlaybackManager> FAvaPlaybackInstance::GetManager() const
```

AST · строки 961–965

```
963 Объявляет — const TSharedPtr<FAvaPlaybackSourceAssetEntry> AssetEntry = AssetEntryWeak.Pin();
964 Возвращает AssetEntry ? AssetEntry->GetManager() : TSharedPtr<FAvaPlaybackManager>()
```

<a id="sym-836341"></a>

## FAvaPlaybackInstance::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 967 · function

```
void FAvaPlaybackInstance::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

AST · строки 967–975

```
970 Если (InPlayable)
972   Вызывает InPlayable->SetInstanceId(InstanceId)
973   Вызывает InPlayable->SetUserData(InstanceUserData)
```

<a id="sym-836342"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 977 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstance(const FGuid & InInstanceId,bool bInAvailableInstances,bool bInUsedInstances) const
```

AST · строки 977–984

```
980 Возвращает FindPlaybackInstanceByPredicate([InInstanceId](const FAvaPlaybackInstance& InPlaybackInstance) ->bool { return InPlaybackInstance.GetInstanceId() == InInstanceId; }, bInAvailableInstances, bInUsedInstances)
```

<a id="sym-836343"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstance::__anon986c5fc20a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 981 · function

```
bool FAvaPlaybackSourceAssetEntry::FindPlaybackInstance::__anon986c5fc20a02(const FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 981–983

```
980 Захват лямбды — [InInstanceId]
982 Возвращает InPlaybackInstance.GetInstanceId() == InInstanceId
```

<a id="sym-836344"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 986 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel(const FString & InChannelName,bool bInAvailableInstances,bool bInUsedInstances) const
```

AST · строки 986–993

```
989 Возвращает FindPlaybackInstanceByPredicate([InChannelName](const FAvaPlaybackInstance& InPlaybackInstance) ->bool { return InPlaybackInstance.GetChannelName() == InChannelName; }, bInAvailableInstances, bInUsedInstances)
```

<a id="sym-836345"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel::__anon986c5fc20b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 990 · function

```
bool FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel::__anon986c5fc20b02(const FAvaPlaybackInstance& InPlaybackInstance)
```

Лямбда AST · строки 990–992

```
989 Захват лямбды — [InChannelName]
991 Возвращает InPlaybackInstance.GetChannelName() == InChannelName
```

<a id="sym-836346"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceByPredicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 995 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceByPredicate(TFunctionRef<bool (const FAvaPlaybackInstance &)> InPredicate,bool bInAvailableInstances,bool bInUsedInstances) const
```

AST · строки 995–1027

```
998 Объявляет — using namespace UE::AvaPlaybackManager::Private;
999 Если (bInAvailableInstances)
1001   Перебор — for (const TSharedPtr<FAvaPlaybackInstance>& PlaybackInstance : AvailableInstances)
1003     Если (PlaybackInstance && IsPlaybackValid(PlaybackInstance->GetPlayback()))
1005       Если (InPredicate(*PlaybackInstance))
1007         Возвращает PlaybackInstance
1012 Если (bInUsedInstances)
1014   Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& PlaybackInstanceWeak : UsedInstances)
1016     Объявляет — TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = PlaybackInstanceWeak.Pin();
1017     Если (PlaybackInstance && IsPlaybackValid(PlaybackInstance->GetPlayback()))
1019       Если (InPredicate(*PlaybackInstance))
1021         Возвращает PlaybackInstance
1026 Возвращает TSharedPtr<FAvaPlaybackInstance>()
```

<a id="sym-836347"></a>

## FAvaPlaybackSourceAssetEntry::ForAllPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1029 · function

```
void FAvaPlaybackSourceAssetEntry::ForAllPlaybackInstances(TFunctionRef<void (FAvaPlaybackInstance &)> InFunction,bool bInAvailableInstances,bool bInUsedInstances)
```

AST · строки 1029–1054

```
1032 Объявляет — using namespace UE::AvaPlaybackManager::Private;
1033 Если (bInAvailableInstances)
1035   Перебор — for (TSharedPtr<FAvaPlaybackInstance>& PlaybackInstance : AvailableInstances)
1037     Если (PlaybackInstance && IsPlaybackValid(PlaybackInstance->GetPlayback()))
1039       Вызывает InFunction(*PlaybackInstance)
1043 Если (bInUsedInstances)
1045   Перебор — for (TWeakPtr<FAvaPlaybackInstance>& PlaybackInstanceWeak : UsedInstances)
1047     Объявляет — TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = PlaybackInstanceWeak.Pin();
1048     Если (PlaybackInstance && IsPlaybackValid(PlaybackInstance->GetPlayback()))
1050       Вызывает InFunction(*PlaybackInstance)
```

<a id="sym-836348"></a>

## FAvaPlaybackSourceAssetEntry::DiscardInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1056 · function

```
void FAvaPlaybackSourceAssetEntry::DiscardInstance(FAvaPlaybackInstance * InInstanceToRemove)
```

AST · строки 1056–1080

```
1059 Объявляет — const int32 Index = AvailableInstances.IndexOfByPredicate([InInstanceToRemove](const TSharedPtr<FAvaPlaybackInstance>& InInstance) { return InInstance.Get() == InInstanceToRemove; });
1063 Если (Index != INDEX_NONE)
1065   Вызывает AvailableInstances.RemoveAtSwap(Index)
1066   Завершает вызов без значения
1070 Объявляет — const int32 Index = UsedInstances.IndexOfByPredicate([InInstanceToRemove](const TWeakPtr<FAvaPlaybackInstance>& InInstanceWeak) { const TSharedPtr<FAvaPlaybackInstance> Instance = InInstanceWeak.Pin(); return Instance.Get() == InInstanceToRemove; });
1075 Если (Index != INDEX_NONE)
1077   Вызывает UsedInstances.RemoveAtSwap(Index)
```

<a id="sym-836349"></a>

## FAvaPlaybackSourceAssetEntry::DiscardInstance::__anon986c5fc20c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1060 · function

```
FAvaPlaybackSourceAssetEntry::DiscardInstance::__anon986c5fc20c02(const TSharedPtr<FAvaPlaybackInstance>& InInstance)
```

Лямбда AST · строки 1060–1062

```
1059 Захват лямбды — [InInstanceToRemove]
1061 Возвращает InInstance.Get() == InInstanceToRemove
```

<a id="sym-836350"></a>

## FAvaPlaybackSourceAssetEntry::DiscardInstance::__anon986c5fc20d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1071 · function

```
FAvaPlaybackSourceAssetEntry::DiscardInstance::__anon986c5fc20d02(const TWeakPtr<FAvaPlaybackInstance>& InInstanceWeak)
```

Лямбда AST · строки 1071–1074

```
1070 Захват лямбды — [InInstanceToRemove]
1072 Объявляет — const TSharedPtr<FAvaPlaybackInstance> Instance = InInstanceWeak.Pin();
1073 Возвращает Instance.Get() == InInstanceToRemove
```

<a id="sym-836351"></a>

## FAvaPlaybackSourceAssetEntry::RecycleInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1082 · function

```
void FAvaPlaybackSourceAssetEntry::RecycleInstance(FAvaPlaybackInstance * InInstanceToRecycle)
```

AST · строки 1082–1095

```
1084 Объявляет — const int32 Index = UsedInstances.IndexOfByPredicate([InInstanceToRecycle](const TWeakPtr<FAvaPlaybackInstance>& InInstanceWeak) { const TSharedPtr<FAvaPlaybackInstance> Instance = InInstanceWeak.Pin(); return Instance.Get() == InInstanceToRecycle; });
1089 Если (Index != INDEX_NONE)
1091   Объявляет — const TSharedPtr<FAvaPlaybackInstance> InstanceToRecycle = UsedInstances[Index].Pin();
1092   Вызывает UsedInstances.RemoveAtSwap(Index)
1093   Вызывает AvailableInstances.Add(InstanceToRecycle)
```

<a id="sym-836352"></a>

## FAvaPlaybackSourceAssetEntry::RecycleInstance::__anon986c5fc20e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackManager.cpp, строка 1085 · function

```
FAvaPlaybackSourceAssetEntry::RecycleInstance::__anon986c5fc20e02(const TWeakPtr<FAvaPlaybackInstance>& InInstanceWeak)
```

Лямбда AST · строки 1085–1088

```
1084 Захват лямбды — [InInstanceToRecycle]
1086 Объявляет — const TSharedPtr<FAvaPlaybackInstance> Instance = InInstanceWeak.Pin();
1087 Возвращает Instance.Get() == InInstanceToRecycle
```

<a id="sym-836353"></a>

## FAvaPlaybackTransitionStartRequest::GetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 495 · function

```
EAvaPlayableTransitionFlags FAvaPlaybackTransitionStartRequest::GetTransitionFlags() const
```

AST · строки 495–495

```
495 Возвращает static_cast<EAvaPlayableTransitionFlags>(TransitionFlags)
```

<a id="sym-836354"></a>

## FAvaPlaybackTransitionStartRequest::SetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 496 · function

```
void FAvaPlaybackTransitionStartRequest::SetTransitionFlags(EAvaPlayableTransitionFlags InTransitionFlags)
```

AST · строки 496–496

```
496 Записывает в TransitionFlags значение static_cast<uint8>(InTransitionFlags)
```

<a id="sym-836355"></a>

## FAvaPlaybackTransitionEventEntry::FAvaPlaybackTransitionEventEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 530 · prototype

```
FAvaPlaybackTransitionEventEntry::FAvaPlaybackTransitionEventEntry()
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836356"></a>

## FAvaPlaybackTransitionEventEntry::FAvaPlaybackTransitionEventEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 532 · function

```
FAvaPlaybackTransitionEventEntry::FAvaPlaybackTransitionEventEntry(const FGuid & InInstanceId,EAvaPlayableTransitionEventFlags InFlags)
```

AST · строки 532–536

```
533 Инициализирует — : InstanceId(InInstanceId) , EventFlags(static_cast<uint8>(InFlags))
535 Пустое тело функции.
```

<a id="sym-836357"></a>

## FAvaPlaybackTransitionEventEntry::GetEventFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 539 · function

```
EAvaPlayableTransitionEventFlags FAvaPlaybackTransitionEventEntry::GetEventFlags() const
```

AST · строки 539–539

```
539 Возвращает static_cast<EAvaPlayableTransitionEventFlags>(EventFlags)
```

<a id="sym-836358"></a>

## FAvaPlaybackTransitionEventEntry::SetEventFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 540 · function

```
void FAvaPlaybackTransitionEventEntry::SetEventFlags(EAvaPlayableTransitionEventFlags InFlags)
```

AST · строки 540–540

```
540 Записывает в EventFlags значение static_cast<uint8>(InFlags)
```

<a id="sym-836359"></a>

## FAvaBroadcastOutputData::GetObjectFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackMessages.h, строка 609 · function

```
EObjectFlags FAvaBroadcastOutputData::GetObjectFlags() const
```

AST · строки 609–609

```
609 Возвращает static_cast<EObjectFlags>(ObjectFlags)
```

<a id="sym-836360"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaPlaybackServer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-836361"></a>

## UE::AvaPlaybackServer::Private::MakePlaybackStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 26 · function

```
FAvaPlaybackStatus * UE::AvaPlaybackServer::Private::MakePlaybackStatusMessage(const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus,const FString & InUserData,const bool bInUserDataValid=true)
```

AST · строки 26–37

```
29 Объявляет — FAvaPlaybackStatus* Message = FMessageEndpoint::MakeMessage<FAvaPlaybackStatus>();
30 Записывает в Message->InstanceId значение InInstanceId
31 Записывает в Message->ChannelName значение InChannelName
32 Записывает в Message->AssetPath значение InAssetPath
33 Записывает в Message->Status значение InStatus
34 Записывает в Message->UserData значение InUserData
35 Записывает в Message->bValidUserData значение bInUserDataValid
36 Возвращает Message
```

<a id="sym-836362"></a>

## UE::AvaPlaybackServer::Private::MakePlaybackStatusMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 39 · function

```
FAvaPlaybackStatus * UE::AvaPlaybackServer::Private::MakePlaybackStatusMessage(const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

AST · строки 39–43

```
42 Возвращает MakePlaybackStatusMessage(InInstanceId, InChannelName, InAssetPath, InStatus, FString(), /*bInUserDataValid*/ false)
```

<a id="sym-836363"></a>

## UE::AvaPlaybackServer::Private::GetCommandActionString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 45 · function

```
FString UE::AvaPlaybackServer::Private::GetCommandActionString(const FAvaPlaybackCommand & InCommand)
```

AST · строки 45–54

```
47 Объявляет — FString ActionString = AvaPlayback::Utils::StaticEnumToString(InCommand.Action);
48 Если (InCommand.Arguments.IsEmpty())
50   Возвращает ActionString
53 Возвращает FString::Printf(TEXT("%s \"%s\""), *ActionString, *InCommand.Arguments)
```

<a id="sym-836364"></a>

## UE::AvaPlaybackServer::Private::GetCommandActionPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 57 · function

```
int32 UE::AvaPlaybackServer::Private::GetCommandActionPriority(EAvaPlaybackAction InAction)
```

AST · строки 57–72

```
59 Выбор ветви — switch (InAction)
61   Ветка EAvaPlaybackAction::None
61     Возвращает 10
62   Ветка EAvaPlaybackAction::Load
62     Возвращает 1
63   Ветка EAvaPlaybackAction::Start
63     Возвращает 2
64   Ветка EAvaPlaybackAction::Stop
64     Возвращает 5
65   Ветка EAvaPlaybackAction::Unload
65     Возвращает 6
66   Ветка EAvaPlaybackAction::Status
66     Возвращает 7
67   Ветка EAvaPlaybackAction::SetUserData
67     Возвращает 3
68   Ветка EAvaPlaybackAction::GetUserData
68     Возвращает 4
69   Ветка default
70     Возвращает 10
```

<a id="sym-836365"></a>

## FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::FServerPlaybackInstanceTransitionCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 92 · prototype

```
FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::FServerPlaybackInstanceTransitionCollection()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836366"></a>

## FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::~FServerPlaybackInstanceTransitionCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 93 · prototype

```
FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::~FServerPlaybackInstanceTransitionCollection()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836367"></a>

## FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 96 · function

```
void FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Transitions. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Collector.AddReferencedObjects(Transitions)
```

<a id="sym-836368"></a>

## FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 101 · function

```
FString FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FServerPlaybackInstanceTransitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает TEXT("FServerPlaybackInstanceTransitions")
```

<a id="sym-836369"></a>

## FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::FindTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 110 · function

```
UAvaPlaybackServerTransition * FAvaPlaybackServer::FServerPlaybackInstanceTransitionCollection::FindTransition(const FGuid & InTransitionId) const
```

AST · строки 110–114

```
112 Объявляет — const TObjectPtr<UAvaPlaybackServerTransition>* FoundTransition = Transitions.Find(InTransitionId);
113 Возвращает FoundTransition ? (*FoundTransition).Get() : nullptr
```

<a id="sym-836370"></a>

## FAvaPlaybackServer::FAvaPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 117 · function

```
FAvaPlaybackServer::FAvaPlaybackServer()
```

AST · строки 117–121

```
118 Инициализирует — : Manager(MakeShared<FAvaPlaybackManager>()) , PlaybackInstanceTransitions(MakeUnique<FServerPlaybackInstanceTransitionCollection>())
120 Пустое тело функции.
```

<a id="sym-836371"></a>

## FAvaPlaybackServer::~FAvaPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 123 · function

```
FAvaPlaybackServer::~FAvaPlaybackServer()
```

AST · строки 123–152

```
125 Вызывает FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged().RemoveAll(this)
126 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
127 Вызывает UAvaPlayable::OnSequenceEvent().RemoveAll(this)
129 Вызывает Manager->OnPlaybackInstanceInvalidated.RemoveAll(this)
130 Вызывает Manager->OnPlaybackInstanceStatusChanged.RemoveAll(this)
131 Вызывает Manager->OnLocalPlaybackAssetRemoved.RemoveAll(this)
133 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
135 Вызывает StopPlaybacks()
137 Перебор — for (IConsoleObject* ConsoleCommand : ConsoleCommands)
139   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCommand)
141 Вызывает ConsoleCommands.Empty()
143 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
145 Ветка препроцессора — #if WITH_EDITOR
146   Если (UObjectInitialized())
148     Объявляет — UAvaMediaSettings* AvaMediaSettings = GetMutableDefault<UAvaMediaSettings>();
149     Вызывает AvaMediaSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-836372"></a>

## FAvaPlaybackServer::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 154 · function

```
void FAvaPlaybackServer::Init(const FString & InAssignedServerName)
```

AST · строки 154–221

```
156 Вызывает Manager->SetEnablePlaybackCommandsBuffering(true)
157 Вызывает Manager->OnPlaybackInstanceInvalidated.AddRaw(this, &FAvaPlaybackServer::OnPlaybackInstanceInvalidated)
158 Вызывает Manager->OnPlaybackInstanceStatusChanged.AddRaw(this, &FAvaPlaybackServer::OnPlaybackInstanceStatusChanged)
159 Вызывает Manager->OnLocalPlaybackAssetRemoved.AddRaw(this, &FAvaPlaybackServer::OnPlaybackAssetRemoved)
161 Записывает в ComputerName значение FPlatformProcess::ComputerName()
162 Записывает в ProjectContentPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
163 Записывает в ProcessId значение FPlatformProcess::GetCurrentProcessId()
164 Записывает в ServerName значение InAssignedServerName.IsEmpty() ? ComputerName : InAssignedServerName
165 Вызывает RegisterCommands()
168 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("AvaPlaybackServer") .Handling<FAvaPlaybackPing>(this, &FAvaPlaybackServer::HandlePlaybackPing) .Handling<FAvaPlaybackUpdateClientUserData>(this, &FAvaPlaybackServer::HandleUpdateClientUserData) .Handling<FAvaPlaybackStatCommand>(this, &FAvaPlaybackServer::HandleStatCommand) .Handling<FAvaPlaybackDeviceProviderDataRequest>(this, &FAvaPlaybackServer::HandleDeviceProviderDataRequest) .Handling<FAvaPlaybackUpdateClientInfo>(this, &FAvaPlaybackServer::HandleUpdateClientInfo) .Handling<FAvaPlaybackInstanceSettingsUpdate>(this, &FAvaPlaybackServer::HandleAvaInstanceSettingsUpdate) .Handling<FAvaPlaybackPlayableSettingsUpdate>(this, &FAvaPlaybackServer::HandlePlayableSettingsUpdate) .Handling<FAvaPlaybackPackageEvent>(this, &FAvaPlaybackServer::HandlePackageEvent) .Handling<FAvaPlaybackAssetStatusRequest>(this, &FAvaPlaybackServer::HandlePlaybackAssetStatusRequest) .Handling<FAvaPlaybackRequest>(this, &FAvaPlaybackServer::HandlePlaybackRequest) .Handling<FAvaPlaybackAnimPlaybackRequest>(this, &FAvaPlaybackServer::HandleAnimPlaybackRequest) .Handling<FAvaPlaybackRemoteControlUpdateRequest>(this, &FAvaPlaybackServer::HandleRemoteControlUpdateRequest) .Handling<FAvaPlaybackTransitionStartRequest>(this, &FAvaPlaybackServer::HandlePlayableTransitionStartRequest) .Handling<FAvaPlaybackTransitionStopRequest>(this, &FAvaPlaybackServer::HandlePlayableTransitionStopRequest) .Handling<FAvaBroadcastSettingsUpdate>(this, &FAvaPlaybackServer::HandleBroadcastSettingsUpdate) .Handling<FAvaBroadcastRequest>(this, &FAvaPlaybackServer::HandleBroadcastRequest) .Handling<FAvaBroadcastChannelSettingsUpdate>(this, &FAvaPlaybackServer::HandleBroadcastChannelSettingsUpdate) .Handling<FAvaBroadcastStatusRequest>(this, &FAvaPlaybackServer::HandleBroadcastStatusRequest)
188 Если (MessageEndpoint.IsValid())
191   Вызывает MessageEndpoint->Subscribe<FAvaPlaybackPing>()
193   Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Motion Design Playback Server \"%ls\" Started.", *ServerName)
197 Если (IConsoleVariable* IdleWhenNotForeground = IConsoleManager::Get().FindConsoleVariable(TEXT("t.IdleWhenNotForeground")))
199   Вызывает IdleWhenNotForeground->Set(0)
202 Вызывает FCoreDelegates::OnEndFrame.AddSP(this, &FAvaPlaybackServer::Tick)
205 Объявляет — FString LogReplicationVerbosity;
206 Если (FParse::Value(FCommandLine::Get(),TEXT("MotionDesignPlaybackServerLogReplication="), LogReplicationVerbosity))
208   Записывает в LogReplicationVerbosityFromCommandLine значение ParseLogVerbosityFromString(LogReplicationVerbosity)
212 Ветка препроцессора — #if WITH_EDITOR
213   Объявляет — UAvaMediaSettings* AvaMediaSettings = GetMutableDefault<UAvaMediaSettings>();
214   Вызывает AvaMediaSettings->OnSettingChanged().AddSP(this, &FAvaPlaybackServer::OnAvaMediaSettingsChanged)
216 Вызывает ApplyAvaMediaSettings()
218 Вызывает FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged().AddSP(this, &FAvaPlaybackServer::OnMediaOutputStateChanged)
219 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddSP(this, &FAvaPlaybackServer::OnChannelChanged)
220 Вызывает UAvaPlayable::OnSequenceEvent().AddSP(this, &FAvaPlaybackServer::OnPlayableSequenceEvent)
```

<a id="sym-836373"></a>

## FAvaPlaybackServer::StopPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 223 · function

```
TArray<FAvaPlaybackServer::FPlaybackInstanceReference> FAvaPlaybackServer::StopPlaybacks(const FString & InChannelName,const FSoftObjectPath & InAssetPath,bool bInUnload)
```

AST · строки 223–280

```
225 Объявляет — TArray<FPlaybackInstanceReference> StoppedPlaybackInstances;
227 Если (UObjectInitialized())
229   Объявляет — const EAvaPlaybackStopOptions PlaybackStopOptions = Manager->GetPlaybackStopOptions(bInUnload);
230   Вызывает StoppedPlaybackInstances.Reserve(ActivePlaybackInstances.Num())
232   Перебор — for (const TPair<FGuid, TSharedPtr<FAvaPlaybackInstance>>& PlaybackInstance : ActivePlaybackInstances)
234     Если (!PlaybackInstance.Value)
236       Переходит к следующей итерации — continue;
240     Если (!InChannelName.IsEmpty() && PlaybackInstance.Value->GetChannelName() != InChannelName)
242       Переходит к следующей итерации — continue;
246     Если (!InAssetPath.IsNull() && PlaybackInstance.Value->GetSourcePath() != InAssetPath)
248       Переходит к следующей итерации — continue;
252     Если (!bInUnload && PlaybackInstance.Value->IsPlaying() == false)
254       Переходит к следующей итерации — continue;
257     Вызывает StoppedPlaybackInstances.Add({PlaybackInstance.Key, PlaybackInstance.Value->GetSourcePath()})
258     Вызывает PlaybackInstance.Value->GetPlayback()->Stop(PlaybackStopOptions)
259     Вызывает PlaybackInstance.Value->SetStatus(EAvaPlaybackStatus::Loaded)
261     Если (bInUnload)
263       Вызывает PlaybackInstance.Value->Unload()
265     Иначе
267       Вызывает PlaybackInstance.Value->Recycle()
272 Если (bInUnload)
274   Перебор — for (const FPlaybackInstanceReference& StoppedInstance : StoppedPlaybackInstances)
276     Вызывает ActivePlaybackInstances.Remove(StoppedInstance.Id)
279 Возвращает StoppedPlaybackInstances
```

<a id="sym-836374"></a>

## FAvaPlaybackServer::StartPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 282 · function

```
TArray<FAvaPlaybackServer::FPlaybackInstanceReference> FAvaPlaybackServer::StartPlaybacks()
```

AST · строки 282–298

```
284 Объявляет — TArray<FPlaybackInstanceReference> Instances;
285 Вызывает Instances.Reserve(ActivePlaybackInstances.Num())
288 Перебор — for (const TPair<FGuid, TSharedPtr<FAvaPlaybackInstance>>& PlaybackInstance : ActivePlaybackInstances)
290   Если (PlaybackInstance.Value->GetPlayback() && PlaybackInstance.Value->GetPlayback()->IsPlaying() == false)
292     Вызывает Instances.Add({PlaybackInstance.Value->GetInstanceId(), PlaybackInstance.Value->GetSourcePath()})
293     Вызывает PlaybackInstance.Value->GetPlayback()->Play()
294     Вызывает PlaybackInstance.Value->SetStatus(EAvaPlaybackStatus::Starting)
297 Возвращает Instances
```

<a id="sym-836375"></a>

## FAvaPlaybackServer::GetAllChannelsFromPlayingPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 300 · function

```
TArray<FString> FAvaPlaybackServer::GetAllChannelsFromPlayingPlaybacks(const FSoftObjectPath & InAssetPath) const
```

AST · строки 300–325

```
302 Объявляет — TSet<FString> Channels;
303 Перебор — for (const TPair<FGuid, TSharedPtr<FAvaPlaybackInstance>>& PlaybackInstance : ActivePlaybackInstances)
305   Если (!PlaybackInstance.Value)
307     Переходит к следующей итерации — continue;
311   Если (!InAssetPath.IsNull() && PlaybackInstance.Value->GetSourcePath() == InAssetPath)
313     Переходит к следующей итерации — continue;
317   Если (!PlaybackInstance.Value->IsPlaying())
319     Переходит к следующей итерации — continue;
322   Вызывает Channels.Add(PlaybackInstance.Value->GetChannelName())
324 Возвращает Channels.Array()
```

<a id="sym-836376"></a>

## FAvaPlaybackServer::StartShuttingDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 327 · function

```
void FAvaPlaybackServer::StartShuttingDown()
```

Передаёт управление Manager->StartShuttingDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает Manager->StartShuttingDown()
```

<a id="sym-836377"></a>

## FAvaPlaybackServer::StartBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 332 · function

```
void FAvaPlaybackServer::StartBroadcast()
```

AST · строки 332–335

```
334 Вызывает UAvaBroadcast::Get().StartBroadcast()
```

<a id="sym-836378"></a>

## FAvaPlaybackServer::StopBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 337 · function

```
void FAvaPlaybackServer::StopBroadcast()
```

AST · строки 337–340

```
339 Вызывает UAvaBroadcast::Get().StopBroadcast()
```

<a id="sym-836379"></a>

## FAvaPlaybackServer::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 342 · function

```
const FString & FAvaPlaybackServer::GetUserData(const FString & InKey) const
```

Границы Ctags · строки 342–350

```
344 Если (const FString* Data = UserDataEntries.Find(InKey))
346   Возвращает *Data
348 Объявляет — static FString EmptyString;
349 Возвращает EmptyString
```

<a id="sym-836380"></a>

## FAvaPlaybackServer::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 352 · function

```
void FAvaPlaybackServer::SetUserData(const FString & InKey,const FString & InData)
```

AST · строки 352–356

```
354 Вызывает UserDataEntries.Add(InKey, InData)
355 Вызывает SendUserDataUpdate(GetAllClientAddresses())
```

<a id="sym-836381"></a>

## FAvaPlaybackServer::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 358 · function

```
void FAvaPlaybackServer::RemoveUserData(const FString & InKey)
```

AST · строки 358–362

```
360 Вызывает UserDataEntries.Remove(InKey)
361 Вызывает SendUserDataUpdate(GetAllClientAddresses())
```

<a id="sym-836382"></a>

## FAvaPlaybackServer::GetClientNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 364 · function

```
TArray<FString> FAvaPlaybackServer::GetClientNames() const
```

AST · строки 364–373

```
366 Объявляет — TArray<FString> ClientNames;
367 Вызывает ClientNames.Empty(Clients.Num())
368 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& ClientInfo : Clients)
370   Вызывает ClientNames.Add(ClientInfo.Value->ClientName)
372 Возвращает ClientNames
```

<a id="sym-836383"></a>

## FAvaPlaybackServer::GetClientAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 375 · function

```
FMessageAddress FAvaPlaybackServer::GetClientAddress(const FString & InClientName) const
```

AST · строки 375–384

```
377 Если (const TSharedPtr<FClientInfo>* ClientInfo = Clients.Find(InClientName))
379   Возвращает (*ClientInfo)->Address
381 Объявляет — FMessageAddress InvalidAddress;
382 Вызывает InvalidAddress.Invalidate()
383 Возвращает InvalidAddress
```

<a id="sym-836384"></a>

## FAvaPlaybackServer::HasClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 386 · function

```
bool FAvaPlaybackServer::HasClientUserData(const FString & InClientName,const FString & InKey) const
```

AST · строки 386–393

```
388 Если (const TSharedPtr<FClientInfo>* ClientInfo = Clients.Find(InClientName))
390   Возвращает (*ClientInfo)->UserDataEntries.Contains(InKey)
392 Возвращает false
```

<a id="sym-836385"></a>

## FAvaPlaybackServer::GetClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 395 · function

```
const FString & FAvaPlaybackServer::GetClientUserData(const FString & InClientName,const FString & InKey) const
```

Границы Ctags · строки 395–406

```
397 Если (const TSharedPtr<FClientInfo>* ClientInfo = Clients.Find(InClientName))
399   Если (const FString* Data = (*ClientInfo)->UserDataEntries.Find(InKey))
401     Возвращает *Data
404 Объявляет — static FString EmptyData;
405 Возвращает EmptyData
```

<a id="sym-836386"></a>

## FAvaPlaybackServer::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 408 · function

```
const IAvaBroadcastSettings * FAvaPlaybackServer::GetBroadcastSettings() const
```

AST · строки 408–417

```
412 Если (!Clients.IsEmpty())
414   Возвращает &Clients.begin()->Value->BroadcastSettings
416 Возвращает nullptr
```

<a id="sym-836387"></a>

## FAvaPlaybackServer::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 419 · function

```
const FAvaInstanceSettings * FAvaPlaybackServer::GetAvaInstanceSettings() const
```

AST · строки 419–428

```
423 Если (!Clients.IsEmpty())
425   Возвращает &Clients.begin()->Value->AvaInstanceSettings
427 Возвращает nullptr
```

<a id="sym-836388"></a>

## FAvaPlaybackServer::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 430 · function

```
const FAvaPlayableSettings * FAvaPlaybackServer::GetPlayableSettings() const
```

AST · строки 430–439

```
434 Если (!Clients.IsEmpty())
436   Возвращает &Clients.begin()->Value->PlayableSettings
438 Возвращает nullptr
```

<a id="sym-836389"></a>

## FAvaPlaybackServer::RemovePlaybackInstanceTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 441 · function

```
bool FAvaPlaybackServer::RemovePlaybackInstanceTransition(const FGuid & InTransitionId)
```

AST · строки 441–448

```
443 Если (PlaybackInstanceTransitions)
445   Возвращает PlaybackInstanceTransitions->Transitions.Remove(InTransitionId) > 0
447 Возвращает false
```

<a id="sym-836390"></a>

## FAvaPlaybackServer::SendPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 450 · function

```
void FAvaPlaybackServer::SendPlayableTransitionEvent(const FGuid & InTransitionId,const FAvaPlaybackTransitionEventEntry & InEntry,const FName & InChannelName,const FString & InClientName)
```

AST · строки 450–462

```
454 Объявляет — FAvaPlaybackTransitionEvent* Message = FMessageEndpoint::MakeMessage<FAvaPlaybackTransitionEvent>();
455 Записывает в Message->ChannelName значение InChannelName.ToString()
456 Записывает в Message->TransitionId значение InTransitionId
457 Записывает в Message->Entry значение InEntry
458 Записывает в Message->FrameNumber значение GFrameNumber
461 Вызывает SendResponse(Message, GetClientAddressSafe(InClientName), EMessageFlags::Reliable)
```

<a id="sym-836391"></a>

## FAvaPlaybackServer::SendPlayableTransitionEventMulti

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 464 · function

```
void FAvaPlaybackServer::SendPlayableTransitionEventMulti(const FGuid & InTransitionId,TArray<FAvaPlaybackTransitionEventEntry> && InEntries,const FName & InChannelName,const FString & InClientName)
```

AST · строки 464–476

```
468 Объявляет — FAvaPlaybackTransitionEventMulti* Message = FMessageEndpoint::MakeMessage<FAvaPlaybackTransitionEventMulti>();
469 Записывает в Message->ChannelName значение InChannelName.ToString()
470 Записывает в Message->TransitionId значение InTransitionId
471 Записывает в Message->Entries значение MoveTemp(InEntries)
472 Записывает в Message->FrameNumber значение GFrameNumber
475 Вызывает SendResponse(Message, GetClientAddressSafe(InClientName), EMessageFlags::Reliable)
```

<a id="sym-836392"></a>

## FAvaPlaybackServer::HandlePlaybackPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 478 · function

```
void FAvaPlaybackServer::HandlePlaybackPing(const FAvaPlaybackPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 478–500

```
480 Если (!InMessage.bAutoPing)
482   Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Received Manual Ping from %ls", *InContext->GetSender().ToString())
485 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
486 Вызывает ClientInfo.ResetPingTimeout()
489 Вызывает ClientInfo.AddTimeout(FDateTime::UtcNow() + FTimespan::FromSeconds(3 * InMessage.PingIntervalSeconds))
493 Объявляет — FAvaPlaybackPong* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaPlaybackPong>();
494 Записывает в ReplyMessage->bAutoPong значение InMessage.bAutoPing
495 Записывает в ReplyMessage->bRequestClientInfo значение !ClientInfo.bClientInfoReceived
496 Записывает в ReplyMessage->ProjectContentPath значение ProjectContentPath
497 Записывает в ReplyMessage->ProcessId значение ProcessId
498 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-836393"></a>

## FAvaPlaybackServer::HandleUpdateClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 502 · function

```
void FAvaPlaybackServer::HandleUpdateClientUserData(const FAvaPlaybackUpdateClientUserData & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 502–514

```
504 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
505 Вызывает ClientInfo.ResetPingTimeout()
506 Записывает в ClientInfo.UserDataEntries значение InMessage.UserDataEntries
509 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Received new user data for client \"%ls\".", *InMessage.ClientName)
510 Перебор — for (const TPair<FString, FString>& UserData : ClientInfo.UserDataEntries)
512   Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
```

<a id="sym-836394"></a>

## FAvaPlaybackServer::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 516 · function

```
void FAvaPlaybackServer::HandleStatCommand(const FAvaPlaybackStatCommand & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 516–541

```
518 Объявляет — IAvaModule& AvaModule = IAvaModule::Get();
520 Объявляет — bool bLocalCommandSucceeded = false;
523 Если (!InMessage.Command.IsEmpty())
525   Записывает в bLocalCommandSucceeded значение Manager->HandleStatCommand({InMessage.Command})
530 Если (InMessage.bClientStateReliable)
532   Вызывает AvaModule.OverwriteEnabledRuntimeStats(InMessage.ClientEnabledRuntimeStats)
536 Объявляет — FAvaPlaybackStatStatus* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaPlaybackStatStatus>();
537 Записывает в ReplyMessage->bClientStateReliable значение InMessage.bClientStateReliable
538 Записывает в ReplyMessage->bCommandSucceeded значение bLocalCommandSucceeded
539 Записывает в ReplyMessage->EnabledRuntimeStats значение AvaModule.GetEnabledRuntimeStats()
540 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-836395"></a>

## FAvaPlaybackServer::HandleDeviceProviderDataRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 543 · function

```
void FAvaPlaybackServer::HandleDeviceProviderDataRequest(const FAvaPlaybackDeviceProviderDataRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 543–548

```
545 Объявляет — FAvaBroadcastDeviceProviderDataList* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaBroadcastDeviceProviderDataList>();
546 Вызывает ReplyMessage->Populate(ServerName)
547 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-836396"></a>

## FAvaPlaybackServer::HandleUpdateClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 550 · function

```
void FAvaPlaybackServer::HandleUpdateClientInfo(const FAvaPlaybackUpdateClientInfo & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 550–561

```
552 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
553 Записывает в ClientInfo.ComputerName значение InMessage.ComputerName
554 Записывает в ClientInfo.ProjectContentPath значение InMessage.ProjectContentPath
555 Записывает в ClientInfo.ProcessId значение InMessage.ProcessId
556 Записывает в ClientInfo.bClientInfoReceived значение true
559 Объявляет — const bool bShouldEnableSyncManager = !IsLocalClient(ClientInfo);
560 Вызывает ClientInfo.MediaSyncManager->SetEnable(bShouldEnableSyncManager)
```

<a id="sym-836397"></a>

## FAvaPlaybackServer::HandleAvaInstanceSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 563 · function

```
void FAvaPlaybackServer::HandleAvaInstanceSettingsUpdate(const FAvaPlaybackInstanceSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 563–569

```
565 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
566 Записывает в ClientInfo.AvaInstanceSettings значение InMessage.InstanceSettings
568 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Received new instance settings from client \"%ls\".", *InMessage.ClientName)
```

<a id="sym-836398"></a>

## FAvaPlaybackServer::HandlePlayableSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 571 · function

```
void FAvaPlaybackServer::HandlePlayableSettingsUpdate(const FAvaPlaybackPlayableSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 571–577

```
573 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
574 Записывает в ClientInfo.PlayableSettings значение InMessage.PlayableSettings
576 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Received new playable settings from client \"%ls\".", *InMessage.ClientName)
```

<a id="sym-836399"></a>

## FAvaPlaybackServer::HandlePackageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 579 · function

```
void FAvaPlaybackServer::HandlePackageEvent(const FAvaPlaybackPackageEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 579–614

```
581 Объявляет — const FClientInfo* ClientInfo = GetClientInfo(InContext->GetSender());
585 Если (ClientInfo && (!IsLocalClient(*ClientInfo) || IsClientOnLocalProcess(*ClientInfo)))
587   Завершает вызов без значения
590 Выбор ветви — switch (InMessage.Event)
592   Ветка EAvaPlaybackPackageEvent::None
593     Выходит из ближайшего цикла или switch — break;
594   Ветка EAvaPlaybackPackageEvent::PostSave
595     Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Client modified package \"%ls\".", *InMessage.PackageName.ToString())
597     Вызывает Manager->OnPackageModified(InMessage.PackageName, EAvaPlaybackPackageEventFlags::External | EAvaPlaybackPackageEventFlags::Saved)
598     Выходит из ближайшего цикла или switch — break;
599   Ветка EAvaPlaybackPackageEvent::PreSave
601     Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
603       Если (UPackage* ExistingPackage = FindPackage(nullptr, *InMessage.PackageName.ToString()))
605         Вызывает FAvaPlaybackUtils::FlushPackageLoading(ExistingPackage)
608     Выходит из ближайшего цикла или switch — break;
609   Ветка EAvaPlaybackPackageEvent::AssetDeleted
610     Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Client deleted asset in package \"%ls\".", *InMessage.PackageName.ToString())
611     Вызывает Manager->OnPackageModified(InMessage.PackageName, EAvaPlaybackPackageEventFlags::External | EAvaPlaybackPackageEventFlags::AssetDeleted)
612     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-836400"></a>

## FAvaPlaybackServer::HandlePlaybackAssetStatusRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 616 · function

```
void FAvaPlaybackServer::HandlePlaybackAssetStatusRequest(const FAvaPlaybackAssetStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 616–644

```
618 Если (!InMessage.AssetPath.IsValid())
620   Завершает вызов без значения
623 Объявляет — EAvaPlaybackAssetStatus PlaybackAssetStatus = EAvaPlaybackAssetStatus::Missing;
625 Если (Manager->IsLocalAssetAvailable(InMessage.AssetPath))
628   Записывает в PlaybackAssetStatus значение EAvaPlaybackAssetStatus::Available
631   Если (const FClientInfo* ClientInfo = GetClientInfo(InContext->GetSender()))
635     Объявляет — const TOptional<bool> NeedsSync = ClientInfo->MediaSyncManager->GetAssetSyncStatus(InMessage.AssetPath, InMessage.bForceRefresh);
636     Если (NeedsSync.IsSet() && NeedsSync.GetValue())
638       Записывает в PlaybackAssetStatus значение EAvaPlaybackAssetStatus::NeedsSync
643 Вызывает SendPlaybackAssetStatus(InContext->GetSender(), InMessage.AssetPath, PlaybackAssetStatus)
```

<a id="sym-836401"></a>

## FAvaPlaybackServer::HandlePlaybackRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 646 · function

```
void FAvaPlaybackServer::HandlePlaybackRequest(const FAvaPlaybackRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 646–671

```
648 Объявляет — using namespace UE::AvaPlaybackServer::Private;
649 Объявляет — const float MaxRandomWait = CVarTestMaxRandomWaitForPlaybackCommands.GetValueOnAnyThread();
651 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
653 Перебор — for (const FAvaPlaybackCommand& Command : InMessage.Commands)
655   Объявляет — TSharedPtr<FPendingPlaybackCommand> PendingCommand = MakeShared<FPendingPlaybackCommand>(UtcNow, GFrameNumber, GetCommandActionPriority(Command.Action), InContext->GetSender(), Command);
658   Если (MaxRandomWait > 0.0f && (Command.Action == EAvaPlaybackAction::Load || Command.Action == EAvaPlaybackAction::Start))
660     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this, PendingCommand] (float) { PendingPlaybackCommands.Add(PendingCommand); return false; }), GPlaybackServerRandomStream.GetFraction() * MaxRandomWait)
666   Иначе
668     Вызывает PendingPlaybackCommands.Add(MoveTemp(PendingCommand))
```

<a id="sym-836402"></a>

## FAvaPlaybackServer::HandlePlaybackRequest::__anonc5b0bdde0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 661 · function

```
FAvaPlaybackServer::HandlePlaybackRequest::__anonc5b0bdde0102(float)
```

Лямбда AST · строки 661–664

```
660 Захват лямбды — [this, PendingCommand]
662 Вызывает PendingPlaybackCommands.Add(PendingCommand)
663 Возвращает false
```

<a id="sym-836403"></a>

## FAvaPlaybackServer::HandleAnimPlaybackRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 673 · function

```
void FAvaPlaybackServer::HandleAnimPlaybackRequest(const FAvaPlaybackAnimPlaybackRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 673–686

```
675 Перебор — for (const FAvaPlaybackAnimPlaySettings& AnimSettings : InMessage.AnimPlaySettings)
677   Вызывает Manager->PushAnimationCommand(InMessage.InstanceId, InMessage.AssetPath, InMessage.ChannelName, AnimSettings.Action, AnimSettings)
680 Перебор — for (const FAvaPlaybackAnimActionInfo& ActionInfo : InMessage.AnimActionInfos)
682   Объявляет — FAvaPlaybackAnimPlaySettings AnimSettings;
683   Записывает в AnimSettings.AnimationName значение !ActionInfo.AnimationName.IsEmpty() ? *ActionInfo.AnimationName : FName()
684   Вызывает Manager->PushAnimationCommand(InMessage.InstanceId, InMessage.AssetPath, InMessage.ChannelName, ActionInfo.AnimationAction, AnimSettings)
```

<a id="sym-836404"></a>

## FAvaPlaybackServer::HandleRemoteControlUpdateRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 688 · function

```
void FAvaPlaybackServer::HandleRemoteControlUpdateRequest(const FAvaPlaybackRemoteControlUpdateRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 688–692

```
690 Вызывает Manager->PushRemoteControlCommand(InMessage.InstanceId, InMessage.AssetPath, InMessage.ChannelName, MakeShared<FAvaPlayableRemoteControlValues>(InMessage.RemoteControlValues), InMessage.UpdateFlags)
```

<a id="sym-836405"></a>

## FAvaPlaybackServer::HandlePlayableTransitionStartRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 694 · function

```
void FAvaPlaybackServer::HandlePlayableTransitionStartRequest(const FAvaPlaybackTransitionStartRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 694–747

```
696 Вызывает check(PlaybackInstanceTransitions)
698 Объявляет — UAvaPlaybackServerTransition* Transition = UAvaPlaybackServerTransition::MakeNew(AsShared());
699 Вызывает Transition->SetTransitionId(InMessage.TransitionId)
700 Вызывает Transition->SetChannelName(FName(InMessage.ChannelName))
701 Вызывает Transition->SetClientName(GetClientNameSafe(InContext->GetSender()))
702 Вызывает Transition->SetUnloadDiscardedInstances(InMessage.bUnloadDiscardedInstances)
703 Вызывает Transition->SetTransitionFlags(InMessage.GetTransitionFlags())
706 Вызывает Transition->AddPendingEnterInstanceIds(InMessage.EnterInstanceIds)
707 Вызывает Transition->SetEnterValues(InMessage.EnterValues)
710 Перебор — for (const FGuid& PlayingInstanceId : InMessage.PlayingInstanceIds)
712   Если (TSharedPtr<FAvaPlaybackInstance> Instance = FindActivePlaybackInstance(PlayingInstanceId))
714     Вызывает Transition->AddPlayingInstance(Instance)
716   Иначе
720     Вызывает Transition->AddPendingPlayingInstanceId(PlayingInstanceId)
722     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Transition \"%ls\" from client \"%ls\": \"Playing\" Instance Id \"%ls\" was not found in active playback instances.", *InMessage.TransitionId.ToString(), *GetClientNameSafe(InContext->GetSender()), *PlayingInstanceId.ToString())
729 Перебор — for (const FGuid& ExitInstanceId : InMessage.ExitInstanceIds)
731   Если (TSharedPtr<FAvaPlaybackInstance> Instance = FindActivePlaybackInstance(ExitInstanceId))
733     Вызывает Transition->AddExitInstance(Instance)
735   Иначе
737     Вызывает Transition->AddPendingExitInstanceId(ExitInstanceId)
739     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Transition \"%ls\" from client \"%ls\": \"Exit\" Instance Id \"%ls\" was not found in active playback instances.", *InMessage.TransitionId.ToString(), *GetClientNameSafe(InContext->GetSender()), *ExitInstanceId.ToString())
745 Вызывает PlaybackInstanceTransitions->Transitions.Add(InMessage.TransitionId, Transition)
746 Вызывает GetPlaybackManager().PushPlaybackTransitionStartCommand(Transition)
```

<a id="sym-836406"></a>

## FAvaPlaybackServer::HandlePlayableTransitionStopRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 749 · function

```
void FAvaPlaybackServer::HandlePlayableTransitionStopRequest(const FAvaPlaybackTransitionStopRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 749–777

```
751 Если (!PlaybackInstanceTransitions)
753   Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Stopping Transition \"%ls\" failed because transition collection is not available.", *InMessage.TransitionId.ToString())
756   Завершает вызов без значения
759 Объявляет — static FString None = TEXT("None");
762 Если (!InMessage.TransitionId.IsValid() && InMessage.ChannelName.Equals(None))
764   Вызывает PlaybackInstanceTransitions->Transitions.GetKeys(PlaybackInstanceTransitions->MarkedForStopAndDiscard)
765   Завершает вызов без значения
768 Если (PlaybackInstanceTransitions->Transitions.Contains(InMessage.TransitionId))
770   Вызывает PlaybackInstanceTransitions->MarkedForStopAndDiscard.Add(InMessage.TransitionId)
772 Иначе
774   Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Stop Transition request: Transition \"%ls\" was not found in the active list.", *InMessage.TransitionId.ToString())
```

<a id="sym-836407"></a>

## FAvaPlaybackServer::HandleBroadcastSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 779 · function

```
void FAvaPlaybackServer::HandleBroadcastSettingsUpdate(const FAvaBroadcastSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 779–788

```
781 Объявляет — FClientInfo& ClientInfo = GetOrCreateClientInfo(InMessage.ClientName, InContext->GetSender());
782 Вызывает ClientInfo.ResetPingTimeout()
785 Записывает в ClientInfo.BroadcastSettings.Settings значение InMessage.BroadcastSettings
787 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Received new broadcast settings from client \"%ls\".", *InMessage.ClientName)
```

<a id="sym-836408"></a>

## FAvaPlaybackServer::HandleBroadcastChannelSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 790 · function

```
void FAvaPlaybackServer::HandleBroadcastChannelSettingsUpdate(const FAvaBroadcastChannelSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 790–798

```
792 Объявляет — const FName ChannelName = *InMessage.Channel;
793 Если (!InMessage.Channel.IsEmpty())
795   Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetOrAddChannel(ChannelName);
796   Вызывает Channel.SetViewportQualitySettings(InMessage.QualitySettings)
```

<a id="sym-836409"></a>

## FAvaPlaybackServer::HandleBroadcastRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 800 · function

```
void FAvaPlaybackServer::HandleBroadcastRequest(const FAvaBroadcastRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 800–860

```
802 Объявляет — const FName ChannelName = *InMessage.Channel;
803 Если (InMessage.Action == EAvaBroadcastAction::Start)
805   Если (InMessage.Channel.IsEmpty())
807     Вызывает StartBroadcast()
809   Иначе
811     Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetOrAddChannel(ChannelName);
812     Если (UpdateChannelOutputConfig(Channel, InMessage.MediaOutputs, false))
814       Вызывает Channel.StartChannelBroadcast()
818 Иначе
818   Если (InMessage.Action == EAvaBroadcastAction::UpdateConfig && !InMessage.Channel.IsEmpty())
820     Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetOrAddChannel(ChannelName);
821     Вызывает UpdateChannelOutputConfig(Channel, InMessage.MediaOutputs, true)
823   Иначе
823     Если (InMessage.Action == EAvaBroadcastAction::Stop)
825       Если (ChannelName.IsNone())
827         Вызывает StopBroadcast()
829       Иначе
831         Объявляет — FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
832         Объявляет — FAvaBroadcastOutputChannel& Channel = Profile.GetChannelMutable(ChannelName);
833         Если (Channel.IsValidChannel())
835           Вызывает Channel.StopChannelBroadcast()
836           Вызывает SendChannelStatusUpdate(InMessage.Channel, Channel, InContext->GetSender())
840     Иначе
840       Если (InMessage.Action == EAvaBroadcastAction::DeleteChannel)
842         Если (!InMessage.Channel.IsEmpty())
844           Объявляет — FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
845           Если (Profile.RemoveChannel(FName(InMessage.Channel)))
847             Вызывает SendAllChannelStatusUpdate(InContext->GetSender(), false)
849           Иначе
852             Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Failed to remove channel \"%ls\".", *InMessage.Channel)
855         Иначе
857           Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Received a \"Delete Channel\" command with an empty channel name.")
```

<a id="sym-836410"></a>

## FAvaPlaybackServer::HandleBroadcastStatusRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 862 · function

```
void FAvaPlaybackServer::HandleBroadcastStatusRequest(const FAvaBroadcastStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 862–876

```
864 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Received a broadcast status request from \"%ls\"", *InMessage.ClientName)
868 Объявляет — TGuardValue<bool> BlockChannelStatusUpdate(bBlockChannelStatusUpdate, true);
869 Перебор — for (FAvaBroadcastOutputChannel* Channel : UAvaBroadcast::Get().GetCurrentProfile().GetChannels())
871   Вызывает Channel->RefreshState()
875 Вызывает SendAllChannelStatusUpdate(InContext->GetSender(), InMessage.bIncludeMediaOutputData)
```

<a id="sym-836411"></a>

## FAvaPlaybackServer::GetMessageEndpointAddressId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 878 · function

```
FString FAvaPlaybackServer::GetMessageEndpointAddressId() const
```

AST · строки 878–881

```
880 Возвращает MessageEndpoint.IsValid() && MessageEndpoint->IsEnabled() ? MessageEndpoint->GetAddress().ToString() : TEXT("")
```

<a id="sym-836412"></a>

## FAvaPlaybackServer::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 883 · function

```
void FAvaPlaybackServer::Tick()
```

AST · строки 883–927

```
885 Объявляет — const FDateTime CurrentTimeUtc = FDateTime::UtcNow();
886 Вызывает RemoveDeadClients(CurrentTimeUtc)
888 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients)
890   Если (Client.Value->MediaSyncManager.IsValid() && Client.Value->MediaSyncManager->IsEnabled())
892     Вызывает Client.Value->MediaSyncManager->Tick()
897 Вызывает ExecutePendingPlaybackCommands(CurrentTimeUtc)
899 Если (PlaybackInstanceTransitions)
901   Перебор — for (const FGuid& TransitionId : PlaybackInstanceTransitions->MarkedForStopAndDiscard)
903     Если (UAvaPlaybackServerTransition* Transition = PlaybackInstanceTransitions->FindTransition(TransitionId))
905       Вызывает Transition->Stop()
907       Если (PlaybackInstanceTransitions->Transitions.Contains(TransitionId))
909         Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Playback Transition %ls is still in the list after being stopped.", *TransitionId.ToString())
910         Вызывает PlaybackInstanceTransitions->Transitions.Remove(TransitionId)
915   Вызывает PlaybackInstanceTransitions->MarkedForStopAndDiscard.Reset()
918   Перебор — for (const TPair<FGuid, TObjectPtr<UAvaPlaybackServerTransition>>& Transition : PlaybackInstanceTransitions->Transitions)
920     Вызывает Transition.Value->TryResolveInstances(*this)
```

<a id="sym-836413"></a>

## FAvaPlaybackServer::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 929 · function

```
void FAvaPlaybackServer::RegisterCommands()
```

AST · строки 929–972

```
931 Если (ConsoleCommands.Num() != 0)
933   Завершает вызов без значения
936 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.StartPlayback"), TEXT("Starts the playback of the given playback object."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::StartPlaybackCommand), ECVF_Default ))
942 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.StopPlayback"), TEXT("Stops the playback of the given playback object."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::StopPlaybackCommand), ECVF_Default ))
948 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.StartBroacast"), TEXT("Starts the broacast on specified (or all) channel(s)."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::StartBroadcastCommand), ECVF_Default ))
954 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.StopBroadcast"), TEXT("Stops the broadcast of the specified (or all) channel(s)."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::StopBroadcastCommand), ECVF_Default ))
960 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.SetUserData"), TEXT("Set Replicated User Data Entry (Key, Value)."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::SetUserDataCommand), ECVF_Default ))
966 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.Status"), TEXT("Display current status of all server info."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaPlaybackServer::ShowStatusCommand), ECVF_Default ))
```

<a id="sym-836414"></a>

## FAvaPlaybackServer::StartPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 974 · function

```
void FAvaPlaybackServer::StartPlaybackCommand(const TArray<FString> & InArgs)
```

AST · строки 974–1001

```
976 Если (InArgs.Num() >= 1)
979   Объявляет — FString ConcatenatedCommands;
980   Цикл — for (int32 Index = 1; Index < InArgs.Num(); ++Index)
982     Обновляет ConcatenatedCommands операцией += с InArgs[Index] + TEXT(" ")
985   Объявляет — FString ChannelName;
986   Вызывает FParse::Value(*ConcatenatedCommands, TEXT("Channel="), ChannelName)
988   Объявляет — const FSoftObjectPath AssetPath(InArgs[0]);
991   Если (UAvaPlaybackGraph* PlaybackObject = Manager->LoadPlaybackObject(AssetPath, ChannelName, FString()))
993     Вызывает PlaybackObject->Play()
994     Вызывает StartBroadcast()
997 Иначе
999   Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Arguments: Package.AssetName. Ex: \"/Game/AvaPlayback.AvaPlayback\"")
```

<a id="sym-836415"></a>

## FAvaPlaybackServer::StopPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1003 · function

```
void FAvaPlaybackServer::StopPlaybackCommand(const TArray<FString> & InArgs)
```

Передаёт управление StopPlaybacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает StopPlaybacks()
```

<a id="sym-836416"></a>

## FAvaPlaybackServer::StartBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1008 · function

```
void FAvaPlaybackServer::StartBroadcastCommand(const TArray<FString> & InArgs)
```

Передаёт управление StartBroadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1008–1011

```
1010 Вызывает StartBroadcast()
```

<a id="sym-836417"></a>

## FAvaPlaybackServer::StopBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1013 · function

```
void FAvaPlaybackServer::StopBroadcastCommand(const TArray<FString> & InArgs)
```

Передаёт управление StopBroadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1013–1016

```
1015 Вызывает StopBroadcast()
```

<a id="sym-836418"></a>

## FAvaPlaybackServer::SetUserDataCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1018 · function

```
void FAvaPlaybackServer::SetUserDataCommand(const TArray<FString> & InArgs)
```

AST · строки 1018–1038

```
1020 Если (InArgs.Num() >= 2)
1022   Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Setting User Data Key \"%ls\" to Value: \"%ls\".", *InArgs[0], *InArgs[1])
1023   Вызывает SetUserData(InArgs[0], InArgs[1])
1025 Иначе
1025   Если (InArgs.Num() == 1)
1028     Если (HasUserData(InArgs[0]))
1030       Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Removing User Data Key \"%ls\".", *InArgs[0])
1031       Вызывает RemoveUserData(InArgs[0])
1033     Иначе
1035       Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "User Data Key \"%ls\" not found.", *InArgs[0])
```

<a id="sym-836419"></a>

## FAvaPlaybackServer::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1040 · function

```
void FAvaPlaybackServer::ShowStatusCommand(const TArray<FString> & InArgs)
```

AST · строки 1040–1117

```
1042 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "Playback Server: \"%ls\"", *ServerName)
1043 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "- Endpoint Bus Address: \"%ls\"", MessageEndpoint.IsValid() ? *MessageEndpoint->GetAddress().ToString() : TEXT("Invalid"))
1044 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "- Computer: \"%ls\"", *ComputerName)
1045 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "- ProcessId: %d", ProcessId)
1046 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "- Content Path: \"%ls\"", *ProjectContentPath)
1048 Перебор — for (const TPair<FString, FString>& UserData : UserDataEntries)
1050   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "- User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
1053 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients)
1055   Объявляет — const FClientInfo& ClientInfo = *Client.Value;
1056   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "Connected Client: \"%ls\"", *ClientInfo.ClientName)
1057   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Endpoint Bus Address: \"%ls\"", *ClientInfo.Address.ToString())
1058   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Computer: \"%ls\"", *ClientInfo.ComputerName)
1059   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - ProcessId: %d", ClientInfo.ProcessId)
1060   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Content Path: \"%ls\"", *ClientInfo.ProjectContentPath)
1062   Перебор — for (const TPair<FString, FString>& UserData : ClientInfo.UserDataEntries)
1064     Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - User data \"%ls\":\"%ls\".", *UserData.Key, *UserData.Value)
1067   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - BroadcastSettings.ChannelClearColor: (%f, %f, %f, %f)", ClientInfo.BroadcastSettings.Settings.ChannelClearColor.R, ClientInfo.BroadcastSettings.Settings.ChannelClearColor.G, ClientInfo.BroadcastSettings.Settings.ChannelClearColor.B, ClientInfo.BroadcastSettings.Settings.ChannelClearColor.A)
1072   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - BroadcastSettings.ChannelDefaultPixelFormat: (%ls)", GetPixelFormatString(ClientInfo.BroadcastSettings.Settings.ChannelDefaultPixelFormat))
1074   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - BroadcastSettings.ChannelDefaultResolution: (%d, %d)", ClientInfo.BroadcastSettings.Settings.ChannelDefaultResolution.X, ClientInfo.BroadcastSettings.Settings.ChannelDefaultResolution.Y)
1077   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - BroadcastSettings.bDrawPlaceholderWidget: %ls", ClientInfo.BroadcastSettings.Settings.bDrawPlaceholderWidget ? TEXT("true") : TEXT("false"))
1079   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - BroadcastSettings.PlaceholderWidgetClass: %ls", *ClientInfo.BroadcastSettings.Settings.PlaceholderWidgetClass.ToString())
1082   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - MediaSyncManager: %ls.", ClientInfo.MediaSyncManager->IsEnabled() ? TEXT("enabled") : TEXT("disabled"))
1084   Вызывает ClientInfo.MediaSyncManager->EnumerateAllTrackedPackages([](const FName& InPackageName, const TOptional<bool>& bInNeedSync) { if (bInNeedSync.IsSet()) { UE_LOGF(LogAvaPlaybackServer, Display, "   - Package Sync Status \"%ls\":\"%ls\".", *InPackageName.ToString(), bInNeedSync.GetValue() ? TEXT("Need Sync") : TEXT("Up To Date")); } })
1092   Перебор — for (const FName& PendingPackage : ClientInfo.MediaSyncManager->GetPendingRequests())
1094     Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Pending Sync Status Request \"%ls\".", *PendingPackage.ToString())
1098 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "Active Playback Instances:")
1099 Перебор — for (const TPair<FGuid, TSharedPtr<FAvaPlaybackInstance>>& ActivePlaybackInstance : ActivePlaybackInstances)
1101   Объявляет — const TSharedPtr<FAvaPlaybackInstance>& Instance = ActivePlaybackInstance.Value;
1102   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Id:%ls, Channel: %ls, Asset: %ls, Status: %ls, UserData: %ls .", *Instance->GetInstanceId().ToString(), *Instance->GetChannelName(), *Instance->GetSourcePath().ToString(), *UE::AvaPlayback::Utils::StaticEnumToString(Instance->GetStatus()), *Instance->GetInstanceUserData())
1108 Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "Active Playback Transitions:")
1109 Перебор — for (const TPair<FGuid, TObjectPtr<UAvaPlaybackServerTransition>>& TransitionEntry : PlaybackInstanceTransitions->Transitions)
1111   Если (const UAvaPlaybackServerTransition* Transition = TransitionEntry.Value)
1113     Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - %ls: %ls", *Transition->GetPrettyTransitionInfo(), *Transition->GetBriefTransitionDescription())
```

<a id="sym-836420"></a>

## FAvaPlaybackServer::ShowStatusCommand::__anonc5b0bdde0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1085 · function

```
FAvaPlaybackServer::ShowStatusCommand::__anonc5b0bdde0202(const FName& InPackageName, const TOptional<bool>& bInNeedSync)
```

Лямбда AST · строки 1085–1091

```
1084 Захват лямбды — []
1086 Если (bInNeedSync.IsSet())
1088   Вызывает UE_LOGF(LogAvaPlaybackServer, Display, "   - Package Sync Status \"%ls\":\"%ls\".", *InPackageName.ToString(), bInNeedSync.GetValue() ? TEXT("Need Sync") : TEXT("Up To Date"))
```

<a id="sym-836421"></a>

## FAvaPlaybackServer::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1119 · function

```
void FAvaPlaybackServer::OnAvaMediaSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

Передаёт управление ApplyAvaMediaSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1119–1122

```
1121 Вызывает ApplyAvaMediaSettings()
```

<a id="sym-836422"></a>

## FAvaPlaybackServer::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1124 · function

```
void FAvaPlaybackServer::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 1124–1135

```
1127 Если (!bBlockChannelStatusUpdate && EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State))
1129   Объявляет — const FString ChannelName = InChannel.GetChannelName().ToString();
1130   Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients)
1132     Вызывает SendChannelStatusUpdate(ChannelName, InChannel, Client.Value->Address)
```

<a id="sym-836423"></a>

## FAvaPlaybackServer::OnMediaOutputStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1137 · function

```
void FAvaPlaybackServer::OnMediaOutputStateChanged(const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput)
```

AST · строки 1137–1145

```
1140 Объявляет — const FString ChannelName = InChannel.GetChannelName().ToString();
1141 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients)
1143   Вызывает SendChannelStatusUpdate(ChannelName, InChannel, Client.Value->Address)
```

<a id="sym-836424"></a>

## FAvaPlaybackServer::OnAvaAssetSyncStatusReceived

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1147 · function

```
void FAvaPlaybackServer::OnAvaAssetSyncStatusReceived(const FAvaPlaybackAssetSyncStatusReceivedParams & InParams)
```

AST · строки 1147–1155

```
1149 Если (const FClientInfo* ClientInfo = GetClientInfo(InParams.RemoteName))
1152   Объявляет — const EAvaPlaybackAssetStatus PlaybackAssetStatus = (InParams.bNeedsSync) ? EAvaPlaybackAssetStatus::NeedsSync : EAvaPlaybackAssetStatus::Available;
1153   Вызывает SendPlaybackAssetStatus(ClientInfo->Address, InParams.AssetPath, PlaybackAssetStatus)
```

<a id="sym-836425"></a>

## FAvaPlaybackServer::OnPlaybackInstanceInvalidated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1157 · function

```
void FAvaPlaybackServer::OnPlaybackInstanceInvalidated(const FAvaPlaybackInstance & InPlaybackInstance)
```

AST · строки 1157–1165

```
1161 Если (!InPlaybackInstance.GetPlayback()->IsPlaying())
1163   Вызывает SendPlaybackStatus(GetAllClientAddresses(), InPlaybackInstance.GetInstanceId(), InPlaybackInstance.GetChannelName(), InPlaybackInstance.GetSourcePath(), GetUnloadedPlaybackStatus(InPlaybackInstance.GetSourcePath()))
```

<a id="sym-836426"></a>

## FAvaPlaybackServer::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1167 · function

```
void FAvaPlaybackServer::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

AST · строки 1167–1170

```
1169 Вызывает SendPlaybackStatus(GetAllClientAddresses(), InPlaybackInstance.GetInstanceId(), InPlaybackInstance.GetChannelName(), InPlaybackInstance.GetSourcePath(), InPlaybackInstance.GetStatus())
```

<a id="sym-836427"></a>

## FAvaPlaybackServer::OnPlaybackAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1172 · function

```
void FAvaPlaybackServer::OnPlaybackAssetRemoved(const FSoftObjectPath & InAssetPath)
```

AST · строки 1172–1178

```
1174 Перебор — for (const FMessageAddress& ClientAddress : GetAllClientAddresses())
1176   Вызывает SendPlaybackAssetStatus(ClientAddress, InAssetPath, EAvaPlaybackAssetStatus::Missing)
```

<a id="sym-836428"></a>

## FAvaPlaybackServer::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1180 · function

```
void FAvaPlaybackServer::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

AST · строки 1180–1211

```
1182 Если (!InPlayable)
1184   Завершает вызов без значения
1188 Объявляет — const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindActivePlaybackInstance(InPlayable->GetInstanceId());
1189 Если (!PlaybackInstance)
1191   Завершает вызов без значения
1195 Объявляет — constexpr bool bExcludeClientOnLocalProcess = true;
1196 Объявляет — const TArray<FMessageAddress> ClientAddresses = GetAllClientAddresses(bExcludeClientOnLocalProcess);
1198 Если (ClientAddresses.IsEmpty())
1200   Завершает вызов без значения
1203 Объявляет — FAvaPlaybackSequenceEvent* Message = FMessageEndpoint::MakeMessage<FAvaPlaybackSequenceEvent>();
1204 Записывает в Message->InstanceId значение InPlayable->GetInstanceId()
1205 Записывает в Message->AssetPath значение PlaybackInstance->GetSourcePath()
1206 Записывает в Message->ChannelName значение PlaybackInstance->GetChannelName()
1207 Записывает в Message->SequenceLabel значение InSequenceLabel.ToString()
1208 Записывает в Message->EventType значение InEventType
1209 Записывает в Message->FrameNumber значение GFrameNumber
1210 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-836429"></a>

## FAvaPlaybackServer::ApplyAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1213 · function

```
void FAvaPlaybackServer::ApplyAvaMediaSettings()
```

AST · строки 1213–1232

```
1215 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
1217 Объявляет — const ELogVerbosity::Type LogReplicationVerbosity = LogReplicationVerbosityFromCommandLine.IsSet() ? LogReplicationVerbosityFromCommandLine.GetValue() : UAvaMediaSettings::ToLogVerbosity(Settings.PlaybackServerLogReplicationVerbosity);
1220 Если (LogReplicationVerbosity > ELogVerbosity::NoLogging && LogReplicationVerbosity < ELogVerbosity::NumVerbosity)
1222   Если (!ReplicationOutputDevice.IsValid())
1224     Записывает в ReplicationOutputDevice значение MakeUnique<FReplicationOutputDevice>(this)
1226   Вызывает ReplicationOutputDevice->SetVerbosityThreshold(LogReplicationVerbosity)
1228 Иначе
1230   Вызывает ReplicationOutputDevice.Reset()
```

<a id="sym-836430"></a>

## FAvaPlaybackServer::SendUserDataUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1234 · function

```
void FAvaPlaybackServer::SendUserDataUpdate(const TArray<FMessageAddress> & InRecipients)
```

AST · строки 1234–1239

```
1236 Объявляет — FAvaPlaybackUpdateServerUserData* UserDataUpdate = FMessageEndpoint::MakeMessage<FAvaPlaybackUpdateServerUserData>();
1237 Записывает в UserDataUpdate->UserDataEntries значение UserDataEntries
1238 Вызывает SendResponse(UserDataUpdate, InRecipients, EMessageFlags::Reliable)
```

<a id="sym-836431"></a>

## FAvaPlaybackServer::SendChannelStatusUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1241 · function

```
void FAvaPlaybackServer::SendChannelStatusUpdate(const FString & InChannelName,const FAvaBroadcastOutputChannel & InChannel,const FMessageAddress & InSender,bool bInIncludeOutputData)
```

AST · строки 1241–1286

```
1243 Объявляет — FAvaBroadcastStatus* Response = FMessageEndpoint::MakeMessage<FAvaBroadcastStatus>();
1244 Записывает в Response->ChannelName значение InChannelName
1248 Записывает в Response->ChannelIndex значение UAvaBroadcast::Get().GetCurrentProfile().GetChannelIndexInProfile(InChannel.GetChannelName())
1249 Записывает в Response->NumChannels значение UAvaBroadcast::Get().GetCurrentProfile().GetChannels().Num()
1250 Записывает в Response->ChannelState значение InChannel.GetState()
1251 Записывает в Response->ChannelIssueSeverity значение InChannel.GetIssueSeverity()
1252 Записывает в Response->bIncludeMediaOutputData значение bInIncludeOutputData
1254 Объявляет — uint32 TotalOutputDataSize = 0;
1255 Объявляет — const TArray<UMediaOutput*>& MediaOutputs = InChannel.GetMediaOutputs();
1256 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
1258   Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = InChannel.GetMediaOutputInfo(MediaOutput);
1259   Объявляет — FAvaBroadcastOutputStatus& OutputStatus = Response->MediaOutputStatuses.Emplace(OutputInfo.Guid);
1260   Объявляет — const EAvaBroadcastOutputState OutputState = InChannel.GetMediaOutputState(MediaOutput);
1261   Записывает в OutputStatus.MediaOutputState значение OutputState
1262   Записывает в OutputStatus.MediaIssueSeverity значение InChannel.GetMediaOutputIssueSeverity(OutputState, MediaOutput)
1263   Записывает в OutputStatus.MediaIssueMessages значение InChannel.GetMediaOutputIssueMessages(MediaOutput)
1265   Если (bInIncludeOutputData)
1267     Объявляет — FAvaBroadcastOutputData MediaOutputData = UE::AvaBroadcastOutputUtils::CreateMediaOutputData(MediaOutput);
1268     Записывает в MediaOutputData.OutputInfo значение InChannel.GetMediaOutputInfo(MediaOutput)
1269     Записывает в MediaOutputData.OutputInfo.ServerName значение ServerName
1270     Обновляет TotalOutputDataSize операцией += с MediaOutputData.SerializedData.Num()
1271     Вызывает Response->MediaOutputs.Add(MoveTemp(MediaOutputData))
1277 Объявляет — const uint32 SafeMessageSizeLimit = UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit();
1278 Если (TotalOutputDataSize > SafeMessageSizeLimit)
1280   Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "The requested channel status update (DataSize: %d) is larger that the safe message size limit (%d).", TotalOutputDataSize, SafeMessageSizeLimit)
1285 Вызывает SendResponse(Response, InSender)
```

<a id="sym-836432"></a>

## FAvaPlaybackServer::SendAllChannelStatusUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1288 · function

```
void FAvaPlaybackServer::SendAllChannelStatusUpdate(const FMessageAddress & InSender,bool bInIncludeOutputData)
```

AST · строки 1288–1294

```
1290 Перебор — for (const FAvaBroadcastOutputChannel* Channel : UAvaBroadcast::Get().GetCurrentProfile().GetChannels())
1292   Вызывает SendChannelStatusUpdate(Channel->GetChannelName().ToString(), *Channel, InSender, bInIncludeOutputData)
```

<a id="sym-836433"></a>

## FAvaPlaybackServer::SendLogMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1296 · function

```
void FAvaPlaybackServer::SendLogMessage(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const FName & InCategory,double InTime)
```

AST · строки 1296–1313

```
1299 Объявляет — constexpr bool bExcludeClientOnLocalProcess = true;
1300 Объявляет — const TArray<FMessageAddress> ClientAddresses = GetAllClientAddresses(bExcludeClientOnLocalProcess);
1302 Если (ClientAddresses.IsEmpty())
1304   Завершает вызов без значения
1307 Объявляет — FAvaPlaybackLog* Message = FMessageEndpoint::MakeMessage<FAvaPlaybackLog>();
1308 Записывает в Message->Text значение InText
1309 Записывает в Message->Verbosity значение InVerbosity
1310 Записывает в Message->Category значение InCategory
1311 Записывает в Message->Time значение InTime
1312 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-836434"></a>

## FAvaPlaybackServer::ExecutePendingPlaybackCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1315 · function

```
void FAvaPlaybackServer::ExecutePendingPlaybackCommands(const FDateTime & InUtcNow)
```

AST · строки 1315–1394

```
1317 Если (PendingPlaybackCommands.IsEmpty())
1319   Завершает вызов без значения
1323 Вызывает Algo::Sort(PendingPlaybackCommands, [](const TSharedPtr<FPendingPlaybackCommand>& InA, const TSharedPtr<FPendingPlaybackCommand>& InB) { return InA->Priority < InB->Priority; })
1328 Цикл — for (TArray<TSharedPtr<FPendingPlaybackCommand>>::TIterator PendingCommandIt(PendingPlaybackCommands); PendingCommandIt; ++PendingCommandIt)
1330   Объявляет — const FAvaPlaybackCommand& Command = (*PendingCommandIt)->Command;
1331   Объявляет — const FMessageAddress& ReplyTo = (*PendingCommandIt)->ReplyTo;
1332   Объявляет — bool bReschedule = false;
1334   Выбор ветви — switch (Command.Action)
1336     Ветка EAvaPlaybackAction::None
1337       Выходит из ближайшего цикла или switch — break;
1339     Ветка EAvaPlaybackAction::Load
1340       Вызывает LoadPlayback(ReplyTo, Command.InstanceId, Command.ChannelName, Command.AssetPath, Command.Arguments)
1341       Выходит из ближайшего цикла или switch — break;
1343     Ветка EAvaPlaybackAction::Start
1344       Вызывает StartPlayback(ReplyTo, Command.InstanceId, Command.ChannelName, Command.AssetPath, Command.Arguments)
1345       Выходит из ближайшего цикла или switch — break;
1347     Ветка EAvaPlaybackAction::Stop
1348       Вызывает StopPlayback(ReplyTo, Command.InstanceId, Command.ChannelName, Command.AssetPath)
1349       Выходит из ближайшего цикла или switch — break;
1351     Ветка EAvaPlaybackAction::Unload
1352       Вызывает UnloadPlayback(ReplyTo, Command.InstanceId, Command.ChannelName, Command.AssetPath)
1353       Выходит из ближайшего цикла или switch — break;
1355     Ветка EAvaPlaybackAction::Status
1356       Вызывает SendPlaybackStatus(ReplyTo, Command.InstanceId, Command.ChannelName, Command.AssetPath)
1357       Выходит из ближайшего цикла или switch — break;
1359     Ветка EAvaPlaybackAction::SetUserData
1360       Записывает в bReschedule значение !SetPlaybackUserData(ReplyTo, Command.InstanceId, Command.Arguments)
1361       Выходит из ближайшего цикла или switch — break;
1363     Ветка EAvaPlaybackAction::GetUserData
1364       Записывает в bReschedule значение !SendPlaybackUserData(ReplyTo, Command.InstanceId)
1365       Выходит из ближайшего цикла или switch — break;
1367   Объявляет — using namespace UE::AvaPlaybackServer::Private;
1368   Объявляет — using namespace UE::AvaPlayback::Utils;
1370   Если (bReschedule)
1372     Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
1373     Объявляет — const float CommandWaitTime = (InUtcNow - (*PendingCommandIt)->ReceivedUtc).GetTotalSeconds();
1375     Если (CommandWaitTime > Settings.ServerPendingPlaybackCommandTimeout)
1377       Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "%ls Discarding Playback Command [%ls] (Timed out after %f seconds) for asset: \"%ls\" (id:%ls) on channel %ls", *GetBriefFrameInfo(), *GetCommandActionString(Command), CommandWaitTime, *Command.AssetPath.GetAssetName(), *Command.InstanceId.ToString(), *Command.ChannelName)
1381       Вызывает PendingCommandIt.RemoveCurrent()
1384   Иначе
1386     Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "%ls Playback Command [%ls] Executed for asset: \"%ls\" (id:%ls) on channel \"%ls\", received frame [%d], wait time: %.2f ms", *GetBriefFrameInfo(), *GetCommandActionString(Command), *Command.AssetPath.GetAssetName(), *Command.InstanceId.ToString(), *Command.ChannelName, (*PendingCommandIt)->ReceivedFrameNumber, (InUtcNow - (*PendingCommandIt)->ReceivedUtc).GetTotalMilliseconds())
1391     Вызывает PendingCommandIt.RemoveCurrent()
```

<a id="sym-836435"></a>

## FAvaPlaybackServer::ExecutePendingPlaybackCommands::__anonc5b0bdde0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1324 · function

```
FAvaPlaybackServer::ExecutePendingPlaybackCommands::__anonc5b0bdde0302(const TSharedPtr<FPendingPlaybackCommand>& InA, const TSharedPtr<FPendingPlaybackCommand>& InB)
```

Лямбда AST · строки 1324–1326

```
1323 Захват лямбды — []
1325 Возвращает InA->Priority < InB->Priority
```

<a id="sym-836436"></a>

## FAvaPlaybackServer::GetOrLoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1396 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackServer::GetOrLoadPlaybackInstance(const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

AST · строки 1396–1440

```
1399 Объявляет — TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindActivePlaybackInstance(InInstanceId);
1400 Если (PlaybackInstance.IsValid())
1402   Объявляет — bool bInstanceIsValid = true;
1406   Если (PlaybackInstance->GetChannelName() != InChannelName)
1408     Вызывает UE_LOGF(LogAvaPlaybackServer, Error , "Existing Playback InstanceId \"%ls\" for asset \"%ls\" has the wrong channel \"%ls\", requested \"%ls\"." , *InInstanceId.ToString(), *InAssetPath.ToString(), *PlaybackInstance->GetChannelName(), *InChannelName)
1411     Записывает в bInstanceIsValid значение false
1414   Если (PlaybackInstance->GetSourcePath() != InAssetPath)
1416     Вызывает UE_LOGF(LogAvaPlaybackServer, Error , "Existing Playback InstanceId \"%ls\" has wrong source asset path \"%ls\", requested \"%ls\"." , *InInstanceId.ToString(), *PlaybackInstance->GetSourcePath().ToString(), *InAssetPath.ToString())
1419     Записывает в bInstanceIsValid значение false
1422   Если (bInstanceIsValid)
1424     Возвращает PlaybackInstance
1429 Записывает в PlaybackInstance значение Manager->AcquireOrLoadPlaybackInstance(InAssetPath, InChannelName, InLoadOptions)
1431 Если (PlaybackInstance.IsValid())
1433   Вызывает PlaybackInstance->SetInstanceId(InInstanceId)
1434   Вызывает PlaybackInstance->SetStatus(EAvaPlaybackStatus::Loading)
1435   Вызывает Manager->ApplyPendingCommands(PlaybackInstance->GetPlayback(), InInstanceId, InAssetPath, InChannelName)
1436   Вызывает ActivePlaybackInstances.Add(InInstanceId, PlaybackInstance)
1439 Возвращает PlaybackInstance
```

<a id="sym-836437"></a>

## FAvaPlaybackServer::LoadPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1442 · function

```
void FAvaPlaybackServer::LoadPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

AST · строки 1442–1466

```
1444 Если (!InAssetPath.IsValid())
1447   Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Specifying invalid path for load command is not supported.")
1449 Иначе
1451   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = GetOrLoadPlaybackInstance(InInstanceId, InChannelName, InAssetPath, InLoadOptions))
1453     Если (PlaybackInstance->GetPlayback())
1455       Вызывает PlaybackInstance->GetPlayback()->LoadInstances()
1457     Вызывает PlaybackInstance->UpdateStatus()
1458     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, PlaybackInstance->GetStatus())
1460   Иначе
1463     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, EAvaPlaybackStatus::Missing)
```

<a id="sym-836438"></a>

## FAvaPlaybackServer::StartPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1468 · function

```
void FAvaPlaybackServer::StartPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

AST · строки 1468–1490

```
1470 Если (!InAssetPath.IsValid())
1473   Объявляет — const TArray<FPlaybackInstanceReference> StartedInstances = StartPlaybacks();
1474   Вызывает SendPlaybackStatuses(InReplyToAddress, InChannelName, StartedInstances, EAvaPlaybackStatus::Starting)
1476 Иначе
1478   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = GetOrLoadPlaybackInstance(InInstanceId, InChannelName, InAssetPath, InLoadOptions))
1480     Вызывает PlaybackInstance->GetPlayback()->Play()
1481     Вызывает PlaybackInstance->SetStatus(EAvaPlaybackStatus::Starting)
1482     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, EAvaPlaybackStatus::Starting)
1484   Иначе
1487     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, EAvaPlaybackStatus::Missing)
```

<a id="sym-836439"></a>

## FAvaPlaybackServer::StopPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1492 · function

```
void FAvaPlaybackServer::StopPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

AST · строки 1492–1535

```
1495 Если (InInstanceId.IsValid())
1497   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindActivePlaybackInstance(InInstanceId))
1499     Если (PlaybackInstance->GetPlayback()->IsPlaying())
1501       Вызывает PlaybackInstance->GetPlayback()->Stop(EAvaPlaybackStopOptions::Default)
1503     Вызывает PlaybackInstance->SetStatus(EAvaPlaybackStatus::Loaded)
1504     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, PlaybackInstance->GetChannelName(), PlaybackInstance->GetSourcePath(), EAvaPlaybackStatus::Loaded)
1506   Иначе
1508     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, GetUnloadedPlaybackStatus(InAssetPath))
1510   Завершает вызов без значения
1513 Объявляет — constexpr bool bUnload = false;
1516 Если (!InChannelName.IsEmpty())
1518   Объявляет — const TArray<FPlaybackInstanceReference> StoppedInstances = StopPlaybacks(InChannelName, InAssetPath, bUnload);
1519   Вызывает SendPlaybackStatuses(InReplyToAddress, InChannelName, StoppedInstances, EAvaPlaybackStatus::Loaded)
1521 Иначе
1525   Объявляет — const TArray<FString> ChannelNames = GetAllChannelsFromPlayingPlaybacks(InAssetPath);
1526   Перебор — for (const FString& ChannelName : ChannelNames)
1528     Объявляет — const TArray<FPlaybackInstanceReference> StoppedInstances = StopPlaybacks(ChannelName, InAssetPath, bUnload);
1529     Если (!StoppedInstances.IsEmpty())
1531       Вызывает SendPlaybackStatuses(InReplyToAddress, ChannelName, StoppedInstances, EAvaPlaybackStatus::Loaded)
```

<a id="sym-836440"></a>

## FAvaPlaybackServer::UnloadPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1537 · function

```
void FAvaPlaybackServer::UnloadPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

AST · строки 1537–1597

```
1540 Если (InInstanceId.IsValid())
1542   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = FindActivePlaybackInstance(InInstanceId))
1546     Если (PlaybackInstanceTransitions)
1548       Перебор — for (const TPair<FGuid, TObjectPtr<UAvaPlaybackServerTransition>>& Transition : PlaybackInstanceTransitions->Transitions)
1550         Если (Transition.Value && Transition.Value->ContainsInstance(InInstanceId))
1553           Вызывает PlaybackInstanceTransitions->MarkedForStopAndDiscard.Add(Transition.Value->GetTransitionId())
1555           Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Unloading instance \"%ls\" (id:%ls) while it is part of transition %ls.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *Instance->GetSourcePath().GetAssetName(), *InInstanceId.ToString(), *Transition.Value->GetTransitionId().ToString())
1561     Вызывает Instance->Unload()
1562     Вызывает ActivePlaybackInstances.Remove(InInstanceId)
1563     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, Instance->GetChannelName(), Instance->GetSourcePath(), GetUnloadedPlaybackStatus(Instance->GetSourcePath()))
1565   Иначе
1567     Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, GetUnloadedPlaybackStatus(InAssetPath))
1569   Завершает вызов без значения
1572 Объявляет — constexpr bool bUnload = true;
1575 Если (!InChannelName.IsEmpty())
1578   Объявляет — const TArray<FPlaybackInstanceReference> StoppedInstances = StopPlaybacks(InChannelName, InAssetPath, bUnload);
1579   Вызывает SendPlaybackStatuses(InReplyToAddress, InChannelName, StoppedInstances, EAvaPlaybackStatus::Available)
1581 Иначе
1585   Объявляет — const FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
1586   Перебор — for (const FAvaBroadcastOutputChannel* Channel : Profile.GetChannels()) // Note: using all channels, not just playing ones.
1588     Объявляет — const FString ChannelName = Channel->GetChannelName().ToString();
1590     Объявляет — const TArray<FPlaybackInstanceReference> StoppedInstances = StopPlaybacks(ChannelName, InAssetPath, bUnload);
1591     Если (!StoppedInstances.IsEmpty())
1593       Вызывает SendPlaybackStatuses(InReplyToAddress, ChannelName, StoppedInstances, EAvaPlaybackStatus::Available)
```

<a id="sym-836441"></a>

## FAvaPlaybackServer::SetPlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1599 · function

```
bool FAvaPlaybackServer::SetPlaybackUserData(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InUserData)
```

AST · строки 1599–1619

```
1601 Если (InInstanceId.IsValid())
1603   Объявляет — const TSharedPtr<FAvaPlaybackInstance> Instance = FindActivePlaybackInstance(InInstanceId);
1606   Если (!Instance)
1608     Возвращает false
1611   Вызывает Instance->SetInstanceUserData(InUserData)
1613   Объявляет — using namespace UE::AvaPlaybackServer::Private;
1614   Вызывает SendResponse( MakePlaybackStatusMessage(InInstanceId, Instance->GetChannelName(), Instance->GetSourcePath(), Instance->GetStatus(), Instance->GetInstanceUserData()), InReplyToAddress)
1618 Возвращает true
```

<a id="sym-836442"></a>

## FAvaPlaybackServer::SendPlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1621 · function

```
bool FAvaPlaybackServer::SendPlaybackUserData(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId)
```

AST · строки 1621–1639

```
1623 Если (InInstanceId.IsValid())
1625   Объявляет — const TSharedPtr<FAvaPlaybackInstance> Instance = FindActivePlaybackInstance(InInstanceId);
1628   Если (!Instance)
1630     Возвращает false
1633   Объявляет — using namespace UE::AvaPlaybackServer::Private;
1634   Вызывает SendResponse( MakePlaybackStatusMessage(InInstanceId, Instance->GetChannelName(), Instance->GetSourcePath(), Instance->GetStatus(), Instance->GetInstanceUserData()), InReplyToAddress)
1638 Возвращает true
```

<a id="sym-836443"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1641 · function

```
void FAvaPlaybackServer::SendPlaybackStatus(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

AST · строки 1641–1681

```
1643 Если (!InAssetPath.IsValid())
1646   Если (!InChannelName.IsEmpty())
1648     Вызывает SendAllPlaybackStatusesForChannelAndAssetPath(InReplyToAddress, InChannelName, FSoftObjectPath())
1650   Иначе
1652     Объявляет — const FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
1653     Перебор — for (const FAvaBroadcastOutputChannel* Channel : Profile.GetChannels())
1655       Вызывает SendAllPlaybackStatusesForChannelAndAssetPath(InReplyToAddress, Channel->GetChannelName().ToString(), FSoftObjectPath())
1659 Иначе
1661   Если (InInstanceId.IsValid())
1665     Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindActivePlaybackInstance(InInstanceId))
1667       Вызывает PlaybackInstance->UpdateStatus()
1668       Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, PlaybackInstance->GetStatus())
1670     Иначе
1672       Вызывает SendPlaybackStatus(InReplyToAddress, InInstanceId, InChannelName, InAssetPath, GetUnloadedPlaybackStatus(InAssetPath))
1675   Иначе
1678     Вызывает SendAllPlaybackStatusesForChannelAndAssetPath(InReplyToAddress, InChannelName, InAssetPath)
```

<a id="sym-836444"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1683 · function

```
void FAvaPlaybackServer::SendPlaybackStatus(const FMessageAddress & InSendTo,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

AST · строки 1683–1687

```
1685 Объявляет — using namespace UE::AvaPlaybackServer::Private;
1686 Вызывает SendResponse(MakePlaybackStatusMessage(InInstanceId, InChannelName, InAssetPath, InStatus), InSendTo)
```

<a id="sym-836445"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1689 · function

```
void FAvaPlaybackServer::SendPlaybackStatus(const TArray<FMessageAddress> & InRecipients,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

AST · строки 1689–1693

```
1691 Объявляет — using namespace UE::AvaPlaybackServer::Private;
1692 Вызывает SendResponse(MakePlaybackStatusMessage(InInstanceId, InChannelName, InAssetPath, InStatus), InRecipients)
```

<a id="sym-836446"></a>

## FAvaPlaybackServer::SendPlaybackStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1695 · function

```
void FAvaPlaybackServer::SendPlaybackStatuses(const FMessageAddress & InSendTo,const FString & InChannelName,const TArray<FPlaybackInstanceReference> & InInstances,EAvaPlaybackStatus InStatus)
```

AST · строки 1695–1708

```
1697 Объявляет — FAvaPlaybackStatuses* Response = FMessageEndpoint::MakeMessage<FAvaPlaybackStatuses>();
1698 Записывает в Response->ChannelName значение InChannelName
1699 Вызывает Response->AssetPaths.Reserve(InInstances.Num())
1700 Вызывает Response->InstanceIds.Reserve(InInstances.Num())
1701 Перебор — for (const FPlaybackInstanceReference& Instance : InInstances)
1703   Вызывает Response->AssetPaths.Add(Instance.Path)
1704   Вызывает Response->InstanceIds.Add(Instance.Id)
1706 Записывает в Response->Status значение InStatus
1707 Вызывает SendResponse(Response, InSendTo)
```

<a id="sym-836447"></a>

## FAvaPlaybackServer::SendAllPlaybackStatusesForChannelAndAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1710 · function

```
void FAvaPlaybackServer::SendAllPlaybackStatusesForChannelAndAssetPath(const FMessageAddress & InSendTo,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

AST · строки 1710–1749

```
1713 Объявляет — TMap<EAvaPlaybackStatus, TArray<FPlaybackInstanceReference>> InstancesPerStatus;
1715 Перебор — for (const TPair<FGuid, TSharedPtr<FAvaPlaybackInstance>>& InstanceEntry : ActivePlaybackInstances)
1717   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceEntry.Value)
1719     Если (!InChannelName.IsEmpty() && Instance->GetChannelName() != InChannelName)
1721       Переходит к следующей итерации — continue;
1724     Если (!InAssetPath.IsNull() && Instance->GetSourcePath() != InAssetPath)
1726       Переходит к следующей итерации — continue;
1729     Объявляет — TArray<FPlaybackInstanceReference>* Instances = InstancesPerStatus.Find(Instance->GetStatus());
1730     Если (!Instances)
1732       Записывает в Instances значение &InstancesPerStatus.Emplace(Instance->GetStatus())
1733       Вызывает Instances->Reserve(32)
1735     Вызывает Instances->Add({Instance->GetInstanceId(), Instance->GetSourcePath()})
1739 Перебор — for (TPair<EAvaPlaybackStatus, TArray<FPlaybackInstanceReference>>& StatusEntry : InstancesPerStatus)
1741   Вызывает SendPlaybackStatuses(InSendTo, InChannelName, StatusEntry.Value, StatusEntry.Key)
1745 Если (InstancesPerStatus.IsEmpty())
1747   Вызывает SendPlaybackStatus(InSendTo, FGuid(), InChannelName, InAssetPath, GetUnloadedPlaybackStatus(InAssetPath))
```

<a id="sym-836448"></a>

## FAvaPlaybackServer::SendPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1751 · function

```
void FAvaPlaybackServer::SendPlaybackAssetStatus(const FMessageAddress & InSendTo,const FSoftObjectPath & InAssetPath,EAvaPlaybackAssetStatus InStatus)
```

AST · строки 1751–1757

```
1753 Объявляет — FAvaPlaybackAssetStatus* Response = FMessageEndpoint::MakeMessage<FAvaPlaybackAssetStatus>();
1754 Записывает в Response->AssetPath значение InAssetPath
1755 Записывает в Response->Status значение InStatus
1756 Вызывает SendResponse(Response, InSendTo)
```

<a id="sym-836449"></a>

## FAvaPlaybackServer::UpdateChannelOutputConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1759 · function

```
bool FAvaPlaybackServer::UpdateChannelOutputConfig(FAvaBroadcastOutputChannel & InChannel,const TArray<FAvaBroadcastOutputData> & InMediaOutputs,bool bInRefreshState)
```

AST · строки 1759–1824

```
1762 Если (InChannel.GetState() == EAvaBroadcastChannelState::Live)
1764   Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Failed to update output config on channel \"%ls\". Channel is live.", *InChannel.GetChannelName().ToString())
1766   Возвращает false
1769 Если (!InMediaOutputs.IsEmpty())
1771   Объявляет — TArray<TStrongObjectPtr<UMediaOutput>> NewOutputs;
1772   Вызывает NewOutputs.Reserve(InMediaOutputs.Num())
1773   Объявляет — TArray<FAvaBroadcastMediaOutputInfo> NewOutputInfos;
1774   Вызывает NewOutputInfos.Reserve(InMediaOutputs.Num())
1776   Перебор — for (const FAvaBroadcastOutputData& MediaOutputData : InMediaOutputs)
1779     Если (MediaOutputData.OutputInfo.ServerName == ServerName)
1781       Вызывает NewOutputs.Emplace_GetRef().Reset( UE::AvaBroadcastOutputUtils::CreateMediaOutput(MediaOutputData, &UAvaBroadcast::Get()))
1783       Вызывает NewOutputInfos.Add(MediaOutputData.OutputInfo)
1785     Иначе
1787       Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Channel \"%ls\" received an output for another server (\"%ls\")", *InChannel.GetChannelName().ToString(), *MediaOutputData.OutputInfo.ServerName)
1793   Если (!NewOutputs.IsEmpty())
1798     Объявляет — TGuardValue<bool> BlockChannelStatusUpdate(bBlockChannelStatusUpdate, true);
1800     Объявляет — TArray<UMediaOutput*> MediaOutputs = InChannel.GetMediaOutputs();
1801     Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
1803       Вызывает InChannel.RemoveMediaOutput(MediaOutput)
1806     Цикл — for (int32 Index = 0; Index < NewOutputs.Num(); ++Index)
1809       Записывает в NewOutputInfos[Index].ServerName значение FAvaBroadcastDeviceProviderProxyManager::LocalServerName
1810       Вызывает InChannel.AddMediaOutput(NewOutputs[Index].Get(), NewOutputInfos[Index])
1816     Если (bInRefreshState)
1818       Вызывает InChannel.RefreshState()
1820     Возвращает true
1823 Возвращает false
```

<a id="sym-836450"></a>

## FAvaPlaybackServer::GetOrCreateClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1826 · function

```
FAvaPlaybackServer::FClientInfo & FAvaPlaybackServer::GetOrCreateClientInfo(const FString & InClientName,const FMessageAddress & InClientAddress)
```

Границы Ctags · строки 1826–1848

```
1829 Если (const TSharedPtr<FClientInfo>* ClientInfo = Clients.Find(InClientName))
1831   Если ((*ClientInfo)->Address != InClientAddress)
1835     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Client \"%ls\" Address changed, possible collision between clients with same name.", *InClientName)
1836     Записывает в (*ClientInfo)->Address значение InClientAddress
1838   Возвращает *(ClientInfo->Get())
1841 Объявляет — const TSharedPtr<FClientInfo> ClientInfo = MakeShared<FClientInfo>(InClientAddress, InClientName);
1842 Вызывает ClientInfo->MediaSyncManager->OnAvaAssetSyncStatusReceived.AddRaw(this, &FAvaPlaybackServer::OnAvaAssetSyncStatusReceived)
1843 Вызывает Clients.Add(InClientName, ClientInfo)
1845 Вызывает OnClientAdded(*ClientInfo)
1847 Возвращает *ClientInfo
```

<a id="sym-836451"></a>

## FAvaPlaybackServer::GetClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1850 · function

```
FAvaPlaybackServer::FClientInfo * FAvaPlaybackServer::GetClientInfo(const FMessageAddress & InClientAddress) const
```

AST · строки 1850–1860

```
1852 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients )
1854   Если (Client.Value->Address == InClientAddress)
1856     Возвращает Client.Value.Get()
1859 Возвращает nullptr
```

<a id="sym-836452"></a>

## FAvaPlaybackServer::GetClientNameSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1862 · function

```
const FString & FAvaPlaybackServer::GetClientNameSafe(const FMessageAddress & InClientAddress) const
```

Границы Ctags · строки 1862–1870

```
1864 Если (const FClientInfo* ClientInfo = GetClientInfo(InClientAddress))
1866   Возвращает ClientInfo->ClientName
1868 Объявляет — static FString ClientNotFoundString(TEXT("[ClientNotFound]"));
1869 Возвращает ClientNotFoundString
```

<a id="sym-836453"></a>

## FAvaPlaybackServer::GetClientAddressSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1872 · function

```
const FMessageAddress & FAvaPlaybackServer::GetClientAddressSafe(const FString & InClientName) const
```

Границы Ctags · строки 1872–1880

```
1874 Если (const FClientInfo* ClientInfo = GetClientInfo(InClientName))
1876   Возвращает ClientInfo->Address
1878 Объявляет — static FMessageAddress Invalid;
1879 Возвращает Invalid
```

<a id="sym-836454"></a>

## FAvaPlaybackServer::GetAllClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1883 · function

```
TArray<FMessageAddress> FAvaPlaybackServer::GetAllClientAddresses(bool bInExcludeClientOnLocalProcess) const
```

AST · строки 1883–1897

```
1885 Объявляет — TArray<FMessageAddress> OutAddresses;
1886 Вызывает OutAddresses.Reserve(Clients.Num())
1887 Перебор — for (const TPair<FString, TSharedPtr<FClientInfo>>& Client : Clients )
1889   Если (bInExcludeClientOnLocalProcess && IsClientOnLocalProcess(*Client.Value))
1891     Переходит к следующей итерации — continue;
1894   Вызывает OutAddresses.Add(Client.Value->Address)
1896 Возвращает OutAddresses
```

<a id="sym-836455"></a>

## FAvaPlaybackServer::RemoveDeadClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1899 · function

```
void FAvaPlaybackServer::RemoveDeadClients(const FDateTime & InCurrentTime)
```

AST · строки 1899–1912

```
1901 Цикл — for (TMap<FString, TSharedPtr<FClientInfo>>::TIterator ServerIter(Clients); ServerIter; ++ServerIter)
1903   Если (ServerIter.Value()->HasTimedOut(InCurrentTime))
1905     Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Client \"%ls\" is not longer sending pings. Removing.", *ServerIter.Key())
1907     Объявляет — const TSharedPtr<FClientInfo> RemovedClient = ServerIter.Value();
1908     Вызывает ServerIter.RemoveCurrent()
1909     Вызывает OnClientRemoved(*RemovedClient)
```

<a id="sym-836456"></a>

## FAvaPlaybackServer::OnClientAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1914 · function

```
void FAvaPlaybackServer::OnClientAdded(const FClientInfo & InClientInfo)
```

AST · строки 1914–1919

```
1916 Вызывает UE_LOGF(LogAvaPlaybackServer, Log, "Registering new playback client \"%ls\".", *InClientInfo.ClientName)
1918 Вызывает SendUserDataUpdate({InClientInfo.Address})
```

<a id="sym-836457"></a>

## FAvaPlaybackServer::OnClientRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1921 · function

```
void FAvaPlaybackServer::OnClientRemoved(const FClientInfo & InRemovedClient)
```

AST · строки 1921–1924

```
1922 Пустое тело функции.
```

<a id="sym-836458"></a>

## FAvaPlaybackServer::IsLocalClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1926 · function

```
bool FAvaPlaybackServer::IsLocalClient(const FClientInfo & ClientInfo) const
```

AST · строки 1926–1929

```
1928 Возвращает ClientInfo.ComputerName == ComputerName && ClientInfo.ProjectContentPath == ProjectContentPath
```

<a id="sym-836459"></a>

## FAvaPlaybackServer::FClientInfo::FClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1931 · function

```
FAvaPlaybackServer::FClientInfo::FClientInfo(const FMessageAddress & InClientAddress,const FString & InClientName)
```

Границы Ctags · строки 1931–1936

```
1935 Записывает в MediaSyncManager значение MakeShared<FAvaPlaybackSyncManager>(InClientName)
```

<a id="sym-836460"></a>

## FAvaPlaybackServer::FClientInfo::~FClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1938 · prototype

```
FAvaPlaybackServer::FClientInfo::~FClientInfo()
```

Явное объявление · строки 1938–1938

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836461"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::FReplicationOutputDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1940 · function

```
FAvaPlaybackServer::FReplicationOutputDevice::FReplicationOutputDevice(FAvaPlaybackServer * InServer)
```

Передаёт управление GLog->AddOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1940–1944

```
1943 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-836462"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::~FReplicationOutputDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1946 · function

```
FAvaPlaybackServer::FReplicationOutputDevice::~FReplicationOutputDevice()
```

Границы Ctags · строки 1946–1953

```
1949 Если (GLog != nullptr)
1951   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-836463"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::SetVerbosityThreshold

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1955 · function

```
void FAvaPlaybackServer::FReplicationOutputDevice::SetVerbosityThreshold(ELogVerbosity::Type InVerbosityThreshold)
```

Выполняет присваивание VerbosityThreshold из InVerbosityThreshold. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1955–1958

```
1957 Записывает в VerbosityThreshold значение InVerbosityThreshold
```

<a id="sym-836464"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1960 · function

```
void FAvaPlaybackServer::FReplicationOutputDevice::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

Передаёт управление Serialize с аргументами InText, InVerbosity, InCategory, {}. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1960–1963

```
1962 Вызывает Serialize(InText, InVerbosity, InCategory, {})
```

<a id="sym-836465"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.cpp, строка 1965 · function

```
void FAvaPlaybackServer::FReplicationOutputDevice::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const FName & InCategory,double InTime)
```

Границы Ctags · строки 1965–1971

```
1967 Если (Server && InVerbosity <= VerbosityThreshold)
1969   Вызывает Server->SendLogMessage(InText, InVerbosity, InCategory, InTime)
```

<a id="sym-836466"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaPlaybackServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-836467"></a>

## FAvaPlaybackServer::FAvaPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 38 · prototype

```
FAvaPlaybackServer::FAvaPlaybackServer()
```

[Разбор связанной реализации](symbols-0837.md#sym-836370)

<a id="sym-836468"></a>

## FAvaPlaybackServer::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 41 · prototype

```
void FAvaPlaybackServer::Init(const FString & InAssignedServerName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836372)

<a id="sym-836469"></a>

## FAvaPlaybackServer::GetAllChannelsFromPlayingPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 47 · prototype

```
TArray<FString> FAvaPlaybackServer::GetAllChannelsFromPlayingPlaybacks(const FSoftObjectPath & InAssetPath=FSoftObjectPath ()) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836375)

Комментарий исходника

```
Returns a list of channel names from all the playing playback instances.
Optionally filter for a given asset.
```

<a id="sym-836470"></a>

## FAvaPlaybackServer::StartShuttingDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 52 · prototype

```
void FAvaPlaybackServer::StartShuttingDown()
```

[Разбор связанной реализации](symbols-0837.md#sym-836376)

Комментарий исходника

```
Indicate the manager is in a shutdown sequence and will force game instances to destroy worlds right away.
```

<a id="sym-836471"></a>

## FAvaPlaybackServer::StopPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 56 · prototype

```
TArray<FPlaybackInstanceReference> FAvaPlaybackServer::StopPlaybacks(const FString & InChannelName=FString (),const FSoftObjectPath & InAssetPath=FSoftObjectPath (),bool bInUnload=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-0837.md#sym-836371) · [строка 1005](symbols-0837.md#sym-836415)

<a id="sym-836472"></a>

## FAvaPlaybackServer::StartPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 57 · prototype

```
TArray<FPlaybackInstanceReference> FAvaPlaybackServer::StartPlaybacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-836473"></a>

## FAvaPlaybackServer::StartBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 59 · prototype

```
void FAvaPlaybackServer::StartBroadcast()
```

[Разбор связанной реализации](symbols-0837.md#sym-836377)

<a id="sym-836474"></a>

## FAvaPlaybackServer::StopBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 60 · prototype

```
void FAvaPlaybackServer::StopBroadcast()
```

[Разбор связанной реализации](symbols-0837.md#sym-836378)

<a id="sym-836475"></a>

## FAvaPlaybackServer::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 62 · function

```
const FString & FAvaPlaybackServer::GetName() const
```

Границы Ctags · строки 62–62

```
62 Возвращает ServerName
```

<a id="sym-836476"></a>

## FAvaPlaybackServer::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 64 · function

```
bool FAvaPlaybackServer::HasUserData(const FString & InKey) const
```

Возвращает результат UserDataEntries.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает UserDataEntries.Contains(InKey)
```

<a id="sym-836477"></a>

## FAvaPlaybackServer::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 66 · prototype

```
const FString & FAvaPlaybackServer::GetUserData(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836379)

<a id="sym-836478"></a>

## FAvaPlaybackServer::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 68 · prototype

```
void FAvaPlaybackServer::SetUserData(const FString & InKey,const FString & InData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836380)

<a id="sym-836479"></a>

## FAvaPlaybackServer::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 70 · prototype

```
void FAvaPlaybackServer::RemoveUserData(const FString & InKey)
```

[Разбор связанной реализации](symbols-0837.md#sym-836381)

<a id="sym-836480"></a>

## FAvaPlaybackServer::GetClientNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 72 · prototype

```
TArray<FString> FAvaPlaybackServer::GetClientNames() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836382)

<a id="sym-836481"></a>

## FAvaPlaybackServer::GetClientAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 74 · prototype

```
FMessageAddress FAvaPlaybackServer::GetClientAddress(const FString & InClientName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836383)

<a id="sym-836482"></a>

## FAvaPlaybackServer::HasClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 76 · prototype

```
bool FAvaPlaybackServer::HasClientUserData(const FString & InClientName,const FString & InKey) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836384)

<a id="sym-836483"></a>

## FAvaPlaybackServer::GetClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 78 · prototype

```
const FString & FAvaPlaybackServer::GetClientUserData(const FString & InClientName,const FString & InKey) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836385)

<a id="sym-836484"></a>

## FAvaPlaybackServer::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 80 · prototype

```
const IAvaBroadcastSettings * FAvaPlaybackServer::GetBroadcastSettings() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836386)

<a id="sym-836485"></a>

## FAvaPlaybackServer::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 82 · prototype

```
const FAvaInstanceSettings * FAvaPlaybackServer::GetAvaInstanceSettings() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836387)

<a id="sym-836486"></a>

## FAvaPlaybackServer::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 84 · prototype

```
const FAvaPlayableSettings * FAvaPlaybackServer::GetPlayableSettings() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836388)

<a id="sym-836487"></a>

## FAvaPlaybackServer::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 86 · function

```
const FAvaPlaybackManager & FAvaPlaybackServer::GetPlaybackManager() const
```

Границы Ctags · строки 86–86

```
86 Вызывает check(Manager)
86 Возвращает *Manager
```

<a id="sym-836488"></a>

## FAvaPlaybackServer::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 87 · function

```
FAvaPlaybackManager & FAvaPlaybackServer::GetPlaybackManager()
```

Границы Ctags · строки 87–87

```
87 Вызывает check(Manager)
87 Возвращает *Manager
```

<a id="sym-836489"></a>

## FAvaPlaybackServer::FindActivePlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 91 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackServer::FindActivePlaybackInstance(const FGuid & InInstanceId) const
```

AST · строки 91–95

```
93 Объявляет — const TSharedPtr<FAvaPlaybackInstance>* FoundInstance = ActivePlaybackInstances.Find(InInstanceId);
94 Возвращает FoundInstance ? *FoundInstance : TSharedPtr<FAvaPlaybackInstance>()
```

<a id="sym-836490"></a>

## FAvaPlaybackServer::RemoveActivePlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 97 · function

```
bool FAvaPlaybackServer::RemoveActivePlaybackInstance(const FGuid & InInstanceId)
```

AST · строки 97–100

```
99 Возвращает ActivePlaybackInstances.Remove(InInstanceId) > 0
```

<a id="sym-836491"></a>

## FAvaPlaybackServer::RemovePlaybackInstanceTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 102 · prototype

```
bool FAvaPlaybackServer::RemovePlaybackInstanceTransition(const FGuid & InTransitionId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836389)

<a id="sym-836492"></a>

## FAvaPlaybackServer::SendPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 104 · prototype

```
void FAvaPlaybackServer::SendPlayableTransitionEvent(const FGuid & InTransitionId,const FAvaPlaybackTransitionEventEntry & InEntry,const FName & InChannelName,const FString & InClientName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836390)

<a id="sym-836493"></a>

## FAvaPlaybackServer::SendPlayableTransitionEventMulti

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 108 · prototype

```
void FAvaPlaybackServer::SendPlayableTransitionEventMulti(const FGuid & InTransitionId,TArray<FAvaPlaybackTransitionEventEntry> && InEntries,const FName & InChannelName,const FString & InClientName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836391)

<a id="sym-836494"></a>

## FAvaPlaybackServer::HandlePlaybackPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 114 · prototype

```
void FAvaPlaybackServer::HandlePlaybackPing(const FAvaPlaybackPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836392)

Комментарий исходника

```
Message handlers
```

<a id="sym-836495"></a>

## FAvaPlaybackServer::HandleUpdateClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 115 · prototype

```
void FAvaPlaybackServer::HandleUpdateClientUserData(const FAvaPlaybackUpdateClientUserData & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836393)

<a id="sym-836496"></a>

## FAvaPlaybackServer::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 116 · prototype

```
void FAvaPlaybackServer::HandleStatCommand(const FAvaPlaybackStatCommand & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836394)

<a id="sym-836497"></a>

## FAvaPlaybackServer::HandleDeviceProviderDataRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 117 · prototype

```
void FAvaPlaybackServer::HandleDeviceProviderDataRequest(const FAvaPlaybackDeviceProviderDataRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836395)

<a id="sym-836498"></a>

## FAvaPlaybackServer::HandleUpdateClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 118 · prototype

```
void FAvaPlaybackServer::HandleUpdateClientInfo(const FAvaPlaybackUpdateClientInfo & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836396)

<a id="sym-836499"></a>

## FAvaPlaybackServer::HandleAvaInstanceSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 119 · prototype

```
void FAvaPlaybackServer::HandleAvaInstanceSettingsUpdate(const FAvaPlaybackInstanceSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836397)

<a id="sym-836500"></a>

## FAvaPlaybackServer::HandlePlayableSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 120 · prototype

```
void FAvaPlaybackServer::HandlePlayableSettingsUpdate(const FAvaPlaybackPlayableSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836398)

<a id="sym-836501"></a>

## FAvaPlaybackServer::HandlePackageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 121 · prototype

```
void FAvaPlaybackServer::HandlePackageEvent(const FAvaPlaybackPackageEvent & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836399)

<a id="sym-836502"></a>

## FAvaPlaybackServer::HandlePlaybackAssetStatusRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 122 · prototype

```
void FAvaPlaybackServer::HandlePlaybackAssetStatusRequest(const FAvaPlaybackAssetStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836400)

<a id="sym-836503"></a>

## FAvaPlaybackServer::HandlePlaybackRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 123 · prototype

```
void FAvaPlaybackServer::HandlePlaybackRequest(const FAvaPlaybackRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836401)

<a id="sym-836504"></a>

## FAvaPlaybackServer::HandleAnimPlaybackRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 124 · prototype

```
void FAvaPlaybackServer::HandleAnimPlaybackRequest(const FAvaPlaybackAnimPlaybackRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836403)

<a id="sym-836505"></a>

## FAvaPlaybackServer::HandleRemoteControlUpdateRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 125 · prototype

```
void FAvaPlaybackServer::HandleRemoteControlUpdateRequest(const FAvaPlaybackRemoteControlUpdateRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836404)

<a id="sym-836506"></a>

## FAvaPlaybackServer::HandlePlayableTransitionStartRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 126 · prototype

```
void FAvaPlaybackServer::HandlePlayableTransitionStartRequest(const FAvaPlaybackTransitionStartRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836405)

<a id="sym-836507"></a>

## FAvaPlaybackServer::HandlePlayableTransitionStopRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 127 · prototype

```
void FAvaPlaybackServer::HandlePlayableTransitionStopRequest(const FAvaPlaybackTransitionStopRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836406)

<a id="sym-836508"></a>

## FAvaPlaybackServer::HandleBroadcastSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 128 · prototype

```
void FAvaPlaybackServer::HandleBroadcastSettingsUpdate(const FAvaBroadcastSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836407)

<a id="sym-836509"></a>

## FAvaPlaybackServer::HandleBroadcastRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 129 · prototype

```
void FAvaPlaybackServer::HandleBroadcastRequest(const FAvaBroadcastRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836409)

<a id="sym-836510"></a>

## FAvaPlaybackServer::HandleBroadcastChannelSettingsUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 130 · prototype

```
void FAvaPlaybackServer::HandleBroadcastChannelSettingsUpdate(const FAvaBroadcastChannelSettingsUpdate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836408)

<a id="sym-836511"></a>

## FAvaPlaybackServer::HandleBroadcastStatusRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 131 · prototype

```
void FAvaPlaybackServer::HandleBroadcastStatusRequest(const FAvaBroadcastStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836410)

<a id="sym-836512"></a>

## FAvaPlaybackServer::GetMessageEndpointAddressId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 134 · prototype

```
FString FAvaPlaybackServer::GetMessageEndpointAddressId() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836411)

Комментарий исходника

```
Returns underlying message bus endpoint address id
```

<a id="sym-836513"></a>

## FAvaPlaybackServer::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 137 · prototype

```
void FAvaPlaybackServer::Tick()
```

[Разбор связанной реализации](symbols-0837.md#sym-836412)

<a id="sym-836514"></a>

## FAvaPlaybackServer::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 139 · prototype

```
void FAvaPlaybackServer::RegisterCommands()
```

[Разбор связанной реализации](symbols-0837.md#sym-836413)

<a id="sym-836515"></a>

## FAvaPlaybackServer::StartPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 142 · prototype

```
void FAvaPlaybackServer::StartPlaybackCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836414)

Комментарий исходника

```
Command handlers
```

<a id="sym-836516"></a>

## FAvaPlaybackServer::StopPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 143 · prototype

```
void FAvaPlaybackServer::StopPlaybackCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836415)

<a id="sym-836517"></a>

## FAvaPlaybackServer::StartBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 144 · prototype

```
void FAvaPlaybackServer::StartBroadcastCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836416)

<a id="sym-836518"></a>

## FAvaPlaybackServer::StopBroadcastCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 145 · prototype

```
void FAvaPlaybackServer::StopBroadcastCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836417)

<a id="sym-836519"></a>

## FAvaPlaybackServer::SetUserDataCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 146 · prototype

```
void FAvaPlaybackServer::SetUserDataCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836418)

<a id="sym-836520"></a>

## FAvaPlaybackServer::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 147 · prototype

```
void FAvaPlaybackServer::ShowStatusCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836419)

<a id="sym-836521"></a>

## FAvaPlaybackServer::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 150 · prototype

```
void FAvaPlaybackServer::OnAvaMediaSettingsChanged(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0837.md#sym-836421)

Комментарий исходника

```
Event handlers
```

<a id="sym-836522"></a>

## FAvaPlaybackServer::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 151 · prototype

```
void FAvaPlaybackServer::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836422)

<a id="sym-836523"></a>

## FAvaPlaybackServer::OnMediaOutputStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 152 · prototype

```
void FAvaPlaybackServer::OnMediaOutputStateChanged(const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0837.md#sym-836423)

<a id="sym-836524"></a>

## FAvaPlaybackServer::OnAvaAssetSyncStatusReceived

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 153 · prototype

```
void FAvaPlaybackServer::OnAvaAssetSyncStatusReceived(const FAvaPlaybackAssetSyncStatusReceivedParams & InParams)
```

[Разбор связанной реализации](symbols-0837.md#sym-836424)

<a id="sym-836525"></a>

## FAvaPlaybackServer::OnPlaybackInstanceInvalidated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 154 · prototype

```
void FAvaPlaybackServer::OnPlaybackInstanceInvalidated(const FAvaPlaybackInstance & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836425)

<a id="sym-836526"></a>

## FAvaPlaybackServer::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 155 · prototype

```
void FAvaPlaybackServer::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836426)

<a id="sym-836527"></a>

## FAvaPlaybackServer::OnPlaybackAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 156 · prototype

```
void FAvaPlaybackServer::OnPlaybackAssetRemoved(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836427)

<a id="sym-836528"></a>

## FAvaPlaybackServer::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 157 · prototype

```
void FAvaPlaybackServer::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

[Разбор связанной реализации](symbols-0837.md#sym-836428)

<a id="sym-836529"></a>

## FAvaPlaybackServer::ApplyAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 159 · prototype

```
void FAvaPlaybackServer::ApplyAvaMediaSettings()
```

[Разбор связанной реализации](symbols-0837.md#sym-836429)

<a id="sym-836530"></a>

## FAvaPlaybackServer::FillServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 162 · function

```
void FAvaPlaybackServer::FillServerInfo(MessageType * InMessage)
```

Выполняет присваивание InMessage->ServerName из ServerName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в InMessage->ServerName значение ServerName
```

<a id="sym-836531"></a>

## FAvaPlaybackServer::SendResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 168 · function

```
void FAvaPlaybackServer::SendResponse(MessageType * InMessage,const FMessageAddress & InRecipient,EMessageFlags flags=EMessageFlags::None)
```

AST · строки 168–173

```
170 Вызывает FillServerInfo(InMessage)
171 Вызывает MessageEndpoint->Send(InMessage, MessageType::StaticStruct(), flags, nullptr, TArrayBuilder<FMessageAddress>().Add(InRecipient), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-836532"></a>

## FAvaPlaybackServer::SendResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 176 · function

```
void FAvaPlaybackServer::SendResponse(MessageType * InMessage,const TArray<FMessageAddress> & InRecipients,EMessageFlags flags=EMessageFlags::None)
```

AST · строки 176–181

```
178 Вызывает FillServerInfo(InMessage)
179 Вызывает MessageEndpoint->Send(InMessage, MessageType::StaticStruct(), flags, nullptr, InRecipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-836533"></a>

## FAvaPlaybackServer::SendUserDataUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 183 · prototype

```
void FAvaPlaybackServer::SendUserDataUpdate(const TArray<FMessageAddress> & InRecipients)
```

[Разбор связанной реализации](symbols-0837.md#sym-836430)

<a id="sym-836534"></a>

## FAvaPlaybackServer::SendChannelStatusUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 185 · prototype

```
void FAvaPlaybackServer::SendChannelStatusUpdate(const FString & InChannelName,const FAvaBroadcastOutputChannel & InChannel,const FMessageAddress & InSender,bool bInIncludeOutputData=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836431)

<a id="sym-836535"></a>

## FAvaPlaybackServer::SendAllChannelStatusUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 186 · prototype

```
void FAvaPlaybackServer::SendAllChannelStatusUpdate(const FMessageAddress & InSender,bool bInIncludeOutputData=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836432)

<a id="sym-836536"></a>

## FAvaPlaybackServer::SendLogMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 187 · prototype

```
void FAvaPlaybackServer::SendLogMessage(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-0837.md#sym-836433)

<a id="sym-836537"></a>

## FAvaPlaybackServer::ExecutePendingPlaybackCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 190 · prototype

```
void FAvaPlaybackServer::ExecutePendingPlaybackCommands(const FDateTime & InUtcNow)
```

[Разбор связанной реализации](symbols-0837.md#sym-836434)

Комментарий исходника

```
Playback Commands
```

<a id="sym-836538"></a>

## FAvaPlaybackServer::GetOrLoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 192 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackServer::GetOrLoadPlaybackInstance(const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836436)

<a id="sym-836539"></a>

## FAvaPlaybackServer::LoadPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 193 · prototype

```
void FAvaPlaybackServer::LoadPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836437)

<a id="sym-836540"></a>

## FAvaPlaybackServer::StartPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 194 · prototype

```
void FAvaPlaybackServer::StartPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836438)

<a id="sym-836541"></a>

## FAvaPlaybackServer::StopPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 195 · prototype

```
void FAvaPlaybackServer::StopPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836439)

<a id="sym-836542"></a>

## FAvaPlaybackServer::UnloadPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 196 · prototype

```
void FAvaPlaybackServer::UnloadPlayback(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836440)

<a id="sym-836543"></a>

## FAvaPlaybackServer::SetPlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 197 · prototype

```
bool FAvaPlaybackServer::SetPlaybackUserData(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InUserData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836441)

<a id="sym-836544"></a>

## FAvaPlaybackServer::SendPlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 198 · prototype

```
bool FAvaPlaybackServer::SendPlaybackUserData(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836442)

<a id="sym-836545"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 199 · prototype

```
void FAvaPlaybackServer::SendPlaybackStatus(const FMessageAddress & InReplyToAddress,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836443)

<a id="sym-836546"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 201 · prototype

```
void FAvaPlaybackServer::SendPlaybackStatus(const FMessageAddress & InSendTo,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

[Разбор связанной реализации](symbols-0837.md#sym-836444)

<a id="sym-836547"></a>

## FAvaPlaybackServer::SendPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 202 · prototype

```
void FAvaPlaybackServer::SendPlaybackStatus(const TArray<FMessageAddress> & InRecipients,const FGuid & InInstanceId,const FString & InChannelName,const FSoftObjectPath & InAssetPath,EAvaPlaybackStatus InStatus)
```

[Разбор связанной реализации](symbols-0837.md#sym-836445)

<a id="sym-836548"></a>

## FAvaPlaybackServer::SendPlaybackStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 203 · prototype

```
void FAvaPlaybackServer::SendPlaybackStatuses(const FMessageAddress & InSendTo,const FString & InChannelName,const TArray<FPlaybackInstanceReference> & InInstances,EAvaPlaybackStatus InStatus)
```

[Разбор связанной реализации](symbols-0837.md#sym-836446)

<a id="sym-836549"></a>

## FAvaPlaybackServer::SendAllPlaybackStatusesForChannelAndAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 204 · prototype

```
void FAvaPlaybackServer::SendAllPlaybackStatusesForChannelAndAssetPath(const FMessageAddress & InSendTo,const FString & InChannelName,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836447)

<a id="sym-836550"></a>

## FAvaPlaybackServer::SendPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 205 · prototype

```
void FAvaPlaybackServer::SendPlaybackAssetStatus(const FMessageAddress & InSendTo,const FSoftObjectPath & InAssetPath,EAvaPlaybackAssetStatus InStatus)
```

[Разбор связанной реализации](symbols-0837.md#sym-836448)

<a id="sym-836551"></a>

## FAvaPlaybackServer::GetUnloadedPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 207 · function

```
EAvaPlaybackStatus FAvaPlaybackServer::GetUnloadedPlaybackStatus(const FSoftObjectPath & InAssetPath)
```

Возвращает результат Manager->GetUnloadedPlaybackStatus с аргументами InAssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает Manager->GetUnloadedPlaybackStatus(InAssetPath)
```

<a id="sym-836552"></a>

## FAvaPlaybackServer::UpdateChannelOutputConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 212 · prototype

```
bool FAvaPlaybackServer::UpdateChannelOutputConfig(FAvaBroadcastOutputChannel & InChannel,const TArray<FAvaBroadcastOutputData> & InMediaOutputs,bool bInRefreshState)
```

[Разбор связанной реализации](symbols-0837.md#sym-836449)

<a id="sym-836553"></a>

## FAvaPlaybackServer::FPendingPlaybackCommand::FPendingPlaybackCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 242 · function

```
FAvaPlaybackServer::FPendingPlaybackCommand::FPendingPlaybackCommand(const FDateTime & InReceivedUtc,uint32 InReceivedFrameNumber,int32 InPriority,const FMessageAddress & InReplyTo,const FAvaPlaybackCommand & InCommand)
```

AST · строки 242–244

```
243 Инициализирует — : ReceivedUtc(InReceivedUtc), ReceivedFrameNumber(InReceivedFrameNumber), Priority(InPriority), ReplyTo(InReplyTo), Command(InCommand)
244 Пустое тело функции.
```

<a id="sym-836554"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::FReplicationOutputDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 262 · prototype

```
FAvaPlaybackServer::FReplicationOutputDevice::FReplicationOutputDevice(FAvaPlaybackServer * InServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836461)

<a id="sym-836555"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::SetVerbosityThreshold

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 266 · prototype

```
void FAvaPlaybackServer::FReplicationOutputDevice::SetVerbosityThreshold(ELogVerbosity::Type InVerbosityThreshold)
```

[Разбор связанной реализации](symbols-0837.md#sym-836463)

Комментарий исходника

```
Set the minimum verbosity that will be replicated to the client.
```

<a id="sym-836556"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 270 · prototype

```
void FAvaPlaybackServer::FReplicationOutputDevice::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

[Разбор связанной реализации](symbols-0837.md#sym-836464)

Комментарий исходника

```
~ FOutputDevice interface.
```

<a id="sym-836557"></a>

## FAvaPlaybackServer::FReplicationOutputDevice::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 271 · prototype

```
void FAvaPlaybackServer::FReplicationOutputDevice::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const FName & InCategory,double InTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836465)

<a id="sym-836558"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::~FClientBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 286 · prototype

```
FAvaPlaybackServer::FClientBroadcastSettings::~FClientBroadcastSettings()
```

Явное объявление · строки 286–286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836559"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 289 · function

```
const FLinearColor & FAvaPlaybackServer::FClientBroadcastSettings::GetChannelClearColor() const
```

Границы Ctags · строки 289–289

```
289 Возвращает Settings.ChannelClearColor
```

<a id="sym-836560"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 290 · function

```
EPixelFormat FAvaPlaybackServer::FClientBroadcastSettings::GetDefaultPixelFormat() const
```

AST · строки 290–290

```
290 Возвращает Settings.ChannelDefaultPixelFormat
```

<a id="sym-836561"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 291 · function

```
const FIntPoint & FAvaPlaybackServer::FClientBroadcastSettings::GetDefaultResolution() const
```

Границы Ctags · строки 291–291

```
291 Возвращает Settings.ChannelDefaultResolution
```

<a id="sym-836562"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 292 · function

```
bool FAvaPlaybackServer::FClientBroadcastSettings::IsDrawPlaceholderWidget() const
```

AST · строки 292–292

```
292 Возвращает Settings.bDrawPlaceholderWidget
```

<a id="sym-836563"></a>

## FAvaPlaybackServer::FClientBroadcastSettings::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 293 · function

```
const FSoftObjectPath & FAvaPlaybackServer::FClientBroadcastSettings::GetPlaceholderWidgetClass() const
```

Границы Ctags · строки 293–293

```
293 Возвращает Settings.PlaceholderWidgetClass
```

<a id="sym-836564"></a>

## FAvaPlaybackServer::FClientInfo::FClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 322 · prototype

```
FAvaPlaybackServer::FClientInfo::FClientInfo(const FMessageAddress & InClientAddress,const FString & InClientName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836459)

<a id="sym-836565"></a>

## FAvaPlaybackServer::FClientInfo::~FClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 323 · prototype

```
FAvaPlaybackServer::FClientInfo::~FClientInfo()
```

[Разбор связанной реализации](symbols-0837.md#sym-836460)

<a id="sym-836566"></a>

## FAvaPlaybackServer::FClientInfo::AddTimeout

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 329 · function

```
void FAvaPlaybackServer::FClientInfo::AddTimeout(const FDateTime & InNewTimeout)
```

AST · строки 329–335

```
331 Если (!PingTimeout || InNewTimeout < PingTimeout.GetValue())
333   Записывает в PingTimeout значение InNewTimeout
```

<a id="sym-836567"></a>

## FAvaPlaybackServer::FClientInfo::HasTimedOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 340 · function

```
bool FAvaPlaybackServer::FClientInfo::HasTimedOut(const FDateTime & InNow) const
```

AST · строки 340–343

```
342 Возвращает PingTimeout && InNow > PingTimeout.GetValue()
```

<a id="sym-836568"></a>

## FAvaPlaybackServer::FClientInfo::ResetPingTimeout

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 349 · function

```
void FAvaPlaybackServer::FClientInfo::ResetPingTimeout()
```

Передаёт управление PingTimeout.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает PingTimeout.Reset()
```

<a id="sym-836569"></a>

## FAvaPlaybackServer::GetOrCreateClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 356 · prototype

```
FClientInfo & FAvaPlaybackServer::GetOrCreateClientInfo(const FString & InClientName,const FMessageAddress & InClientAddress)
```

[Разбор связанной реализации](symbols-0837.md#sym-836450)

<a id="sym-836570"></a>

## FAvaPlaybackServer::GetClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 357 · prototype

```
FClientInfo * FAvaPlaybackServer::GetClientInfo(const FMessageAddress & InClientAddress) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836451)

<a id="sym-836571"></a>

## FAvaPlaybackServer::GetClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 358 · function

```
FClientInfo * FAvaPlaybackServer::GetClientInfo(const FString & InClientName) const
```

AST · строки 358–362

```
360 Объявляет — const TSharedPtr<FClientInfo>* ClientInfoPtr = Clients.Find(InClientName);
361 Возвращает ClientInfoPtr ? ClientInfoPtr->Get() : nullptr
```

<a id="sym-836572"></a>

## FAvaPlaybackServer::GetClientNameSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 363 · prototype

```
const FString & FAvaPlaybackServer::GetClientNameSafe(const FMessageAddress & InClientAddress) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836452)

<a id="sym-836573"></a>

## FAvaPlaybackServer::GetClientAddressSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 364 · prototype

```
const FMessageAddress & FAvaPlaybackServer::GetClientAddressSafe(const FString & InClientName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836453)

<a id="sym-836574"></a>

## FAvaPlaybackServer::GetAllClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 365 · prototype

```
TArray<FMessageAddress> FAvaPlaybackServer::GetAllClientAddresses(bool bInExcludeClientOnLocalProcess=false) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836454)

<a id="sym-836575"></a>

## FAvaPlaybackServer::RemoveDeadClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 366 · prototype

```
void FAvaPlaybackServer::RemoveDeadClients(const FDateTime & InCurrentTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836455)

<a id="sym-836576"></a>

## FAvaPlaybackServer::OnClientAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 367 · prototype

```
void FAvaPlaybackServer::OnClientAdded(const FClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0837.md#sym-836456)

<a id="sym-836577"></a>

## FAvaPlaybackServer::OnClientRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 368 · prototype

```
void FAvaPlaybackServer::OnClientRemoved(const FClientInfo & InRemovedClient)
```

[Разбор связанной реализации](symbols-0837.md#sym-836457)

<a id="sym-836578"></a>

## FAvaPlaybackServer::IsLocalClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 370 · prototype

```
bool FAvaPlaybackServer::IsLocalClient(const FClientInfo & ClientInfo) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836458)

Комментарий исходника

```
A local client will run from the same computer and project folder as the current server.
```

<a id="sym-836579"></a>

## FAvaPlaybackServer::IsLocalClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 371 · function

```
bool FAvaPlaybackServer::IsLocalClient(const FMessageAddress & InClientAddress) const
```

AST · строки 371–375

```
373 Объявляет — const FClientInfo* ClientInfo = GetClientInfo(InClientAddress);
374 Возвращает ClientInfo && IsLocalClient(*ClientInfo)
```

<a id="sym-836580"></a>

## FAvaPlaybackServer::IsClientOnLocalProcess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServer.h, строка 376 · function

```
bool FAvaPlaybackServer::IsClientOnLocalProcess(const FClientInfo & ClientInfo) const
```

AST · строки 376–379

```
378 Возвращает ClientInfo.ComputerName == ComputerName && ClientInfo.ProcessId == ProcessId
```

<a id="sym-836581"></a>

## UE::AvaPlaybackServerProcess::Private::GetLocalServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 13 · function

```
FString UE::AvaPlaybackServerProcess::Private::GetLocalServerName()
```

AST · строки 13–16

```
15 Возвращает UAvaMediaSettings::Get().LocalPlaybackServerSettings.ServerName
```

<a id="sym-836582"></a>

## UE::AvaPlaybackServerProcess::Private::GetPlaybackServerLogReplicationVerbosityString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 18 · function

```
const TCHAR * UE::AvaPlaybackServerProcess::Private::GetPlaybackServerLogReplicationVerbosityString()
```

AST · строки 18–22

```
20 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
21 Возвращает ToString(UAvaMediaSettings::ToLogVerbosity(Settings.PlaybackServerLogReplicationVerbosity))
```

<a id="sym-836583"></a>

## FAvaPlaybackServerProcess::FAvaPlaybackServerProcess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 25 · function

```
FAvaPlaybackServerProcess::FAvaPlaybackServerProcess(FProcHandle && InProcessHandle)
```

AST · строки 25–27

```
26 Инициализирует — : ProcessHandle(MoveTemp(InProcessHandle))
27 Пустое тело функции.
```

<a id="sym-836584"></a>

## FAvaPlaybackServerProcess::IsLaunched

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 29 · function

```
bool FAvaPlaybackServerProcess::IsLaunched()
```

AST · строки 29–32

```
31 Возвращает ProcessHandle.IsValid() && FPlatformProcess::IsProcRunning(ProcessHandle)
```

<a id="sym-836585"></a>

## FAvaPlaybackServerProcess::Launch

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 34 · function

```
bool FAvaPlaybackServerProcess::Launch()
```

AST · строки 34–76

```
36 Если (IsLaunched())
38   Вызывает UE_LOGF(LogAvaMedia, Warning, "Local playback server is already running.")
39   Возвращает true
42 Объявляет — using namespace UE::AvaPlaybackServerProcess::Private;
44 Объявляет — FString GameNameOrProjectFile;
45 Если (FPaths::IsProjectFilePathSet())
47   Записывает в GameNameOrProjectFile значение FString::Printf(TEXT("\"%s\""), *FPaths::GetProjectFilePath())
49 Иначе
51   Записывает в GameNameOrProjectFile значение FApp::GetProjectName()
55 Объявляет — const FString CommandLine = FString::Printf(TEXT("%s %s") , *GameNameOrProjectFile , *UAvaMediaSettings::Get().GenerateLocalPlaybackServerCommandLine());
59 Объявляет — const FString ExecutablePath = FPlatformProcess::ExecutablePath();
61 Объявляет — uint32 ProcessID = 0;
62 Объявляет — constexpr bool bLaunchDetached = true;
63 Объявляет — constexpr bool bLaunchMinimized = false;
64 Объявляет — constexpr bool bLaunchWindowHidden = false;
65 Объявляет — constexpr uint32 PriorityModifier = 0;
67 Вызывает UE_LOGF(LogAvaMedia, Log, "Launching a playback server in game mode in a new process with the following command line:")
68 Вызывает UE_LOGF(LogAvaMedia, Log, "%ls %ls", *ExecutablePath, *CommandLine)
70 Записывает в ProcessHandle значение FPlatformProcess::CreateProc( *ExecutablePath, *CommandLine, bLaunchDetached, bLaunchMinimized, bLaunchWindowHidden, &ProcessID, PriorityModifier, nullptr, nullptr, nullptr)
75 Возвращает ProcessHandle.IsValid()
```

<a id="sym-836586"></a>

## FAvaPlaybackServerProcess::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 78 · function

```
void FAvaPlaybackServerProcess::Stop()
```

Передаёт управление FPlatformProcess::TerminateProc с аргументами ProcessHandle. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
```

<a id="sym-836587"></a>

## FAvaPlaybackServerProcess::Find

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 83 · function

```
TSharedPtr<FAvaPlaybackServerProcess> FAvaPlaybackServerProcess::Find(const FAvaPlaybackClient & InPlaybackClient)
```

AST · строки 83–135

```
85 Объявляет — using namespace UE::AvaPlaybackServerProcess::Private;
91 Объявляет — const FString ProjectContentPath = InPlaybackClient.GetProjectContentPath();
92 Объявляет — const uint32 ClientProcessId = FPlatformProcess::GetCurrentProcessId();
93 Объявляет — const FString LocalServerName = GetLocalServerName();
96 Если (InPlaybackClient.GetServerProjectContentPath(LocalServerName) == ProjectContentPath)
98   Объявляет — const uint32 ServerProcessId = InPlaybackClient.GetServerProcessId(LocalServerName);
99   Если (ServerProcessId != 0 && ClientProcessId != ServerProcessId)
101     Объявляет — FProcHandle ProcessHandle = FPlatformProcess::OpenProcess(ServerProcessId);
102     Если (ProcessHandle.IsValid())
104       Возвращает MakeShared<FAvaPlaybackServerProcess>(MoveTemp(ProcessHandle))
108     Вызывает UE_LOGF(LogAvaMedia, Warning, "Found Connected Server \"%ls\" but it is not a local process.", *LocalServerName)
109     Вызывает UE_LOGF(LogAvaMedia, Warning, "This indicates a name collision between the servers. The local server should be renamed.")
117 Объявляет — TArray<FString> ServerNames = InPlaybackClient.GetServerNames();
118 Перебор — for (const FString& ServerName : ServerNames)
120   Если (InPlaybackClient.GetServerProjectContentPath(ServerName) == ProjectContentPath)
122     Объявляет — const uint32 ServerProcessId = InPlaybackClient.GetServerProcessId(ServerName);
123     Если (ClientProcessId != ServerProcessId)
125       Объявляет — FProcHandle ProcessHandle = FPlatformProcess::OpenProcess(ServerProcessId);
126       Если (ProcessHandle.IsValid())
128         Возвращает MakeShared<FAvaPlaybackServerProcess>(MoveTemp(ProcessHandle))
134 Возвращает nullptr
```

<a id="sym-836588"></a>

## FAvaPlaybackServerProcess::FindOrCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.cpp, строка 137 · function

```
TSharedPtr<FAvaPlaybackServerProcess> FAvaPlaybackServerProcess::FindOrCreate(const FAvaPlaybackClient & InPlaybackClient)
```

AST · строки 137–145

```
139 Объявляет — TSharedPtr<FAvaPlaybackServerProcess> ServerProcess = Find(InPlaybackClient);
140 Если (!ServerProcess.IsValid())
142   Записывает в ServerProcess значение MakeShared<FAvaPlaybackServerProcess>()
144 Возвращает ServerProcess
```

<a id="sym-836589"></a>

## FAvaPlaybackServerProcess::FAvaPlaybackServerProcess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 16 · prototype

```
FAvaPlaybackServerProcess::FAvaPlaybackServerProcess()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836590"></a>

## FAvaPlaybackServerProcess::FAvaPlaybackServerProcess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 22 · prototype

```
FAvaPlaybackServerProcess::FAvaPlaybackServerProcess(FProcHandle && InProcessHandle)
```

[Разбор связанной реализации](symbols-0837.md#sym-836583)

Комментарий исходника

```
@brief Construct from an already running process handle.
@param InProcessHandle Existing process handle.
```

<a id="sym-836591"></a>

## FAvaPlaybackServerProcess::IsLaunched

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 24 · prototype

```
bool FAvaPlaybackServerProcess::IsLaunched()
```

[Разбор связанной реализации](symbols-0837.md#sym-836584)

<a id="sym-836592"></a>

## FAvaPlaybackServerProcess::Launch

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 25 · prototype

```
bool FAvaPlaybackServerProcess::Launch()
```

[Разбор связанной реализации](symbols-0837.md#sym-836585)

<a id="sym-836593"></a>

## FAvaPlaybackServerProcess::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 26 · prototype

```
void FAvaPlaybackServerProcess::Stop()
```

[Разбор связанной реализации](symbols-0837.md#sym-836586)

<a id="sym-836594"></a>

## FAvaPlaybackServerProcess::Find

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 33 · prototype

```
TSharedPtr<FAvaPlaybackServerProcess> FAvaPlaybackServerProcess::Find(const FAvaPlaybackClient & InPlaybackClient)
```

[Разбор связанной реализации](symbols-0837.md#sym-836587)

Комментарий исходника

```
@brief Returns a playback server process object wrapping the process handle of an existing server process.
@param InPlaybackClient Playback client instance to use for finding the server.
@return A new object wrapping the process handle of the existing server process. It will return null if no existing server is found.
```

<a id="sym-836595"></a>

## FAvaPlaybackServerProcess::FindOrCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackServerProcess.h, строка 44 · prototype

```
TSharedPtr<FAvaPlaybackServerProcess> FAvaPlaybackServerProcess::FindOrCreate(const FAvaPlaybackClient & InPlaybackClient)
```

[Разбор связанной реализации](symbols-0837.md#sym-836588)

Комментарий исходника

```
@brief Returns a playback server process object that wraps the process handle of either the existing server process or a newly created one.

The playback server may be running in a separate process already. If so, it will be detected by the playback client.
The playback client will also know it's process id so a handle to the process can be opened.

@param InPlaybackClient Playback client instance to use for finding the server.
@return A new object wrapping the process handle of the server process.
```

<a id="sym-836596"></a>

## FAvaPlaybackSyncManager::FAvaPlaybackSyncManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 14 · function

```
FAvaPlaybackSyncManager::FAvaPlaybackSyncManager(const FString & InRemoteName)
```

AST · строки 14–21

```
15 Инициализирует — : RemoteName(InRemoteName)
17 Если (bEnabled)
19   Вызывает RegisterEventHandlers()
```

<a id="sym-836597"></a>

## FAvaPlaybackSyncManager::~FAvaPlaybackSyncManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 23 · function

```
FAvaPlaybackSyncManager::~FAvaPlaybackSyncManager()
```

Передаёт управление UnregisterEventHandlers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает UnregisterEventHandlers()
```

<a id="sym-836598"></a>

## FAvaPlaybackSyncManager::SetEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 28 · function

```
void FAvaPlaybackSyncManager::SetEnable(bool bInEnabled)
```

AST · строки 28–49

```
30 Если (bInEnabled == bEnabled)
32   Завершает вызов без значения
35 Записывает в bEnabled значение bInEnabled
37 Если (bEnabled)
39   Вызывает RegisterEventHandlers()
41 Иначе
43   Вызывает UnregisterEventHandlers()
44   Вызывает PackageStatuses.Reset()
45   Вызывает CompareRequests.Reset()
47 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Server's Media Sync Manager is %ls.", bEnabled ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-836599"></a>

## FAvaPlaybackSyncManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 51 · function

```
void FAvaPlaybackSyncManager::Tick()
```

AST · строки 51–62

```
53 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
54 Цикл — for (TMap<FName, FDateTime>::TIterator PendingRequestIterator(CompareRequests); PendingRequestIterator; ++PendingRequestIterator)
56   Если (CurrentTime > PendingRequestIterator.Value())
58     Вызывает HandleExpiredRequest(PendingRequestIterator.Key())
59     Вызывает PendingRequestIterator.RemoveCurrent()
```

<a id="sym-836600"></a>

## FAvaPlaybackSyncManager::GetAssetSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 64 · function

```
TOptional<bool> FAvaPlaybackSyncManager::GetAssetSyncStatus(const FSoftObjectPath & InAssetPath,bool bInForceRefresh)
```

AST · строки 64–84

```
67 Если (!bEnabled || !IAvaMediaModule::Get().GetAvaMediaSyncProvider())
70   Возвращает TOptional<bool>(false)
73 Если (bInForceRefresh)
75   Вызывает PackageStatuses.Remove(InAssetPath.GetLongPackageFName())
77 Иначе
77   Если (const bool *bNeedSynchronization = PackageStatuses.Find(InAssetPath.GetLongPackageFName()))
79     Возвращает TOptional<bool>(*bNeedSynchronization)
82 Вызывает RequestPackageSyncStatus(InAssetPath.GetLongPackageFName())
83 Возвращает TOptional<bool>()
```

<a id="sym-836601"></a>

## FAvaPlaybackSyncManager::EnumerateAllTrackedPackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 86 · function

```
void FAvaPlaybackSyncManager::EnumerateAllTrackedPackages(TFunctionRef<void (const FName &,bool)> InFunction) const
```

AST · строки 86–92

```
88 Перебор — for (const TPair<FName, bool>& PackageStatusEntry : PackageStatuses)
90   Вызывает InFunction(PackageStatusEntry.Key, PackageStatusEntry.Value)
```

<a id="sym-836602"></a>

## FAvaPlaybackSyncManager::GetPendingRequests

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 94 · function

```
TArray<FName> FAvaPlaybackSyncManager::GetPendingRequests() const
```

AST · строки 94–103

```
96 Объявляет — TArray<FName> Requests;
97 Вызывает Requests.Reserve(CompareRequests.Num())
98 Перебор — for (const TPair<FName, FDateTime>& Entry : CompareRequests)
100   Вызывает Requests.Add(Entry.Key)
102 Возвращает Requests
```

<a id="sym-836603"></a>

## FAvaPlaybackSyncManager::RegisterEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 105 · function

```
void FAvaPlaybackSyncManager::RegisterEventHandlers()
```

AST · строки 105–113

```
107 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FAvaPlaybackSyncManager::HandlePackageSaved)
108 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().AddRaw(this, &FAvaPlaybackSyncManager::HandleAvaSyncPackageModified)
109 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
111   Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FAvaPlaybackSyncManager::HandleAssetRemoved)
```

<a id="sym-836604"></a>

## FAvaPlaybackSyncManager::UnregisterEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 115 · function

```
void FAvaPlaybackSyncManager::UnregisterEventHandlers()
```

AST · строки 115–123

```
117 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
118 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().RemoveAll(this)
119 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
121   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
```

<a id="sym-836605"></a>

## FAvaPlaybackSyncManager::RequestPackageSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 125 · function

```
void FAvaPlaybackSyncManager::RequestPackageSyncStatus(const FName & InPackageName)
```

AST · строки 125–171

```
128 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
129 Объявляет — const FDateTime* PendingRequest = CompareRequests.Find(InPackageName);
130 Если (PendingRequest && CurrentTime < *PendingRequest)
132   Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "Sync Compare of package \"%ls\" with remote \"%ls\" is already pending.", *InPackageName.ToString(), *RemoteName)
135   Завершает вызов без значения
138 Если (PendingRequest)
140   Вызывает HandleExpiredRequest(InPackageName)
141   Вызывает CompareRequests.Remove(InPackageName)
142   Завершает вызов без значения
145 Объявляет — IAvaMediaSyncProvider* AvaMediaSyncProvider = IAvaMediaModule::Get().GetAvaMediaSyncProvider();
146 Если (!AvaMediaSyncProvider)
148   Завершает вызов без значения
151 Объявляет — const FDateTime ExpirationTime = CurrentTime + FTimespan::FromSeconds(UAvaMediaSettings::Get().ServerPendingStatusRequestTimeout);
152 Вызывает CompareRequests.Add(InPackageName, ExpirationTime)
154 Объявляет — TWeakPtr<FAvaPlaybackSyncManager> LocalWeakThis = SharedThis(this);
155 Вызывает AvaMediaSyncProvider->CompareWithRemote(RemoteName,{InPackageName}, FOnAvaMediaSyncCompareResponse::CreateLambda([LocalWeakThis, InPackageName](const TSharedPtr<FAvaMediaSyncCompareResponse>& Response) { if (const TSharedPtr<FAvaPlaybackSyncManager> LocalThis = LocalWeakThis.Pin()) { LocalThis->CompareRequests.Remove(InPackageName); if (Response->IsValid()) { LocalThis->HandleSyncStatusReceived(InPackageName, Response->bNeedsSynchronization); } else { LocalThis->HandleFailedRequest(InPackageName, Response->HasError() ? Response->ToString() : FString(TEXT("Unknown error"))); } } }))
```

<a id="sym-836606"></a>

## FAvaPlaybackSyncManager::RequestPackageSyncStatus::__anon34e96f5f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 157 · function

```
FAvaPlaybackSyncManager::RequestPackageSyncStatus::__anon34e96f5f0102(const TSharedPtr<FAvaMediaSyncCompareResponse>& Response)
```

Лямбда AST · строки 157–170

```
156 Захват лямбды — [LocalWeakThis, InPackageName]
158 Если (const TSharedPtr<FAvaPlaybackSyncManager> LocalThis = LocalWeakThis.Pin())
160   Вызывает LocalThis->CompareRequests.Remove(InPackageName)
161   Если (Response->IsValid())
163     Вызывает LocalThis->HandleSyncStatusReceived(InPackageName, Response->bNeedsSynchronization)
165   Иначе
167     Вызывает LocalThis->HandleFailedRequest(InPackageName, Response->HasError() ? Response->ToString() : FString(TEXT("Unknown error")))
```

<a id="sym-836607"></a>

## FAvaPlaybackSyncManager::HandleExpiredRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 173 · function

```
void FAvaPlaybackSyncManager::HandleExpiredRequest(const FName & InPackageName)
```

AST · строки 173–184

```
178 Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "Sync Compare of package \"%ls\" with remote \"%ls\" timed out. Asset will be considered up to date until sync layer can resume operation.", *InPackageName.ToString(), *RemoteName)
183 Вызывает HandleSyncStatusReceived(InPackageName, false)
```

<a id="sym-836608"></a>

## FAvaPlaybackSyncManager::HandleFailedRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 186 · function

```
void FAvaPlaybackSyncManager::HandleFailedRequest(const FName & InPackageName,const FString & InErrorMessage)
```

AST · строки 186–197

```
191 Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "Sync Compare of package \"%ls\" with remote \"%ls\" failed: %ls. Asset will be considered up to date until sync layer can resume operation.", *InPackageName.ToString(), *RemoteName, *InErrorMessage)
196 Вызывает HandleSyncStatusReceived(InPackageName, false)
```

<a id="sym-836609"></a>

## FAvaPlaybackSyncManager::HandleSyncStatusReceived

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 199 · function

```
void FAvaPlaybackSyncManager::HandleSyncStatusReceived(const FName & InPackageName,bool bInNeedsSynchronization)
```

AST · строки 199–228

```
201 Вызывает PackageStatuses.Add(InPackageName, bInNeedsSynchronization)
204 Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
206   Объявляет — IAssetRegistry::FLoadPackageRegistryData RegistryData;
207   Если (AssetRegistry->GetAssetsByPackageName(InPackageName, RegistryData.Data))
210     Если (RegistryData.Data.Num() == 0)
212       Объявляет — FString PackageFilename;
213       Если (FPackageName::DoesPackageExist(InPackageName.ToString(), &PackageFilename))
215         Вызывает AssetRegistry->LoadPackageRegistryData(PackageFilename, RegistryData)
219     Перебор — for (const FAssetData& Asset : RegistryData.Data)
221       Если (FAvaPlaybackManager::IsPlaybackAsset(Asset))
223         Вызывает OnAvaAssetSyncStatusReceived.Broadcast({RemoteName, Asset.GetSoftObjectPath(), bInNeedsSynchronization})
```

<a id="sym-836610"></a>

## FAvaPlaybackSyncManager::HandleAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 230 · function

```
void FAvaPlaybackSyncManager::HandleAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

AST · строки 230–242

```
232 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
235   Вызывает AssetRegistry->WaitForPackage(InPackageName.ToString())
241 Вызывает HandleSyncStatusReceived(InPackageName, false)
```

<a id="sym-836611"></a>

## FAvaPlaybackSyncManager::HandlePackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 244 · function

```
void FAvaPlaybackSyncManager::HandlePackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 244–254

```
246 Объявляет — const FName PackageName = InPackage->GetFName();
247 Если (PackageStatuses.Contains(PackageName))
249   Вызывает PackageStatuses.Remove(PackageName)
252   Вызывает RequestPackageSyncStatus(PackageName)
```

<a id="sym-836612"></a>

## FAvaPlaybackSyncManager::HandleAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.cpp, строка 256 · function

```
void FAvaPlaybackSyncManager::HandleAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 256–272

```
258 Если (PackageStatuses.Contains(InAssetData.PackageName))
261   Вызывает PackageStatuses.Remove(InAssetData.PackageName)
264   Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
266     Если (AssetRegistry->HasAssets(InAssetData.PackageName))
268       Вызывает RequestPackageSyncStatus(InAssetData.PackageName)
```

<a id="sym-836613"></a>

## FAvaPlaybackSyncManager::FAvaPlaybackSyncManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 27 · prototype

```
FAvaPlaybackSyncManager::FAvaPlaybackSyncManager(const FString & InRemoteName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836596)

<a id="sym-836614"></a>

## FAvaPlaybackSyncManager::~FAvaPlaybackSyncManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 28 · prototype

```
FAvaPlaybackSyncManager::~FAvaPlaybackSyncManager()
```

[Разбор связанной реализации](symbols-0837.md#sym-836597)

<a id="sym-836615"></a>

## FAvaPlaybackSyncManager::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 30 · function

```
bool FAvaPlaybackSyncManager::IsEnabled() const
```

AST · строки 30–30

```
30 Возвращает bEnabled
```

<a id="sym-836616"></a>

## FAvaPlaybackSyncManager::SetEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 31 · prototype

```
void FAvaPlaybackSyncManager::SetEnable(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0837.md#sym-836598)

<a id="sym-836617"></a>

## FAvaPlaybackSyncManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 33 · prototype

```
void FAvaPlaybackSyncManager::Tick()
```

[Разбор связанной реализации](symbols-0837.md#sym-836599)

<a id="sym-836618"></a>

## FAvaPlaybackSyncManager::GetAssetSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 43 · prototype

```
TOptional<bool> FAvaPlaybackSyncManager::GetAssetSyncStatus(const FSoftObjectPath & InAssetPath,bool bInForceRefresh)
```

[Разбор связанной реализации](symbols-0837.md#sym-836600)

Комментарий исходника

```
Returns the last cached asset sync status for the given asset if available.
The sync status can be true (i.e. need sync) or false (i.e. up to date).
If it is not available, a sync compare request is made with the specified
remote and the result is posted through OnAvaAssetSyncStatusReceived event
when it is received.
If bInForceRefresh is true, a request will be made even if the status was already cached.
```

<a id="sym-836619"></a>

## FAvaPlaybackSyncManager::EnumerateAllTrackedPackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 48 · prototype

```
void FAvaPlaybackSyncManager::EnumerateAllTrackedPackages(TFunctionRef<void (const FName &,bool)> InFunction) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836601)

Комментарий исходника

```
Enumerate all tracked packages in the manager.
```

<a id="sym-836620"></a>

## FAvaPlaybackSyncManager::GetPendingRequests

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 50 · prototype

```
TArray<FName> FAvaPlaybackSyncManager::GetPendingRequests() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836602)

<a id="sym-836621"></a>

## FAvaPlaybackSyncManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 55 · prototype

```
FAvaPlaybackSyncManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAvaAssetSyncStatusReceived,const FAvaPlaybackAssetSyncStatusReceivedParams &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaAssetSyncStatusReceived,const FAvaPlaybackAssetSyncStatusReceivedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-836622"></a>

## FAvaPlaybackSyncManager::RegisterEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 59 · prototype

```
void FAvaPlaybackSyncManager::RegisterEventHandlers()
```

[Разбор связанной реализации](symbols-0837.md#sym-836603)

<a id="sym-836623"></a>

## FAvaPlaybackSyncManager::UnregisterEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 60 · prototype

```
void FAvaPlaybackSyncManager::UnregisterEventHandlers()
```

[Разбор связанной реализации](symbols-0837.md#sym-836604)

<a id="sym-836624"></a>

## FAvaPlaybackSyncManager::RequestPackageSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 62 · prototype

```
void FAvaPlaybackSyncManager::RequestPackageSyncStatus(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836605)

<a id="sym-836625"></a>

## FAvaPlaybackSyncManager::HandleExpiredRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 63 · prototype

```
void FAvaPlaybackSyncManager::HandleExpiredRequest(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836607)

<a id="sym-836626"></a>

## FAvaPlaybackSyncManager::HandleFailedRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 64 · prototype

```
void FAvaPlaybackSyncManager::HandleFailedRequest(const FName & InPackageName,const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-0837.md#sym-836608)

<a id="sym-836627"></a>

## FAvaPlaybackSyncManager::HandleSyncStatusReceived

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 65 · prototype

```
void FAvaPlaybackSyncManager::HandleSyncStatusReceived(const FName & InPackageName,bool bInNeedsSynchronization)
```

[Разбор связанной реализации](symbols-0837.md#sym-836609)

<a id="sym-836628"></a>

## FAvaPlaybackSyncManager::HandleAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 68 · prototype

```
void FAvaPlaybackSyncManager::HandleAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836610)

Комментарий исходника

```
Event handlers
```

<a id="sym-836629"></a>

## FAvaPlaybackSyncManager::HandlePackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 69 · prototype

```
void FAvaPlaybackSyncManager::HandlePackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836611)

<a id="sym-836630"></a>

## FAvaPlaybackSyncManager::HandleAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackSyncManager.h, строка 70 · prototype

```
void FAvaPlaybackSyncManager::HandleAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836612)

<a id="sym-836631"></a>

## FAvaPlaybackUtils::FlushPackageLoading

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 50 · function

```
void FAvaPlaybackUtils::FlushPackageLoading(UPackage * InPackage,bool bInResetLoaders)
```

AST · строки 50–72

```
52 Если (!InPackage->IsFullyLoaded())
54   Вызывает FlushAsyncLoading()
55   Вызывает InPackage->FullyLoad()
58 Если (bInResetLoaders || UE::AvaPlayback::Utils::Private::CVarForceResetLoadersInPackageFlush.GetValueOnGameThread())
60   Вызывает ResetLoaders(InPackage)
62 Иначе
62   Если (FLinkerLoad* LinkerLoad = FLinkerLoad::FindExistingLinkerForPackage(InPackage))
64     Если (!LinkerLoad->IsDestroyingLoader())
69       Вызывает LinkerLoad->DetachLoader()
```

<a id="sym-836632"></a>

## FAvaPlaybackUtils::IsPackageDeleted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 74 · function

```
bool FAvaPlaybackUtils::IsPackageDeleted(const UPackage * InExistingPackage)
```

AST · строки 74–85

```
76 Если (!InExistingPackage)
78   Возвращает false
81 Объявляет — const FString PackageExtension = InExistingPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
82 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InExistingPackage->GetName(), PackageExtension);
84 Возвращает !FPaths::FileExists(PackageFilename)
```

<a id="sym-836633"></a>

## UE::AvaPlaybackUtils::Private::CollectObjectToPurge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 90 · function

```
void UE::AvaPlaybackUtils::Private::CollectObjectToPurge(UObject * InObject,TArray<UObject * > & OutObjectsToPurge)
```

AST · строки 90–98

```
92 Если (InObject->IsAsset() && GIsEditor)
94   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(InObject)
95   Вызывает GEditor->GetSelectedObjects()->Deselect(InObject)
97 Вызывает OutObjectsToPurge.Add(InObject)
```

<a id="sym-836634"></a>

## FAvaPlaybackUtils::PurgePackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 109 · function

```
void FAvaPlaybackUtils::PurgePackages(const TArray<UPackage * > & InExistingPackages)
```

AST · строки 109–152

```
111 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — using namespace UE::AvaPlaybackUtils::Private;
114   Объявляет — TArray<UObject*> ObjectsToPurge;
116   Перебор — for (UPackage* ExistingPackage : InExistingPackages)
118     Если (!IsValid(ExistingPackage))
120       Переходит к следующей итерации — continue;
124     Вызывает ExistingPackage->SetDirtyFlag(false)
126     Вызывает CollectObjectToPurge(ExistingPackage, ObjectsToPurge)
127     Вызывает ForEachObjectWithPackage(ExistingPackage, [&ObjectsToPurge](UObject* InObject) { CollectObjectToPurge(InObject, ObjectsToPurge); return true; })
135   Вызывает FEditorDelegates::OnAssetsPreDelete.Broadcast(ObjectsToPurge)
138   Перебор — for (UObject* Object : ObjectsToPurge)
140     Если (Object->IsRooted())
142       Вызывает Object->RemoveFromRoot()
144     Вызывает Object->ClearFlags(RF_Public | RF_Standalone)
147   Если (ObjectsToPurge.Num() > 0)
149     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-836635"></a>

## FAvaPlaybackUtils::PurgePackages::__anone4455a380102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 128 · function

```
FAvaPlaybackUtils::PurgePackages::__anone4455a380102(UObject* InObject)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [&ObjectsToPurge]
129 Вызывает CollectObjectToPurge(InObject, ObjectsToPurge)
130 Возвращает true
```

<a id="sym-836636"></a>

## FAvaPlaybackUtils::ReloadPackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 155 · function

```
bool FAvaPlaybackUtils::ReloadPackages(const TArray<UPackage * > & InExistingPackages)
```

AST · строки 155–192

```
157 Вызывает FlushAsyncLoading()
159 Объявляет — bool bRunGC = false;
160 Перебор — for (UPackage* Package : InExistingPackages)
162   Если (FLinkerLoad::RemoveKnownMissingPackage(Package->GetFName()))
164     Вызывает UE_LOGF(LogAvaMedia, Verbose, "Package \"%ls\" was removed from known missing.", *Package->GetName())
165     Записывает в bRunGC значение true
167   Если (Package->HasAnyPackageFlags(PKG_NewlyCreated))
169     Вызывает UE_LOGF(LogAvaMedia, Verbose, "Clearing Newly Created flag on Package \"%ls\".", *Package->GetName())
170     Вызывает Package->ClearPackageFlags(PKG_NewlyCreated)
173 Если (bRunGC)
175   Вызывает UE_LOGF(LogAvaMedia, Log, "Some packages where removed from known missing, garbage collecting ...")
176   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
179 Вызывает FlushRenderingCommands()
181 Объявляет — FText ErrorMessage;
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает UPackageTools::ReloadPackages(InExistingPackages, ErrorMessage, UPackageTools::EReloadPackagesInteractionMode::AssumePositive)
186 Если (!ErrorMessage.IsEmpty())
188   Вызывает UE_LOGF(LogAvaMedia, Error, "%ls", *ErrorMessage.ToString())
189   Возвращает false
191 Возвращает true
```

<a id="sym-836637"></a>

## FAvaPlaybackUtils::IsMapAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 194 · function

```
bool FAvaPlaybackUtils::IsMapAsset(const FString & InPackageName)
```

AST · строки 194–221

```
196 Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
198   Объявляет — IAssetRegistry::FLoadPackageRegistryData RegistryData;
199   Если (AssetRegistry->GetAssetsByPackageName(FName(*InPackageName), RegistryData.Data))
202     Если (RegistryData.Data.Num() == 0)
204       Объявляет — FString PackageFilename;
205       Если (FPackageName::DoesPackageExist(InPackageName, &PackageFilename))
207         Вызывает AssetRegistry->LoadPackageRegistryData(PackageFilename, RegistryData)
211     Перебор — for (const FAssetData& AssetData : RegistryData.Data)
213       Если (AssetData.IsValid() && AssetData.HasAnyPackageFlags(PKG_ContainsMap))
215         Возвращает true
220 Возвращает false
```

<a id="sym-836638"></a>

## FAvaPlaybackUtils::IsPlayableAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 223 · function

```
bool FAvaPlaybackUtils::IsPlayableAsset(const FAssetData & InAssetData)
```

AST · строки 223–240

```
225 Объявляет — const EMotionDesignAssetType AssetType = FAvaSoftAssetPath::GetAssetTypeFromClass(InAssetData.GetClass(), true);
226 Если (AssetType == EMotionDesignAssetType::Unknown)
228   Возвращает false
231 Если (AssetType == EMotionDesignAssetType::World)
233   Объявляет — const FAssetTagValueRef SceneTag = InAssetData.TagsAndValues.FindTag(UE::Ava::AssetTags::MotionDesignScene);
234   Если (!SceneTag.IsSet() || !SceneTag.Equals(UE::Ava::AssetTags::Values::Enabled))
236     Возвращает false
239 Возвращает true
```

<a id="sym-836639"></a>

## UE::AvaPlayback::Utils::GetBriefFrameInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 245 · function

```
FString UE::AvaPlayback::Utils::GetBriefFrameInfo()
```

AST · строки 245–248

```
247 Возвращает FString::Printf(TEXT("[%d]"), GFrameNumber)
```

<a id="sym-836640"></a>

## UE::AvaPlayback::Utils::StreamRenderAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 250 · function

```
UStreamableRenderAsset * UE::AvaPlayback::Utils::StreamRenderAsset(UObject * InObject)
```

AST · строки 250–262

```
252 Объявляет — UStreamableRenderAsset* const StreamableAsset = Cast<UStreamableRenderAsset>(InObject);
254 Если (StreamableAsset && StreamableAsset->IsStreamable())
256   Объявляет — constexpr bool bHighPriority = false;
257   Вызывает StreamableAsset->StreamIn(FStreamableRenderResourceState::MAX_LOD_COUNT, bHighPriority)
258   Возвращает StreamableAsset
261 Возвращает nullptr
```

<a id="sym-836641"></a>

## UE::AvaPlayback::Utils::CacheObjectMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 264 · function

```
bool UE::AvaPlayback::Utils::CacheObjectMaterials(UObject * InObject,FName InShaderProfile)
```

AST · строки 264–267

```
266 Возвращает UE::Ava::FMaterialCacheHelper::Get().RequestCacheMaterials(InObject, InShaderProfile)
```

<a id="sym-836642"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::ProcessLoadedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 269 · function

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::ProcessLoadedObject(UObject * InObject,FName InShaderProfile)
```

AST · строки 269–286

```
271 Если (Private::CVarRuntimePrestreamRCReferencedAssets.GetValueOnGameThread())
273   Если (UStreamableRenderAsset* RenderAsset = StreamRenderAsset(InObject))
275     Вызывает PendingStreamingAssets.Add(RenderAsset)
279 Если (Private::CVarRuntimePrecacheRCReferencedAssetsMaterials.GetValueOnGameThread())
281   Если (CacheObjectMaterials(InObject, InShaderProfile))
283     Вызывает PendingMaterialCompletionObjects.Add(InObject)
```

<a id="sym-836643"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 288 · function

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets(const TArray<FSoftObjectPath> & InAssetsToLoad)
```

AST · строки 288–320

```
290 Объявляет — const FName ShaderProfile = GetDefault<UAvaMaterialCacheSettings>()->GetRealtimeProfile();
292 Перебор — for (const FSoftObjectPath& AssetToLoad : InAssetsToLoad)
294   Если (PendingAssets.Contains(AssetToLoad))
297     Переходит к следующей итерации — continue;
300   Объявляет — UObject* ResolvedObject = AssetToLoad.ResolveObject();
301   Если (ResolvedObject)
304     Вызывает ProcessLoadedObject(ResolvedObject, ShaderProfile)
305     Переходит к следующей итерации — continue;
308   Вызывает PendingAssets.Add(AssetToLoad)
310   Вызывает AssetToLoad.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateSPLambda(this, [this, ShaderProfile](const FSoftObjectPath& InObjectPath, UObject* InLoadedObject) { PendingAssets.Remove(InObjectPath); if (PendingAssets.IsEmpty()) { OnLoadingCompleted.Broadcast(); } ProcessLoadedObject(InLoadedObject, ShaderProfile); }))
```

<a id="sym-836644"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets::__anone4455a380202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 311 · function

```
UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets::__anone4455a380202(const FSoftObjectPath& InObjectPath, UObject* InLoadedObject)
```

Лямбда AST · строки 311–318

```
310 Захват лямбды — [this, ShaderProfile]
312 Вызывает PendingAssets.Remove(InObjectPath)
313 Если (PendingAssets.IsEmpty())
315   Вызывает OnLoadingCompleted.Broadcast()
317 Вызывает ProcessLoadedObject(InLoadedObject, ShaderProfile)
```

<a id="sym-836645"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::IsLoadingCompleted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 322 · function

```
bool UE::AvaPlayback::Utils::FAsyncAssetLoader::IsLoadingCompleted() const
```

AST · строки 322–342

```
324 Если (!PendingAssets.IsEmpty())
326   Возвращает false
329 Вызывает CleanupStreamingAssets()
330 Если (!PendingStreamingAssets.IsEmpty())
332   Возвращает false
335 Вызывает CleanupObjectsWithCompleteMaterials()
336 Если (!PendingMaterialCompletionObjects.IsEmpty())
338   Возвращает false
341 Возвращает true
```

<a id="sym-836646"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 344 · function

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets() const
```

AST · строки 344–351

```
346 Вызывает PendingStreamingAssets.RemoveAll( [](UStreamableRenderAsset* InObject) { return !InObject || !InObject->HasPendingInitOrStreaming(); })
```

<a id="sym-836647"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets::__anone4455a380302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 348 · function

```
UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets::__anone4455a380302(UStreamableRenderAsset* InObject)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — []
349 Возвращает !InObject || !InObject->HasPendingInitOrStreaming()
```

<a id="sym-836648"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 353 · function

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials() const
```

AST · строки 353–362

```
355 Объявляет — UE::Ava::FMaterialCacheHelper& MaterialCacheHelper = UE::Ava::FMaterialCacheHelper::Get();
357 Вызывает PendingMaterialCompletionObjects.RemoveAll( [&MaterialCacheHelper](UObject* InObject) { return !InObject || !MaterialCacheHelper.IsCaching(InObject); })
```

<a id="sym-836649"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials::__anone4455a380402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 359 · function

```
UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials::__anone4455a380402(UObject* InObject)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [&MaterialCacheHelper]
360 Возвращает !InObject || !MaterialCacheHelper.IsCaching(InObject)
```

<a id="sym-836650"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 364 · function

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 364–368

```
366 Вызывает InCollector.AddReferencedObjects(PendingMaterialCompletionObjects)
367 Вызывает InCollector.AddReferencedObjects(PendingStreamingAssets)
```

<a id="sym-836651"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackUtils.cpp, строка 370 · function

```
FString UE::AvaPlayback::Utils::FAsyncAssetLoader::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::AvaPlayback::Utils::FAsyncAssetLoader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает TEXT("UE::AvaPlayback::Utils::FAsyncAssetLoader")
```

<a id="sym-836652"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 10 · function

```
DEFINE_LOG_CATEGORY(LogAvaPlaybackHttpServer) const
```

Границы Ctags · строки 10–31

```
14 Объявляет — static TMap<EHttpServerRequestVerbs, FString> VerbStrings = { { EHttpServerRequestVerbs::VERB_POST, TEXT("POST") }, { EHttpServerRequestVerbs::VERB_PUT, TEXT("PUT") }, { EHttpServerRequestVerbs::VERB_GET, TEXT("GET") }, { EHttpServerRequestVerbs::VERB_PATCH, TEXT("PATCH") }, { EHttpServerRequestVerbs::VERB_DELETE, TEXT("DELETE") }, { EHttpServerRequestVerbs::VERB_NONE, TEXT("NONE") }, };
24 Если (const FString* FoundEntry = VerbStrings.Find(InVerbs))
26   Возвращает *FoundEntry
29 Объявляет — static const FString Unknown = TEXT("UNKNOWN");
30 Возвращает Unknown
```

<a id="sym-836653"></a>

## FAvaPlaybackHttpRouteBuilder::FAvaPlaybackHttpRouteBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 33 · function

```
FAvaPlaybackHttpRouteBuilder::FAvaPlaybackHttpRouteBuilder(const TSharedPtr<FAvaPlaybackHttpServer> & InHttpServer,const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

AST · строки 33–39

```
36 Инициализирует — : HttpServer(InHttpServer) , PlaybackServer(InPlaybackServer)
38 Пустое тело функции.
```

<a id="sym-836654"></a>

## FAvaPlaybackHttpServer::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 41 · function

```
void FAvaPlaybackHttpServer::Start(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer,int32 InPortToUse)
```

AST · строки 41–49

```
43 Записывает в PortToUse значение InPortToUse
44 Записывает в HttpRouter значение FHttpServerModule::Get().GetHttpRouter(PortToUse)
46 Вызывает RegisterRoutes(InPlaybackServer)
48 Вызывает FHttpServerModule::Get().StartAllListeners()
```

<a id="sym-836655"></a>

## FAvaPlaybackHttpServer::RegisterRoutes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 51 · function

```
void FAvaPlaybackHttpServer::RegisterRoutes(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

AST · строки 51–65

```
54 Вызывает FAvaPlaybackHttpServer::FBuilder(AsShared(), InPlaybackServer) .Route<FAvaPlaybackPing>(TEXT("/playback/ping"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandlePlaybackPing) .Route<FAvaPlaybackDeviceProviderDataRequest>(TEXT("/playback/devices"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandleDeviceProviderDataRequest) .Route<FAvaPlaybackRequest>(TEXT("/playback"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandlePlaybackRequest) .Route<FAvaPlaybackAnimPlaybackRequest>(TEXT("/playback/animation"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandleAnimPlaybackRequest) .Route<FAvaBroadcastRequest>(TEXT("/broadcast"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandleBroadcastRequest) .Route<FAvaBroadcastStatusRequest>(TEXT("/broadcast/status"), EHttpServerRequestVerbs::VERB_POST, &FAvaPlaybackServer::HandleBroadcastStatusRequest)
63 Вызывает RegisterNewRoute(TEXT("ListRegisteredRoutes"), FHttpPath("/listroutes"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateSP(this, &FAvaPlaybackHttpServer::HttpListOpenRoutes), true)
```

<a id="sym-836656"></a>

## FAvaPlaybackHttpServer::GetRegisteredRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 67 · function

```
bool FAvaPlaybackHttpServer::GetRegisteredRoute(FName RouteName,FAvaPlaybackHttpRouteInfo & OutRouteInfo)
```

AST · строки 67–79

```
69 Если (RegisteredRoutes.Find(RouteName))
71   Записывает в OutRouteInfo.RouteName значение RouteName
72   Записывает в OutRouteInfo.RoutePath значение RegisteredRoutes[RouteName].Handle->Path
73   Записывает в OutRouteInfo.RequestVerbs значение RegisteredRoutes[RouteName].Handle->Verbs
74   Записывает в OutRouteInfo.InputContentType значение RegisteredRoutes[RouteName].InputContentType
75   Записывает в OutRouteInfo.InputExpectedFormat значение RegisteredRoutes[RouteName].InputExpectedFormat
76   Возвращает true
78 Возвращает false
```

<a id="sym-836657"></a>

## FAvaPlaybackHttpServer::RegisterNewRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 81 · function

```
void FAvaPlaybackHttpServer::RegisterNewRoute(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound,FString OptionalContentType,FString OptionalExpectedFormat)
```

AST · строки 81–90

```
83 Объявляет — FAvaPlaybackHttpRouteInfo InRouteInfo;
84 Записывает в InRouteInfo.RouteName значение RouteName
85 Записывает в InRouteInfo.RoutePath значение HttpPath
86 Записывает в InRouteInfo.RequestVerbs значение RequestVerbs
87 Записывает в InRouteInfo.InputContentType значение OptionalContentType
88 Записывает в InRouteInfo.InputExpectedFormat значение OptionalExpectedFormat
89 Вызывает RegisterNewRoute(InRouteInfo, Handler, bOverrideIfBound)
```

<a id="sym-836658"></a>

## FAvaPlaybackHttpServer::RegisterNewRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 92 · function

```
void FAvaPlaybackHttpServer::RegisterNewRoute(FAvaPlaybackHttpRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound)
```

AST · строки 92–112

```
94 Если (HttpRouter.IsValid())
96   Если (RegisteredRoutes.Find(InRouteInfo.RouteName))
98     Если (!bOverrideIfBound)
100       Вызывает UE_LOGF(LogAvaPlaybackHttpServer, Error, "Failed to bind route with friendly key %ls - a route at location %ls already exists.", *InRouteInfo.RouteName.ToString(), *InRouteInfo.RoutePath.GetPath())
101       Завершает вызов без значения
103     Вызывает UE_LOGF(LogAvaPlaybackHttpServer, Log, "Overwriting route at friendly key %ls - from %ls to %ls ", *InRouteInfo.RouteName.ToString(), *RegisteredRoutes[InRouteInfo.RouteName].Handle->Path, *InRouteInfo.RoutePath.GetPath())
104     Вызывает HttpRouter->UnbindRoute(RegisteredRoutes[InRouteInfo.RouteName].Handle)
106   Объявляет — FAvaPlaybackHttpRouteDesc RouteDesc;
107   Записывает в RouteDesc.Handle значение HttpRouter->BindRoute(InRouteInfo.RoutePath, InRouteInfo.RequestVerbs, Handler)
108   Записывает в RouteDesc.InputContentType значение InRouteInfo.InputContentType
109   Записывает в RouteDesc.InputExpectedFormat значение InRouteInfo.InputExpectedFormat
110   Вызывает RegisteredRoutes.Add(InRouteInfo.RouteName, RouteDesc)
```

<a id="sym-836659"></a>

## FAvaPlaybackHttpServer::CleanUpRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 114 · function

```
void FAvaPlaybackHttpServer::CleanUpRoute(FName RouteName,bool bFailIfUnbound)
```

AST · строки 114–130

```
116 Если (HttpRouter.IsValid())
118   Если (RegisteredRoutes.Find(RouteName))
120     Вызывает HttpRouter->UnbindRoute(RegisteredRoutes[RouteName].Handle)
121     Вызывает RegisteredRoutes.Remove(RouteName)
122     Вызывает UE_LOGF(LogAvaPlaybackHttpServer, Log, "Route name %ls was unbound!", *RouteName.ToString())
124   Иначе
126     Вызывает UE_LOGF(LogAvaPlaybackHttpServer, Warning, "Route name %ls does not exist, could not unbind.", *RouteName.ToString())
127     Вызывает check(!bFailIfUnbound)
```

<a id="sym-836660"></a>

## FAvaPlaybackHttpServer::HttpListOpenRoutes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.cpp, строка 132 · function

```
bool FAvaPlaybackHttpServer::HttpListOpenRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 132–160

```
134 Объявляет — FString ResponseStr;
135 Объявляет — TArray<FName> OutRouteKeys;
136 Вызывает RegisteredRoutes.GetKeys(OutRouteKeys)
137 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
138 Вызывает JsonWriter->WriteArrayStart()
139 Перебор — for (const FName& RouteKey : OutRouteKeys)
141   Вызывает JsonWriter->WriteObjectStart()
142   Вызывает JsonWriter->WriteValue(TEXT("name"), RouteKey.ToString())
143   Вызывает JsonWriter->WriteValue(TEXT("route"), RegisteredRoutes[RouteKey].Handle->Path)
144   Вызывает JsonWriter->WriteValue(TEXT("verb"), GetHttpRouteVerbString(RegisteredRoutes[RouteKey].Handle->Verbs))
145   Если (!RegisteredRoutes[RouteKey].InputContentType.IsEmpty())
147     Вызывает JsonWriter->WriteValue(TEXT("inputContentType"), RegisteredRoutes[RouteKey].InputContentType)
149   Если (!RegisteredRoutes[RouteKey].InputExpectedFormat.IsEmpty())
151     Вызывает JsonWriter->WriteValue(TEXT("inputExpectedFormat"), RegisteredRoutes[RouteKey].InputExpectedFormat)
153   Вызывает JsonWriter->WriteObjectEnd()
155 Вызывает JsonWriter->WriteArrayEnd()
156 Вызывает JsonWriter->Close()
157 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
158 Вызывает OnComplete(MoveTemp(Response))
159 Возвращает true
```

<a id="sym-836661"></a>

## UE::Ava::Web::Private::DeserializeRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 21 · prototype

```
bool UE::Ava::Web::Private::DeserializeRequest(const FHttpServerRequest & InRequest,const FHttpResultCallback * InCompleteCallback,MessageType & OutDeserializedRequest)
```

[Разбор связанной реализации](symbols-0837.md#sym-836695)

<a id="sym-836662"></a>

## FAvaPlaybackEmptyMessageContext::FAvaPlaybackEmptyMessageContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 29 · prototype

```
FAvaPlaybackEmptyMessageContext::FAvaPlaybackEmptyMessageContext()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836663"></a>

## FAvaPlaybackEmptyMessageContext::~FAvaPlaybackEmptyMessageContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 30 · prototype

```
FAvaPlaybackEmptyMessageContext::~FAvaPlaybackEmptyMessageContext()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836664"></a>

## FAvaPlaybackEmptyMessageContext::GetAnnotations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 34 · function

```
const TMap<FName,FString> & FAvaPlaybackEmptyMessageContext::GetAnnotations() const
```

Границы Ctags · строки 34–34

```
34 Возвращает EmptyMap
```

<a id="sym-836665"></a>

## FAvaPlaybackEmptyMessageContext::GetAttachment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 35 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FAvaPlaybackEmptyMessageContext::GetAttachment() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-836666"></a>

## FAvaPlaybackEmptyMessageContext::GetExpiration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 36 · function

```
const FDateTime & FAvaPlaybackEmptyMessageContext::GetExpiration() const
```

Границы Ctags · строки 36–36

```
36 Возвращает EmptyDate
```

<a id="sym-836667"></a>

## FAvaPlaybackEmptyMessageContext::GetMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 37 · function

```
const void * FAvaPlaybackEmptyMessageContext::GetMessage() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-836668"></a>

## FAvaPlaybackEmptyMessageContext::GetMessageTypeInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 38 · function

```
const TWeakObjectPtr<UScriptStruct> & FAvaPlaybackEmptyMessageContext::GetMessageTypeInfo() const
```

Границы Ctags · строки 38–38

```
38 Возвращает EmptyTypeInfo
```

<a id="sym-836669"></a>

## FAvaPlaybackEmptyMessageContext::GetOriginalContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 39 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FAvaPlaybackEmptyMessageContext::GetOriginalContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–39

```
39 Возвращает nullptr
```

<a id="sym-836670"></a>

## FAvaPlaybackEmptyMessageContext::GetRecipients

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 40 · function

```
const TArray<FMessageAddress> & FAvaPlaybackEmptyMessageContext::GetRecipients() const
```

Границы Ctags · строки 40–40

```
40 Возвращает EmptyRecipients
```

<a id="sym-836671"></a>

## FAvaPlaybackEmptyMessageContext::GetScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 41 · function

```
EMessageScope FAvaPlaybackEmptyMessageContext::GetScope() const
```

AST · строки 41–41

```
41 Возвращает {}
```

<a id="sym-836672"></a>

## FAvaPlaybackEmptyMessageContext::GetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 42 · function

```
EMessageFlags FAvaPlaybackEmptyMessageContext::GetFlags() const
```

AST · строки 42–42

```
42 Возвращает {}
```

<a id="sym-836673"></a>

## FAvaPlaybackEmptyMessageContext::GetSender

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 43 · function

```
const FMessageAddress & FAvaPlaybackEmptyMessageContext::GetSender() const
```

Границы Ctags · строки 43–43

```
43 Возвращает EmptyAddress
```

<a id="sym-836674"></a>

## FAvaPlaybackEmptyMessageContext::GetForwarder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 44 · function

```
const FMessageAddress & FAvaPlaybackEmptyMessageContext::GetForwarder() const
```

Границы Ctags · строки 44–44

```
44 Возвращает EmptyAddress
```

<a id="sym-836675"></a>

## FAvaPlaybackEmptyMessageContext::GetSenderThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 45 · function

```
ENamedThreads::Type FAvaPlaybackEmptyMessageContext::GetSenderThread() const
```

AST · строки 45–45

```
45 Возвращает {}
```

<a id="sym-836676"></a>

## FAvaPlaybackEmptyMessageContext::GetTimeForwarded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 46 · function

```
const FDateTime & FAvaPlaybackEmptyMessageContext::GetTimeForwarded() const
```

Границы Ctags · строки 46–46

```
46 Возвращает EmptyDate
```

<a id="sym-836677"></a>

## FAvaPlaybackEmptyMessageContext::GetTimeSent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 47 · function

```
const FDateTime & FAvaPlaybackEmptyMessageContext::GetTimeSent() const
```

Границы Ctags · строки 47–47

```
47 Возвращает EmptyDate
```

<a id="sym-836678"></a>

## FAvaPlaybackHttpRouteInfo::FAvaPlaybackHttpRouteInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 67 · function

```
FAvaPlaybackHttpRouteInfo::FAvaPlaybackHttpRouteInfo()
```

AST · строки 67–74

```
69 Записывает в RouteName значение FName(TEXT(""))
70 Записывает в RoutePath значение FHttpPath()
71 Записывает в RequestVerbs значение EHttpServerRequestVerbs::VERB_NONE
72 Записывает в InputContentType значение TEXT("")
73 Записывает в InputExpectedFormat значение TEXT("")
```

<a id="sym-836679"></a>

## FAvaPlaybackHttpRouteInfo::FAvaPlaybackHttpRouteInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 75 · function

```
FAvaPlaybackHttpRouteInfo::FAvaPlaybackHttpRouteInfo(FName InRouteName,FHttpPath InRoutePath,EHttpServerRequestVerbs InRequestVerbs,FString InContentType=TEXT (""),FString InExpectedFormat=TEXT (""))
```

AST · строки 75–82

```
77 Записывает в RouteName значение InRouteName
78 Записывает в RoutePath значение InRoutePath
79 Записывает в RequestVerbs значение InRequestVerbs
80 Записывает в InputContentType значение InContentType
81 Записывает в InputExpectedFormat значение InExpectedFormat
```

<a id="sym-836680"></a>

## FAvaPlaybackHttpRouteDesc::FAvaPlaybackHttpRouteDesc

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 93 · function

```
FAvaPlaybackHttpRouteDesc::FAvaPlaybackHttpRouteDesc()
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-836681"></a>

## FAvaPlaybackHttpRouteDesc::FAvaPlaybackHttpRouteDesc

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 97 · function

```
FAvaPlaybackHttpRouteDesc::FAvaPlaybackHttpRouteDesc(FHttpRouteHandle InHandle,FString InContentType,FString InExpectedFormat)
```

AST · строки 97–102

```
99 Записывает в Handle значение InHandle
100 Записывает в InputContentType значение InContentType
101 Записывает в InputExpectedFormat значение InExpectedFormat
```

<a id="sym-836682"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 105 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaPlaybackHttpServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-836683"></a>

## FAvaPlaybackHttpRouteBuilder::FAvaPlaybackHttpRouteBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 119 · prototype

```
FAvaPlaybackHttpRouteBuilder::FAvaPlaybackHttpRouteBuilder(const TSharedPtr<FAvaPlaybackHttpServer> & InHttpServer,const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836653)

<a id="sym-836684"></a>

## FAvaPlaybackHttpRouteBuilder::Route

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 123 · prototype

```
FAvaPlaybackHttpRouteBuilder & FAvaPlaybackHttpRouteBuilder::Route(const FString & InPath,const EHttpServerRequestVerbs & InVerb,typename TMessageHandler<MessageType,FAvaPlaybackServer>::FuncType InHandlerFunc)
```

[Разбор связанной реализации](symbols-0837.md#sym-836696)

<a id="sym-836685"></a>

## FAvaPlaybackHttpServer::FAvaPlaybackHttpServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 135 · prototype

```
FAvaPlaybackHttpServer::FAvaPlaybackHttpServer()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836686"></a>

## FAvaPlaybackHttpServer::~FAvaPlaybackHttpServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 136 · prototype

```
FAvaPlaybackHttpServer::~FAvaPlaybackHttpServer()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836687"></a>

## FAvaPlaybackHttpServer::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 138 · prototype

```
void FAvaPlaybackHttpServer::Start(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer,int32 InPortToUse=10123)
```

[Разбор связанной реализации](symbols-0837.md#sym-836654)

<a id="sym-836688"></a>

## FAvaPlaybackHttpServer::RegisterRoutes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 140 · prototype

```
void FAvaPlaybackHttpServer::RegisterRoutes(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836655)

<a id="sym-836689"></a>

## FAvaPlaybackHttpServer::GetRegisteredRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 145 · prototype

```
bool FAvaPlaybackHttpServer::GetRegisteredRoute(FName RouteName,FAvaPlaybackHttpRouteInfo & OutRouteInfo)
```

[Разбор связанной реализации](symbols-0837.md#sym-836656)

Комментарий исходника

```
Try to get a route registered under given friendly name. Returns false if could not be found.
```

<a id="sym-836690"></a>

## FAvaPlaybackHttpServer::RegisterNewRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 147 · prototype

```
void FAvaPlaybackHttpServer::RegisterNewRoute(FAvaPlaybackHttpRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836658)

<a id="sym-836691"></a>

## FAvaPlaybackHttpServer::RegisterNewRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 153 · prototype

```
void FAvaPlaybackHttpServer::RegisterNewRoute(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false,FString OptionalContentType=TEXT (""),FString OptionalExpectedFormat=TEXT (""))
```

[Разбор связанной реализации](symbols-0837.md#sym-836657)

Комментарий исходника

```
Register a new route.
Will override existing routes if option is set, otherwise will error and fail to bind.
```

<a id="sym-836692"></a>

## FAvaPlaybackHttpServer::CleanUpRoute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 159 · prototype

```
void FAvaPlaybackHttpServer::CleanUpRoute(FName RouteName,bool bFailIfUnbound=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836659)

Комментарий исходника

```
Clean up a route.
Can be set to fail if trying to unbind an unbound route.
```

<a id="sym-836693"></a>

## FAvaPlaybackHttpServer::HttpListOpenRoutes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 165 · prototype

```
bool FAvaPlaybackHttpServer::HttpListOpenRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0837.md#sym-836660)

Комментарий исходника

```
Default Route Listing http call. Spits out all registered routes and describes them via a REST API call.
Always registered at /listroutes GET by default
```

<a id="sym-836694"></a>

## FAvaPlaybackHttpServer::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 167 · function

```
bool FAvaPlaybackHttpServer::IsRunning() const
```

Возвращает результат HttpRouter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает HttpRouter.IsValid()
```

<a id="sym-836695"></a>

## UE::Ava::Web::Private::DeserializeRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 176 · function

```
bool UE::Ava::Web::Private::DeserializeRequest(const FHttpServerRequest & InRequest,const FHttpResultCallback * InCompleteCallback,MessageType & OutDeserializedRequest)
```

Границы Ctags · строки 176–201

```
181 Объявляет — TArray<uint8> TCHARPayload;
183 Объявляет — const int32 StartIndex = TCHARPayload.Num();
184 Вызывает TCHARPayload.AddUninitialized(FUTF8ToTCHAR_Convert::ConvertedLength((ANSICHAR*)InRequest.Body.GetData(), InRequest.Body.Num() / sizeof(ANSICHAR)) * sizeof(TCHAR))
185 Вызывает FUTF8ToTCHAR_Convert::Convert((TCHAR*)(TCHARPayload.GetData() + StartIndex), (TCHARPayload.Num() - StartIndex) / sizeof(TCHAR), (ANSICHAR*)InRequest.Body.GetData(), InRequest.Body.Num() / sizeof(ANSICHAR))
187 Объявляет — FMemoryReaderView Reader(TCHARPayload);
188 Объявляет — FJsonStructDeserializerBackend DeserializerBackend(Reader);
189 Если (!FStructDeserializer::Deserialize(&OutDeserializedRequest, *MessageType::StaticStruct(), DeserializerBackend, FStructDeserializerPolicies()))
191   Если (InCompleteCallback)
193     Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
194     Записывает в Response->Code значение EHttpServerResponseCodes::BadRequest
195     Вызывает (*InCompleteCallback)(MoveTemp(Response))
197   Возвращает false
200 Возвращает true
```

<a id="sym-836696"></a>

## FAvaPlaybackHttpRouteBuilder::Route

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 204 · function

```
FAvaPlaybackHttpRouteBuilder & FAvaPlaybackHttpRouteBuilder::Route(const FString & InPath,const EHttpServerRequestVerbs & InVerb,typename TMessageHandler<MessageType,FAvaPlaybackServer>::FuncType InHandlerFunc)
```

Границы Ctags с фрагментами · строки 204–242

```
209 Операция — static_assert(TModels<CStaticStructProvider, MessageType>::Value, "MessageType must be a UStruct");
211 Объявляет — TWeakPtr<FAvaPlaybackServer> WeakPlaybackServerPtr = TWeakPtr<FAvaPlaybackServer>(PlaybackServer);
213 Вызывает HttpServer->RegisterNewRoute(MessageType::StaticStruct()->GetFName(), FHttpPath(InPath), InVerb, FHttpRequestHandler::CreateLambda([WeakPlaybackServerPtr, HandlerFunc = MoveTemp(InHandlerFunc)](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { if (WeakPlaybackServerPtr.IsValid()) { MessageType DeserializedMessage; if (!UE::Ava::Web::Private::DeserializeRequest(Request, &OnComplete, DeserializedMessage)) { return false; } static TSharedRef<IMessageContext> EmptyContext = MakeShared<FAvaPlaybackEmptyMessageContext>(); (WeakPlaybackServerPtr.Pin().Get()->*HandlerFunc)(DeserializedMessage, EmptyContext); if (OnComplete) { TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>(); Response->Headers.Add(TEXT("content-type"), { TEXT("application/json") }); Response->Code = EHttpServerResponseCodes::Ok; OnComplete(MoveTemp(Response)); } return true; } return false; }), true)
241 Возвращает *this
```

<a id="sym-836697"></a>

## FAvaPlaybackHttpRouteBuilder::Route::__anon700088720102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Http/AvaPlaybackHttpServer.h, строка 215 · function

```
FAvaPlaybackHttpRouteBuilder::Route::__anon700088720102(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST с фрагментами · строки 215–239

```
214 Захват лямбды — [WeakPlaybackServerPtr, HandlerFunc = MoveTemp(InHandlerFunc)]
216 Если (WeakPlaybackServerPtr.IsValid())
218   Объявляет — MessageType DeserializedMessage;
219   Если (!UE::Ava::Web::Private::DeserializeRequest(Request, &OnComplete, DeserializedMessage))
221     Возвращает false
224   Объявляет — static TSharedRef<IMessageContext> EmptyContext = MakeShared<FAvaPlaybackEmptyMessageContext>();
225   Вызывает (WeakPlaybackServerPtr.Pin().Get()->*HandlerFunc)(DeserializedMessage, EmptyContext)
227   Если (OnComplete)
229     Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
230     Вызывает Response->Headers.Add(TEXT("content-type"), { TEXT("application/json") })
231     Записывает в Response->Code значение EHttpServerResponseCodes::Ok
233     Вызывает OnComplete(MoveTemp(Response))
236   Возвращает true
238 Возвращает false
```

<a id="sym-836698"></a>

## UAvaPlaybackNode::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 23 · function

```
void UAvaPlaybackNode::PostAllocateNode()
```

AST · строки 23–29

```
25 Если (UAvaPlaybackGraph* const Playback = GetPlayback())
27   Записывает в PlaybackStateChangedHandle значение Playback->OnPlaybackStateChanged.AddUObject(this, &UAvaPlaybackNode::NotifyPlaybackStateChanged)
```

<a id="sym-836699"></a>

## UAvaPlaybackNode::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 31 · function

```
void UAvaPlaybackNode::BeginDestroy()
```

AST · строки 31–38

```
33 Если (PlaybackStateChangedHandle.IsValid() && GetPlayback())
35   Вызывает GetPlayback()->OnPlaybackStateChanged.Remove(PlaybackStateChangedHandle)
37 Вызывает UObject::BeginDestroy()
```

<a id="sym-836700"></a>

## UAvaPlaybackNode::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 40 · function

```
UAvaPlaybackGraph * UAvaPlaybackNode::GetPlayback() const
```

AST · строки 40–43

```
42 Возвращает Cast<UAvaPlaybackGraph>(GetOuter())
```

<a id="sym-836701"></a>

## UAvaPlaybackNode::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 45 · function

```
FText UAvaPlaybackNode::GetNodeDisplayNameText() const
```

AST · строки 45–48

```
47 Возвращает FText::FromName(GetClass()->GetFName())
```

<a id="sym-836702"></a>

## UAvaPlaybackNode::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 50 · function

```
FText UAvaPlaybackNode::GetNodeCategoryText() const
```

AST · строки 50–53

```
52 Возвращает NodeCategory::Default
```

<a id="sym-836703"></a>

## UAvaPlaybackNode::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 55 · function

```
FText UAvaPlaybackNode::GetNodeTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FText::GetEmpty()
```

<a id="sym-836704"></a>

## UAvaPlaybackNode::GetLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 60 · function

```
double UAvaPlaybackNode::GetLastTimeTicked() const
```

AST · строки 60–63

```
62 Возвращает LastValidTick
```

<a id="sym-836705"></a>

## UAvaPlaybackNode::GetChildLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 65 · function

```
double UAvaPlaybackNode::GetChildLastTimeTicked(int32 ChildIndex) const
```

AST · строки 65–72

```
67 Если (const double* const FoundTime = ChildLastValidTicks.Find(ChildIndex))
69   Возвращает *FoundTime
71 Возвращает -1.f
```

<a id="sym-836706"></a>

## UAvaPlaybackNode::DryRunNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 74 · function

```
void UAvaPlaybackNode::DryRunNode(TArray<UAvaPlaybackNode * > & InAncestors)
```

AST · строки 74–92

```
76 Вызывает DryRun(InAncestors)
78 Объявляет — TSet<TObjectPtr<UAvaPlaybackNode>> TraversedChildNodes;
79 Вызывает TraversedChildNodes.Reserve(ChildNodes.Num())
81 Перебор — for (const TObjectPtr<UAvaPlaybackNode>& ChildNode : ChildNodes)
83   Если (ChildNode && !TraversedChildNodes.Contains(ChildNode))
85     Вызывает TraversedChildNodes.Add(ChildNode)
87     Вызывает InAncestors.Push(this)
88     Вызывает ChildNode->DryRunNode(InAncestors)
89     Вызывает InAncestors.Pop(EAllowShrinking::No)
```

<a id="sym-836707"></a>

## UAvaPlaybackNode::NotifyChildNodeSucceeded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 94 · function

```
void UAvaPlaybackNode::NotifyChildNodeSucceeded(int32 ChildIndex)
```

AST · строки 94–99

```
96 Объявляет — const double Time = FApp::GetCurrentTime();
97 Записывает в ChildNodes[ChildIndex]->LastValidTick значение Time
98 Вызывает ChildLastValidTicks.Add(ChildIndex, Time)
```

<a id="sym-836708"></a>

## UAvaPlaybackNode::TickChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 101 · function

```
void UAvaPlaybackNode::TickChild(float DeltaTime,int32 ChildIndex,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 101–113

```
103 Если (ChildNodes.IsValidIndex(ChildIndex) && ChildNodes[ChildIndex])
105   Вызывает ChildNodes[ChildIndex]->Tick(DeltaTime, ChannelParameters)
108   Если (ChannelParameters.HasAssets())
110     Вызывает NotifyChildNodeSucceeded(ChildIndex)
```

<a id="sym-836709"></a>

## UAvaPlaybackNode::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 115 · function

```
void UAvaPlaybackNode::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 115–121

```
117 Цикл — for (int32 Index = 0; Index < ChildNodes.Num(); ++Index)
119   Вызывает TickChild(DeltaTime, Index, ChannelParameters)
```

<a id="sym-836710"></a>

## UAvaPlaybackNode::GetAllNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 123 · function

```
void UAvaPlaybackNode::GetAllNodes(TArray<UAvaPlaybackNode * > & OutPlaybackNodes)
```

AST · строки 123–133

```
125 Вызывает OutPlaybackNodes.Add(this)
126 Перебор — for (UAvaPlaybackNode* const ChildNode : ChildNodes)
128   Если (ChildNode)
130     Вызывает ChildNode->GetAllNodes(OutPlaybackNodes)
```

<a id="sym-836711"></a>

## UAvaPlaybackNode::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 135 · function

```
void UAvaPlaybackNode::PostLoad()
```

AST · строки 135–145

```
137 Вызывает UObject::PostLoad()
139 Вызывает PostAllocateNode()
141 Ветка препроцессора — #if WITH_EDITOR
143   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-836712"></a>

## UAvaPlaybackNode::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 148 · function

```
void UAvaPlaybackNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 148–153

```
150 Объявляет — UAvaPlaybackNode* const This = CastChecked<UAvaPlaybackNode>(InThis);
151 Вызывает Collector.AddReferencedObject(This->GraphNode, This)
152 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-836713"></a>

## UAvaPlaybackNode::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 155 · function

```
void UAvaPlaybackNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 155–160

```
157 Объявляет — const bool bDryRunGraph = EditorDryRunGraphOnNodeRefresh(PropertyChangedEvent);
158 Вызывает RefreshNode(bDryRunGraph)
159 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-836714"></a>

## UAvaPlaybackNode::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 163 · function

```
void UAvaPlaybackNode::Serialize(FArchive & Ar)
```

AST · строки 163–173

```
165 Вызывает Super::Serialize(Ar)
166 Объявляет — FStripDataFlags StripFlags(Ar);
167 Ветка препроцессора — #if WITH_EDITORONLY_DATA
168   Если (!StripFlags.IsEditorDataStripped())
170     Операция — Ar << GraphNode
```

<a id="sym-836715"></a>

## UAvaPlaybackNode::SetGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 176 · function

```
void UAvaPlaybackNode::SetGraphNode(UEdGraphNode * InGraphNode)
```

Выполняет присваивание GraphNode из InGraphNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в GraphNode значение InGraphNode
```

<a id="sym-836716"></a>

## UAvaPlaybackNode::GetGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 181 · function

```
UEdGraphNode * UAvaPlaybackNode::GetGraphNode() const
```

AST · строки 181–184

```
183 Возвращает GraphNode
```

<a id="sym-836717"></a>

## UAvaPlaybackNode::SetChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 187 · function

```
void UAvaPlaybackNode::SetChildNodes(TArray<UAvaPlaybackNode * > && InChildNodes)
```

AST · строки 187–196

```
189 Объявляет — const int32 MaxChildNodes = GetMaxChildNodes();
190 Объявляет — const int32 MinChildNodes = GetMinChildNodes();
192 Если (MaxChildNodes >= InChildNodes.Num() && InChildNodes.Num() >= MinChildNodes)
194   Записывает в ChildNodes значение MoveTemp(InChildNodes)
```

<a id="sym-836718"></a>

## UAvaPlaybackNode::ReconstructNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 198 · function

```
void UAvaPlaybackNode::ReconstructNode()
```

AST · строки 198–215

```
200 Вызывает CreateStartingConnectors()
202 Объявляет — const int32 MaxChildNodes = GetMaxChildNodes();
203 Цикл с условием — while (ChildNodes.Num() > MaxChildNodes)
205   Вызывает RemoveChildNode(ChildNodes.Num() - 1)
208 Ветка препроцессора — #if WITH_EDITOR
209   Если (GraphNode)
211     Вызывает GraphNode->ReconstructNode()
212     Вызывает GraphNode->GetGraph()->NotifyGraphChanged()
```

<a id="sym-836719"></a>

## UAvaPlaybackNode::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 217 · function

```
void UAvaPlaybackNode::RefreshNode(bool bDryRunGraph)
```

AST · строки 217–230

```
219 Если (UAvaPlaybackGraph* const Playback = GetPlayback())
221   Ветка препроцессора — #if WITH_EDITOR
222     Вызывает Playback->RefreshPlaybackNode(this)
224   Если (bDryRunGraph)
227     Вызывает Playback->DryRunGraph(true)
```

<a id="sym-836720"></a>

## UAvaPlaybackNode::GetChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 232 · function

```
const TArray<TObjectPtr<UAvaPlaybackNode>> & UAvaPlaybackNode::GetChildNodes() const
```

Границы Ctags · строки 232–235

```
234 Возвращает ChildNodes
```

<a id="sym-836721"></a>

## UAvaPlaybackNode::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 237 · function

```
void UAvaPlaybackNode::CreateStartingConnectors()
```

AST · строки 237–244

```
239 Объявляет — const int32 MinChildNodes = GetMinChildNodes();
240 Цикл с условием — while (ChildNodes.Num() < MinChildNodes)
242   Вызывает InsertChildNode(ChildNodes.Num())
```

<a id="sym-836722"></a>

## UAvaPlaybackNode::InsertChildNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 246 · function

```
void UAvaPlaybackNode::InsertChildNode(int32 Index)
```

AST · строки 246–261

```
248 Вызывает check(Index >= 0 && Index <= ChildNodes.Num())
249 Объявляет — int32 MaxChildNodes = GetMaxChildNodes();
250 Если (MaxChildNodes > ChildNodes.Num())
252   Вызывает ChildNodes.InsertZeroed(Index)
253   Ветка препроцессора — #if WITH_EDITOR
254     Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
255     Если (Playback && GraphNode && Playback->GetGraphEditor().IsValid())
257       Вызывает Playback->GetGraphEditor()->CreateInputPin(GraphNode)
```

<a id="sym-836723"></a>

## UAvaPlaybackNode::RemoveChildNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 263 · function

```
void UAvaPlaybackNode::RemoveChildNode(int32 Index)
```

AST · строки 263–271

```
265 Вызывает check(Index >= 0 && Index < ChildNodes.Num())
266 Объявляет — const int32 MinChildNodes = GetMinChildNodes();
267 Если (ChildNodes.Num() > MinChildNodes)
269   Вызывает ChildNodes.RemoveAt(Index)
```

<a id="sym-836724"></a>

## UAvaPlaybackNode::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNode.cpp, строка 274 · function

```
FName UAvaPlaybackNode::GetInputPinName(int32 InputPinIndex) const
```

AST · строки 274–277

```
276 Возвращает NAME_None
```

<a id="sym-836725"></a>

## UAvaPlaybackNodeCombiner::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.cpp, строка 14 · function

```
FText UAvaPlaybackNodeCombiner::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "CombinerNode_Title", "Combiner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("CombinerNode_Title", "Combiner")
```

<a id="sym-836726"></a>

## UAvaPlaybackNodeCombiner::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.cpp, строка 19 · function

```
void UAvaPlaybackNodeCombiner::CreateStartingConnectors()
```

AST · строки 19–23

```
21 Вызывает InsertChildNode(ChildNodes.Num())
22 Вызывает InsertChildNode(ChildNodes.Num())
```

<a id="sym-836727"></a>

## UAvaPlaybackNodeCombiner::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.cpp, строка 25 · function

```
void UAvaPlaybackNodeCombiner::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 25–46

```
27 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex)
29   Если (!ChildNodes.IsValidIndex(ChildIndex) || !ChildNodes[ChildIndex])
31     Переходит к следующей итерации — continue;
34   Если (EnabledIndices.IsValidIndex(ChildIndex) && EnabledIndices[ChildIndex])
36     Вызывает TickChild(DeltaTime, ChildIndex, ChannelParameters)
38   Иначе
41     Объявляет — FAvaPlaybackChannelParameters TmpParameters;
42     Записывает в TmpParameters.ChannelIndex значение ChannelParameters.ChannelIndex
43     Вызывает ChildNodes[ChildIndex]->Tick(DeltaTime, TmpParameters)
```

<a id="sym-836728"></a>

## UAvaPlaybackNodeCombiner::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.cpp, строка 49 · function

```
FName UAvaPlaybackNodeCombiner::GetInputPinName(int32 InputPinIndex) const
```

AST · строки 49–52

```
51 Возвращает *FString::FromInt(InputPinIndex)
```

<a id="sym-836729"></a>

## UAvaPlaybackNodeCombiner::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 20 · prototype

```
FText UAvaPlaybackNodeCombiner::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836725)

<a id="sym-836730"></a>

## UAvaPlaybackNodeCombiner::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 22 · function

```
int32 UAvaPlaybackNodeCombiner::GetMinChildNodes() const
```

AST · строки 22–22

```
22 Возвращает 1
```

<a id="sym-836731"></a>

## UAvaPlaybackNodeCombiner::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 23 · function

```
int32 UAvaPlaybackNodeCombiner::GetMaxChildNodes() const
```

AST · строки 23–23

```
23 Возвращает MaxAllowedChildNodes
```

<a id="sym-836732"></a>

## UAvaPlaybackNodeCombiner::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 25 · prototype

```
void UAvaPlaybackNodeCombiner::CreateStartingConnectors()
```

[Разбор связанной реализации](symbols-0837.md#sym-836726)

<a id="sym-836733"></a>

## UAvaPlaybackNodeCombiner::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 27 · prototype

```
void UAvaPlaybackNodeCombiner::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836727)

<a id="sym-836734"></a>

## UAvaPlaybackNodeCombiner::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeCombiner.h, строка 30 · prototype

```
FName UAvaPlaybackNodeCombiner::GetInputPinName(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836728)

<a id="sym-836735"></a>

## UAvaPlaybackNodeLevelPlayer::UAvaPlaybackNodeLevelPlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 11 · function

```
UAvaPlaybackNodeLevelPlayer::UAvaPlaybackNodeLevelPlayer()
```

Передаёт управление UpdateDisplayNameText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–15

```
14 Вызывает UpdateDisplayNameText()
```

<a id="sym-836736"></a>

## UAvaPlaybackNodeLevelPlayer::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 17 · function

```
void UAvaPlaybackNodeLevelPlayer::RefreshNode(bool bDryRunGraph)
```

AST · строки 17–21

```
19 Вызывает UpdateDisplayNameText()
20 Вызывает Super::RefreshNode(bDryRunGraph)
```

<a id="sym-836737"></a>

## UAvaPlaybackNodeLevelPlayer::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 23 · function

```
void UAvaPlaybackNodeLevelPlayer::PostLoad()
```

AST · строки 23–27

```
25 Вызывает Super::PostLoad()
26 Вызывает UpdateDisplayNameText()
```

<a id="sym-836738"></a>

## UAvaPlaybackNodeLevelPlayer::SetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 29 · function

```
void UAvaPlaybackNodeLevelPlayer::SetAsset(const TSoftObjectPtr<UWorld> & InAsset)
```

Выполняет присваивание LevelAsset из InAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в LevelAsset значение InAsset
```

<a id="sym-836739"></a>

## UAvaPlaybackNodeLevelPlayer::UpdateDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 34 · function

```
void UAvaPlaybackNodeLevelPlayer::UpdateDisplayNameText()
```

AST · строки 34–47

```
36 Объявляет — const FString AssetName = LevelAsset.GetAssetName();
38 Если (AssetName.IsEmpty())
40   Записывает в DisplayNameText значение LOCTEXT("AvaPlaybackNode_LevelPlayerNoName", "Motion Design Level Player")
42 Иначе
44   Записывает в DisplayNameText значение FText::Format(LOCTEXT("AvaPlaybackNode_LevelPlayerName", "Motion Design Level Player\n{0}") , FText::FromString(AssetName))
```

<a id="sym-836740"></a>

## UAvaPlaybackNodeLevelPlayer::GetAssetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeLevelPlayer.cpp, строка 49 · function

```
FAvaSoftAssetPtr UAvaPlaybackNodeLevelPlayer::GetAssetPtr() const
```

AST · строки 49–55

```
51 Объявляет — FAvaSoftAssetPtr OutAsset;
52 Записывает в OutAsset.AssetClassPath значение FSoftClassPath(UWorld::StaticClass())
53 Записывает в OutAsset.AssetPtr значение LevelAsset
54 Возвращает OutAsset
```

<a id="sym-836741"></a>

## UAvaPlaybackNodePlayer::UAvaPlaybackNodePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 14 · prototype

```
UAvaPlaybackNodePlayer::UAvaPlaybackNodePlayer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836742"></a>

## UAvaPlaybackNodePlayer::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 16 · function

```
void UAvaPlaybackNodePlayer::PostAllocateNode()
```

AST · строки 16–23

```
18 Вызывает Super::PostAllocateNode()
19 Если (UAvaPlaybackGraph* const Playback = GetPlayback())
21   Вызывает Playback->AddPlayerNode(this)
```

<a id="sym-836743"></a>

## UAvaPlaybackNodePlayer::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 25 · function

```
void UAvaPlaybackNodePlayer::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 25–43

```
27 Объявляет — FAvaSoftAssetPtr Asset = GetAssetPtr();
30 Объявляет — auto IsSameAsset = [&Asset](const FAvaPlaybackPlayerParameters& InPlayer) { return InPlayer.Asset == Asset; };
35 Если (!ChannelParameters.Players.FindByPredicate(IsSameAsset))
37   Вызывает ChannelParameters.Players.Add({this, Asset})
40 Вызывает ChannelIndices.Add(ChannelParameters.ChannelIndex)
```

<a id="sym-836744"></a>

## UAvaPlaybackNodePlayer::Tick::__anona7fe74220102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 31 · function

```
UAvaPlaybackNodePlayer::Tick::__anona7fe74220102(const FAvaPlaybackPlayerParameters& InPlayer)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&Asset]
32 Возвращает InPlayer.Asset == Asset
```

<a id="sym-836745"></a>

## UAvaPlaybackNodePlayer::TickEventFeed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 45 · function

```
void UAvaPlaybackNodePlayer::TickEventFeed(float DeltaTime)
```

AST · строки 45–64

```
47 Цикл — for (int32 Index = 0; Index < ChildNodes.Num(); ++Index)
50   Если (UAvaPlaybackNodeEvent* const EventNode = Cast<UAvaPlaybackNodeEvent>(ChildNodes[Index]))
52     Объявляет — FAvaPlaybackEventParameters EventParameters;
53     Записывает в EventParameters.ChannelIndices значение ChannelIndices
54     Записывает в EventParameters.Asset значение GetAssetPtr()
56     Вызывает EventNode->TickEvent(DeltaTime, EventParameters)
58     Если (EventParameters.ShouldTriggerEventAction())
60       Вызывает NotifyChildNodeSucceeded(Index)
```

<a id="sym-836746"></a>

## UAvaPlaybackNodePlayer::ResetEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 66 · function

```
void UAvaPlaybackNodePlayer::ResetEvents()
```

AST · строки 66–85

```
71 Записывает в LastTickChannelIndices значение ChannelIndices
73 Вызывает ChannelIndices.Reset()
75 Объявляет — TArray<TObjectPtr<UAvaPlaybackNode>> RemainingNodes = ChildNodes;
76 Цикл с условием — while (!RemainingNodes.IsEmpty())
79   Если (UAvaPlaybackNodeEvent* const EventNode = Cast<UAvaPlaybackNodeEvent>(RemainingNodes.Pop()))
81     Вызывает EventNode->Reset()
82     Вызывает RemainingNodes.Append(EventNode->GetChildNodes())
```

<a id="sym-836747"></a>

## UAvaPlaybackNodePlayer::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 87 · function

```
FText UAvaPlaybackNodePlayer::GetNodeDisplayNameText() const
```

AST · строки 87–90

```
89 Возвращает DisplayNameText
```

<a id="sym-836748"></a>

## UAvaPlaybackNodePlayer::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 92 · function

```
FText UAvaPlaybackNodePlayer::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "PlayerNode_ToolTip", "Plays the given Motion Design Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("PlayerNode_ToolTip", "Plays the given Motion Design Asset")
```

<a id="sym-836749"></a>

## UAvaPlaybackNodePlayer::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 99 · function

```
UTextureRenderTarget2D * UAvaPlaybackNodePlayer::GetPreviewRenderTarget() const
```

AST · строки 99–132

```
102 Перебор — for (const int32 ChannelIndex : LastTickChannelIndices)
104   Объявляет — const FName ChannelName = UAvaBroadcast::Get().GetChannelName(ChannelIndex);
105   Если (ChannelName.IsNone())
107     Переходит к следующей итерации — continue;
110   Если (const UAvaPlaybackGraph* const Playback = GetPlayback())
112     Если (const UAvaPlayable* const Playable = Playback->FindPlayable(GetAssetPath(), ChannelName))
114       Если (const UAvaPlayableGroup* PlayableGroup = Playable->GetPlayableGroup())
116         Если (UTextureRenderTarget2D* RenderTarget = PlayableGroup->GetRenderTarget())
118           Возвращает RenderTarget
125   Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(ChannelName);
126   Если (Channel.IsValidChannel())
128     Возвращает Channel.GetCurrentRenderTarget(true)
131 Возвращает nullptr
```

<a id="sym-836750"></a>

## UAvaPlaybackNodePlayer::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 135 · function

```
const FSoftObjectPath & UAvaPlaybackNodePlayer::GetAssetPath() const
```

Границы Ctags · строки 135–139

```
137 Объявляет — static FSoftObjectPath EmptyPath;
138 Возвращает EmptyPath
```

<a id="sym-836751"></a>

## UAvaPlaybackNodePlayer::SetLoadOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodePlayer.cpp, строка 141 · function

```
void UAvaPlaybackNodePlayer::SetLoadOptions(const FString & InLoadOptions)
```

Выполняет присваивание LoadOptions из InLoadOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в LoadOptions значение InLoadOptions
```

<a id="sym-836752"></a>

## UAvaPlaybackNodeRoot::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 10 · function

```
void UAvaPlaybackNodeRoot::PostAllocateNode()
```

AST · строки 10–26

```
12 Вызывает Super::PostAllocateNode()
14 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
16 Записывает в BroadcastChangedHandle значение Broadcast.AddChangeListener(FOnAvaBroadcastChanged::FDelegate::CreateUObject(this , &UAvaPlaybackNodeRoot::OnBroadcastChanged))
19 Записывает в ChannelChangedHandle значение FAvaBroadcastOutputChannel::GetOnChannelChanged().AddUObject(this , &UAvaPlaybackNodeRoot::OnChannelChanged)
22 Если (UAvaPlaybackGraph* const Playback = GetPlayback())
24   Вызывает Playback->SetRootNode(this)
```

<a id="sym-836753"></a>

## UAvaPlaybackNodeRoot::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 28 · function

```
void UAvaPlaybackNodeRoot::BeginDestroy()
```

AST · строки 28–39

```
30 Если (BroadcastChangedHandle.IsValid())
32   Вызывает UAvaBroadcast::Get().RemoveChangeListener(BroadcastChangedHandle)
34 Если (ChannelChangedHandle.IsValid())
36   Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().Remove(ChannelChangedHandle)
38 Вызывает Super::BeginDestroy()
```

<a id="sym-836754"></a>

## UAvaPlaybackNodeRoot::TickRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 41 · function

```
void UAvaPlaybackNodeRoot::TickRoot(float InDeltaTime,TMap<FName,FAvaPlaybackChannelParameters> & OutPlaybackSettings)
```

AST · строки 41–56

```
43 Вызывает OutPlaybackSettings.Empty(ChildNodes.Num())
44 Записывает в LastValidTick значение FApp::GetCurrentTime()
46 Цикл — for (int32 Index = 0; Index < ChildNodes.Num(); ++Index)
48   Объявляет — FName ChannelName = GetChannelName(Index);
49   Если (!ChannelName.IsNone())
51     Объявляет — FAvaPlaybackChannelParameters& PlaybackParameters = OutPlaybackSettings.Add(ChannelName);
52     Записывает в PlaybackParameters.ChannelIndex значение Index
53     Вызывает TickChild(InDeltaTime, Index, PlaybackParameters)
```

<a id="sym-836755"></a>

## UAvaPlaybackNodeRoot::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 58 · function

```
FText UAvaPlaybackNodeRoot::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "RootNode_Title", "Channels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("RootNode_Title", "Channels")
```

<a id="sym-836756"></a>

## UAvaPlaybackNodeRoot::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 63 · function

```
FText UAvaPlaybackNodeRoot::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RootNode_Tooltip", "Wire the Playback Nodes into this Final Node for Broadcast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("RootNode_Tooltip", "Wire the Playback Nodes into this Final Node for Broadcast")
```

<a id="sym-836757"></a>

## UAvaPlaybackNodeRoot::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 68 · function

```
void UAvaPlaybackNodeRoot::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

Передаёт управление ReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–72

```
71 Вызывает ReconstructNode()
```

<a id="sym-836758"></a>

## UAvaPlaybackNodeRoot::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 74 · function

```
void UAvaPlaybackNodeRoot::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 74–81

```
76 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State))
79   Вызывает ReconstructNode()
```

<a id="sym-836759"></a>

## UAvaPlaybackNodeRoot::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 83 · function

```
int32 UAvaPlaybackNodeRoot::GetMinChildNodes() const
```

AST · строки 83–86

```
85 Возвращает UAvaBroadcast::Get().GetChannelNameCount()
```

<a id="sym-836760"></a>

## UAvaPlaybackNodeRoot::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 88 · function

```
int32 UAvaPlaybackNodeRoot::GetMaxChildNodes() const
```

AST · строки 88–91

```
90 Возвращает UAvaBroadcast::Get().GetChannelNameCount()
```

<a id="sym-836761"></a>

## UAvaPlaybackNodeRoot::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 94 · function

```
FName UAvaPlaybackNodeRoot::GetInputPinName(int32 InputPinIndex) const
```

AST · строки 94–97

```
96 Возвращает UAvaBroadcast::Get().GetChannelName(InputPinIndex)
```

<a id="sym-836762"></a>

## UAvaPlaybackNodeRoot::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeRoot.cpp, строка 100 · function

```
FName UAvaPlaybackNodeRoot::GetChannelName(int32 InChannelNameIndex) const
```

AST · строки 100–104

```
102 Объявляет — const UAvaBroadcast& AvaBroadcast = UAvaBroadcast::Get();
103 Возвращает AvaBroadcast.GetChannelName(InChannelNameIndex)
```

<a id="sym-836763"></a>

## UAvaPlaybackNodeSwitcher::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.cpp, строка 14 · function

```
FText UAvaPlaybackNodeSwitcher::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "SwitcherNode_Title", "Switcher". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("SwitcherNode_Title", "Switcher")
```

<a id="sym-836764"></a>

## UAvaPlaybackNodeSwitcher::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.cpp, строка 19 · function

```
void UAvaPlaybackNodeSwitcher::CreateStartingConnectors()
```

AST · строки 19–23

```
21 Вызывает InsertChildNode(ChildNodes.Num())
22 Вызывает InsertChildNode(ChildNodes.Num())
```

<a id="sym-836765"></a>

## UAvaPlaybackNodeSwitcher::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.cpp, строка 25 · function

```
void UAvaPlaybackNodeSwitcher::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 25–42

```
28 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex)
30   Если (ChildIndex != SelectedIndex && ChildNodes.IsValidIndex(ChildIndex) && ChildNodes[ChildIndex])
32     Объявляет — FAvaPlaybackChannelParameters TmpParameters;
33     Записывает в TmpParameters.ChannelIndex значение ChannelParameters.ChannelIndex
34     Вызывает ChildNodes[ChildIndex]->Tick(DeltaTime, TmpParameters)
38 Если (bEnabled && ChildNodes.IsValidIndex(SelectedIndex) && IsValid(ChildNodes[SelectedIndex]))
40   Вызывает TickChild(DeltaTime, SelectedIndex, ChannelParameters)
```

<a id="sym-836766"></a>

## UAvaPlaybackNodeSwitcher::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.cpp, строка 45 · function

```
FName UAvaPlaybackNodeSwitcher::GetInputPinName(int32 InputPinIndex) const
```

AST · строки 45–48

```
47 Возвращает *FString::FromInt(InputPinIndex)
```

<a id="sym-836767"></a>

## UAvaPlaybackNodeSwitcher::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 17 · prototype

```
FText UAvaPlaybackNodeSwitcher::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836763)

<a id="sym-836768"></a>

## UAvaPlaybackNodeSwitcher::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 19 · function

```
int32 UAvaPlaybackNodeSwitcher::GetMinChildNodes() const
```

AST · строки 19–19

```
19 Возвращает 1
```

<a id="sym-836769"></a>

## UAvaPlaybackNodeSwitcher::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 20 · function

```
int32 UAvaPlaybackNodeSwitcher::GetMaxChildNodes() const
```

AST · строки 20–20

```
20 Возвращает MaxAllowedChildNodes
```

<a id="sym-836770"></a>

## UAvaPlaybackNodeSwitcher::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 22 · prototype

```
void UAvaPlaybackNodeSwitcher::CreateStartingConnectors()
```

[Разбор связанной реализации](symbols-0837.md#sym-836764)

<a id="sym-836771"></a>

## UAvaPlaybackNodeSwitcher::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 24 · prototype

```
void UAvaPlaybackNodeSwitcher::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836765)

<a id="sym-836772"></a>

## UAvaPlaybackNodeSwitcher::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/AvaPlaybackNodeSwitcher.h, строка 27 · prototype

```
FName UAvaPlaybackNodeSwitcher::GetInputPinName(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836766)

<a id="sym-836773"></a>

## UE::AvaMedia::NodePlayAnim::Private::GetSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 21 · function

```
FName UE::AvaMedia::NodePlayAnim::Private::GetSequenceName(const TObjectPtr<UAvaSequence> & InSequence)
```

Возвращает результат InSequence->GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает InSequence->GetFName()
```

<a id="sym-836774"></a>

## UAvaPlaybackNode_PlayAnim::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 27 · function

```
FText UAvaPlaybackNode_PlayAnim::GetNodeDisplayNameText() const
```

AST · строки 27–57

```
29 Объявляет — FFormatNamedArguments Args;
30 Если (HasAnyFlags(RF_ClassDefaultObject))
32   Вызывает Args.Add("AnimationTree", FText::GetEmpty())
34 Иначе
36   Объявляет — FString AnimationTree;
37   Цикл — for (TMap<FSoftObjectPath, FAvaPlaybackAnimations>::TConstIterator Iter(AnimationMap); Iter; ++Iter)
39     Объявляет — bool bAction = false;
40     Перебор — for (const FAvaPlaybackAnimPlaySettings& PlaySettings : Iter->Value.AvailableAnimations)
42       Если (PlaySettings.Action != EAvaPlaybackAnimAction::None)
44         Записывает в bAction значение true
45         Выходит из ближайшего цикла или switch — break;
49     Если (bAction)
51       Вызывает AnimationTree.Append(TEXT("\n") + Iter->Key.GetAssetName())
54   Вызывает Args.Add("AnimationTree", FText::FromString(AnimationTree))
56 Возвращает FText::Format(LOCTEXT("PlayAnimNode_Title", "Play Animation{AnimationTree}"), Args)
```

<a id="sym-836775"></a>

## UAvaPlaybackNode_PlayAnim::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 59 · function

```
FText UAvaPlaybackNode_PlayAnim::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "PlayAnimNode_Tooltip", "Plays an Animation from the Motion Design Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("PlayAnimNode_Tooltip", "Plays an Animation from the Motion Design Asset")
```

<a id="sym-836776"></a>

## UAvaPlaybackNode_PlayAnim::OnEventTriggered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 64 · function

```
void UAvaPlaybackNode_PlayAnim::OnEventTriggered(const FAvaPlaybackEventParameters & InEventParameters)
```

AST · строки 64–89

```
66 Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
67 Если (!Playback)
69   Завершает вызов без значения
72 Объявляет — const FSoftObjectPath& AssetPath = InEventParameters.Asset.ToSoftObjectPath();
73 Объявляет — TArray<FName> ChannelNames = Playback->GetChannelNamesForIndices(InEventParameters.ChannelIndices);
76 Если (FAvaPlaybackAnimations* const FoundAnimations = AnimationMap.Find(AssetPath))
78   Перебор — for (const FAvaPlaybackAnimPlaySettings& PlaySettings : FoundAnimations->AvailableAnimations)
80     Если (PlaySettings.Action != EAvaPlaybackAnimAction::None)
82       Перебор — for (const FName& ChannelName : ChannelNames)
84         Вызывает Playback->PushAnimationCommand(AssetPath, ChannelName.ToString(), PlaySettings.Action, PlaySettings)
```

<a id="sym-836777"></a>

## UAvaPlaybackNode_PlayAnim::PreDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 91 · function

```
void UAvaPlaybackNode_PlayAnim::PreDryRun()
```

Передаёт управление SeenAssetsInDryRun.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает SeenAssetsInDryRun.Empty()
```

<a id="sym-836778"></a>

## UAvaPlaybackNode_PlayAnim::DryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 96 · function

```
void UAvaPlaybackNode_PlayAnim::DryRun(const TArray<UAvaPlaybackNode * > & InAncestors)
```

AST · строки 96–123

```
98 Перебор — for (UAvaPlaybackNode* const PlaybackNode : InAncestors)
100   Если (UAvaPlaybackNodeLevelPlayer* const PlayerNode = Cast<UAvaPlaybackNodeLevelPlayer>(PlaybackNode))
102     Объявляет — TSoftObjectPtr<UWorld> Asset = PlayerNode->GetAsset();
103     Если (UWorld* const World = Asset.LoadSynchronous())
105       Вызывает SeenAssetsInDryRun.Add(PlayerNode->GetAssetPath())
106       Объявляет — FAvaPlaybackAnimations& Animations = AnimationMap.FindOrAdd(PlayerNode->GetAssetPath());
108       Объявляет — AAvaScene* Scene = nullptr;
109       Вызывает World->PersistentLevel->Actors.FindItemByClass(&Scene)
110       Если (IsValid(Scene))
112         Перебор — for (const TObjectPtr<UAvaSequence>& Animation : Scene->GetSequences())
114           Если (Animation)
116             Вызывает Animations.AvailableAnimations.FindOrAdd(UE::AvaMedia::NodePlayAnim::Private::GetSequenceName(Animation))
```

<a id="sym-836779"></a>

## UAvaPlaybackNode_PlayAnim::PostDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.cpp, строка 125 · function

```
void UAvaPlaybackNode_PlayAnim::PostDryRun()
```

AST · строки 125–145

```
127 Объявляет — bool bRefreshNode = false;
130 Цикл — for (TMap<FSoftObjectPath, FAvaPlaybackAnimations>::TIterator Iter(AnimationMap); Iter; ++Iter)
132   Если (!SeenAssetsInDryRun.Contains(Iter->Key))
134     Вызывает Iter.RemoveCurrent()
135     Записывает в bRefreshNode значение true
139 Если (bRefreshNode)
141   Вызывает RefreshNode(false)
144 Вызывает SeenAssetsInDryRun.Empty()
```

<a id="sym-836780"></a>

## UAvaPlaybackNode_PlayAnim::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 24 · prototype

```
FText UAvaPlaybackNode_PlayAnim::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836774)

<a id="sym-836781"></a>

## UAvaPlaybackNode_PlayAnim::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 25 · prototype

```
FText UAvaPlaybackNode_PlayAnim::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836775)

<a id="sym-836782"></a>

## UAvaPlaybackNode_PlayAnim::OnEventTriggered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 26 · prototype

```
void UAvaPlaybackNode_PlayAnim::OnEventTriggered(const FAvaPlaybackEventParameters & InEventParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836776)

<a id="sym-836783"></a>

## UAvaPlaybackNode_PlayAnim::PreDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 28 · prototype

```
void UAvaPlaybackNode_PlayAnim::PreDryRun()
```

[Разбор связанной реализации](symbols-0837.md#sym-836777)

<a id="sym-836784"></a>

## UAvaPlaybackNode_PlayAnim::DryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 29 · prototype

```
void UAvaPlaybackNode_PlayAnim::DryRun(const TArray<UAvaPlaybackNode * > & InAncestors)
```

[Разбор связанной реализации](symbols-0837.md#sym-836778)

<a id="sym-836785"></a>

## UAvaPlaybackNode_PlayAnim::PostDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PlayAnim.h, строка 30 · prototype

```
void UAvaPlaybackNode_PlayAnim::PostDryRun()
```

[Разбор связанной реализации](symbols-0837.md#sym-836779)

<a id="sym-836786"></a>

## UAvaPlaybackNode_PreloadPlayer::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.cpp, строка 11 · function

```
FText UAvaPlaybackNode_PreloadPlayer::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PreloadPlayerNode_Title", "Preload Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("PreloadPlayerNode_Title", "Preload Player")
```

<a id="sym-836787"></a>

## UAvaPlaybackNode_PreloadPlayer::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.cpp, строка 16 · function

```
FText UAvaPlaybackNode_PreloadPlayer::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "PreloadPlayerNode_Tooltip", "Loads the Motion Design World Preemptively and Begins Play on that World". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("PreloadPlayerNode_Tooltip", "Loads the Motion Design World Preemptively and Begins Play on that World")
```

<a id="sym-836788"></a>

## UAvaPlaybackNode_PreloadPlayer::OnEventTriggered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.cpp, строка 21 · function

```
void UAvaPlaybackNode_PreloadPlayer::OnEventTriggered(const FAvaPlaybackEventParameters & InEventParameters)
```

AST · строки 21–34

```
23 Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
26 Если (Playback && InEventParameters.IsAssetValid())
28   Объявляет — TArray<FName> ChannelNames = Playback->GetChannelNamesForIndices(InEventParameters.ChannelIndices);
29   Перебор — for (const FName& ChannelName : ChannelNames)
31     Вызывает Playback->LoadAsset(InEventParameters.Asset, ChannelName, FString())
```

<a id="sym-836789"></a>

## UAvaPlaybackNode_PreloadPlayer::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.h, строка 17 · prototype

```
FText UAvaPlaybackNode_PreloadPlayer::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836786)

<a id="sym-836790"></a>

## UAvaPlaybackNode_PreloadPlayer::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.h, строка 18 · prototype

```
FText UAvaPlaybackNode_PreloadPlayer::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836787)

<a id="sym-836791"></a>

## UAvaPlaybackNode_PreloadPlayer::OnEventTriggered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Actions/AvaPlaybackNode_PreloadPlayer.h, строка 19 · prototype

```
void UAvaPlaybackNode_PreloadPlayer::OnEventTriggered(const FAvaPlaybackEventParameters & InEventParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836788)

<a id="sym-836792"></a>

## UAvaPlaybackNodeAction::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeAction.cpp, строка 7 · function

```
FText UAvaPlaybackNodeAction::GetNodeCategoryText() const
```

AST · строки 7–10

```
9 Возвращает NodeCategory::EventAction
```

<a id="sym-836793"></a>

## UAvaPlaybackNodeEvent::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeEvent.cpp, строка 6 · function

```
void UAvaPlaybackNodeEvent::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

AST · строки 6–28

```
8 Объявляет — bool bShouldTriggerEventAction = false;
10 Цикл — for (int32 Index = 0; Index < ChildNodes.Num(); ++Index)
12   Если (ChildNodes.IsValidIndex(Index) && ChildNodes[Index])
14     Вызывает Cast<UAvaPlaybackNodeEvent>(ChildNodes[Index])->TickEvent(DeltaTime, OutEventParameters)
15     Если (OutEventParameters.ShouldTriggerEventAction())
17       Записывает в bShouldTriggerEventAction значение true
18       Вызывает NotifyChildNodeSucceeded(Index)
24 Если (bShouldTriggerEventAction)
26   Вызывает OnEventTriggered(OutEventParameters)
```

<a id="sym-836794"></a>

## UAvaPlaybackNodeFlow::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeFlow.cpp, строка 7 · function

```
FText UAvaPlaybackNodeFlow::GetNodeCategoryText() const
```

AST · строки 7–10

```
9 Возвращает NodeCategory::EventFlowControl
```

<a id="sym-836795"></a>

## UAvaPlaybackNodeTrigger::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeTrigger.cpp, строка 8 · function

```
FText UAvaPlaybackNodeTrigger::GetNodeCategoryText() const
```

AST · строки 8–11

```
10 Возвращает NodeCategory::EventTrigger
```

<a id="sym-836796"></a>

## UAvaPlaybackNodeTrigger::TriggerEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeTrigger.cpp, строка 13 · function

```
void UAvaPlaybackNodeTrigger::TriggerEvent()
```

Выполняет присваивание bEventTriggered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в bEventTriggered значение true
```

<a id="sym-836797"></a>

## UAvaPlaybackNodeTrigger::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeTrigger.cpp, строка 18 · function

```
void UAvaPlaybackNodeTrigger::Reset()
```

Выполняет присваивание bEventTriggered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bEventTriggered значение false
```

<a id="sym-836798"></a>

## UAvaPlaybackNodeTrigger::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/AvaPlaybackNodeTrigger.cpp, строка 23 · function

```
void UAvaPlaybackNodeTrigger::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

AST · строки 23–29

```
25 Если (bEventTriggered)
27   Вызывает OutEventParameters.RequestTriggerEventAction()
```

<a id="sym-836799"></a>

## UAvaPlaybackNode_Hub::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.cpp, строка 9 · function

```
FText UAvaPlaybackNode_Hub::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "HubNode_Title", "Hub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("HubNode_Title", "Hub")
```

<a id="sym-836800"></a>

## UAvaPlaybackNode_Hub::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.cpp, строка 14 · function

```
FText UAvaPlaybackNode_Hub::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "HubNode_Tooltip", "Iterates each Input in order, from start to finish.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("HubNode_Tooltip", "Iterates each Input in order, from start to finish.")
```

<a id="sym-836801"></a>

## UAvaPlaybackNode_Hub::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.cpp, строка 19 · function

```
void UAvaPlaybackNode_Hub::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

AST · строки 19–37

```
21 Цикл — for (int32 Index = 0; Index < ChildNodes.Num(); ++Index)
23   Если (ChildNodes.IsValidIndex(Index) && ChildNodes[Index])
25     Объявляет — FAvaPlaybackEventParameters EventParameters;
26     Записывает в EventParameters.Asset значение OutEventParameters.Asset
28     Вызывает Cast<UAvaPlaybackNodeEvent>(ChildNodes[Index])->TickEvent(DeltaTime, EventParameters)
30     Если (EventParameters.ShouldTriggerEventAction())
32       Вызывает OutEventParameters.RequestTriggerEventAction()
33       Вызывает NotifyChildNodeSucceeded(Index)
```

<a id="sym-836802"></a>

## UAvaPlaybackNode_Hub::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.h, строка 17 · prototype

```
FText UAvaPlaybackNode_Hub::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836799)

<a id="sym-836803"></a>

## UAvaPlaybackNode_Hub::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.h, строка 18 · prototype

```
FText UAvaPlaybackNode_Hub::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836800)

<a id="sym-836804"></a>

## UAvaPlaybackNode_Hub::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.h, строка 19 · function

```
int32 UAvaPlaybackNode_Hub::GetMaxChildNodes() const
```

AST · строки 19–19

```
19 Возвращает MaxAllowedChildNodes
```

<a id="sym-836805"></a>

## UAvaPlaybackNode_Hub::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/FlowControl/AvaPlaybackNode_Hub.h, строка 21 · prototype

```
void UAvaPlaybackNode_Hub::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836801)

<a id="sym-836806"></a>

## UAvaPlaybackNode_BeginPlay::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.cpp, строка 8 · function

```
FText UAvaPlaybackNode_BeginPlay::GetNodeDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "BeginPlayNode_Title", "Event Begin Play". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("BeginPlayNode_Title", "Event Begin Play")
```

<a id="sym-836807"></a>

## UAvaPlaybackNode_BeginPlay::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.cpp, строка 13 · function

```
FText UAvaPlaybackNode_BeginPlay::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "BeginPlayNode_Tooltip", "Triggers when the Playback Asset Starts Play". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("BeginPlayNode_Tooltip", "Triggers when the Playback Asset Starts Play")
```

<a id="sym-836808"></a>

## UAvaPlaybackNode_BeginPlay::NotifyPlaybackStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.cpp, строка 18 · function

```
void UAvaPlaybackNode_BeginPlay::NotifyPlaybackStateChanged(bool bPlaying)
```

AST · строки 18–24

```
20 Если (bPlaying)
22   Вызывает TriggerEvent()
```

<a id="sym-836809"></a>

## UAvaPlaybackNode_BeginPlay::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.h, строка 16 · prototype

```
FText UAvaPlaybackNode_BeginPlay::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836806)

<a id="sym-836810"></a>

## UAvaPlaybackNode_BeginPlay::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.h, строка 17 · prototype

```
FText UAvaPlaybackNode_BeginPlay::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836807)

<a id="sym-836811"></a>

## UAvaPlaybackNode_BeginPlay::NotifyPlaybackStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_BeginPlay.h, строка 18 · prototype

```
void UAvaPlaybackNode_BeginPlay::NotifyPlaybackStateChanged(bool bPlaying)
```

[Разбор связанной реализации](symbols-0837.md#sym-836808)

<a id="sym-836812"></a>

## UAvaPlaybackNode_KeyInput::FEventInputProcessor::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 12 · function

```
bool UAvaPlaybackNode_KeyInput::FEventInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Границы Ctags · строки 12–15

```
14 Возвращает Node ? Node->HandleKeyDownEvent(SlateApp, InKeyEvent) : false
```

<a id="sym-836813"></a>

## UAvaPlaybackNode_KeyInput::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 17 · function

```
void UAvaPlaybackNode_KeyInput::PostAllocateNode()
```

AST · строки 17–27

```
19 Вызывает Super::PostAllocateNode()
21 Записывает в InputProcessor значение MakeShared<FEventInputProcessor>(this)
23 Если (FSlateApplication::IsInitialized())
25   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
```

<a id="sym-836814"></a>

## UAvaPlaybackNode_KeyInput::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 29 · function

```
void UAvaPlaybackNode_KeyInput::BeginDestroy()
```

AST · строки 29–36

```
31 Если (InputProcessor.IsValid() && FSlateApplication::IsInitialized())
33   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
35 Вызывает Super::BeginDestroy()
```

<a id="sym-836815"></a>

## UAvaPlaybackNode_KeyInput::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 38 · function

```
FText UAvaPlaybackNode_KeyInput::GetNodeDisplayNameText() const
```

AST · строки 38–65

```
40 Объявляет — FFormatNamedArguments Args;
42 Если (!HasAnyFlags(RF_ClassDefaultObject))
44   Объявляет — static const FText LineBreak = FText::FromString(TEXT("\n"));
45   Вызывает Args.Add(TEXT("LineBreak"), LineBreak)
47   Если (InputChord.IsValidChord())
49     Вызывает Args.Add(TEXT("InputChord"), InputChord.GetInputText())
51   Иначе
53     Объявляет — static const FText None = LOCTEXT("KeyInput_NoInputTitle", "None");
54     Вызывает Args.Add(TEXT("InputChord"), None)
57 Иначе
60   Вызывает Args.Add(TEXT("LineBreak"), FText::GetEmpty())
61   Вызывает Args.Add(TEXT("InputChord"), FText::GetEmpty())
64 Возвращает FText::Format(LOCTEXT("KeyInput_Title", "Event Key Input{LineBreak}{InputChord}"), Args)
```

<a id="sym-836816"></a>

## UAvaPlaybackNode_KeyInput::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 67 · function

```
FText UAvaPlaybackNode_KeyInput::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "KeyInputNode_Tooltip", "Triggers the Event when the set Key is pressed". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("KeyInputNode_Tooltip", "Triggers the Event when the set Key is pressed")
```

<a id="sym-836817"></a>

## UAvaPlaybackNode_KeyInput::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.cpp, строка 72 · function

```
bool UAvaPlaybackNode_KeyInput::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 72–94

```
75 Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
76 Если (!Playback || !Playback->IsPlaying())
78   Возвращает false
81 Объявляет — const FInputChord KeyDownChord(InKeyEvent.GetKey() , InKeyEvent.IsShiftDown() , InKeyEvent.IsControlDown() , InKeyEvent.IsAltDown() , InKeyEvent.IsCommandDown());
87 Если (InputChord.IsValidChord() && KeyDownChord == InputChord)
89   Вызывает TriggerEvent()
90   Возвращает true
93 Возвращает false
```

<a id="sym-836818"></a>

## UAvaPlaybackNode_KeyInput::FEventInputProcessor::FEventInputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 24 · function

```
UAvaPlaybackNode_KeyInput::FEventInputProcessor::FEventInputProcessor(UAvaPlaybackNode_KeyInput * InNode)
```

AST · строки 24–24

```
24 Инициализирует — : Node(InNode)
24 Пустое тело функции.
```

<a id="sym-836819"></a>

## UAvaPlaybackNode_KeyInput::FEventInputProcessor::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 25 · function

```
void UAvaPlaybackNode_KeyInput::FEventInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-836820"></a>

## UAvaPlaybackNode_KeyInput::FEventInputProcessor::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 26 · prototype

```
bool UAvaPlaybackNode_KeyInput::FEventInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0837.md#sym-836812)

<a id="sym-836821"></a>

## UAvaPlaybackNode_KeyInput::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 33 · prototype

```
void UAvaPlaybackNode_KeyInput::PostAllocateNode()
```

[Разбор связанной реализации](symbols-0837.md#sym-836813)

<a id="sym-836822"></a>

## UAvaPlaybackNode_KeyInput::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 34 · prototype

```
void UAvaPlaybackNode_KeyInput::BeginDestroy()
```

[Разбор связанной реализации](symbols-0837.md#sym-836814)

<a id="sym-836823"></a>

## UAvaPlaybackNode_KeyInput::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 36 · prototype

```
FText UAvaPlaybackNode_KeyInput::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836815)

<a id="sym-836824"></a>

## UAvaPlaybackNode_KeyInput::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 37 · prototype

```
FText UAvaPlaybackNode_KeyInput::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836816)

<a id="sym-836825"></a>

## UAvaPlaybackNode_KeyInput::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Nodes/Events/Triggers/AvaPlaybackNode_KeyInput.h, строка 39 · prototype

```
bool UAvaPlaybackNode_KeyInput::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0837.md#sym-836817)

<a id="sym-836826"></a>

## UE::AvaPlaybackServerTransition::Private::GetPrettyPlaybackInstanceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 13 · function

```
FString UE::AvaPlaybackServerTransition::Private::GetPrettyPlaybackInstanceInfo(const FAvaPlaybackInstance * InPlaybackInstance)
```

AST · строки 13–24

```
15 Если (InPlaybackInstance)
17   Возвращает FString::Printf(TEXT("Id:%s, Asset:%s, Channel:%s, UserData:\"%s\""), *InPlaybackInstance->GetInstanceId().ToString(), *InPlaybackInstance->GetSourcePath().GetAssetName(), *InPlaybackInstance->GetChannelName(), *InPlaybackInstance->GetInstanceUserData())
23 Возвращает TEXT("")
```

<a id="sym-836827"></a>

## UE::AvaPlaybackServerTransition::Private::GetPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 26 · function

```
UAvaPlayable * UE::AvaPlaybackServerTransition::Private::GetPlayable(const FAvaPlaybackInstance * InPlaybackInstance)
```

AST · строки 26–33

```
28 Если (InPlaybackInstance && InPlaybackInstance->GetPlayback())
30   Возвращает InPlaybackInstance->GetPlayback()->GetFirstPlayable()
32 Возвращает nullptr
```

<a id="sym-836828"></a>

## UE::AvaPlaybackServerTransition::Private::FindInstanceForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 35 · function

```
TSharedPtr<FAvaPlaybackInstance> UE::AvaPlaybackServerTransition::Private::FindInstanceForPlayable(const TArray<TWeakPtr<FAvaPlaybackInstance>> & InPlaybackInstancesWeak,const UAvaPlayable * InPlayable)
```

AST · строки 35–46

```
37 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
39   Объявляет — TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin();
40   Если (GetPlayable(Instance.Get()) == InPlayable)
42     Возвращает Instance
45 Возвращает nullptr
```

<a id="sym-836829"></a>

## UE::AvaPlaybackServerTransition::Private::FindInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 48 · function

```
TSharedPtr<FAvaPlaybackInstance> UE::AvaPlaybackServerTransition::Private::FindInstance(const TArray<TWeakPtr<FAvaPlaybackInstance>> & InPlaybackInstancesWeak,const FGuid & InInstanceId)
```

AST · строки 48–59

```
50 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
52   Объявляет — TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin();
53   Если (Instance && Instance->GetInstanceId() == InInstanceId)
55     Возвращает Instance
58 Возвращает nullptr
```

<a id="sym-836830"></a>

## UE::AvaPlaybackServerTransition::Private::CanStartTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 62 · function

```
bool UE::AvaPlaybackServerTransition::Private::CanStartTransition(const UAvaPlaybackServerTransition * InTransition,const TArray<TWeakPtr<FAvaPlaybackInstance>> & InPlaybackInstancesWeak,EAvaPlayableTransitionEntryRole InEntryRole,bool & bOutShouldDiscard)
```

AST · строки 62–132

```
65 Объявляет — using namespace UE::AvaPlayback::Utils;
66 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
68   Объявляет — const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin();
69   Если (!Instance)
72     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "%ls Discarding Playback Transition {%ls}. Reason: Invalid Instance. ", *GetBriefFrameInfo(), *InTransition->GetPrettyTransitionInfo())
76     Записывает в bOutShouldDiscard значение true
77     Возвращает false
80   Объявляет — const UAvaPlayable* Playable = GetPlayable(Instance.Get());
81   Если (!Playable)
83     Записывает в bOutShouldDiscard значение false
84     Возвращает false
87   Объявляет — const EAvaPlayableStatus PlayableStatus = Playable->GetPlayableStatus();
89   Если (PlayableStatus == EAvaPlayableStatus::Unknown || PlayableStatus == EAvaPlayableStatus::Error)
92     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "%ls Discarding Playback Transition {%ls}. Reason: Playable status: \"%ls\". ", *GetBriefFrameInfo(), *InTransition->GetPrettyTransitionInfo(), *StaticEnumToString(PlayableStatus))
97     Записывает в bOutShouldDiscard значение true
98     Возвращает false
102   Если (PlayableStatus == EAvaPlayableStatus::Unloaded)
104     Вызывает UE_LOGF(LogAvaPlaybackServer, Warning, "%ls Playback Transition {%ls}: Playable \"%ls\" (Id:%ls) is unloaded.", *GetBriefFrameInfo(), *InTransition->GetPrettyTransitionInfo(), *Playable->GetSourceAssetPath().GetAssetName(), *Playable->GetInstanceId().ToString())
108     Возвращает false
113   Если (PlayableStatus != EAvaPlayableStatus::Visible)
116     Записывает в bOutShouldDiscard значение false
117     Возвращает false
122   Если (InEntryRole == EAvaPlayableTransitionEntryRole::Enter && !Playable->IsReadyToPlay())
125     Записывает в bOutShouldDiscard значение false
126     Возвращает false
130 Записывает в bOutShouldDiscard значение true
131 Возвращает true
```

<a id="sym-836831"></a>

## UAvaPlaybackServerTransition::MakeNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 135 · function

```
UAvaPlaybackServerTransition * UAvaPlaybackServerTransition::MakeNew(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

AST · строки 135–140

```
137 Объявляет — UAvaPlaybackServerTransition* NewTransition = NewObject<UAvaPlaybackServerTransition>();
138 Записывает в NewTransition->PlaybackServerWeak значение InPlaybackServer.ToWeakPtr()
139 Возвращает NewTransition
```

<a id="sym-836832"></a>

## UAvaPlaybackServerTransition::AddPendingEnterInstanceIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 142 · function

```
void UAvaPlaybackServerTransition::AddPendingEnterInstanceIds(const TArray<FGuid> & InInstanceIds)
```

AST · строки 142–150

```
144 Вызывает PendingEnterInstanceIds.Reserve(InInstanceIds.Num())
146 Перебор — for (const FGuid& InstanceId : InInstanceIds)
148   Вызывает PendingEnterInstanceIds.AddUnique(InstanceId)
```

<a id="sym-836833"></a>

## UAvaPlaybackServerTransition::AddPendingPlayingInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 152 · function

```
void UAvaPlaybackServerTransition::AddPendingPlayingInstanceId(const FGuid & InInstanceId)
```

Передаёт управление PendingPlayingInstanceIds.AddUnique с аргументами InInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает PendingPlayingInstanceIds.AddUnique(InInstanceId)
```

<a id="sym-836834"></a>

## UAvaPlaybackServerTransition::AddPendingExitInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 157 · function

```
void UAvaPlaybackServerTransition::AddPendingExitInstanceId(const FGuid & InInstanceId)
```

Передаёт управление PendingExitInstanceIds.AddUnique с аргументами InInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает PendingExitInstanceIds.AddUnique(InInstanceId)
```

<a id="sym-836835"></a>

## UAvaPlaybackServerTransition::SetEnterValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 162 · function

```
void UAvaPlaybackServerTransition::SetEnterValues(const TArray<FAvaPlayableRemoteControlValues> & InEnterValues)
```

AST · строки 162–169

```
164 Вызывает EnterValues.Reserve(InEnterValues.Num())
165 Перебор — for (const FAvaPlayableRemoteControlValues& Values : InEnterValues)
167   Вызывает EnterValues.Add(MakeShared<FAvaPlayableRemoteControlValues>(Values))
```

<a id="sym-836836"></a>

## UAvaPlaybackServerTransition::AddEnterInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 171 · function

```
bool UAvaPlaybackServerTransition::AddEnterInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

AST · строки 171–194

```
173 Если (!InPlaybackInstance)
175   Возвращает false
179 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
180 Если (const UAvaPlayable* Playable = GetPlayable(InPlaybackInstance.Get()))
182   Если (UAvaPlayableGroup* PlayableGroup = Playable->GetPlayableGroup())
184     Вызывает PlayableGroup->RegisterVisibilityConstraint(this)
187 Иначе
187   Если (UAvaPlaybackGraph* Playback = InPlaybackInstance->GetPlayback())
190     Вызывает Playback->OnPlayableCreated.AddUObject(this, &UAvaPlaybackServerTransition::OnPlayableCreated)
193 Возвращает AddPlaybackInstance(InPlaybackInstance, EnterPlaybackInstancesWeak)
```

<a id="sym-836837"></a>

## UAvaPlaybackServerTransition::AddPlayingInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 196 · function

```
bool UAvaPlaybackServerTransition::AddPlayingInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

Возвращает результат AddPlaybackInstance с аргументами InPlaybackInstance, PlayingPlaybackInstancesWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает AddPlaybackInstance(InPlaybackInstance, PlayingPlaybackInstancesWeak)
```

<a id="sym-836838"></a>

## UAvaPlaybackServerTransition::AddExitInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 201 · function

```
bool UAvaPlaybackServerTransition::AddExitInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

Возвращает результат AddPlaybackInstance с аргументами InPlaybackInstance, ExitPlaybackInstancesWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает AddPlaybackInstance(InPlaybackInstance, ExitPlaybackInstancesWeak)
```

<a id="sym-836839"></a>

## UAvaPlaybackServerTransition::TryResolveInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 206 · function

```
void UAvaPlaybackServerTransition::TryResolveInstances(const FAvaPlaybackServer & InPlaybackServer)
```

AST · строки 206–234

```
208 Цикл — for (TArray<FGuid>::TIterator InstanceIdIt(PendingEnterInstanceIds); InstanceIdIt; ++InstanceIdIt)
210   Если (TSharedPtr<FAvaPlaybackInstance> Instance = InPlaybackServer.FindActivePlaybackInstance(*InstanceIdIt))
212     Вызывает AddEnterInstance(Instance)
213     Вызывает InstanceIdIt.RemoveCurrent()
217 Цикл — for (TArray<FGuid>::TIterator InstanceIdIt(PendingPlayingInstanceIds); InstanceIdIt; ++InstanceIdIt)
219   Если (TSharedPtr<FAvaPlaybackInstance> Instance = InPlaybackServer.FindActivePlaybackInstance(*InstanceIdIt))
221     Вызывает AddPlayingInstance(Instance)
222     Вызывает InstanceIdIt.RemoveCurrent()
226 Цикл — for (TArray<FGuid>::TIterator InstanceIdIt(PendingExitInstanceIds); InstanceIdIt; ++InstanceIdIt)
228   Если (TSharedPtr<FAvaPlaybackInstance> Instance = InPlaybackServer.FindActivePlaybackInstance(*InstanceIdIt))
230     Вызывает AddExitInstance(Instance)
231     Вызывает InstanceIdIt.RemoveCurrent()
```

<a id="sym-836840"></a>

## UAvaPlaybackServerTransition::ContainsInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 236 · function

```
bool UAvaPlaybackServerTransition::ContainsInstance(const FGuid & InInstanceId) const
```

AST · строки 236–253

```
238 Если (PendingEnterInstanceIds.Contains(InInstanceId) || PendingPlayingInstanceIds.Contains(InInstanceId) || PendingExitInstanceIds.Contains(InInstanceId))
242   Возвращает true
245 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
246 Если (FindInstance(EnterPlaybackInstancesWeak, InInstanceId).IsValid() || FindInstance(PlayingPlaybackInstancesWeak, InInstanceId).IsValid() || FindInstance(ExitPlaybackInstancesWeak, InInstanceId).IsValid())
250   Возвращает true
252 Возвращает false
```

<a id="sym-836841"></a>

## UAvaPlaybackServerTransition::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 255 · function

```
bool UAvaPlaybackServerTransition::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

AST · строки 255–280

```
257 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
258 Объявляет — bool bAllPlayablesLoaded = true;
259 Объявляет — bool bIsPlayableInThisTransition = false;
261 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : EnterPlaybackInstancesWeak)
263   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin())
265     Если (const UAvaPlayable* Playable = GetPlayable(Instance.Get()))
267       Если (Playable == InPlayable)
269         Записывает в bIsPlayableInThisTransition значение true
271       Объявляет — const EAvaPlayableStatus PlayableStatus = Playable->GetPlayableStatus();
272       Если (PlayableStatus != EAvaPlayableStatus::Loaded && PlayableStatus != EAvaPlayableStatus::Visible)
274         Записывает в bAllPlayablesLoaded значение false
279 Возвращает bIsPlayableInThisTransition && !bAllPlayablesLoaded
```

<a id="sym-836842"></a>

## UAvaPlaybackServerTransition::CanStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 283 · function

```
bool UAvaPlaybackServerTransition::CanStart(bool & bOutShouldDiscard)
```

AST · строки 283–336

```
285 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
288 Если (!PendingEnterInstanceIds.IsEmpty() || !PendingPlayingInstanceIds.IsEmpty() || !PendingExitInstanceIds.IsEmpty())
292   Записывает в bOutShouldDiscard значение false
293   Возвращает false
296 Если (!EnterValues.IsEmpty() && !AsyncAssetLoader)
299   Записывает в AsyncAssetLoader значение MakeShared<UE::AvaPlayback::Utils::FAsyncAssetLoader>()
300   Объявляет — TSet<FSoftObjectPath> Assets;
301   Перебор — for (const TSharedPtr<FAvaPlayableRemoteControlValues>& Values : EnterValues)
303     Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values->ControllerValues, Assets)
304     Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values->EntityValues, Assets)
306   Вызывает AsyncAssetLoader->BeginLoadingAssets(Assets.Array())
309 Если (!CanStartTransition(this, EnterPlaybackInstancesWeak, EAvaPlayableTransitionEntryRole::Enter, bOutShouldDiscard))
311   Возвращает false
317 Если (!CanStartTransition(this, PlayingPlaybackInstancesWeak, EAvaPlayableTransitionEntryRole::Playing, bOutShouldDiscard))
319   Возвращает false
322 Если (!CanStartTransition(this, ExitPlaybackInstancesWeak, EAvaPlayableTransitionEntryRole::Exit, bOutShouldDiscard))
324   Возвращает false
328 Если (AsyncAssetLoader && !AsyncAssetLoader->IsLoadingCompleted())
330   Записывает в bOutShouldDiscard значение false
331   Возвращает false
334 Записывает в bOutShouldDiscard значение true
335 Возвращает true
```

<a id="sym-836843"></a>

## UAvaPlaybackServerTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 338 · function

```
void UAvaPlaybackServerTransition::Start()
```

AST · строки 338–361

```
340 Объявляет — TWeakObjectPtr<UAvaPlaybackServerTransition> ThisWeak(this);
341 Объявляет — auto StartEventHandler = [ThisWeak]() { if (UAvaPlaybackServerTransition* This = ThisWeak.Get()) { This->Start_Synchronized(); } };
349 Объявляет — FString StartEventSignature = FString(TEXT("PlaybackServerTransitionStart_")) + TransitionId.ToString();
351 Если (TSharedPtr<FAvaPlaybackServer> PlaybackServer = PlaybackServerWeak.Pin())
353   Если (UAvaPlayableGroupManager* GroupManager = PlaybackServer->GetPlaybackManager().GetPlayableGroupManager())
355     Если (!GroupManager->IsSynchronizedEventPushed(StartEventSignature))
357       Вызывает GroupManager->PushSynchronizedEvent(MoveTemp(StartEventSignature), MoveTemp(StartEventHandler))
```

<a id="sym-836844"></a>

## UAvaPlaybackServerTransition::Start::__anon859055a30102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 342 · function

```
UAvaPlaybackServerTransition::Start::__anon859055a30102()
```

Лямбда AST · строки 342–347

```
341 Захват лямбды — [ThisWeak]
343 Если (UAvaPlaybackServerTransition* This = ThisWeak.Get())
345   Вызывает This->Start_Synchronized()
```

<a id="sym-836845"></a>

## UAvaPlaybackServerTransition::Start_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 363 · function

```
void UAvaPlaybackServerTransition::Start_Synchronized()
```

AST · строки 363–382

```
365 Вызывает RegisterToPlayableTransitionEvent()
368 Вызывает MakePlayableTransition()
370 Объявляет — bool bTransitionStarted = false;
372 Если (PlayableTransition)
374   Вызывает LogDetailedTransitionInfo()
375   Записывает в bTransitionStarted значение PlayableTransition->Start()
378 Если (!bTransitionStarted)
380   Вызывает Stop()
```

<a id="sym-836846"></a>

## UAvaPlaybackServerTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 384 · function

```
void UAvaPlaybackServerTransition::Stop()
```

AST · строки 384–431

```
388 Если (bIsStopping)
390   Завершает вызов без значения
393 Объявляет — TGuardValue ReentrancyGuard(bIsStopping, true);
395 Если (PlayableTransition)
397   Вызывает PlayableTransition->Stop()
398   Записывает в PlayableTransition значение nullptr
401 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : EnterPlaybackInstancesWeak)
403   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin())
405     Если (UAvaPlaybackGraph* Playback = Instance->GetPlayback())
407       Вызывает Playback->OnPlayableCreated.RemoveAll(this)
412 Вызывает UnregisterFromPlayableTransitionEvent()
415 Если (const TSharedPtr<FAvaPlaybackServer> PlaybackServer = PlaybackServerWeak.Pin())
417   Если (!PlaybackServer->RemovePlaybackInstanceTransition(TransitionId))
419     Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Failed to remove Playback Transition {%ls}. Reason: not found in server's active transitions.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *GetPrettyTransitionInfo())
426   Если (!bIsFinishedSent)
428     Вызывает SendFinishTransitionEvent(*PlaybackServer, EAvaPlayableTransitionEventFlags::Finished)
```

<a id="sym-836847"></a>

## UAvaPlaybackServerTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 433 · function

```
bool UAvaPlaybackServerTransition::IsRunning() const
```

AST · строки 433–436

```
435 Возвращает PlayableTransition ? PlayableTransition->IsRunning() : false
```

<a id="sym-836848"></a>

## UAvaPlaybackServerTransition::GetPrettyTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 438 · function

```
FString UAvaPlaybackServerTransition::GetPrettyTransitionInfo() const
```

AST · строки 438–442

```
440 Возвращает FString::Printf(TEXT("Id:%s, Channel:%s, Client:%s"), *TransitionId.ToString(), *ChannelName.ToString(), *ClientName)
```

<a id="sym-836849"></a>

## UAvaPlaybackServerTransition::GetBriefTransitionDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 444 · function

```
FString UAvaPlaybackServerTransition::GetBriefTransitionDescription() const
```

AST · строки 444–464

```
446 Объявляет — auto MakeInstanceIdList = [](const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak) -> FString { FString InstanceIdList; for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak) { if (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin()) { InstanceIdList += FString::Printf(TEXT("%s%s"), InstanceIdList.IsEmpty() ? TEXT("") : TEXT(", "), *Instance->GetInstanceId().ToString()); } } return InstanceIdList.IsEmpty() ? TEXT("None") : InstanceIdList; };
459 Объявляет — const FString EnterInstanceList = MakeInstanceIdList(EnterPlaybackInstancesWeak);
460 Объявляет — const FString PlayingInstanceList = MakeInstanceIdList(PlayingPlaybackInstancesWeak);
461 Объявляет — const FString ExitInstanceList = MakeInstanceIdList(ExitPlaybackInstancesWeak);
463 Возвращает FString::Printf(TEXT("Enter Instance(s): [%s], Playing Instance(s): [%s], Exit Instance(s): [%s]."), *EnterInstanceList, *PlayingInstanceList, *ExitInstanceList)
```

<a id="sym-836850"></a>

## UAvaPlaybackServerTransition::GetBriefTransitionDescription::__anon859055a30202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 447 · function

```
FString UAvaPlaybackServerTransition::GetBriefTransitionDescription::__anon859055a30202(const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak)
```

Лямбда AST · строки 447–457

```
446 Захват лямбды — []
448 Объявляет — FString InstanceIdList;
449 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
451   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin())
453     Обновляет InstanceIdList операцией += с FString::Printf(TEXT("%s%s"), InstanceIdList.IsEmpty() ? TEXT("") : TEXT(", "), *Instance->GetInstanceId().ToString())
456 Возвращает InstanceIdList.IsEmpty() ? TEXT("None") : InstanceIdList
```

<a id="sym-836851"></a>

## UAvaPlaybackServerTransition::FindInstanceForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 466 · function

```
TSharedPtr<FAvaPlaybackInstance> UAvaPlaybackServerTransition::FindInstanceForPlayable(const UAvaPlayable * InPlayable)
```

AST · строки 466–492

```
468 Объявляет — using namespace UE::AvaPlaybackServerTransition;
469 Если (!InPlayable)
471   Возвращает nullptr
474 Объявляет — TSharedPtr<FAvaPlaybackInstance> Instance = Private::FindInstanceForPlayable(EnterPlaybackInstancesWeak, InPlayable);
475 Если (Instance)
477   Возвращает Instance
480 Записывает в Instance значение Private::FindInstanceForPlayable(PlayingPlaybackInstancesWeak, InPlayable)
481 Если (Instance)
483   Возвращает Instance
486 Записывает в Instance значение Private::FindInstanceForPlayable(ExitPlaybackInstancesWeak, InPlayable)
487 Если (Instance)
489   Возвращает Instance
491 Возвращает nullptr
```

<a id="sym-836852"></a>

## UAvaPlaybackServerTransition::OnTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 494 · function

```
void UAvaPlaybackServerTransition::OnTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

AST · строки 494–565

```
496 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
497 Объявляет — using namespace UE::AvaPlayback::Utils;
500 Если (InTransition != PlayableTransition || PlayableTransition == nullptr)
502   Завершает вызов без значения
505 Объявляет — const TSharedPtr<FAvaPlaybackServer> PlaybackServer = PlaybackServerWeak.Pin();
508 Если (const TSharedPtr<FAvaPlaybackInstance> Instance = FindInstanceForPlayable(InPlayable))
511   Если (PlaybackServer)
514     Объявляет — FAvaPlaybackTransitionEventEntry& EventEntry = InstanceEventEntries.Emplace_GetRef(InPlayable->GetInstanceId(), InTransitionFlags);
518     Вызывает PlaybackServer->SendPlayableTransitionEvent(TransitionId, EventEntry, ChannelName, ClientName)
521   Если (EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::StopPlayable))
524     Если (PlayableTransition->IsEnterPlayable(InPlayable))
526       Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Playback Transition {%ls} Error: An \"enter\" playable is being discarded for instance {%ls}.", *GetBriefFrameInfo(), *GetPrettyTransitionInfo(), *GetPrettyPlaybackInstanceInfo(Instance.Get()))
532     Объявляет — const EAvaPlaybackStopOptions PlaybackStopOptions = bUnloadDiscardedInstances ? EAvaPlaybackStopOptions::Default | EAvaPlaybackStopOptions::Unload : EAvaPlaybackStopOptions::Default;
534     Вызывает Instance->GetPlayback()->Stop(PlaybackStopOptions)
536     Если (bUnloadDiscardedInstances)
538       Вызывает Instance->Unload()
540       Если (PlaybackServer)
542         Если (!PlaybackServer->RemoveActivePlaybackInstance(Instance->GetInstanceId()))
544           Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Playback Transition {%ls} Error: \"exit\" instance {%ls} was not found in server's active instances. ", *GetBriefFrameInfo(), *GetPrettyTransitionInfo(), *GetPrettyPlaybackInstanceInfo(Instance.Get()))
550     Иначе
552       Вызывает Instance->Recycle()
557 Если (EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::Finished))
559   Если (PlaybackServer)
561     Вызывает SendFinishTransitionEvent(*PlaybackServer, InTransitionFlags)
563   Вызывает Stop()
```

<a id="sym-836853"></a>

## UAvaPlaybackServerTransition::SendFinishTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 567 · function

```
void UAvaPlaybackServerTransition::SendFinishTransitionEvent(FAvaPlaybackServer & InPlaybackServer,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

AST · строки 567–575

```
570 Вызывает InstanceEventEntries.Add({FGuid(), InTransitionFlags})
573 Вызывает InPlaybackServer.SendPlayableTransitionEventMulti(TransitionId, MoveTemp(InstanceEventEntries), ChannelName, ClientName)
574 Записывает в bIsFinishedSent значение true
```

<a id="sym-836854"></a>

## UAvaPlaybackServerTransition::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 577 · function

```
void UAvaPlaybackServerTransition::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

AST · строки 577–583

```
579 Если (UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup())
581   Вызывает PlayableGroup->RegisterVisibilityConstraint(this)
```

<a id="sym-836855"></a>

## UAvaPlaybackServerTransition::MakePlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 585 · function

```
void UAvaPlaybackServerTransition::MakePlayableTransition()
```

AST · строки 585–634

```
587 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
588 Объявляет — using namespace UE::AvaPlayback::Utils;
590 Объявляет — FAvaPlayableTransitionBuilder TransitionBuilder;
592 Объявляет — auto AddInstancesToBuilder = [&TransitionBuilder, this](const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak, const TCHAR* InCategory, EAvaPlayableTransitionEntryRole InEntryRole, bool bInAllowMultipleAdd) { using namespace UE::AvaPlaybackServerTransition::Private; int32 ArrayIndex = 0; for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak) { if (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin()) { if (UAvaPlayable* Playable = GetPlayable(Instance.Get())) { const bool bPlayableAdded = TransitionBuilder.AddPlayable(Playable, InEntryRole, bInAllowMultipleAdd); if (InEntryRole == EAvaPlayableTransitionEntryRole::Enter && bPlayableAdded) { TransitionBuilder.AddEnterPlayableValues(EnterValues.IsValidIndex(ArrayIndex) ? EnterValues[ArrayIndex] : nullptr); } } else { // If this happens, likely the playable is not yet loaded. UE_LOGF(LogAvaPlaybackServer, Error, "%ls Playback Transition {%ls} Error: Failed to retrieve \"%ls\" playable for instance {%ls}.", *GetBriefFrameInfo(), *GetPrettyTransitionInfo(), InCategory, *GetPrettyPlaybackInstanceInfo(Instance.Get())); } } ++ArrayIndex; } };
621 Объявляет — constexpr bool bAllowMultipleAddEnter = false;
622 Объявляет — const bool bAllowMultipleAddPlaying = EnumHasAnyFlags(TransitionFlags, EAvaPlayableTransitionFlags::HasReusedPlayables);
623 Объявляет — constexpr bool bAllowMultipleAddExit = false;
625 Вызывает AddInstancesToBuilder(EnterPlaybackInstancesWeak, TEXT("Enter"), EAvaPlayableTransitionEntryRole::Enter, bAllowMultipleAddEnter)
626 Вызывает AddInstancesToBuilder(PlayingPlaybackInstancesWeak, TEXT("Playing"), EAvaPlayableTransitionEntryRole::Playing, bAllowMultipleAddPlaying)
627 Вызывает AddInstancesToBuilder(ExitPlaybackInstancesWeak, TEXT("Exit"), EAvaPlayableTransitionEntryRole::Exit, bAllowMultipleAddExit)
628 Записывает в PlayableTransition значение TransitionBuilder.MakeTransition(this, TransitionId)
630 Если (PlayableTransition)
632   Вызывает PlayableTransition->SetTransitionFlags(TransitionFlags)
```

<a id="sym-836856"></a>

## UAvaPlaybackServerTransition::MakePlayableTransition::__anon859055a30302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 594 · function

```
UAvaPlaybackServerTransition::MakePlayableTransition::__anon859055a30302(const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak, const TCHAR* InCategory, EAvaPlayableTransitionEntryRole InEntryRole, bool bInAllowMultipleAdd)
```

Лямбда AST · строки 594–619

```
592 Захват лямбды — [&TransitionBuilder, this]
595 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
596 Объявляет — int32 ArrayIndex = 0;
597 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
599   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin())
601     Если (UAvaPlayable* Playable = GetPlayable(Instance.Get()))
603       Объявляет — const bool bPlayableAdded = TransitionBuilder.AddPlayable(Playable, InEntryRole, bInAllowMultipleAdd);
604       Если (InEntryRole == EAvaPlayableTransitionEntryRole::Enter && bPlayableAdded)
606         Вызывает TransitionBuilder.AddEnterPlayableValues(EnterValues.IsValidIndex(ArrayIndex) ? EnterValues[ArrayIndex] : nullptr)
609     Иначе
612       Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Playback Transition {%ls} Error: Failed to retrieve \"%ls\" playable for instance {%ls}.", *GetBriefFrameInfo(), *GetPrettyTransitionInfo(), InCategory, *GetPrettyPlaybackInstanceInfo(Instance.Get()))
617   Операция — ++ArrayIndex
```

<a id="sym-836857"></a>

## UAvaPlaybackServerTransition::LogDetailedTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 636 · function

```
void UAvaPlaybackServerTransition::LogDetailedTransitionInfo() const
```

AST · строки 636–657

```
638 Объявляет — using namespace UE::AvaPlayback::Utils;
639 Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "%ls Playback Transition {%ls}:", *GetBriefFrameInfo(), *GetPrettyTransitionInfo())
641 Объявляет — auto LogInstances = [](const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak, const TCHAR* InCategory) { using namespace UE::AvaPlaybackServerTransition::Private; for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak) { if (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin()) { UE_LOGF(LogAvaPlaybackServer, Verbose, "- %ls Instance: {%ls}.", InCategory, *GetPrettyPlaybackInstanceInfo(Instance.Get())); } } };
654 Вызывает LogInstances(EnterPlaybackInstancesWeak, TEXT("Enter"))
655 Вызывает LogInstances(PlayingPlaybackInstancesWeak, TEXT("Playing"))
656 Вызывает LogInstances(ExitPlaybackInstancesWeak, TEXT("Exit"))
```

<a id="sym-836858"></a>

## UAvaPlaybackServerTransition::LogDetailedTransitionInfo::__anon859055a30402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 642 · function

```
UAvaPlaybackServerTransition::LogDetailedTransitionInfo::__anon859055a30402(const TArray<TWeakPtr<FAvaPlaybackInstance>>& InPlaybackInstancesWeak, const TCHAR* InCategory)
```

Лямбда AST · строки 642–652

```
641 Захват лямбды — []
643 Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
645 Перебор — for (const TWeakPtr<FAvaPlaybackInstance>& InstanceWeak : InPlaybackInstancesWeak)
647   Если (const TSharedPtr<FAvaPlaybackInstance> Instance = InstanceWeak.Pin())
649     Вызывает UE_LOGF(LogAvaPlaybackServer, Verbose, "- %ls Instance: {%ls}.", InCategory, *GetPrettyPlaybackInstanceInfo(Instance.Get()))
```

<a id="sym-836859"></a>

## UAvaPlaybackServerTransition::RegisterToPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 659 · function

```
void UAvaPlaybackServerTransition::RegisterToPlayableTransitionEvent()
```

AST · строки 659–663

```
661 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
662 Вызывает UAvaPlayable::OnTransitionEvent().AddUObject(this, &UAvaPlaybackServerTransition::OnTransitionEvent)
```

<a id="sym-836860"></a>

## UAvaPlaybackServerTransition::UnregisterFromPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 665 · function

```
void UAvaPlaybackServerTransition::UnregisterFromPlayableTransitionEvent() const
```

AST · строки 665–668

```
667 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
```

<a id="sym-836861"></a>

## UAvaPlaybackServerTransition::AddPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 670 · function

```
bool UAvaPlaybackServerTransition::AddPlaybackInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance,TArray<TWeakPtr<FAvaPlaybackInstance>> & OutPlaybackInstancesWeak)
```

AST · строки 670–680

```
672 Если (!InPlaybackInstance)
674   Возвращает false
677 Вызывает OutPlaybackInstancesWeak.Add(InPlaybackInstance)
678 Вызывает UpdateChannelName(InPlaybackInstance.Get())
679 Возвращает true
```

<a id="sym-836862"></a>

## UAvaPlaybackServerTransition::UpdateChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.cpp, строка 682 · function

```
void UAvaPlaybackServerTransition::UpdateChannelName(const FAvaPlaybackInstance * InPlaybackInstance)
```

AST · строки 682–701

```
684 Если (ChannelName.IsNone())
686   Записывает в ChannelName значение InPlaybackInstance->GetChannelFName()
688 Иначе
690   Объявляет — using namespace UE::AvaPlaybackServerTransition::Private;
691   Объявляет — using namespace UE::AvaPlayback::Utils;
694   Если (ChannelName != InPlaybackInstance->GetChannelFName())
696     Вызывает UE_LOGF(LogAvaPlaybackServer, Error, "%ls Playback Transition {%ls}: Adding Playback Instance {%ls} in a different channel than previous playback instance (\"%ls\").", *GetBriefFrameInfo(), *GetPrettyTransitionInfo(), *GetPrettyPlaybackInstanceInfo(InPlaybackInstance), *ChannelName.ToString())
```

<a id="sym-836863"></a>

## UAvaPlaybackServerTransition::MakeNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 34 · prototype

```
UAvaPlaybackServerTransition * UAvaPlaybackServerTransition::MakeNew(const TSharedPtr<FAvaPlaybackServer> & InPlaybackServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836831)

<a id="sym-836864"></a>

## UAvaPlaybackServerTransition::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 36 · function

```
void UAvaPlaybackServerTransition::SetChannelName(const FName & InChannelName)
```

Выполняет присваивание ChannelName из InChannelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в ChannelName значение InChannelName
```

<a id="sym-836865"></a>

## UAvaPlaybackServerTransition::SetTransitionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 37 · function

```
void UAvaPlaybackServerTransition::SetTransitionId(const FGuid & InTransitionId)
```

Выполняет присваивание TransitionId из InTransitionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в TransitionId значение InTransitionId
```

<a id="sym-836866"></a>

## UAvaPlaybackServerTransition::SetClientName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 38 · function

```
void UAvaPlaybackServerTransition::SetClientName(const FString & InClientName)
```

Выполняет присваивание ClientName из InClientName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в ClientName значение InClientName
```

<a id="sym-836867"></a>

## UAvaPlaybackServerTransition::SetUnloadDiscardedInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 39 · function

```
void UAvaPlaybackServerTransition::SetUnloadDiscardedInstances(bool bInUnloadDiscardedInstances)
```

Выполняет присваивание bUnloadDiscardedInstances из bInUnloadDiscardedInstances. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bUnloadDiscardedInstances значение bInUnloadDiscardedInstances
```

<a id="sym-836868"></a>

## UAvaPlaybackServerTransition::SetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 40 · function

```
void UAvaPlaybackServerTransition::SetTransitionFlags(EAvaPlayableTransitionFlags InTransitionFlags)
```

Выполняет присваивание TransitionFlags из InTransitionFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в TransitionFlags значение InTransitionFlags
```

<a id="sym-836869"></a>

## UAvaPlaybackServerTransition::AddPendingEnterInstanceIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 41 · prototype

```
void UAvaPlaybackServerTransition::AddPendingEnterInstanceIds(const TArray<FGuid> & InInstanceIds)
```

[Разбор связанной реализации](symbols-0837.md#sym-836832)

<a id="sym-836870"></a>

## UAvaPlaybackServerTransition::AddPendingPlayingInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 42 · prototype

```
void UAvaPlaybackServerTransition::AddPendingPlayingInstanceId(const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836833)

<a id="sym-836871"></a>

## UAvaPlaybackServerTransition::AddPendingExitInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 43 · prototype

```
void UAvaPlaybackServerTransition::AddPendingExitInstanceId(const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836834)

<a id="sym-836872"></a>

## UAvaPlaybackServerTransition::SetEnterValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 44 · prototype

```
void UAvaPlaybackServerTransition::SetEnterValues(const TArray<FAvaPlayableRemoteControlValues> & InEnterValues)
```

[Разбор связанной реализации](symbols-0837.md#sym-836835)

<a id="sym-836873"></a>

## UAvaPlaybackServerTransition::AddEnterInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 45 · prototype

```
bool UAvaPlaybackServerTransition::AddEnterInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836836)

<a id="sym-836874"></a>

## UAvaPlaybackServerTransition::AddPlayingInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 46 · prototype

```
bool UAvaPlaybackServerTransition::AddPlayingInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836837)

<a id="sym-836875"></a>

## UAvaPlaybackServerTransition::AddExitInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 47 · prototype

```
bool UAvaPlaybackServerTransition::AddExitInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836838)

<a id="sym-836876"></a>

## UAvaPlaybackServerTransition::TryResolveInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 49 · prototype

```
void UAvaPlaybackServerTransition::TryResolveInstances(const FAvaPlaybackServer & InPlaybackServer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836839)

<a id="sym-836877"></a>

## UAvaPlaybackServerTransition::ContainsInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 51 · prototype

```
bool UAvaPlaybackServerTransition::ContainsInstance(const FGuid & InInstanceId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836840)

<a id="sym-836878"></a>

## UAvaPlaybackServerTransition::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 54 · prototype

```
bool UAvaPlaybackServerTransition::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836841)

Комментарий исходника

```
~ Begin IAvaPlayableVisibilityConstraint
```

<a id="sym-836879"></a>

## UAvaPlaybackServerTransition::CanStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 58 · prototype

```
bool UAvaPlaybackServerTransition::CanStart(bool & bOutShouldDiscard)
```

[Разбор связанной реализации](symbols-0837.md#sym-836842)

Комментарий исходника

```
~ Begin UAvaPlaybackTransition
```

<a id="sym-836880"></a>

## UAvaPlaybackServerTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 59 · prototype

```
void UAvaPlaybackServerTransition::Start()
```

[Разбор связанной реализации](symbols-0837.md#sym-836843)

<a id="sym-836881"></a>

## UAvaPlaybackServerTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 60 · prototype

```
void UAvaPlaybackServerTransition::Stop()
```

[Разбор связанной реализации](symbols-0837.md#sym-836846)

<a id="sym-836882"></a>

## UAvaPlaybackServerTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 61 · prototype

```
bool UAvaPlaybackServerTransition::IsRunning() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836847)

<a id="sym-836883"></a>

## UAvaPlaybackServerTransition::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 65 · function

```
FName UAvaPlaybackServerTransition::GetChannelName() const
```

AST · строки 65–65

```
65 Возвращает ChannelName
```

<a id="sym-836884"></a>

## UAvaPlaybackServerTransition::GetPrettyTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 67 · prototype

```
FString UAvaPlaybackServerTransition::GetPrettyTransitionInfo() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836848)

<a id="sym-836885"></a>

## UAvaPlaybackServerTransition::GetBriefTransitionDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 68 · prototype

```
FString UAvaPlaybackServerTransition::GetBriefTransitionDescription() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836849)

<a id="sym-836886"></a>

## UAvaPlaybackServerTransition::Start_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 72 · prototype

```
void UAvaPlaybackServerTransition::Start_Synchronized()
```

[Разбор связанной реализации](symbols-0837.md#sym-836845)

Комментарий исходника

```
Implementation of the Start function intended to be synchronized on cluster.
```

<a id="sym-836887"></a>

## UAvaPlaybackServerTransition::FindInstanceForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 74 · prototype

```
TSharedPtr<FAvaPlaybackInstance> UAvaPlaybackServerTransition::FindInstanceForPlayable(const UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0837.md#sym-836851)

<a id="sym-836888"></a>

## UAvaPlaybackServerTransition::OnTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 76 · prototype

```
void UAvaPlaybackServerTransition::OnTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0837.md#sym-836852)

<a id="sym-836889"></a>

## UAvaPlaybackServerTransition::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 77 · prototype

```
void UAvaPlaybackServerTransition::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0837.md#sym-836854)

<a id="sym-836890"></a>

## UAvaPlaybackServerTransition::MakePlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 79 · prototype

```
void UAvaPlaybackServerTransition::MakePlayableTransition()
```

[Разбор связанной реализации](symbols-0837.md#sym-836855)

<a id="sym-836891"></a>

## UAvaPlaybackServerTransition::LogDetailedTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 81 · prototype

```
void UAvaPlaybackServerTransition::LogDetailedTransitionInfo() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836857)

<a id="sym-836892"></a>

## UAvaPlaybackServerTransition::RegisterToPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 83 · prototype

```
void UAvaPlaybackServerTransition::RegisterToPlayableTransitionEvent()
```

[Разбор связанной реализации](symbols-0837.md#sym-836859)

<a id="sym-836893"></a>

## UAvaPlaybackServerTransition::UnregisterFromPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 84 · prototype

```
void UAvaPlaybackServerTransition::UnregisterFromPlayableTransitionEvent() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836860)

<a id="sym-836894"></a>

## UAvaPlaybackServerTransition::AddPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 86 · prototype

```
bool UAvaPlaybackServerTransition::AddPlaybackInstance(const TSharedPtr<FAvaPlaybackInstance> & InPlaybackInstance,TArray<TWeakPtr<FAvaPlaybackInstance>> & OutPlaybackInstancesWeak)
```

[Разбор связанной реализации](symbols-0837.md#sym-836861)

<a id="sym-836895"></a>

## UAvaPlaybackServerTransition::UpdateChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 87 · prototype

```
void UAvaPlaybackServerTransition::UpdateChannelName(const FAvaPlaybackInstance * InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0837.md#sym-836862)

<a id="sym-836896"></a>

## UAvaPlaybackServerTransition::SendFinishTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackServerTransition.h, строка 89 · prototype

```
void UAvaPlaybackServerTransition::SendFinishTransitionEvent(FAvaPlaybackServer & InPlaybackServer,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0837.md#sym-836853)

<a id="sym-836897"></a>

## UAvaPlaybackTransition::CanStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 24 · function

```
bool UAvaPlaybackTransition::CanStart(bool & bOutShouldDiscard)
```

AST · строки 24–24

```
24 Записывает в bOutShouldDiscard значение true
24 Возвращает false
```

<a id="sym-836898"></a>

## UAvaPlaybackTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 30 · function

```
void UAvaPlaybackTransition::Start()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-836899"></a>

## UAvaPlaybackTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 33 · function

```
void UAvaPlaybackTransition::Stop()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-836900"></a>

## UAvaPlaybackTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 36 · function

```
bool UAvaPlaybackTransition::IsRunning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-836901"></a>

## UAvaPlaybackTransition::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 39 · function

```
bool UAvaPlaybackTransition::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-836902"></a>

## UAvaPlaybackTransition::GetTransitionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/Transition/AvaPlaybackTransition.h, строка 43 · function

```
const FGuid & UAvaPlaybackTransition::GetTransitionId() const
```

Границы Ctags · строки 43–43

```
43 Возвращает TransitionId
```

<a id="sym-836903"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaRundown)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-836904"></a>

## FAvaRundownPageCollection::Empty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 33 · function

```
void FAvaRundownPageCollection::Empty(UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 33–52

```
35 Объявляет — TArray<int32> PageIds;
36 Если (InRundown->GetOnPageListChanged().IsBound() && Pages.IsEmpty() == false)
38   Вызывает PageIds.Reserve(Pages.Num())
39   Перебор — for (const FAvaRundownPage& Page : Pages)
41     Вызывает PageIds.Add(Page.GetPageId())
45 Вызывает Pages.Empty()
46 Вызывает PageIndices.Empty()
48 Если (PageIds.IsEmpty() == false)
50   Вызывает InRundown->GetOnPageListChanged().Broadcast({InRundown, InPageListReference, EAvaRundownPageListChange::RemovedPages, PageIds})
```

<a id="sym-836905"></a>

## UE::AvaMedia::Rundown::Private::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 56 · function

```
FString UE::AvaMedia::Rundown::Private::ToString(const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 56–61

```
58 Возвращает FString::Printf(TEXT("{ Type: %s, Id: %s"), *StaticEnum<EAvaRundownPageListType>()->GetNameStringByValue((int64)InPageListReference.Type), *InPageListReference.SubListId.ToString())
```

<a id="sym-836906"></a>

## UAvaRundown::UAvaRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 69 · function

```
UAvaRundown::UAvaRundown()
```

AST · строки 69–77

```
71 Если (!HasAnyFlags(RF_ClassDefaultObject))
73   Ветка препроцессора — #if WITH_EDITOR
74     Вызывает FEditorDelegates::PrePIEEnded.AddUObject(this, &UAvaRundown::NotifyPIEEnded)
```

<a id="sym-836907"></a>

## UAvaRundown::~UAvaRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 79 · prototype

```
UAvaRundown::~UAvaRundown()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-836908"></a>

## UAvaRundown::GenerateUniquePageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 81 · function

```
int32 UAvaRundown::GenerateUniquePageId(int32 InReferencePageId,int32 InIncrement) const
```

AST · строки 81–104

```
83 Если (InIncrement == 0)
85   Записывает в InIncrement значение 1
89 Объявляет — int32 UniquePageId = FMath::Max(0, InReferencePageId);
92 Цикл с условием — while (!IsPageIdUnique(UniquePageId))
94   Обновляет UniquePageId операцией += с InIncrement
97   Если (UniquePageId < 0 && InIncrement < 0)
99     Возвращает GenerateUniquePageId(InReferencePageId, -InIncrement)
103 Возвращает UniquePageId
```

<a id="sym-836909"></a>

## UAvaRundown::GenerateUniquePageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 106 · function

```
int32 UAvaRundown::GenerateUniquePageId(const FAvaRundownPageIdGeneratorParams & InParams) const
```

Возвращает результат GenerateUniquePageId с аргументами InParams.ReferenceId, InParams.Increment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GenerateUniquePageId(InParams.ReferenceId, InParams.Increment)
```

<a id="sym-836910"></a>

## UAvaRundown::RefreshPageIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 111 · function

```
void UAvaRundown::RefreshPageIndices()
```

AST · строки 111–115

```
113 Вызывает TemplatePages.RefreshPageIndices()
114 Вызывает InstancedPages.RefreshPageIndices()
```

<a id="sym-836911"></a>

## UAvaRundown::RefreshSubListIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 117 · function

```
void UAvaRundown::RefreshSubListIndices()
```

AST · строки 117–124

```
119 Вызывает SubListIndices.Empty(SubLists.Num())
120 Цикл — for (int32 Index = 0; Index < SubLists.Num(); ++Index)
122   Вызывает SubListIndices.Add(SubLists[Index].Id, Index)
```

<a id="sym-836912"></a>

## UE::AvaMedia::Rundown::Private::OnPostLoadPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 128 · function

```
void UE::AvaMedia::Rundown::Private::OnPostLoadPages(TArray<FAvaRundownPage> & InPages)
```

AST · строки 128–134

```
130 Перебор — for (FAvaRundownPage& Page : InPages)
132   Вызывает Page.PostLoad()
```

<a id="sym-836913"></a>

## UE::AvaMedia::Rundown::Private::CollectReferencedAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 139 · function

```
void UE::AvaMedia::Rundown::Private::CollectReferencedAssetPaths(const TArray<FAvaRundownPage> & InPages,TSet<FSoftObjectPath> & OutReferencedPaths)
```

AST · строки 139–148

```
141 Перебор — for (const FAvaRundownPage& Page : InPages)
144   Объявляет — const FAvaPlayableRemoteControlValues& Values = Page.GetRemoteControlValues();
145   Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values.EntityValues, OutReferencedPaths)
146   Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values.ControllerValues, OutReferencedPaths)
```

<a id="sym-836914"></a>

## UAvaRundown::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 151 · function

```
void UAvaRundown::BeginDestroy()
```

AST · строки 151–158

```
153 Вызывает Super::BeginDestroy()
155 Ветка препроцессора — #if WITH_EDITOR
156   Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
```

<a id="sym-836915"></a>

## UAvaRundown::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 160 · function

```
void UAvaRundown::PostLoad()
```

AST · строки 160–183

```
162 Вызывает UObject::PostLoad()
164 Если (!Pages_DEPRECATED.IsEmpty())
166   Вызывает AddPagesFromTemplates(AddTemplates(Pages_DEPRECATED))
167   Вызывает Pages_DEPRECATED.Empty()
170 Вызывает UE::AvaMedia::Rundown::Private::OnPostLoadPages(TemplatePages.Pages)
171 Вызывает UE::AvaMedia::Rundown::Private::OnPostLoadPages(InstancedPages.Pages)
173 Перебор — for (FAvaRundownSubList& SubList : SubLists)
175   Если (!SubList.Id.IsValid())
177     Записывает в SubList.Id значение FGuid::NewGuid()
181 Вызывает RefreshSubListIndices()
182 Вызывает RefreshPageIndices()
```

<a id="sym-836916"></a>

## UAvaRundown::FPreUndoBackup::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 194 · function

```
const FAvaRundownPage & UAvaRundown::FPreUndoBackup::GetPage(int32 InPageId,const FAvaRundownPageCollection & InCollection)
```

Границы Ctags · строки 194–198

```
196 Объявляет — const int32 PageIndex = InCollection.GetPageIndex(InPageId);
197 Возвращает InCollection.Pages.IsValidIndex(PageIndex) ? InCollection.Pages[PageIndex] : FAvaRundownPage::NullPage
```

<a id="sym-836917"></a>

## UAvaRundown::FPreUndoBackup::NofifyPageValueChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 200 · function

```
void UAvaRundown::FPreUndoBackup::NofifyPageValueChanges(UAvaRundown * InRundown,const FAvaRundownPageCollection & InCollection,const FAvaRundownPageCollection & InOtherCollection)
```

AST · строки 200–222

```
202 Перебор — for (const FAvaRundownPage& Page : InCollection.Pages)
204   Объявляет — const FAvaRundownPage& BackupPage = GetPage(Page.GetPageId(), InOtherCollection);
205   Если (BackupPage.IsValidPage())
207     Объявляет — EAvaPlayableRemoteControlChanges ValueChanges = EAvaPlayableRemoteControlChanges::None;
208     Если (!BackupPage.GetRemoteControlValues().HasSameControllerValues(Page.GetRemoteControlValues()))
210       Обновляет ValueChanges операцией |= с EAvaPlayableRemoteControlChanges::ControllerValues
212     Если (!BackupPage.GetRemoteControlValues().HasSameEntityValues(Page.GetRemoteControlValues()))
214       Обновляет ValueChanges операцией |= с EAvaPlayableRemoteControlChanges::EntityValues
216     Если (ValueChanges != EAvaPlayableRemoteControlChanges::None)
218       Вызывает InRundown->NotifyPageRemoteControlValueChanged(Page.GetPageId(), ValueChanges)
```

<a id="sym-836918"></a>

## UAvaRundown::PreEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 225 · function

```
void UAvaRundown::PreEditUndo()
```

AST · строки 225–230

```
227 Записывает в PreUndoBackup значение MakePimpl<FPreUndoBackup>()
228 Записывает в PreUndoBackup->TemplatePages значение TemplatePages
229 Записывает в PreUndoBackup->InstancedPages значение InstancedPages
```

<a id="sym-836919"></a>

## UAvaRundown::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 232 · function

```
void UAvaRundown::PostEditUndo()
```

AST · строки 232–256

```
234 Вызывает UObject::PostEditUndo()
237 Вызывает RefreshPageIndices()
238 Вызывает RefreshSubListIndices()
240 Вызывает GetOnPageListChanged().Broadcast({this, TemplatePageList, EAvaRundownPageListChange::All, {}})
241 Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::All, {}})
243 Перебор — for (const FAvaRundownSubList& SubList : SubLists)
245   Вызывает GetOnPageListChanged().Broadcast({this, CreateSubListReference(SubList), EAvaRundownPageListChange::All, {}})
248 Вызывает GetOnActiveListChanged().Broadcast()
250 Если (PreUndoBackup)
252   Вызывает FPreUndoBackup::NofifyPageValueChanges(this, TemplatePages, PreUndoBackup->TemplatePages)
253   Вызывает FPreUndoBackup::NofifyPageValueChanges(this, InstancedPages, PreUndoBackup->InstancedPages)
254   Вызывает PreUndoBackup.Reset()
```

<a id="sym-836920"></a>

## UAvaRundown::OnCookEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 258 · function

```
void UAvaRundown::OnCookEvent(UE::Cook::ECookEvent InCookEvent,UE::Cook::FCookEventContext & InCookContext)
```

AST · строки 258–286

```
260 Вызывает Super::OnCookEvent(InCookEvent, InCookContext)
262 Если (InCookEvent == UE::Cook::ECookEvent::PlatformCookDependencies)
264   Объявляет — TSet<FSoftObjectPath> ReferencedPaths;
265   Вызывает UE::AvaMedia::Rundown::Private::CollectReferencedAssetPaths(TemplatePages.Pages, ReferencedPaths)
266   Вызывает UE::AvaMedia::Rundown::Private::CollectReferencedAssetPaths(InstancedPages.Pages, ReferencedPaths)
268   Объявляет — TSet<FName> ReferencedPackages;
269   Вызывает Algo::Transform(ReferencedPaths, ReferencedPackages, [](const FSoftObjectPath& InPath){ return InPath.GetLongPackageFName(); })
272   Перебор — for (const FName PackageName : ReferencedPackages)
274     Вызывает InCookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::Package(PackageName))
277   Если (InCookContext.IsCooking())
280     Перебор — for (const FSoftObjectPath& ObjectPath : ReferencedPaths)
282       Вызывает InCookContext.AddRuntimeDependency(ObjectPath)
```

<a id="sym-836921"></a>

## UAvaRundown::OnCookEvent::__anon1f502c730102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 269 · function

```
UAvaRundown::OnCookEvent::__anon1f502c730102(const FSoftObjectPath& InPath)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает InPath.GetLongPackageFName()
```

<a id="sym-836922"></a>

## UAvaRundown::IsEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 290 · function

```
bool UAvaRundown::IsEmpty() const
```

AST · строки 290–293

```
292 Возвращает TemplatePages.Pages.IsEmpty() && InstancedPages.Pages.IsEmpty()
```

<a id="sym-836923"></a>

## UAvaRundown::Empty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 295 · function

```
bool UAvaRundown::Empty()
```

AST · строки 295–314

```
297 Если (IsPlaying())
299   Возвращает false
304 Если (HasActiveSubList())
306   Вызывает SetActivePageList(InstancePageList)
309 Вызывает SubLists.Empty()
310 Вызывает InstancedPages.Empty(this, InstancePageList)
311 Вызывает TemplatePages.Empty(this, TemplatePageList)
313 Возвращает true
```

<a id="sym-836924"></a>

## UAvaRundown::AddTemplateInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 316 · function

```
int32 UAvaRundown::AddTemplateInternal(const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams,const TFunctionRef<bool (FAvaRundownPage &)> InSetupTemplateFunction)
```

AST · строки 316–337

```
318 Если (!CanAddPage())
320   Возвращает FAvaRundownPage::InvalidPageId
322 Объявляет — const int32 TemplateId = GenerateUniquePageId(InIdGeneratorParams);
323 Объявляет — FAvaRundownPage NewTemplate(TemplateId);
325 Если (!InSetupTemplateFunction(NewTemplate))
327   Возвращает FAvaRundownPage::InvalidPageId
330 Вызывает TemplatePages.Pages.Emplace(MoveTemp(NewTemplate))
332 Вызывает RefreshPageIndices()
334 Вызывает GetOnPageListChanged().Broadcast({this, TemplatePageList, EAvaRundownPageListChange::AddedPages, {TemplateId}})
336 Возвращает TemplateId
```

<a id="sym-836925"></a>

## UAvaRundown::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 339 · function

```
int32 UAvaRundown::AddTemplate(const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams)
```

AST · строки 339–342

```
341 Возвращает AddTemplateInternal(InIdGeneratorParams, [](FAvaRundownPage&){return true;})
```

<a id="sym-836926"></a>

## UAvaRundown::AddTemplate::__anon1f502c730202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 341 · function

```
UAvaRundown::AddTemplate::__anon1f502c730202(FAvaRundownPage&)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — []
341 Возвращает true
```

<a id="sym-836927"></a>

## UAvaRundown::AddComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 344 · function

```
int32 UAvaRundown::AddComboTemplate(const TArray<int32> & InTemplateIds,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams)
```

AST · строки 344–351

```
346 Возвращает AddTemplateInternal(InIdGeneratorParams, [&InTemplateIds](FAvaRundownPage& InNewTemplate) { InNewTemplate.CombinedTemplateIds = InTemplateIds; return true; })
```

<a id="sym-836928"></a>

## UAvaRundown::AddComboTemplate::__anon1f502c730302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 347 · function

```
UAvaRundown::AddComboTemplate::__anon1f502c730302(FAvaRundownPage& InNewTemplate)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — [&InTemplateIds]
348 Записывает в InNewTemplate.CombinedTemplateIds значение InTemplateIds
349 Возвращает true
```

<a id="sym-836929"></a>

## UAvaRundown::ValidateTemplateIdsForComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 353 · function

```
TArray<int32> UAvaRundown::ValidateTemplateIdsForComboTemplate(const TArray<int32> & InTemplateIds,FOutputDevice & InErrorLog)
```

AST · строки 353–406

```
355 Объявляет — TSet<FAvaTagId> LayerIds;
356 Объявляет — TArray<int32> TemplateIds;
357 Вызывает TemplateIds.Reserve(InTemplateIds.Num())
358 Объявляет — FAvaPlayableRemoteControlValues MergedValues;
360 Перебор — for (const int32 SelectedPageId : InTemplateIds)
362   Объявляет — const FAvaRundownPage& Page = GetPage(SelectedPageId);
363   Если (!Page.IsValidPage())
365     Вызывает InErrorLog.Logf(TEXT("Template %d is not valid."), SelectedPageId)
366     Переходит к следующей итерации — continue;
368   Если (!Page.IsTemplate())
370     Вызывает InErrorLog.Logf(TEXT("Page %d is not a template."), SelectedPageId)
371     Переходит к следующей итерации — continue;
373   Если (Page.IsComboTemplate())
375     Вызывает InErrorLog.Logf(TEXT("Template %d is already a combo template."), SelectedPageId)
376     Переходит к следующей итерации — continue;
378   Если (!Page.HasTransitionLogic(this))
380     Вызывает InErrorLog.Logf(TEXT("Template %d doesn't have transition logic."), SelectedPageId)
381     Переходит к следующей итерации — continue;
383   Если (!Page.GetTransitionLayer(this).IsValid())
385     Вызывает InErrorLog.Logf(TEXT("Template %d doesn't have a valid transition logic layer."), SelectedPageId)
386     Переходит к следующей итерации — continue;
388   Если (LayerIds.Contains(Page.GetTransitionLayer(this).TagId))
390     Вызывает InErrorLog.Logf(TEXT("Template %d's layer %s is already in the selection."), SelectedPageId, *Page.GetTransitionLayer(this).ToString())
391     Переходит к следующей итерации — continue;
395   Если (MergedValues.HasIdCollisions(Page.GetRemoteControlValues()))
397     Вызывает InErrorLog.Logf(TEXT("Template %d's RemoteControl values have Id collisions with other templates in the selection."), SelectedPageId)
398     Переходит к следующей итерации — continue;
401   Вызывает MergedValues.Merge(Page.GetRemoteControlValues())
402   Вызывает LayerIds.Add(Page.GetTransitionLayer(this).TagId)
403   Вызывает TemplateIds.Add(Page.GetPageId())
405 Возвращает TemplateIds
```

<a id="sym-836930"></a>

## UAvaRundown::AddTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 408 · function

```
TArray<int32> UAvaRundown::AddTemplates(const TArray<FAvaRundownPage> & InSourceTemplates)
```

AST · строки 408–438

```
410 Если (!CanAddPage() || InSourceTemplates.IsEmpty())
412   Возвращает {}
415 Объявляет — TArray<int32> OutTemplateIds;
416 Вызывает OutTemplateIds.Reserve(InSourceTemplates.Num())
418 Перебор — for (const FAvaRundownPage& SourceTemplate : InSourceTemplates)
421   Объявляет — int32 NewTemplateId = GenerateUniquePageId(SourceTemplate.GetPageId());
424   Объявляет — const int32 Index = TemplatePages.Pages.Add(SourceTemplate);
425   Записывает в TemplatePages.Pages[Index].PageId значение NewTemplateId
426   Записывает в TemplatePages.Pages[Index].TemplateId значение FAvaRundownPage::InvalidPageId
427   Вызывает TemplatePages.PageIndices.Emplace(NewTemplateId, Index)
429   Вызывает OutTemplateIds.Add(NewTemplateId)
432 Если (!OutTemplateIds.IsEmpty())
434   Вызывает GetOnPageListChanged().Broadcast({this, TemplatePageList, EAvaRundownPageListChange::AddedPages, OutTemplateIds})
437 Возвращает OutTemplateIds
```

<a id="sym-836931"></a>

## UAvaRundown::AddPagesFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 440 · function

```
TArray<int32> UAvaRundown::AddPagesFromTemplates(const TArray<int32> & InTemplateIds)
```

AST · строки 440–471

```
442 Объявляет — TArray<int32> OutPageIds;
443 Вызывает OutPageIds.Reserve(InTemplateIds.Num())
445 Объявляет — FAvaRundownPageIdGeneratorParams IdGeneratorParams;
449 Объявляет — int32 LastInstancedPageId = 0;
450 Перебор — for (const FAvaRundownPage& Page : InstancedPages.Pages)
452   Записывает в LastInstancedPageId значение FMath::Max(LastInstancedPageId, Page.GetPageId())
454 Записывает в IdGeneratorParams.ReferenceId значение LastInstancedPageId
457 Перебор — for (const int32& TemplateId : InTemplateIds)
459   Объявляет — const int32 NewId = AddPageFromTemplateInternal(TemplateId, IdGeneratorParams);
460   Если (NewId != FAvaRundownPage::InvalidPageId)
462     Вызывает OutPageIds.Add(NewId)
463     Записывает в IdGeneratorParams.ReferenceId значение NewId
467 Вызывает RefreshPageIndices()
468 Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::AddedPages, OutPageIds})
470 Возвращает OutPageIds
```

<a id="sym-836932"></a>

## UAvaRundown::AddPageFromTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 473 · function

```
int32 UAvaRundown::AddPageFromTemplate(int32 InTemplateId,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams,const FAvaRundownPageInsertPosition & InInsertAt)
```

AST · строки 473–484

```
475 Объявляет — const int32 NewId = AddPageFromTemplateInternal(InTemplateId, InIdGeneratorParams, InInsertAt);
477 Если (NewId != FAvaRundownPage::InvalidPageId)
479   Вызывает RefreshPageIndices()
480   Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::AddedPages, {NewId}})
483 Возвращает NewId
```

<a id="sym-836933"></a>

## UAvaRundown::CanAddPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 486 · function

```
bool UAvaRundown::CanAddPage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 486–492

```
491 Возвращает true
```

<a id="sym-836934"></a>

## UAvaRundown::CanChangePageOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 494 · function

```
bool UAvaRundown::CanChangePageOrder() const
```

AST · строки 494–497

```
496 Возвращает !IsPlaying()
```

<a id="sym-836935"></a>

## UAvaRundown::ChangePageOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 499 · function

```
bool UAvaRundown::ChangePageOrder(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIndices)
```

AST · строки 499–562

```
501 Объявляет — TSet<int32> MovedIndices;
504 Если (InPageListReference.Type != EAvaRundownPageListType::View)
506   Объявляет — FAvaRundownPageCollection& Collection = InPageListReference.Type == EAvaRundownPageListType::Template ? TemplatePages : InstancedPages;
507   Объявляет — TArray<FAvaRundownPage> NewPages;
508   Вызывает NewPages.Reserve(Collection.Pages.Num())
510   Перебор — for (int32 PageIndex : InPageIndices)
512     Вызывает NewPages.Add(MoveTemp(Collection.Pages[PageIndex]))
513     Вызывает MovedIndices.Add(PageIndex)
517   Цикл — for (int32 PageIndex = 0; PageIndex < Collection.Pages.Num(); ++PageIndex)
519     Если (!MovedIndices.Contains(PageIndex))
521       Вызывает NewPages.Add(MoveTemp(Collection.Pages[PageIndex]))
525   Записывает в Collection.Pages значение NewPages
526   Вызывает Collection.PageIndices.Empty()
527   Вызывает RefreshPageIndices()
529   Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::ReorderedPageView, {}})
531   Возвращает true
534 Если (IsValidSubList(InPageListReference))
536   Объявляет — FAvaRundownSubList& SubList = GetSubList(InPageListReference);
537   Объявляет — TArray<int32> NewIndices;
538   Вызывает NewIndices.Reserve(SubList.PageIds.Num())
540   Перебор — for (int32 PageIndex : InPageIndices)
542     Вызывает NewIndices.Add(SubList.PageIds[PageIndex])
543     Вызывает MovedIndices.Add(PageIndex)
547   Цикл — for (int32 PageIndex = 0; PageIndex < SubList.PageIds.Num(); ++PageIndex)
549     Если (!MovedIndices.Contains(PageIndex))
551       Вызывает NewIndices.Add(SubList.PageIds[PageIndex])
555   Записывает в SubList.PageIds значение NewIndices
556   Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::ReorderedPageView, {}})
558   Возвращает true
561 Возвращает false
```

<a id="sym-836936"></a>

## UAvaRundown::RemovePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 564 · function

```
bool UAvaRundown::RemovePage(int32 InPageId)
```

AST · строки 564–567

```
566 Возвращает RemovePages({InPageId}) > 0
```

<a id="sym-836937"></a>

## UAvaRundown::CanRemovePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 569 · function

```
bool UAvaRundown::CanRemovePage(int32 InPageId) const
```

Возвращает результат CanRemovePages с аргументами {InPageId}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает CanRemovePages({InPageId})
```

<a id="sym-836938"></a>

## UAvaRundown::RemovePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 574 · function

```
int32 UAvaRundown::RemovePages(const TArray<int32> & InPageIds)
```

AST · строки 574–698

```
576 Если (!CanRemovePages(InPageIds))
578   Возвращает 0
582 Объявляет — TArray<int32> TemplatesIndicesToRemove;
583 Объявляет — TSet<int32> InstancesToRemove;
585 Перебор — for (int32 PageId : InPageIds)
587   Объявляет — const int32* TemplateIdx = TemplatePages.PageIndices.Find(PageId);
588   Объявляет — const int32* InstanceIdx = InstancedPages.PageIndices.Find(PageId);
590   Если (TemplateIdx)
592     Если (TemplatePages.Pages[*TemplateIdx].Instances.IsEmpty() == false)
594       Вызывает InstancesToRemove.Append(TemplatePages.Pages[*TemplateIdx].Instances)
598     Перебор — for (const FAvaRundownPage& Page : InstancedPages.Pages)
600       Если (Page.TemplateId == PageId)
602         Вызывает InstancesToRemove.Add(Page.GetPageId())
606     Вызывает TemplatesIndicesToRemove.Add(*TemplateIdx)
607     Вызывает TemplatePages.PageIndices.Remove(PageId)
609   Иначе
609     Если (InstanceIdx)
611       Вызывает InstancesToRemove.Add(PageId)
613       Объявляет — const FAvaRundownPage& Instance = InstancedPages.Pages[*InstanceIdx];
615       Если (const int32* InstanceTemplateIdx = TemplatePages.PageIndices.Find(Instance.TemplateId))
617         Вызывает TemplatePages.Pages[*InstanceTemplateIdx].Instances.Remove(PageId)
622 Объявляет — TArray<int32> RemovedTemplateIds;
624 Если (TemplatesIndicesToRemove.IsEmpty() == false)
626   Вызывает TemplatesIndicesToRemove.Sort()
627   Вызывает RemovedTemplateIds.Reserve(TemplatesIndicesToRemove.Num())
629   Цикл — for (int32 TemplateIdx = TemplatesIndicesToRemove.Num() - 1; TemplateIdx >= 0; --TemplateIdx)
631     Вызывает RemovedTemplateIds.Add(TemplatePages.Pages[TemplatesIndicesToRemove[TemplateIdx]].PageId)
632     Вызывает TemplatePages.Pages.RemoveAt(TemplatesIndicesToRemove[TemplateIdx])
636 Если (InstancesToRemove.IsEmpty() == false)
639   Объявляет — TArray<int32> InstancesToRemoveIndices;
640   Вызывает InstancesToRemoveIndices.Reserve(InstancesToRemove.Num())
642   Перебор — for (int32 InstanceToRemove : InstancesToRemove)
644     Если (int32* InstanceIndexPtr = InstancedPages.PageIndices.Find(InstanceToRemove))
646       Вызывает InstancesToRemoveIndices.Add(*InstanceIndexPtr)
647       Вызывает InstancedPages.PageIndices.Remove(InstanceToRemove)
651   Вызывает InstancesToRemoveIndices.Sort()
653   Цикл — for (int32 RemoveIdx = InstancesToRemoveIndices.Num() - 1; RemoveIdx >= 0; --RemoveIdx)
655     Объявляет — const int32 InstanceToRemoveIdx = InstancesToRemoveIndices[RemoveIdx];
656     Вызывает InstancedPages.Pages.RemoveAt(InstanceToRemoveIdx)
660 Если (RemovedTemplateIds.IsEmpty() && InstancesToRemove.IsEmpty())
662   Возвращает 0
665 Вызывает RefreshPageIndices()
667 Если (!RemovedTemplateIds.IsEmpty())
669   Вызывает GetOnPageListChanged().Broadcast({this, TemplatePageList, EAvaRundownPageListChange::RemovedPages, RemovedTemplateIds})
672 Если (!InstancesToRemove.IsEmpty())
674   Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::RemovedPages, InstancesToRemove.Array()})
677 Перебор — for (FAvaRundownSubList& SubList : SubLists)
679   Объявляет — TArray<int32> RemovedInstanceIds;
680   Вызывает RemovedInstanceIds.Reserve(InstancesToRemove.Num())
682   Цикл — for (TArray<int32>::TIterator Iter(SubList.PageIds); Iter; ++Iter)
684     Если (InstancesToRemove.Contains(*Iter))
686       Вызывает RemovedInstanceIds.Add(*Iter)
687       Вызывает Iter.RemoveCurrent()
691   Если (!RemovedInstanceIds.IsEmpty())
693     Вызывает GetOnPageListChanged().Broadcast({this, CreateSubListReference(SubList), EAvaRundownPageListChange::RemovedPages, RemovedInstanceIds})
697 Возвращает RemovedTemplateIds.Num() + InstancesToRemove.Num()
```

<a id="sym-836939"></a>

## UAvaRundown::CanRemovePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 700 · function

```
bool UAvaRundown::CanRemovePages(const TArray<int32> & InPageIds) const
```

AST · строки 700–723

```
702 Перебор — for (int32 PageId : InPageIds)
704   Если (IsPagePlayingOrPreviewing(PageId))
706     Возвращает false
710   Объявляет — const FAvaRundownPage& Page = GetPage(PageId);
711   Если (Page.IsValidPage() && Page.IsTemplate())
713     Перебор — for (const int32 InstancePageId : Page.GetInstancedIds())
715       Если (IsPagePlayingOrPreviewing(InstancePageId))
717         Возвращает false
722 Возвращает InPageIds.Num() > 0
```

<a id="sym-836940"></a>

## UAvaRundown::RenumberPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 725 · function

```
bool UAvaRundown::RenumberPageIds(const TArray<int32> & InPageIds,const FAvaRundownPageIdGeneratorParams & InIdParams)
```

AST · строки 725–740

```
727 Объявляет — int32 CurrentId = InIdParams.ReferenceId;
729 Перебор — for (const int32 PageId : InPageIds)
731   Объявляет — const int32 NewId = GenerateUniquePageId(CurrentId, InIdParams.Increment);
734   Вызывает RenumberPageId(PageId, NewId)
736   Обновляет CurrentId операцией += с InIdParams.Increment
739 Возвращает true
```

<a id="sym-836941"></a>

## UAvaRundown::RenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 742 · function

```
bool UAvaRundown::RenumberPageId(int32 InPageId,int32 InNewPageId)
```

AST · строки 742–813

```
744 Если (!CanRenumberPageId(InPageId, InNewPageId))
746   Возвращает false
749 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
750 Вызывает check(Page.IsValidPage())
752 Записывает в Page.PageId значение InNewPageId
754 Объявляет — const int32* TemplateIdx = TemplatePages.PageIndices.Find(InPageId);
755 Объявляет — const int32* InstanceIdx = InstancedPages.PageIndices.Find(InPageId);
757 Если (TemplateIdx)
759   Объявляет — bool bFoundInstanceOfTemplate = false;
761   Перебор — for (const int32& InstancePageId : TemplatePages.Pages[*TemplateIdx].Instances)
763     Если (const int32* InstancePageIdx = InstancedPages.PageIndices.Find(InstancePageId))
765       Записывает в InstancedPages.Pages[*InstancePageIdx].TemplateId значение InNewPageId
766       Записывает в bFoundInstanceOfTemplate значение true
771   Перебор — for (FAvaRundownPage& InstancedPage : InstancedPages.Pages)
773     Если (InstancedPage.TemplateId == InPageId)
775       Записывает в InstancedPage.TemplateId значение InNewPageId
776       Записывает в bFoundInstanceOfTemplate значение true
779       Вызывает TemplatePages.Pages[*TemplateIdx].Instances.Add(InstancedPage.GetPageId())
783   Вызывает GetOnPageListChanged().Broadcast({this, TemplatePageList, EAvaRundownPageListChange::RenumberedPageId, {InNewPageId}})
785   Если (bFoundInstanceOfTemplate)
787     Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::RenumberedPageId, {InNewPageId}})
790 Иначе
790   Если (InstanceIdx)
792     Вызывает GetOnPageListChanged().Broadcast({this, InstancePageList, EAvaRundownPageListChange::RenumberedPageId, {InNewPageId}})
794     Перебор — for (FAvaRundownSubList& SubList : SubLists)
796       Объявляет — const int32 Index = SubList.PageIds.Find(InPageId);
798       Если (Index != INDEX_NONE)
800         Записывает в SubList.PageIds[Index] значение InNewPageId
801         Вызывает GetOnPageListChanged().Broadcast({this, CreateSubListReference(SubList), EAvaRundownPageListChange::RenumberedPageId, {InNewPageId}})
805   Иначе
807     Возвращает false
810 Вызывает RefreshPageIndices()
812 Возвращает true
```

<a id="sym-836942"></a>

## UAvaRundown::CanRenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 815 · function

```
bool UAvaRundown::CanRenumberPageId(int32 InPageId) const
```

AST · строки 815–822

```
818 Объявляет — const bool bPageIdValid = GetPage(InPageId).IsValidPage();
820 Возвращает !IsPagePlayingOrPreviewing(InPageId) && bPageIdValid
```

<a id="sym-836943"></a>

## UAvaRundown::CanRenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 824 · function

```
bool UAvaRundown::CanRenumberPageId(int32 InPageId,int32 InNewPageId) const
```

AST · строки 824–836

```
827 Объявляет — const bool bPageIdValid = GetPage(InPageId).IsValidPage();
830 Объявляет — const bool bNewPageIdAvailable = !GetPage(InNewPageId).IsValidPage();
832 Возвращает !IsPagePlayingOrPreviewing(InPageId) && InPageId != InNewPageId && bPageIdValid && bNewPageIdAvailable
```

<a id="sym-836944"></a>

## UAvaRundown::SetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 838 · function

```
bool UAvaRundown::SetRemoteControlEntityValue(int32 InPageId,const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

AST · строки 838–848

```
840 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
841 Если (Page.IsValidPage())
843   Вызывает Page.SetRemoteControlEntityValue(InId, InValue)
844   Вызывает NotifyPageRemoteControlValueChanged(InPageId, EAvaPlayableRemoteControlChanges::EntityValues)
845   Возвращает true
847 Возвращает false
```

<a id="sym-836945"></a>

## UAvaRundown::SetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 850 · function

```
bool UAvaRundown::SetRemoteControlControllerValue(int32 InPageId,const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

AST · строки 850–860

```
852 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
853 Если (Page.IsValidPage())
855   Вызывает Page.SetRemoteControlControllerValue(InId, InValue)
856   Вызывает NotifyPageRemoteControlValueChanged(InPageId, EAvaPlayableRemoteControlChanges::ControllerValues)
857   Возвращает true
859 Возвращает false
```

<a id="sym-836946"></a>

## UAvaRundown::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 862 · function

```
EAvaPlayableRemoteControlChanges UAvaRundown::UpdateRemoteControlValues(int32 InPageId,const FAvaPlayableRemoteControlValues & InRemoteControlValues,bool bInUpdateDefaults)
```

AST · строки 862–875

```
864 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
865 Если (Page.IsValidPage())
867   Объявляет — const EAvaPlayableRemoteControlChanges Changes = Page.UpdateRemoteControlValues(InRemoteControlValues, bInUpdateDefaults);
868   Если (Changes != EAvaPlayableRemoteControlChanges::None)
870     Вызывает NotifyPageRemoteControlValueChanged(InPageId, Changes)
872   Возвращает Changes
874 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-836947"></a>

## UAvaRundown::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 877 · function

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlValues(int32 InPageId,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 877–890

```
879 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
880 Если (Page.IsValidPage())
882   Объявляет — EAvaPlayableRemoteControlChanges Changes = Page.ResetRemoteControlValues(this, bInUseTemplateValues, bInIsDefault);
883   Если (Changes != EAvaPlayableRemoteControlChanges::None)
885     Вызывает NotifyPageRemoteControlValueChanged(InPageId, Changes)
887   Возвращает Changes
889 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-836948"></a>

## UAvaRundown::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 893 · function

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlControllerValue(int32 InPageId,const FGuid & InControllerId,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 893–906

```
895 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
896 Если (Page.IsValidPage())
898   Объявляет — EAvaPlayableRemoteControlChanges Changes = Page.ResetRemoteControlControllerValue(this, InControllerId, bInUseTemplateValues, bInIsDefault);
899   Если (Changes != EAvaPlayableRemoteControlChanges::None)
901     Вызывает NotifyPageRemoteControlValueChanged(InPageId, Changes)
903   Возвращает Changes
905 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-836949"></a>

## UAvaRundown::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 908 · function

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlEntityValue(int32 InPageId,const FGuid & InEntityId,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 908–921

```
910 Объявляет — FAvaRundownPage& Page = GetPage(InPageId);
911 Если (Page.IsValidPage())
913   Объявляет — EAvaPlayableRemoteControlChanges Changes = Page.ResetRemoteControlEntityValue(this, InEntityId, bInUseTemplateValues, bInIsDefault);
914   Если (Changes != EAvaPlayableRemoteControlChanges::None)
916     Вызывает NotifyPageRemoteControlValueChanged(InPageId, Changes)
918   Возвращает Changes
920 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-836950"></a>

## UAvaRundown::InvalidateManagedInstanceCacheForPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 923 · function

```
void UAvaRundown::InvalidateManagedInstanceCacheForPages(const TArray<int32> & InPageIds) const
```

AST · строки 923–944

```
925 Если (!IAvaMediaModule::IsModuleLoaded())
927   Завершает вызов без значения
930 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
932 Перебор — for (const int32 PageId : InPageIds)
934   Объявляет — const FAvaRundownPage& Page = GetPage(PageId);
936   Если (Page.IsValidPage())
938     Вызывает ManagedInstanceCache.InvalidateNoDelete(Page.GetAssetPath(this))
943 Вызывает ManagedInstanceCache.FinishPendingActions()
```

<a id="sym-836951"></a>

## UAvaRundown::UpdateAssetForPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 946 · function

```
void UAvaRundown::UpdateAssetForPages(const TArray<int32> & InPageIds,bool bInReimportPage)
```

AST · строки 946–963

```
948 Перебор — for (const int32 SelectedPageId : InPageIds)
950   Объявляет — FAvaRundownPage& Page = GetPage(SelectedPageId);
951   Если (!Page.IsValidPage())
953     Вызывает UE_LOGF(LogAvaRundown, Error, "Reimport asset failed: page id %d is not valid.", SelectedPageId)
954     Переходит к следующей итерации — continue;
956   Если (!Page.IsTemplate())
958     Вызывает UE_LOGF(LogAvaRundown, Error, "Reimport asset failed: page id %d is not a template.", SelectedPageId)
959     Переходит к следующей итерации — continue;
961   Вызывает Page.UpdateAsset(Page.GetAssetPath(this), bInReimportPage)
```

<a id="sym-836952"></a>

## UAvaRundown::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 965 · function

```
const FAvaRundownPage & UAvaRundown::GetPage(int32 InPageId) const
```

Границы Ctags · строки 965–978

```
967 Если (const int32* TemplateIdx = TemplatePages.PageIndices.Find(InPageId))
969   Возвращает TemplatePages.Pages[*TemplateIdx]
972 Если (const int32* InstancedIdx = InstancedPages.PageIndices.Find(InPageId))
974   Возвращает InstancedPages.Pages[*InstancedIdx]
977 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-836953"></a>

## UAvaRundown::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 980 · function

```
FAvaRundownPage & UAvaRundown::GetPage(int32 InPageId)
```

Границы Ctags · строки 980–993

```
982 Если (const int32* TemplateIdx = TemplatePages.PageIndices.Find(InPageId))
984   Возвращает TemplatePages.Pages[*TemplateIdx]
987 Если (const int32* InstancedIdx = InstancedPages.PageIndices.Find(InPageId))
989   Возвращает InstancedPages.Pages[*InstancedIdx]
992 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-836954"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 995 · function

```
const FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId,const FAvaRundownPageListReference & InPageListReference) const
```

Границы Ctags · строки 995–1034

```
997 Если (const int32* TemplateIdx = TemplatePages.PageIndices.Find(InPageId))
999   Если (TemplatePages.Pages.IsValidIndex((*TemplateIdx) + 1))
1001     Возвращает TemplatePages.Pages[(*TemplateIdx) + 1]
1003   Иначе
1003     Если (TemplatePages.Pages.IsEmpty() == false)
1005       Возвращает TemplatePages.Pages[0]
1009 Если (const int32* InstancedIdx = InstancedPages.PageIndices.Find(InPageId))
1011   Если (IsValidSubList(InPageListReference))
1013     Объявляет — const FAvaRundownSubList& SubList = GetSubList(InPageListReference);
1014     Объявляет — const int32 Index = SubList.PageIds.Find(InPageId);
1016     Если (Index != INDEX_NONE)
1018       Возвращает GetNextFromSubList(SubList.PageIds, Index)
1021     Если (SubList.PageIds.IsEmpty())
1023       Возвращает GetNextFromPages(InstancedPages.Pages, (*InstancedIdx))
1027   Если (InPageListReference.Type == EAvaRundownPageListType::Instance)
1029     Возвращает GetNextFromPages(InstancedPages.Pages, (*InstancedIdx))
1033 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-836955"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1036 · function

```
FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId,const FAvaRundownPageListReference & InPageListReference)
```

Границы Ctags · строки 1036–1075

```
1038 Если (const int32* TemplateIdx = TemplatePages.PageIndices.Find(InPageId))
1040   Если (TemplatePages.Pages.IsValidIndex((*TemplateIdx) + 1))
1042     Возвращает TemplatePages.Pages[(*TemplateIdx) + 1]
1044   Иначе
1044     Если (TemplatePages.Pages.IsEmpty() == false)
1046       Возвращает TemplatePages.Pages[0]
1050 Если (const int32* InstancedIdx = InstancedPages.PageIndices.Find(InPageId))
1052   Если (IsValidSubList(InPageListReference))
1054     Объявляет — const FAvaRundownSubList& SubList = GetSubList(InPageListReference);
1055     Объявляет — const int32 Index = SubList.PageIds.Find(InPageId);
1057     Если (Index != INDEX_NONE)
1059       Возвращает GetNextFromSubList(SubList.PageIds, Index)
1062     Если (SubList.PageIds.IsEmpty())
1064       Возвращает GetNextFromPages(InstancedPages.Pages, (*InstancedIdx))
1068   Если (InPageListReference.Type == EAvaRundownPageListType::Instance)
1070     Возвращает GetNextFromPages(InstancedPages.Pages, (*InstancedIdx))
1074 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-836956"></a>

## UAvaRundown::InitializePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1077 · function

```
void UAvaRundown::InitializePlaybackContext()
```

AST · строки 1077–1083

```
1079 Если (!PlaybackClientWatcher)
1081   Записывает в PlaybackClientWatcher значение MakePimpl<FAvaRundownPlaybackClientWatcher>(this)
```

<a id="sym-836957"></a>

## UAvaRundown::CanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1085 · function

```
bool UAvaRundown::CanClosePlaybackContext() const
```

AST · строки 1085–1090

```
1087 Объявляет — bool bResult = true;
1088 Вызывает OnCanClosePlaybackContext.Broadcast(this, bResult)
1089 Возвращает bResult
```

<a id="sym-836958"></a>

## UAvaRundown::ClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1092 · function

```
void UAvaRundown::ClosePlaybackContext(bool bInStopAllPages)
```

AST · строки 1092–1107

```
1094 Если (bInStopAllPages)
1096   Перебор — for (UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1098     Если (PagePlayer)
1100       Вызывает PagePlayer->Stop()
1103   Вызывает RemoveStoppedPagePlayers()
1106 Вызывает PlaybackClientWatcher.Reset()
```

<a id="sym-836959"></a>

## UAvaRundown::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1109 · function

```
bool UAvaRundown::IsPlaying() const
```

AST · строки 1109–1112

```
1111 Возвращает PagePlayers.Num() > 0
```

<a id="sym-836960"></a>

## UAvaRundown::IsPagePreviewing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1114 · function

```
bool UAvaRundown::IsPagePreviewing(int32 InPageId) const
```

AST · строки 1114–1120

```
1116 Возвращает PagePlayers.ContainsByPredicate([InPageId](const UAvaRundownPagePlayer* InPagePlayer) { return InPagePlayer->bIsPreview && InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying(); })
```

<a id="sym-836961"></a>

## UAvaRundown::IsPagePreviewing::__anon1f502c730402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1117 · function

```
UAvaRundown::IsPagePreviewing::__anon1f502c730402(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 1117–1119

```
1116 Захват лямбды — [InPageId]
1118 Возвращает InPagePlayer->bIsPreview && InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying()
```

<a id="sym-836962"></a>

## UAvaRundown::IsPagePlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1122 · function

```
bool UAvaRundown::IsPagePlaying(int32 InPageId) const
```

AST · строки 1122–1128

```
1124 Возвращает PagePlayers.ContainsByPredicate([InPageId](const UAvaRundownPagePlayer* InPagePlayer) { return !InPagePlayer->bIsPreview && InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying(); })
```

<a id="sym-836963"></a>

## UAvaRundown::IsPagePlaying::__anon1f502c730502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1125 · function

```
UAvaRundown::IsPagePlaying::__anon1f502c730502(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — [InPageId]
1126 Возвращает !InPagePlayer->bIsPreview && InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying()
```

<a id="sym-836964"></a>

## UAvaRundown::IsPagePlayingOrPreviewing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1130 · function

```
bool UAvaRundown::IsPagePlayingOrPreviewing(int32 InPageId) const
```

AST · строки 1130–1136

```
1132 Возвращает PagePlayers.ContainsByPredicate([InPageId](const UAvaRundownPagePlayer* InPagePlayer) { return InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying(); })
```

<a id="sym-836965"></a>

## UAvaRundown::IsPagePlayingOrPreviewing::__anon1f502c730602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1133 · function

```
UAvaRundown::IsPagePlayingOrPreviewing::__anon1f502c730602(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 1133–1135

```
1132 Захват лямбды — [InPageId]
1134 Возвращает InPagePlayer->PageId == InPageId && InPagePlayer->IsPlaying()
```

<a id="sym-836966"></a>

## UAvaRundown::UnloadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1138 · function

```
bool UAvaRundown::UnloadPage(int32 InPageId,const FString & InChannelName)
```

AST · строки 1138–1163

```
1140 Объявляет — FAvaPlaybackManager& Manager = GetPlaybackManager();
1142 Если (const FAvaRundownPage& SelectedPage = GetPage(InPageId); SelectedPage.IsValidPage())
1145   Перебор — for (UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1147     Если (PagePlayer->PageId == InPageId)
1149       Вызывает PagePlayer->Stop()
1152   Вызывает RemoveStoppedPagePlayers()
1154   Объявляет — bool bSuccess = false;
1155   Перебор — for (const FSoftObjectPath& AssetPath : SelectedPage.GetAssetPaths(this))
1158     Обновляет bSuccess операцией |= с Manager.UnloadPlaybackInstances(AssetPath, InChannelName)
1160   Возвращает bSuccess
1162 Возвращает false
```

<a id="sym-836967"></a>

## UAvaRundown::LoadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1165 · function

```
TArray<UAvaRundown::FLoadedInstanceInfo> UAvaRundown::LoadPage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 1165–1246

```
1167 Объявляет — const FAvaRundownPage& Page = GetPage(InPageId);
1168 Если (!Page.IsValidPage())
1170   Возвращает {}
1173 Объявляет — const FName ChannelName = bInPreview ? (InPreviewChannelName.IsNone() ? GetDefaultPreviewChannelName() : InPreviewChannelName) : Page.GetChannelName();
1176 Объявляет — FString LoadOptions;
1177 Объявляет — FAvaRundownPageCommandContext PageCommandContext = {*this, Page, ChannelName};
1180 Обновляет LoadOptions операцией += с TEXT(" -CacheShaders")
1182 Вызывает Page.ForEachInstancedCommands( [&PageCommandContext, &LoadOptions](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage) { InCommand.ExecuteOnLoad(PageCommandContext, LoadOptions); }, this, /*bInDirectOnly*/ false)
1189 Объявляет — const TArray<FSoftObjectPath> AssetPaths = Page.GetAssetPaths(this);
1191 Объявляет — TArray<FLoadedInstanceInfo> LoadedInstances;
1192 Вызывает LoadedInstances.Reserve(AssetPaths.Num())
1194 Перебор — for (const FSoftObjectPath& AssetPath : AssetPaths)
1196   Объявляет — const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = GetPlaybackManager().AcquireOrLoadPlaybackInstance(AssetPath, ChannelName.ToString(), LoadOptions);
1197   Если (!PlaybackInstance || !PlaybackInstance->GetPlayback())
1199     Переходит к следующей итерации — continue;
1202   Вызывает UAvaRundownPagePlayer::SetInstanceUserDataFromPage(*PlaybackInstance, Page)
1203   Если (bInPreview)
1205     Вызывает PlaybackInstance->GetPlayback()->SetPreviewChannelName(ChannelName)
1207   Вызывает PlaybackInstance->GetPlayback()->LoadInstances()
1208   Вызывает PlaybackInstance->UpdateStatus()
1209   Вызывает PlaybackInstance->Recycle()
1210   Вызывает LoadedInstances.Add({PlaybackInstance->GetInstanceId(), AssetPath})
1215 Объявляет — TSet<FSoftObjectPath> RemoteControlAssets;
1217 Объявляет — const FAvaPlayableRemoteControlValues& RemoteControlValues = Page.GetRemoteControlValues();
1218 Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(RemoteControlValues.ControllerValues, RemoteControlAssets)
1219 Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(RemoteControlValues.EntityValues, RemoteControlAssets)
1221 Объявляет — const FName ShaderProfile = GetDefault<UAvaMaterialCacheSettings>()->GetOfflineProfile();
1223 Перебор — for (const FSoftObjectPath& Asset : RemoteControlAssets)
1225   Если (UObject* Object = Asset.ResolveObject())
1227     Вызывает UE::AvaPlayback::Utils::StreamRenderAsset(Object)
1228     Вызывает UE::AvaPlayback::Utils::CacheObjectMaterials(Object, ShaderProfile)
1230   Иначе
1232     Вызывает Asset.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda( [ShaderProfile](const FSoftObjectPath&, UObject* InObject) { if (InObject) { UE::AvaPlayback::Utils::StreamRenderAsset(InObject); UE::AvaPlayback::Utils::CacheObjectMaterials(InObject, ShaderProfile); } }))
1245 Возвращает LoadedInstances
```

<a id="sym-836968"></a>

## UAvaRundown::LoadPage::__anon1f502c730702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1184 · function

```
UAvaRundown::LoadPage::__anon1f502c730702(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage)
```

Лямбда AST · строки 1184–1186

```
1183 Захват лямбды — [&PageCommandContext, &LoadOptions]
1185 Вызывает InCommand.ExecuteOnLoad(PageCommandContext, LoadOptions)
```

<a id="sym-836969"></a>

## UAvaRundown::LoadPage::__anon1f502c730802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1234 · function

```
UAvaRundown::LoadPage::__anon1f502c730802(const FSoftObjectPath&, UObject* InObject)
```

Лямбда AST · строки 1234–1240

```
1233 Захват лямбды — [ShaderProfile]
1235 Если (InObject)
1237   Вызывает UE::AvaPlayback::Utils::StreamRenderAsset(InObject)
1238   Вызывает UE::AvaPlayback::Utils::CacheObjectMaterials(InObject, ShaderProfile)
```

<a id="sym-836970"></a>

## UAvaRundown::PlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1248 · function

```
TArray<int32> UAvaRundown::PlayPages(const TArray<int32> & InPageIds,EAvaRundownPagePlayType InPlayType,EAvaRundownPagePlaySource InSource)
```

AST · строки 1248–1251

```
1250 Возвращает PlayPages(InPageIds, InPlayType, UE::AvaRundown::IsPreviewPlayType(InPlayType) ? GetDefaultPreviewChannelName() : NAME_None, InSource)
```

<a id="sym-836971"></a>

## UAvaRundown::PlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1253 · function

```
TArray<int32> UAvaRundown::PlayPages(const TArray<int32> & InPageIds,EAvaRundownPagePlayType InPlayType,const FName & InPreviewChannelName,EAvaRundownPagePlaySource InSource)
```

AST · строки 1253–1284

```
1255 Объявляет — const bool bIsPreview = UE::AvaRundown::IsPreviewPlayType(InPlayType);
1257 Объявляет — TArray<int32> PlayedPageIds;
1258 Вызывает PlayedPageIds.Reserve(InPageIds.Num())
1260 Объявляет — FAvaRundownPageTransitionBuilder TransitionBuilder(this);
1262 Перебор — for (const int32 PageId : InPageIds)
1264   Объявляет — const FAvaRundownPage& SelectedPage = GetPage(PageId);
1265   Если (SelectedPage.IsValidPage() && SelectedPage.IsEnabled())
1267     Объявляет — FString FailureReason;
1268     Если (!IsChannelTypeCompatibleForRequest(SelectedPage, bIsPreview, InPreviewChannelName, &FailureReason) || !CanPlayPage(PageId, bIsPreview))
1270       Вызывает UE_LOGF(LogAvaRundown, Error, "Page Id:%d failed to play: %ls.", PageId, *FailureReason)
1271       Переходит к следующей итерации — continue;
1274     Если (PlayPageWithTransition(TransitionBuilder, SelectedPage, InPlayType, bIsPreview, InPreviewChannelName))
1276       Записывает в GetOrCreatePageListPlaybackContextCollection().GetOrCreateContext(bIsPreview, InPreviewChannelName).PlayHeadPageId значение PageId
1277       Вызывает PlayedPageIds.Add(PageId)
1282 Вызывает OnPlayPages(PlayedPageIds, InPlayType, InPreviewChannelName, InSource)
1283 Возвращает PlayedPageIds
```

<a id="sym-836972"></a>

## UAvaRundown::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1286 · function

```
bool UAvaRundown::PlayPage(int32 InPageId,EAvaRundownPagePlayType InPlayType,EAvaRundownPagePlaySource InSource)
```

AST · строки 1286–1289

```
1288 Возвращает !PlayPages({InPageId}, InPlayType, InSource).IsEmpty()
```

<a id="sym-836973"></a>

## UAvaRundown::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1291 · function

```
bool UAvaRundown::PlayPage(int32 InPageId,EAvaRundownPagePlayType InPlayType,const FName & InPreviewChannelName,EAvaRundownPagePlaySource InSource)
```

AST · строки 1291–1294

```
1293 Возвращает !PlayPages({InPageId}, InPlayType, InPreviewChannelName, InSource).IsEmpty()
```

<a id="sym-836974"></a>

## UAvaRundown::RestorePlaySubPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1296 · function

```
bool UAvaRundown::RestorePlaySubPage(int32 InPageId,int32 InSubPageIndex,const FGuid & InExistingInstanceId,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 1296–1359

```
1298 Объявляет — using namespace UE::AvaPlayback::Utils;
1300 Объявляет — auto LogError = [InPageId, InPreviewChannelName](const FString& InReason) { UE_LOGF(LogAvaRundown, Error, "%ls Couldn't restore playback state of page %d on channel \"%ls\": %ls.", *GetBriefFrameInfo(), InPageId, *InPreviewChannelName.ToString(), *InReason); };
1307 Объявляет — const FAvaRundownPage& Page = GetPage(InPageId);
1308 Если (!Page.IsValidPage() || !Page.IsEnabled())
1310   Вызывает LogError(TEXT("Page is either not valid or disabled"))
1311   Возвращает false
1314 Объявляет — FString FailureReason;
1315 Если (!IsChannelTypeCompatibleForRequest(Page, bInIsPreview, InPreviewChannelName, &FailureReason))
1317   Вызывает LogError(FString::Printf(TEXT("Channel Type is not compatible: %s"), *FailureReason))
1318   Возвращает false
1321 Если (!InExistingInstanceId.IsValid())
1323   Вызывает LogError(TEXT("Specified instance id is invalid"))
1324   Возвращает false
1327 Объявляет — bool bPagePlayerCreated = false;
1328 Объявляет — UAvaRundownPagePlayer* PagePlayer = FindPlayerForPage(InPageId, bInIsPreview, InPreviewChannelName);
1330 Если (!PagePlayer)
1332   Записывает в bPagePlayerCreated значение true
1333   Записывает в PagePlayer значение NewObject<UAvaRundownPagePlayer>(this)
1334   Если (!PagePlayer->Initialize(this, Page, bInIsPreview, InPreviewChannelName))
1336     Возвращает false
1338   Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Restored page player for page %d.", *GetBriefFrameInfo(), InPageId)
1341 Если (const UAvaRundownPlaybackInstancePlayer* LoadedInstancePlayer = PagePlayer->LoadInstancePlayer(InSubPageIndex, InExistingInstanceId))
1343   Если (bPagePlayerCreated)
1345     Вызывает AddPagePlayer(PagePlayer)
1346     Записывает в GetOrCreatePageListPlaybackContextCollection().GetOrCreateContext(bInIsPreview, InPreviewChannelName).PlayHeadPageId значение InPageId
1349   Объявляет — UAvaPlaybackGraph* Playback = LoadedInstancePlayer->Playback;
1350   Если (Playback && !Playback->IsPlaying())
1352     Вызывает Playback->Play()
1354   Возвращает true
1357 Вызывает LogError(TEXT("Unable to acquire or load playback object"))
1358 Возвращает false
```

<a id="sym-836975"></a>

## UAvaRundown::RestorePlaySubPage::__anon1f502c730902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1301 · function

```
UAvaRundown::RestorePlaySubPage::__anon1f502c730902(const FString& InReason)
```

Лямбда AST · строки 1301–1305

```
1300 Захват лямбды — [InPageId, InPreviewChannelName]
1302 Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Couldn't restore playback state of page %d on channel \"%ls\": %ls.", *GetBriefFrameInfo(), InPageId, *InPreviewChannelName.ToString(), *InReason)
```

<a id="sym-836976"></a>

## UAvaRundown::CanPlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1361 · function

```
bool UAvaRundown::CanPlayPage(int32 InPageId,bool bInPreview) const
```

AST · строки 1361–1364

```
1363 Возвращает CanPlayPage(InPageId, bInPreview, bInPreview ? GetDefaultPreviewChannelName() : NAME_None, nullptr)
```

<a id="sym-836977"></a>

## UAvaRundown::CanPlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1366 · function

```
bool UAvaRundown::CanPlayPage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

AST · строки 1366–1450

```
1368 Объявляет — using namespace UE::AvaPlayback::Utils;
1371 Объявляет — const FAvaRundownPage& SelectedPage = GetPage(InPageId);
1372 Если (!SelectedPage.IsValidPage())
1374   Если (OutFailureReason)
1376     Записывает в *OutFailureReason значение TEXT("Invalid Page Id")
1378   Возвращает false
1381 Если (!SelectedPage.IsEnabled())
1383   Если (OutFailureReason)
1385     Записывает в *OutFailureReason значение TEXT("Page is disabled")
1387   Возвращает false
1391 Если (!IsChannelTypeCompatibleForRequest(SelectedPage, bInPreview, InPreviewChannelName, OutFailureReason))
1393   Возвращает false
1397 Если (SelectedPage.IsTemplate() && !bInPreview)
1399   Если (OutFailureReason)
1401     Записывает в *OutFailureReason значение TEXT("Template page can't be taken to program")
1403   Возвращает false
1407 Если (!SelectedPage.HasAssets(*this))
1409   Если (!SelectedPage.HasCommands(this))
1411     Если (OutFailureReason)
1413       Записывает в *OutFailureReason значение TEXT("Page has no assets nor commands")
1415     Возвращает false
1419   Объявляет — bool bCanRunCommand = false;
1420   Объявляет — FName ChannelName = bInPreview ? InPreviewChannelName : SelectedPage.GetChannelName();
1421   Объявляет — FAvaRundownPageCommandContext PageCommandContext = { *this, SelectedPage, ChannelName };
1423   Вызывает SelectedPage.ForEachInstancedCommands([&bCanRunCommand, &PageCommandContext, OutFailureReason](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage) { FString FailureReason; const bool bCanExec = InCommand.CanExecuteOnPlay(PageCommandContext, OutFailureReason ? &FailureReason : nullptr); bCanRunCommand |= bCanExec; if (!bCanExec && OutFailureReason) { *OutFailureReason += FString::Printf(TEXT("%s%s"), OutFailureReason->IsEmpty() ? TEXT("") : TEXT("; "), *FailureReason); } }, this, /*bDirectOnly*/ false)
1434   Если (!bCanRunCommand)
1436     Возвращает false
1441 Если (SelectedPage.HasTransitionLogic(this) && !CanStartTransitionForPage(SelectedPage, bInPreview, InPreviewChannelName, OutFailureReason))
1443   Возвращает false
1449 Возвращает true
```

<a id="sym-836978"></a>

## UAvaRundown::CanPlayPage::__anon1f502c730a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1424 · function

```
UAvaRundown::CanPlayPage::__anon1f502c730a02(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage)
```

Лямбда AST · строки 1424–1432

```
1423 Захват лямбды — [&bCanRunCommand, &PageCommandContext, OutFailureReason]
1425 Объявляет — FString FailureReason;
1426 Объявляет — const bool bCanExec = InCommand.CanExecuteOnPlay(PageCommandContext, OutFailureReason ? &FailureReason : nullptr);
1427 Обновляет bCanRunCommand операцией |= с bCanExec
1428 Если (!bCanExec && OutFailureReason)
1430   Обновляет *OutFailureReason операцией += с FString::Printf(TEXT("%s%s"), OutFailureReason->IsEmpty() ? TEXT("") : TEXT("; "), *FailureReason)
```

<a id="sym-836979"></a>

## UAvaRundown::StopPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1452 · function

```
TArray<int32> UAvaRundown::StopPages(const TArray<int32> & InPageIds,EAvaRundownPageStopOptions InOptions,bool bInPreview)
```

AST · строки 1452–1455

```
1454 Возвращает StopPages(InPageIds, InOptions, bInPreview, bInPreview ? GetDefaultPreviewChannelName() : NAME_None)
```

<a id="sym-836980"></a>

## UAvaRundown::StopPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1457 · function

```
TArray<int32> UAvaRundown::StopPages(const TArray<int32> & InPageIds,EAvaRundownPageStopOptions InOptions,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 1457–1496

```
1459 Объявляет — const bool bForceNoTransition = EnumHasAnyFlags(InOptions, EAvaRundownPageStopOptions::ForceNoTransition);
1460 Объявляет — TArray<int32> StoppedPageIds;
1461 Вызывает StoppedPageIds.Reserve(InPageIds.Num())
1463 Объявляет — FAvaRundownPageTransitionBuilder TransitionBuilder(this);
1465 Перебор — for (const int32 PageId : InPageIds)
1467   Объявляет — const FAvaRundownPage& SelectedPage = GetPage(PageId);
1469   Если (!SelectedPage.IsValidPage())
1471     Переходит к следующей итерации — continue;
1475   Если (bForceNoTransition)
1477     Вызывает StopPageTransitionsForPage(SelectedPage, bInPreview, InPreviewChannelName)
1480   Если (SelectedPage.HasTransitionLogic(this) && !bForceNoTransition)
1482     Если (StopPageWithTransition(TransitionBuilder, SelectedPage, bInPreview, InPreviewChannelName))
1484       Вызывает StoppedPageIds.Add(PageId)
1487   Иначе
1489     Если (StopPageNoTransition(SelectedPage, bInPreview, InPreviewChannelName))
1491       Вызывает StoppedPageIds.Add(PageId)
1495 Возвращает StoppedPageIds
```

<a id="sym-836981"></a>

## UAvaRundown::CanStopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1498 · function

```
bool UAvaRundown::CanStopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview) const
```

AST · строки 1498–1501

```
1500 Возвращает CanStopPage(InPageId, InOptions, bInPreview, bInPreview ? GetDefaultPreviewChannelName() : NAME_None, nullptr)
```

<a id="sym-836982"></a>

## UAvaRundown::CanStopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1503 · function

```
bool UAvaRundown::CanStopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

AST · строки 1503–1542

```
1505 Объявляет — const FAvaRundownPage& SelectedPage = GetPage(InPageId);
1507 Если (!SelectedPage.IsValidPage())
1509   Если (OutFailureReason)
1511     Записывает в *OutFailureReason значение TEXT("Invalid Page Id")
1513   Возвращает false
1517 Если (!EnumHasAnyFlags(InOptions, EAvaRundownPageStopOptions::ForceNoTransition) && SelectedPage.HasTransitionLogic(this) && !CanStartTransitionForPage(SelectedPage, bInPreview, InPreviewChannelName, OutFailureReason))
1521   Возвращает false
1524 Объявляет — const UAvaRundownPagePlayer* Player = FindPlayerForPage(InPageId, bInPreview, InPreviewChannelName);
1526 Если (!Player)
1528   Если (OutFailureReason)
1530     Записывает в *OutFailureReason значение FString::Printf(TEXT("No page player found on channel \"%s\""), bInPreview ? *InPreviewChannelName.ToString() : *SelectedPage.GetChannelName().ToString())
1532   Возвращает false
1536 Если (OutFailureReason && !Player->IsPlaying())
1538   Записывает в *OutFailureReason значение TEXT("Page Player is not playing.")
1541 Возвращает Player->IsPlaying()
```

<a id="sym-836983"></a>

## UAvaRundown::StopLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1544 · function

```
TArray<int32> UAvaRundown::StopLayers(FName InChannelName,const TArray<FAvaTagHandle> & InLayers,EAvaRundownPageStopOptions InOptions)
```

AST · строки 1544–1600

```
1546 Объявляет — TArray<int32> StoppedPageIds;
1547 Вызывает StoppedPageIds.Reserve(PagePlayers.Num())
1550 Объявляет — FAvaRundownPageTransitionBuilder TransitionBuilder(this);
1552 Объявляет — const bool bUseTransition = !EnumHasAnyFlags(InOptions, EAvaRundownPageStopOptions::ForceNoTransition);
1554 Если (bUseTransition)
1557   Если (UAvaRundownPageTransition* PageTransition = TransitionBuilder.FindOrAddTransition(InChannelName))
1560     Вызывает PageTransition->ExitLayers.Append(InLayers)
1564 Перебор — for (UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1566   Если (PagePlayer->ChannelFName != InChannelName)
1568     Переходит к следующей итерации — continue;
1571   Объявляет — int32 LayerOverlapCount = 0;
1572   Вызывает PagePlayer->ForEachInstancePlayer([&InLayers, &LayerOverlapCount, bUseTransition](UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { for (const FAvaTagHandle& Layer : InLayers) { if (InInstancePlayer->TransitionLayer.Overlaps(Layer)) { if (!bUseTransition) { InInstancePlayer->Stop(); } ++LayerOverlapCount; break; } } })
1589   Если (LayerOverlapCount)
1591     Вызывает StoppedPageIds.Add(PagePlayer->PageId)
1595 Если (!StoppedPageIds.IsEmpty() && !bUseTransition)
1597   Вызывает RemoveStoppedPagePlayers()
1599 Возвращает StoppedPageIds
```

<a id="sym-836984"></a>

## UAvaRundown::StopLayers::__anon1f502c730b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1573 · function

```
UAvaRundown::StopLayers::__anon1f502c730b02(UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 1573–1586

```
1572 Захват лямбды — [&InLayers, &LayerOverlapCount, bUseTransition]
1574 Перебор — for (const FAvaTagHandle& Layer : InLayers)
1576   Если (InInstancePlayer->TransitionLayer.Overlaps(Layer))
1578     Если (!bUseTransition)
1580       Вызывает InInstancePlayer->Stop()
1582     Операция — ++LayerOverlapCount
1583     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-836985"></a>

## UAvaRundown::CanStopLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1602 · function

```
bool UAvaRundown::CanStopLayer(FName InChannelName,const FAvaTagHandle & InLayer) const
```

AST · строки 1602–1626

```
1604 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1606   Если (PagePlayer->ChannelFName != InChannelName)
1608     Переходит к следующей итерации — continue;
1611   Объявляет — int32 LayerOverlapCount = 0;
1612   Вызывает PagePlayer->ForEachInstancePlayer([&InLayer, &LayerOverlapCount](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (InInstancePlayer->TransitionLayer.Overlaps(InLayer)) { ++LayerOverlapCount; } })
1620   Если (LayerOverlapCount)
1622     Возвращает true
1625 Возвращает false
```

<a id="sym-836986"></a>

## UAvaRundown::CanStopLayer::__anon1f502c730c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1613 · function

```
UAvaRundown::CanStopLayer::__anon1f502c730c02(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 1613–1618

```
1612 Захват лямбды — [&InLayer, &LayerOverlapCount]
1614 Если (InInstancePlayer->TransitionLayer.Overlaps(InLayer))
1616   Операция — ++LayerOverlapCount
```

<a id="sym-836987"></a>

## UAvaRundown::StopChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1628 · function

```
bool UAvaRundown::StopChannel(const FString & InChannelName)
```

AST · строки 1628–1645

```
1630 Объявляет — const FName ChannelName(InChannelName);
1631 Объявляет — int32 NumStoppedPages = 0;
1632 Перебор — for (UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1635   Если (PagePlayer->ChannelName == ChannelName)
1637     Если (PagePlayer->Stop())
1639       Операция — ++NumStoppedPages
1643 Вызывает RemoveStoppedPagePlayers()
1644 Возвращает NumStoppedPages > 0 ? true : false
```

<a id="sym-836988"></a>

## UAvaRundown::CanStopChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1647 · function

```
bool UAvaRundown::CanStopChannel(const FString & InChannelName) const
```

AST · строки 1647–1658

```
1649 Объявляет — const FName ChannelName(InChannelName);
1650 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1652   Если (PagePlayer->ChannelName == ChannelName && PagePlayer->IsPlaying())
1654     Возвращает true
1657 Возвращает false
```

<a id="sym-836989"></a>

## UAvaRundown::ContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1660 · function

```
bool UAvaRundown::ContinuePage(int32 InPageId,bool bInPreview)
```

AST · строки 1660–1663

```
1662 Возвращает ContinuePage(InPageId, bInPreview, bInPreview ? GetDefaultPreviewChannelName() : NAME_None)
```

<a id="sym-836990"></a>

## UAvaRundown::ContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1665 · function

```
bool UAvaRundown::ContinuePage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 1665–1677

```
1667 Объявляет — const FAvaRundownPage& SelectedPage = GetPage(InPageId);
1669 Если (SelectedPage.IsValidPage() && SelectedPage.IsEnabled())
1671   Если (UAvaRundownPagePlayer* Player = FindPlayerForPage(InPageId, bInPreview, InPreviewChannelName))
1673     Возвращает Player->Continue()
1676 Возвращает false
```

<a id="sym-836991"></a>

## UAvaRundown::CanContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1679 · function

```
bool UAvaRundown::CanContinuePage(int32 InPageId,bool bInPreview) const
```

AST · строки 1679–1682

```
1681 Возвращает CanContinuePage(InPageId, bInPreview, bInPreview ? GetDefaultPreviewChannelName() : NAME_None)
```

<a id="sym-836992"></a>

## UAvaRundown::CanContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1684 · function

```
bool UAvaRundown::CanContinuePage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName) const
```

AST · строки 1684–1695

```
1686 Объявляет — const FAvaRundownPage& SelectedPage = GetPage(InPageId);
1688 Если (SelectedPage.IsValidPage() && SelectedPage.IsEnabled())
1690   Объявляет — const UAvaRundownPagePlayer* Player = FindPlayerForPage(InPageId, bInPreview, InPreviewChannelName);
1691   Возвращает Player && Player->IsPlaying()
1694 Возвращает false
```

<a id="sym-836993"></a>

## UAvaRundown::AddSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1697 · function

```
FAvaRundownPageListReference UAvaRundown::AddSubList()
```

AST · строки 1697–1707

```
1699 Объявляет — const int32 SubListIdx = SubLists.Add(FAvaRundownSubList());
1700 Записывает в SubLists[SubListIdx].Id значение FGuid::NewGuid()
1701 Вызывает SubListIndices.Add(SubLists[SubListIdx].Id, SubListIdx)
1703 Объявляет — const FAvaRundownPageListReference SubListReference = CreateSubListReference(SubLists[SubListIdx].Id);
1704 Вызывает GetOnPageListChanged().Broadcast({this, SubListReference, EAvaRundownPageListChange::SubListAddedOrRemoved, {}})
1706 Возвращает SubListReference
```

<a id="sym-836994"></a>

## UAvaRundown::RemoveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1709 · function

```
bool UAvaRundown::RemoveSubList(const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 1709–1734

```
1711 Если (IsValidSubList(InPageListReference))
1714   Если (ActivePageList == InPageListReference)
1716     Вызывает SetActivePageList(InstancePageList)
1719   Если (const int32 *SubListIndex = SubListIndices.Find(InPageListReference.SubListId))
1721     Если (SubLists.IsValidIndex(*SubListIndex))
1723       Вызывает SubLists.RemoveAt(*SubListIndex)
1724       Вызывает RefreshSubListIndices()
1725       Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::SubListAddedOrRemoved, {}})
1726       Возвращает true
1731 Объявляет — using namespace UE::AvaMedia::Rundown::Private;
1732 Вызывает UE_LOGF(LogAvaRundown, Error, "Remove SubList failed: Invalid SubList Reference: %ls.", *ToString(InPageListReference))
1733 Возвращает false
```

<a id="sym-836995"></a>

## UAvaRundown::RenameSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1736 · function

```
bool UAvaRundown::RenameSubList(const FAvaRundownPageListReference & InPageListReference,const FText & InNewName)
```

AST · строки 1736–1749

```
1738 Объявляет — FAvaRundownSubList& SubList = GetSubList(InPageListReference);
1739 Если (SubList.IsValid())
1741   Записывает в SubList.Name значение InNewName
1742   Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::SubListRenamed, {}})
1743   Возвращает true
1746 Объявляет — using namespace UE::AvaMedia::Rundown::Private;
1747 Вызывает UE_LOGF(LogAvaRundown, Error, "Rename SubList failed: Invalid SubList Reference: %ls.", *ToString(InPageListReference))
1748 Возвращает false
```

<a id="sym-836996"></a>

## UAvaRundown::GetPlayingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1751 · function

```
TArray<int32> UAvaRundown::GetPlayingPageIds(const FName InProgramChannelName) const
```

AST · строки 1751–1770

```
1753 Объявляет — TArray<int32> OutPlayedIds;
1754 Вызывает OutPlayedIds.Reserve(PagePlayers.Num())
1755 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1757   Если (PagePlayer->bIsPreview || !PagePlayer->IsPlaying())
1759     Переходит к следующей итерации — continue;
1762   Если (!InProgramChannelName.IsNone() && PagePlayer->ChannelFName != InProgramChannelName)
1764     Переходит к следующей итерации — continue;
1767   Вызывает OutPlayedIds.AddUnique(PagePlayer->PageId)
1769 Возвращает OutPlayedIds
```

<a id="sym-836997"></a>

## UAvaRundown::GetPreviewingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1772 · function

```
TArray<int32> UAvaRundown::GetPreviewingPageIds(const FName InPreviewChannelName) const
```

AST · строки 1772–1791

```
1774 Объявляет — TArray<int32> OutPreviewingIds;
1775 Вызывает OutPreviewingIds.Reserve(PagePlayers.Num())
1776 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
1778   Если (!PagePlayer->bIsPreview || !PagePlayer->IsPlaying())
1780     Переходит к следующей итерации — continue;
1783   Если (!InPreviewChannelName.IsNone() && PagePlayer->ChannelFName != InPreviewChannelName)
1785     Переходит к следующей итерации — continue;
1788   Вызывает OutPreviewingIds.AddUnique(PagePlayer->PageId)
1790 Возвращает OutPreviewingIds
```

<a id="sym-836998"></a>

## UAvaRundown::SetActivePageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1793 · function

```
bool UAvaRundown::SetActivePageList(const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 1793–1810

```
1795 Если (InPageListReference.Type == EAvaRundownPageListType::Instance)
1797   Записывает в ActivePageList значение InstancePageList
1798   Вызывает OnActiveListChanged.Broadcast()
1799   Возвращает true
1802 Если (IsValidSubList(InPageListReference))
1804   Записывает в ActivePageList значение InPageListReference
1805   Вызывает OnActiveListChanged.Broadcast()
1806   Возвращает true
1809 Возвращает false
```

<a id="sym-836999"></a>

## UAvaRundown::HasActiveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1812 · function

```
bool UAvaRundown::HasActiveSubList() const
```

Возвращает результат IsValidSubList с аргументами ActivePageList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1812–1815

```
1814 Возвращает IsValidSubList(ActivePageList)
```

<a id="sym-837000"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1817 · function

```
const FAvaRundownSubList & UAvaRundown::GetSubList(int32 InSubListIndex) const
```

Границы Ctags · строки 1817–1820

```
1819 Возвращает SubLists.IsValidIndex(InSubListIndex) ? SubLists[InSubListIndex] : InvalidSubList
```

