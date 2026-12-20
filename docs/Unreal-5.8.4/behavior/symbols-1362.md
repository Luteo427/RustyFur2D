# Записи 1361001–1362000

[По модулям](README.md) · [Предыдущий том](symbols-1361.md) · [Следующий том](symbols-1363.md)

<a id="sym-1361001"></a>

## UWorld::GetModel

Source/Runtime/Engine/Private/World.cpp, строка 6988 · function

```
UModel * UWorld::GetModel() const
```

AST · строки 6988–6995

```
6990 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
6991   Объявляет — ULevel* CurrentLevel = PersistentLevel;
6993 Вызывает check(CurrentLevel)
6994 Возвращает CurrentLevel->Model
```

<a id="sym-1361002"></a>

## UWorld::GetGravityZ

Source/Runtime/Engine/Private/World.cpp, строка 6998 · function

```
float UWorld::GetGravityZ() const
```

AST · строки 6998–7002

```
7000 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
7001 Возвращает (WorldSettings != NULL) ? WorldSettings->GetGravityZ() : 0.f
```

<a id="sym-1361003"></a>

## UWorld::GetDefaultGravityZ

Source/Runtime/Engine/Private/World.cpp, строка 7005 · function

```
float UWorld::GetDefaultGravityZ() const
```

AST · строки 7005–7009

```
7007 Объявляет — UPhysicsSettings * PhysSetting = UPhysicsSettings::Get();
7008 Возвращает (PhysSetting != NULL) ? PhysSetting->DefaultGravityZ : 0.f
```

<a id="sym-1361004"></a>

## GetMapNameStatic

Source/Runtime/Engine/Private/World.cpp, строка 7012 · function

```
const FString GetMapNameStatic()
```

AST · строки 7012–7050

```
7014 Объявляет — FString Retval;
7016 Объявляет — FWorldContext const* ContextToUse = NULL;
7017 Если ( GEngine )
7022   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
7024     Если (WorldContext.WorldType == EWorldType::Game)
7026       Записывает в ContextToUse значение &WorldContext
7027       Выходит из ближайшего цикла или switch — break;
7029     Иначе
7029       Если (WorldContext.WorldType == EWorldType::PIE && (ContextToUse == NULL || ContextToUse->WorldType != EWorldType::PIE))
7031         Записывает в ContextToUse значение &WorldContext
7033       Иначе
7033         Если (WorldContext.WorldType == EWorldType::Editor && ContextToUse == NULL)
7035           Записывает в ContextToUse значение &WorldContext
7040 Если ( ContextToUse != NULL && ContextToUse->World() != NULL )
7042   Записывает в Retval значение ContextToUse->World()->GetMapName()
7044 Иначе
7044   Если ( UObjectInitialized() )
7046     Записывает в Retval значение appGetStartupMap( FCommandLine::Get() )
7049 Возвращает Retval
```

<a id="sym-1361005"></a>

## UWorld::GetMapName

Source/Runtime/Engine/Private/World.cpp, строка 7052 · function

```
const FString UWorld::GetMapName() const
```

AST · строки 7052–7078

```
7055 Объявляет — FString MapName;
7059 Перебор — for (ULevelStreaming* StreamingLevel : StreamingLevels)
7062   Если (ULevelStreamingPersistent* PersistentStreamingLevel = Cast<ULevelStreamingPersistent>(StreamingLevel))
7064     Записывает в MapName значение PersistentStreamingLevel->GetWorldAssetPackageName()
7065     Выходит из ближайшего цикла или switch — break;
7069 Если (MapName.IsEmpty())
7071   Записывает в MapName значение GetOutermost()->GetName()
7075 Записывает в MapName значение FPackageName::GetLongPackageAssetName(MapName)
7077 Возвращает MapName
```

<a id="sym-1361006"></a>

## UWorld::NotifyAcceptingConnection

Source/Runtime/Engine/Private/World.cpp, строка 7080 · function

```
EAcceptConnection::Type UWorld::NotifyAcceptingConnection()
```

AST · строки 7080–7101

```
7082 Вызывает check(NetDriver)
7083 Если ( NetDriver->ServerConnection )
7086   Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection: Client refused" )
7087   Возвращает EAcceptConnection::Reject
7089 Иначе
7089   Если ( NextURL!=TEXT("") )
7092     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingConnection: Server %ls refused", *GetName() )
7093     Возвращает EAcceptConnection::Ignore
7095   Иначе
7098     Вызывает UE_CLOGF(!NetDriver->DDoS.CheckLogRestrictions(), LogNet, Verbose, "NotifyAcceptingConnection: Server %ls accept", *GetName())
7099     Возвращает EAcceptConnection::Accept
```

<a id="sym-1361007"></a>

## UWorld::NotifyAcceptedConnection

Source/Runtime/Engine/Private/World.cpp, строка 7103 · function

```
void UWorld::NotifyAcceptedConnection(UNetConnection * Connection)
```

AST · строки 7103–7109

```
7105 Вызывает check(NetDriver!=NULL)
7106 Вызывает check(NetDriver->ServerConnection==NULL)
7107 Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptedConnection: Name: %ls, TimeStamp: %ls, %ls", *GetName(), FPlatformTime::StrTimestamp(), *Connection->Describe() )
7108 Вызывает NETWORK_PROFILER( GNetworkProfiler.TrackEvent( TEXT( "OPEN" ), *( GetName() + TEXT( " " ) + Connection->LowLevelGetRemoteAddress() ), Connection ) )
```

<a id="sym-1361008"></a>

## UWorld::NotifyAcceptingChannel

Source/Runtime/Engine/Private/World.cpp, строка 7111 · function

```
bool UWorld::NotifyAcceptingChannel(UChannel * Channel)
```

AST · строки 7111–7149

```
7113 Вызывает check(Channel)
7114 Вызывает check(Channel->Connection)
7115 Вызывает check(Channel->Connection->Driver)
7116 Объявляет — UNetDriver* Driver = Channel->Connection->Driver;
7118 Если ( Driver->ServerConnection )
7121   Если (Driver->ChannelDefinitionMap[Channel->ChName].bServerOpen)
7124     Возвращает true
7126   Иначе
7129     Вызывает UE_LOGF(LogNet, Log, "Client refusing unwanted channel of type %ls", *Channel->ChName.ToString() )
7130     Возвращает false
7133 Иначе
7136   Если (Driver->ChannelDefinitionMap[Channel->ChName].bClientOpen)
7139     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingChannel %ls %i server %ls: Accepted", *Channel->ChName.ToString(), Channel->ChIndex, *GetFullName() )
7140     Возвращает true
7142   Иначе
7145     Вызывает UE_LOGF(LogNet, Log, "NotifyAcceptingChannel %ls %i server %ls: Refused", *Channel->ChName.ToString(), Channel->ChIndex, *GetFullName() )
7146     Возвращает false
```

<a id="sym-1361009"></a>

## UWorld::WelcomePlayer

Source/Runtime/Engine/Private/World.cpp, строка 7151 · function

```
void UWorld::WelcomePlayer(UNetConnection * Connection)
```

AST · строки 7151–7226

```
7153 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
7154   Объявляет — ULevel* CurrentLevel = PersistentLevel;
7157 Вызывает check(CurrentLevel)
7159 Объявляет — FString LevelName;
7161 Объявляет — const FSeamlessTravelHandler& SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld(this);
7162 Если (SeamlessTravelHandler.IsInTransition())
7165   Записывает в LevelName значение SeamlessTravelHandler.GetDestinationMapName()
7166   Вызывает Connection->SetClientWorldPackageName(NAME_None)
7168 Иначе
7170   Записывает в LevelName значение CurrentLevel->GetOutermost()->GetName()
7171   Вызывает Connection->SetClientWorldPackageName(CurrentLevel->GetOutermost()->GetFName())
7173 Если (UGameInstance* GameInst = GetGameInstance())
7175   Вызывает GameInst->ModifyClientTravelLevelURL(LevelName)
7178 Объявляет — FString GameName;
7179 Объявляет — FString RedirectURL;
7180 Если (AuthorityGameMode != NULL)
7182   Записывает в GameName значение AuthorityGameMode->GetClass()->GetPathName()
7183   Вызывает AuthorityGameMode->GameWelcomePlayer(Connection, RedirectURL)
7186 Вызывает FNetControlMessage<NMT_Welcome>::Send(Connection, LevelName, GameName, RedirectURL)
7188 Объявляет — FString ClientNetPingICMPAddress;
7189 Объявляет — FString ClientNetPingUDPAddress;
7190 Объявляет — FString ClientNetPingAccelUDPAddress;
7192 Если (FParse::Value(FCommandLine::Get(), TEXT("ClientNetPingICMPAddress="), ClientNetPingICMPAddress) && ClientNetPingICMPAddress.Len() > 0)
7194   Объявляет — const uint32 PingType = static_cast<uint32>(EPingType::ICMP);
7195   Объявляет — ENetPingControlMessage MessageType = ENetPingControlMessage::SetPingAddress;
7196   Объявляет — FString MessageStr = FString::Printf(TEXT("%i=%s"), PingType, ToCStr(ClientNetPingICMPAddress));
7198   Вызывает FNetControlMessage<NMT_NetPing>::Send(Connection, MessageType, MessageStr)
7201 Если (FParse::Value(FCommandLine::Get(), TEXT("ClientNetPingUDPAddress="), ClientNetPingUDPAddress) && ClientNetPingUDPAddress.Len() > 0)
7203   Объявляет — const uint32 PingType = static_cast<uint32>(EPingType::UDPQoS);
7204   Объявляет — ENetPingControlMessage MessageType = ENetPingControlMessage::SetPingAddress;
7205   Объявляет — FString MessageStr = FString::Printf(TEXT("%i=%s"), PingType, ToCStr(ClientNetPingUDPAddress));
7207   Вызывает FNetControlMessage<NMT_NetPing>::Send(Connection, MessageType, MessageStr)
7212 Если (FParse::Value(FCommandLine::Get(), TEXT("ClientNetPingAccelUDPAddress="), ClientNetPingAccelUDPAddress) && ClientNetPingAccelUDPAddress.Len() > 0)
7214   Объявляет — const uint32 PingType = static_cast<uint32>(EPingType::UDPQoS);
7215   Объявляет — ENetPingControlMessage MessageType = ENetPingControlMessage::SetAlternatePingAddress;
7216   Объявляет — FString MessageStr = FString::Printf(TEXT("%i=%s"), PingType, ToCStr(ClientNetPingAccelUDPAddress));
7218   Вызывает FNetControlMessage<NMT_NetPing>::Send(Connection, MessageType, MessageStr)
7221 Вызывает Connection->FlushNet()
7224 Записывает в Connection->QueuedBits значение 0
7225 Вызывает Connection->SetClientLoginState( EClientLoginState::Welcomed )
```

<a id="sym-1361010"></a>

## UWorld::DestroySwappedPC

Source/Runtime/Engine/Private/World.cpp, строка 7228 · function

```
bool UWorld::DestroySwappedPC(UNetConnection * Connection)
```

AST · строки 7228–7241

```
7230 Цикл — for( FConstPlayerControllerIterator Iterator = GetPlayerControllerIterator(); Iterator; ++Iterator )
7232   Объявляет — APlayerController* PlayerController = Iterator->Get();
7233   Если (PlayerController && PlayerController->Player == NULL && PlayerController->PendingSwapConnection == Connection)
7235     Вызывает DestroyActor(PlayerController)
7236     Возвращает true
7240 Возвращает false
```

<a id="sym-1361011"></a>

## UWorld::NotifyControlMessage

Source/Runtime/Engine/Private/World.cpp, строка 7243 · function

```
void UWorld::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 7243–7829

```
7245 Если ( NetDriver->ServerConnection )
7247   Вызывает check(Connection == NetDriver->ServerConnection)
7250   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
7251     Вызывает UE_LOGF(LogNet, Verbose, "Level client received: %ls", FNetControlMessageInfo::GetName(MessageType))
7253   Выбор ветви — switch (MessageType)
7255     Ветка NMT_CloseChildConnection
7257       Объявляет — int32 NetPlayerIndexToClose;
7258       Если (FNetControlMessage<NMT_CloseChildConnection>::Receive(Bunch, NetPlayerIndexToClose))
7260         Вызывает UE_LOGF(LogNet, Log, "Received NMT_CloseChildConnection with NetPlayerIndex %d on the client", NetPlayerIndexToClose)
7262         Если (UChildConnection* ChildConnection = Connection->GetChildConnectionWithNetPlayerIndex(NetPlayerIndexToClose))
7265           Вызывает ChildConnection->CloseAndRemoveChild(UE::Net::ECloseChildFlags::None)
7267         Иначе
7269           Вызывает UE_LOGF(LogNet, Warning, "Unable to find a child connection matching NetPlayerIndex %d", NetPlayerIndexToClose)
7272       Выходит из ближайшего цикла или switch — break;
7275     Ветка NMT_Failure
7279       Объявляет — FString EntryURL = "?failed";
7280       Объявляет — FString ErrorMsg;
7282       Если (FNetControlMessage<NMT_Failure>::Receive(Bunch, ErrorMsg))
7284         Если (ErrorMsg.IsEmpty())
7286           Записывает в ErrorMsg значение NSLOCTEXT("NetworkErrors", "GenericConnectionFailed", "Connection Failed.").ToString()
7289         Если (Connection != nullptr)
7291           Вызывает Connection->SendCloseReason(ENetCloseResult::FailureReceived)
7294         Вызывает GEngine->BroadcastNetworkFailure(this, NetDriver, ENetworkFailure::FailureReceived, ErrorMsg)
7296         Если (Connection != nullptr)
7298           Вызывает Connection->Close(ENetCloseResult::FailureReceived)
7302       Выходит из ближайшего цикла или switch — break;
7304     Ветка NMT_DebugText
7307       Объявляет — FString Text;
7309       Если (FNetControlMessage<NMT_DebugText>::Receive(Bunch, Text))
7311         Вызывает UE_LOGF(LogNet, Log, "%ls received NMT_DebugText Text=[%ls] Desc=%ls DescRemote=%ls", *Connection->Driver->GetDescription(), *Text, *Connection->LowLevelDescribe(), ToCStr(Connection->LowLevelGetRemoteAddress(true)))
7316       Выходит из ближайшего цикла или switch — break;
7318     Ветка NMT_NetGUIDAssign
7320       Объявляет — FNetworkGUID NetGUID;
7321       Объявляет — FString Path;
7323       Если (FNetControlMessage<NMT_NetGUIDAssign>::Receive(Bunch, NetGUID, Path))
7325         Вызывает UE_LOGF(LogNet, Verbose, "NMT_NetGUIDAssign  NetGUID %ls. Path: %ls. ", *NetGUID.ToString(), *Path)
7326         Вызывает Connection->PackageMap->ResolvePathAndAssignNetGUID(NetGUID, Path)
7329       Выходит из ближайшего цикла или switch — break;
7333 Иначе
7336   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
7337     Вызывает UE_LOGF(LogNet, Verbose, "Level server received: %ls", FNetControlMessageInfo::GetName(MessageType))
7339   Если ( !Connection->IsClientMsgTypeValid( MessageType ) )
7342     Вызывает UE_LOGF(LogNet, Error, "IsClientMsgTypeValid FAILED (%i): Remote Address = %ls", (int)MessageType, ToCStr(Connection->LowLevelGetRemoteAddress(true)))
7344     Вызывает Bunch.SetError()
7345     Завершает вызов без значения
7348   Выбор ветви — switch (MessageType)
7350     Ветка NMT_CloseChildConnection
7352       Объявляет — int32 NetPlayerIndexToClose;
7353       Если (FNetControlMessage<NMT_CloseChildConnection>::Receive(Bunch, NetPlayerIndexToClose))
7355         Вызывает UE_LOGF(LogNet, Log, "Received NMT_CloseChildConnection with NetPlayerIndex %d on the server", NetPlayerIndexToClose)
7357         Если (UChildConnection* ChildConnection = Connection->GetChildConnectionWithNetPlayerIndex(NetPlayerIndexToClose))
7359           Вызывает ChildConnection->CloseAndRemoveChild(UE::Net::ECloseChildFlags::DestroyActors)
7361         Иначе
7363           Вызывает UE_LOGF(LogNet, Warning, "Unable to find a child connection matching NetPlayerIndex %d", NetPlayerIndexToClose)
7366       Выходит из ближайшего цикла или switch — break;
7369     Ветка NMT_Hello
7371       Объявляет — uint8 IsLittleEndian = 0;
7372       Объявляет — uint32 RemoteNetworkVersion = 0;
7373       Объявляет — uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
7374       Объявляет — FString EncryptionToken;
7376       Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = NetDriver->GetNetworkRuntimeFeatures();
7377       Объявляет — EEngineNetworkRuntimeFeatures RemoteNetworkFeatures = EEngineNetworkRuntimeFeatures::None;
7379       Если (FNetControlMessage<NMT_Hello>::Receive(Bunch, IsLittleEndian, RemoteNetworkVersion, EncryptionToken, RemoteNetworkFeatures))
7381         Объявляет — const bool bIsNetCLCompatible = FNetworkVersion::IsNetworkCompatible(LocalNetworkVersion, RemoteNetworkVersion);
7382         Объявляет — const bool bAreNetFeaturesCompatible = FNetworkVersion::AreNetworkRuntimeFeaturesCompatible(LocalNetworkFeatures, RemoteNetworkFeatures);
7384         Если (!bIsNetCLCompatible || !bAreNetFeaturesCompatible)
7386           Объявляет — TStringBuilder<128> LocalNetFeaturesDescription;
7387           Объявляет — TStringBuilder<128> RemoteNetFeaturesDescription;
7388           Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(LocalNetworkFeatures, LocalNetFeaturesDescription)
7389           Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(RemoteNetworkFeatures, RemoteNetFeaturesDescription)
7391           Вызывает UE_LOGF(LogNet, Log, "NotifyControlMessage: Client %ls connecting with invalid version. LocalNetworkVersion: %u, RemoteNetworkVersion: %u, LocalNetFeatures=%ls, RemoteNetFeatures=%ls", *Connection->GetName(), LocalNetworkVersion, RemoteNetworkVersion, LocalNetFeaturesDescription.ToString(), RemoteNetFeaturesDescription.ToString() )
7397           Вызывает FNetControlMessage<NMT_Upgrade>::Send(Connection, LocalNetworkVersion, LocalNetworkFeatures)
7398           Вызывает Connection->FlushNet(true)
7401           Если (!bIsNetCLCompatible)
7403             Вызывает Connection->Close(ENetCloseResult::Upgrade)
7404             Ветка препроцессора — #if USE_SERVER_PERF_COUNTERS
7405               Вызывает PerfCountersIncrement(TEXT("ClosedConnectionsDueToIncompatibleVersion"))
7409         Иначе
7411           Если (EncryptionToken.IsEmpty())
7413             Объявляет — EEncryptionFailureAction FailureResult = EEncryptionFailureAction::Default;
7415             Если (FNetDelegates::OnReceivedNetworkEncryptionFailure.IsBound())
7417               Записывает в FailureResult значение FNetDelegates::OnReceivedNetworkEncryptionFailure.Execute(Connection)
7420             Объявляет — const bool bGameplayDisableEncryptionCheck = FailureResult == EEncryptionFailureAction::AllowConnection;
7421             Объявляет — const bool bEncryptionRequired = NetDriver->IsEncryptionRequired() && !bGameplayDisableEncryptionCheck;
7423             Если (!bEncryptionRequired)
7425               Вызывает Connection->SendChallengeControlMessage()
7427             Иначе
7429               Объявляет — FString FailureMsg("Encryption token missing");
7431               Вызывает UE_LOGF(LogNet, Warning, "%ls: No EncryptionToken specified, disconnecting.", ToCStr(Connection->GetName()))
7433               Вызывает Connection->SendCloseReason(ENetCloseResult::EncryptionTokenMissing)
7434               Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, FailureMsg)
7435               Вызывает Connection->FlushNet(true)
7436               Вызывает Connection->Close(ENetCloseResult::EncryptionTokenMissing)
7439           Иначе
7441             Если (FNetDelegates::OnReceivedNetworkEncryptionToken.IsBound())
7443               Вызывает FNetDelegates::OnReceivedNetworkEncryptionToken.Execute(EncryptionToken, FOnEncryptionKeyResponse::CreateUObject(Connection, &UNetConnection::SendChallengeControlMessage))
7446             Иначе
7448               Объявляет — FString FailureMsg("Encryption failure");
7450               Вызывает UE_LOGF(LogNet, Warning, "%ls: No delegate available to handle encryption token, disconnecting.", ToCStr(Connection->GetName()))
7453               Вызывает Connection->SendCloseReason(ENetCloseResult::EncryptionFailure)
7454               Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, FailureMsg)
7455               Вызывает Connection->FlushNet(true)
7456               Вызывает Connection->Close(ENetCloseResult::EncryptionFailure)
7462       Выходит из ближайшего цикла или switch — break;
7465     Ветка NMT_Netspeed
7467       Объявляет — int32 Rate;
7469       Если (FNetControlMessage<NMT_Netspeed>::Receive(Bunch, Rate))
7471         Записывает в Connection->CurrentNetSpeed значение FMath::Clamp(Rate, 1800, NetDriver->MaxClientRate)
7472         Вызывает UE_LOGF(LogNet, Log, "Client netspeed is %i", Connection->CurrentNetSpeed)
7475       Выходит из ближайшего цикла или switch — break;
7477     Ветка NMT_Abort
7479       Выходит из ближайшего цикла или switch — break;
7481     Ветка NMT_Skip
7483       Выходит из ближайшего цикла или switch — break;
7485     Ветка NMT_Login
7488       Объявляет — FUniqueNetIdRepl UniqueIdRepl;
7489       Объявляет — FString OnlinePlatformName;
7490       Объявляет — FString& RequestURL = Connection->RequestURL;
7493       Обновляет Bunch.ArMaxSerializeSize операцией += с (16 * 1024 * 1024)
7495       Объявляет — bool bReceived = FNetControlMessage<NMT_Login>::Receive(Bunch, Connection->ClientResponse, RequestURL, UniqueIdRepl, OnlinePlatformName);
7498       Обновляет Bunch.ArMaxSerializeSize операцией -= с (16 * 1024 * 1024)
7500       Если (bReceived)
7503         Объявляет — const TCHAR* NewRequestURL = *RequestURL;
7505         Цикл — for (; *NewRequestURL != '\0' && *NewRequestURL != '?' && *NewRequestURL != '#'; NewRequestURL++)
7508         Вызывает UE_LOGF(LogNet, Log, "Login request: %ls userId: %ls platform: %ls", NewRequestURL, UniqueIdRepl.IsValid() ? *UniqueIdRepl.ToDebugString() : TEXT("UNKNOWN"), *OnlinePlatformName)
7514         Объявляет — FURL InURL( NULL, NewRequestURL, TRAVEL_Absolute );
7516         Если ( !InURL.Valid )
7518           Записывает в RequestURL значение NewRequestURL
7520           Вызывает UE_LOGF( LogNet, Error, "NMT_Login: Invalid URL %ls", *RequestURL )
7521           Вызывает Bunch.SetError()
7522           Выходит из ближайшего цикла или switch — break;
7525         Если (InURL.HasOption(TEXT("Proxy")))
7529           Вызывает Connection->SetProxyConnection(true)
7532         Объявляет — int32 SplitscreenCount = FMath::Min(Connection->Children.Num() + 1, 255);
7535         Вызывает InURL.RemoveOption(TEXT("SplitscreenCount"))
7536         Вызывает InURL.AddOption(*FString::Printf(TEXT("SplitscreenCount=%i"), SplitscreenCount))
7538         Записывает в RequestURL значение InURL.ToString()
7541         Объявляет — const TCHAR* Tmp = *RequestURL;
7542         Цикл — for (; *Tmp && *Tmp != '?'; Tmp++)
7542           Операция — ;
7545         Записывает в Connection->PlayerId значение UniqueIdRepl
7548         Вызывает Connection->SetPlayerOnlinePlatformName(FName(*OnlinePlatformName))
7551         Объявляет — AGameModeBase* GameMode = GetAuthGameMode();
7552         Объявляет — AGameModeBase::FOnPreLoginCompleteDelegate OnComplete = AGameModeBase::FOnPreLoginCompleteDelegate::CreateUObject( this, &UWorld::PreLoginComplete, TWeakObjectPtr<UNetConnection>(Connection));
7554         Если (GameMode)
7556           Вызывает GameMode->PreLoginAsync(Tmp, Connection->LowLevelGetRemoteAddress(), Connection->PlayerId, OnComplete)
7558         Иначе
7560           Вызывает OnComplete.ExecuteIfBound(FString())
7563       Иначе
7565         Вызывает Connection->ClientResponse.Empty()
7566         Вызывает RequestURL.Empty()
7569       Выходит из ближайшего цикла или switch — break;
7571     Ветка NMT_Join
7573       Если (Connection->PlayerController == NULL)
7576         Объявляет — FString ErrorMsg;
7577         Вызывает UE_LOGF(LogNet, Log, "Join request: %ls", *Connection->RequestURL)
7579         Объявляет — FURL InURL( NULL, *Connection->RequestURL, TRAVEL_Absolute );
7581         Если ( !InURL.Valid )
7583           Вызывает UE_LOGF( LogNet, Error, "NMT_Login: Invalid URL %ls", *Connection->RequestURL )
7584           Вызывает Bunch.SetError()
7585           Выходит из ближайшего цикла или switch — break;
7588         Вызывает UE::Private::World::ParseAndSetClientHandshakeId(InURL, Connection)
7590         Записывает в Connection->PlayerController значение SpawnPlayActor( Connection, ROLE_AutonomousProxy, InURL, Connection->PlayerId, ErrorMsg, 0 )
7591         Если (Connection->PlayerController == NULL)
7594           Вызывает UE_LOGF(LogNet, Log, "Join failure: %ls", *ErrorMsg)
7595           Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackEvent(TEXT("JOIN FAILURE"), *ErrorMsg, Connection))
7597           Вызывает Connection->SendCloseReason(ENetCloseResult::JoinFailure)
7598           Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg)
7599           Вызывает Connection->FlushNet(true)
7600           Вызывает Connection->Close(ENetCloseResult::JoinFailure)
7602         Иначе
7605           Вызывает UE_LOGF(LogNet, Log, "Join succeeded: %ls", *Connection->PlayerController->PlayerState->GetPlayerName())
7606           Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackEvent(TEXT("JOIN"), *Connection->PlayerController->PlayerState->GetPlayerName(), Connection))
7608           Вызывает Connection->SetClientLoginState(EClientLoginState::ReceivedJoin)
7611           Объявляет — FString LevelName;
7612           Объявляет — FSeamlessTravelHandler &SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld( this );
7614           Если (SeamlessTravelHandler.IsInTransition())
7617             Записывает в LevelName значение SeamlessTravelHandler.GetDestinationMapName()
7619           Иначе
7619             Если (!Connection->PlayerController->HasClientLoadedCurrentWorld())
7622               Объявляет — FString NewLevelName = GetOutermost()->GetName();
7623               Вызывает UE_LOGF(LogNet, Log, "Client joined but was sent to another level. Asking client to travel to: '%ls'", *NewLevelName)
7624               Записывает в LevelName значение NewLevelName
7626           Если (LevelName != TEXT(""))
7628             Вызывает Connection->PlayerController->ClientTravel(LevelName, TRAVEL_Relative, true)
7632           Записывает в Connection->QueuedBits значение 0
7635       Выходит из ближайшего цикла или switch — break;
7637     Ветка NMT_JoinSplit
7640       Объявляет — FString SplitRequestURL;
7641       Объявляет — FUniqueNetIdRepl SplitRequestUniqueIdRepl;
7643       Если (FNetControlMessage<NMT_JoinSplit>::Receive(Bunch, SplitRequestURL, SplitRequestUniqueIdRepl))
7646         Объявляет — const TCHAR* NewRequestURL = *SplitRequestURL;
7648         Цикл — for (; *NewRequestURL != '\0' && *NewRequestURL != '?' && *NewRequestURL != '#'; NewRequestURL++)
7650         Вызывает UE_LOGF(LogNet, Log, "Join splitscreen request: %ls userId: %ls parentUserId: %ls", NewRequestURL, SplitRequestUniqueIdRepl.IsValid() ? *SplitRequestUniqueIdRepl.ToString() : TEXT("Invalid"), Connection->PlayerId.IsValid() ? *Connection->PlayerId.ToString() : TEXT("Invalid"))
7659         Объявляет — FURL InURL(NULL, NewRequestURL, TRAVEL_Absolute);
7661         Если (!InURL.Valid)
7663           Записывает в SplitRequestURL значение NewRequestURL
7665           Вызывает UE_LOGF(LogNet, Error, "NMT_JoinSplit: Invalid URL %ls", *SplitRequestURL)
7666           Вызывает Bunch.SetError()
7667           Выходит из ближайшего цикла или switch — break;
7670         Объявляет — int32 SplitscreenCount = FMath::Min(Connection->Children.Num() + 2, 255);
7673         Вызывает InURL.RemoveOption(TEXT("SplitscreenCount"))
7674         Вызывает InURL.AddOption(*FString::Printf(TEXT("SplitscreenCount=%i"), SplitscreenCount))
7676         Записывает в SplitRequestURL значение InURL.ToString()
7679         Объявляет — const TCHAR* Tmp = *SplitRequestURL;
7680         Цикл — for (; *Tmp && *Tmp != '?'; Tmp++)
7680           Операция — ;
7683         Объявляет — AGameModeBase* GameMode = GetAuthGameMode();
7684         Объявляет — AGameModeBase::FOnPreLoginCompleteDelegate OnComplete = AGameModeBase::FOnPreLoginCompleteDelegate::CreateUObject( this, &UWorld::PreLoginCompleteSplit, TWeakObjectPtr<UNetConnection>(Connection), SplitRequestUniqueIdRepl, SplitRequestURL);
7686         Если (GameMode)
7688           Вызывает GameMode->PreLoginAsync(Tmp, Connection->LowLevelGetRemoteAddress(), SplitRequestUniqueIdRepl, OnComplete)
7690         Иначе
7692           Вызывает OnComplete.ExecuteIfBound(FString())
7696       Выходит из ближайшего цикла или switch — break;
7698     Ветка NMT_JoinNoPawn
7700       Если (NetDriver->HasSupportForNoPawnConnection())
7702         Объявляет — FURL InURL(NULL, *Connection->RequestURL, TRAVEL_Absolute);
7704         Если (!InURL.Valid)
7706           Вызывает UE_LOGF(LogNet, Error, "NMT_JoinNoPawn: Invalid URL %ls", *Connection->RequestURL)
7707           Вызывает Bunch.SetError()
7708           Выходит из ближайшего цикла или switch — break;
7711         Вызывает UE::Private::World::ParseAndSetClientHandshakeId(InURL, Connection)
7713         Вызывает SpawnAndSetNoPawnPlayerController(Connection, 0, 0)
7715         Ветка препроцессора — #if WITH_EDITORONLY_DATA
7716           Вызывает check(CurrentLevel)
7717           Ветка препроцессора — #else
7718             Объявляет — ULevel* CurrentLevel = PersistentLevel;
7721         Вызывает Connection->SetClientWorldPackageName(CurrentLevel->GetOutermost()->GetFName())
7723       Иначе
7725         Объявляет — FString Msg("Server doesn't support NMT_JoinNoPawn.");
7726         Вызывает Connection->SendCloseReason(ENetCloseResult::JoinFailure)
7727         Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, Msg)
7728         Вызывает Connection->FlushNet(true)
7729         Вызывает Connection->Close(ENetCloseResult::JoinFailure)
7732       Выходит из ближайшего цикла или switch — break;
7734     Ветка NMT_JoinNoPawnSplit
7736       Если (NetDriver->HasSupportForNoPawnConnection())
7738         Объявляет — FString SplitRequestURL;
7739         Объявляет — FUniqueNetIdRepl UniqueIdRepl;
7740         Если (FNetControlMessage<NMT_JoinNoPawnSplit>::Receive(Bunch, SplitRequestURL, UniqueIdRepl))
7742           Объявляет — FURL InURL(NULL, *SplitRequestURL, TRAVEL_Absolute);
7744           Если (!InURL.Valid)
7746             Вызывает UE_LOGF(LogNet, Error, "NMT_JoinNoPawnSplit: Invalid URL %ls", *SplitRequestURL)
7747             Вызывает Bunch.SetError()
7748             Выходит из ближайшего цикла или switch — break;
7751           Объявляет — FActorSpawnParameters SpawnInfo;
7752           Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
7753           Записывает в SpawnInfo.bDeferConstruction значение true
7755           Объявляет — int32 NetPlayerIndex = 0;
7756           Объявляет — UChildConnection* ChildConnection = Connection->CreateChild(&NetPlayerIndex);
7757           Записывает в ChildConnection->PlayerId значение UniqueIdRepl
7759           Вызывает UE::Private::World::ParseAndSetClientHandshakeId(InURL, ChildConnection)
7761           Объявляет — const int32 LocalPlayerIdentifier = UE::Private::World::GetLocalPlayerIdentifier(InURL);
7763           Вызывает SpawnAndSetNoPawnPlayerController(ChildConnection, NetPlayerIndex, LocalPlayerIdentifier)
7765           Ветка препроцессора — #if WITH_EDITORONLY_DATA
7766             Вызывает check(CurrentLevel)
7767             Ветка препроцессора — #else
7768               Объявляет — ULevel* CurrentLevel = PersistentLevel;
7771           Вызывает ChildConnection->SetClientWorldPackageName(CurrentLevel->GetOutermost()->GetFName())
7774       Иначе
7776         Вызывает UE_LOGF(LogNet, Log, "Server doesn't support NMT_JoinNoPawnSplit (enable with UNetDriver::SetSupportForNoPawnConnection() or net.EnableSupportForNoPawnConnection).")
7777         Объявляет — FString Msg("Server doesn't support NMT_JoinNoPawnSplit.");
7778         Вызывает Connection->SendCloseReason(ENetCloseResult::JoinFailure)
7779         Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, Msg)
7780         Вызывает Connection->FlushNet(true)
7781         Вызывает Connection->Close(ENetCloseResult::JoinFailure)
7784       Выходит из ближайшего цикла или switch — break;
7786     Ветка NMT_PCSwap
7788       Объявляет — UNetConnection* SwapConnection = Connection;
7789       Объявляет — int32 ChildIndex;
7791       Если (FNetControlMessage<NMT_PCSwap>::Receive(Bunch, ChildIndex))
7793         Если (ChildIndex >= 0)
7795           Записывает в SwapConnection значение Connection->Children.IsValidIndex(ChildIndex) ? ToRawPtr(Connection->Children[ChildIndex]) : nullptr
7798         Объявляет — bool bSuccess = false;
7800         Если (SwapConnection != nullptr)
7802           Записывает в bSuccess значение DestroySwappedPC(SwapConnection)
7805         Если (!bSuccess)
7807           Вызывает UE_LOGF(LogNet, Log, "Received invalid swap message with child index %i", ChildIndex)
7811       Выходит из ближайшего цикла или switch — break;
7813     Ветка NMT_DebugText
7816       Объявляет — FString Text;
7818       Если (FNetControlMessage<NMT_DebugText>::Receive(Bunch, Text))
7820         Вызывает UE_LOGF(LogNet, Log, "%ls received NMT_DebugText Text=[%ls] Desc=%ls DescRemote=%ls", *Connection->Driver->GetDescription(), *Text, *Connection->LowLevelDescribe(), ToCStr(Connection->LowLevelGetRemoteAddress(true)))
7825       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1361012"></a>

## UWorld::PreLoginCheckError

Source/Runtime/Engine/Private/World.cpp, строка 7831 · function

```
bool UWorld::PreLoginCheckError(UNetConnection * Connection,const FString & ErrorMsg)
```

AST · строки 7831–7854

```
7833 Если (Connection)
7835   Если (ErrorMsg.IsEmpty())
7837     Возвращает true
7840   Вызывает UE_LOGF(LogNet, Log, "PreLogin failure: %ls", *ErrorMsg)
7841   Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackEvent(TEXT("PRELOGIN FAILURE"), *ErrorMsg, Connection))
7842   Вызывает Connection->SendCloseReason(ENetCloseResult::PreLoginFailure)
7843   Объявляет — FString ErrorMsgCopy(ErrorMsg);
7844   Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsgCopy)
7845   Вызывает Connection->FlushNet(true)
7846   Вызывает Connection->Close(ENetCloseResult::PreLoginFailure)
7848 Иначе
7850   Вызывает UE_LOGF(LogNet, Log, "PreLogin failure: connection was null")
7853 Возвращает false
```

<a id="sym-1361013"></a>

## UWorld::PreLoginComplete

Source/Runtime/Engine/Private/World.cpp, строка 7856 · function

```
void UWorld::PreLoginComplete(const FString & ErrorMsg,TWeakObjectPtr<UNetConnection> WeakConnection)
```

AST · строки 7856–7865

```
7858 Объявляет — UNetConnection* Connection = WeakConnection.Get();
7859 Если (!PreLoginCheckError(Connection, ErrorMsg))
7861   Завершает вызов без значения
7864 Вызывает WelcomePlayer(Connection)
```

<a id="sym-1361014"></a>

## UWorld::PreLoginCompleteSplit

Source/Runtime/Engine/Private/World.cpp, строка 7867 · function

```
void UWorld::PreLoginCompleteSplit(const FString & ErrorMsg,TWeakObjectPtr<UNetConnection> WeakConnection,FUniqueNetIdRepl SplitRequestUniqueIdRepl,FString SplitRequestURL)
```

AST · строки 7867–7921

```
7869 Объявляет — UNetConnection* Connection = WeakConnection.Get();
7870 Если (!PreLoginCheckError(Connection, ErrorMsg))
7872   Завершает вызов без значения
7876 Вызывает check(Connection->GetUChildConnection() == NULL)
7877 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7878   Вызывает check(CurrentLevel)
7879   Ветка препроцессора — #else
7880     Объявляет — ULevel* CurrentLevel = PersistentLevel;
7883 Объявляет — int32 NetPlayerIndex = 0;
7884 Объявляет — UChildConnection* ChildConn = Connection->CreateChild(&NetPlayerIndex);
7885 Записывает в ChildConn->PlayerId значение SplitRequestUniqueIdRepl
7886 Вызывает ChildConn->SetPlayerOnlinePlatformName(Connection->GetPlayerOnlinePlatformName())
7887 Записывает в ChildConn->RequestURL значение SplitRequestURL
7888 Вызывает ChildConn->SetClientWorldPackageName(CurrentLevel->GetOutermost()->GetFName())
7891 Объявляет — FURL JoinSplitURL(NULL, *SplitRequestURL, TRAVEL_Absolute);
7893 Вызывает UE::Private::World::ParseAndSetClientHandshakeId(JoinSplitURL, ChildConn)
7895 Объявляет — const int32 LocalPlayerIdentifier = UE::Private::World::GetLocalPlayerIdentifier(JoinSplitURL);
7897 Вызывает UE_LOGF(LogNet, Log, "JOINSPLIT: Join request: URL=%ls", *JoinSplitURL.ToString())
7898 Объявляет — FString SpawnErrorMsg;
7899 Объявляет — APlayerController* PC = SpawnPlayActor(ChildConn, ROLE_AutonomousProxy, JoinSplitURL, ChildConn->PlayerId, SpawnErrorMsg, NetPlayerIndex, LocalPlayerIdentifier);
7900 Если (PC == NULL)
7903   Вызывает UE_LOGF(LogNet, Log, "JOINSPLIT: Join failure: %ls", *SpawnErrorMsg)
7904   Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackEvent(TEXT("JOINSPLIT FAILURE"), *SpawnErrorMsg, Connection))
7906   Вызывает Connection->Children.Remove(ChildConn)
7909   Вызывает Connection->SendCloseReason(ENetCloseResult::JoinSplitFailure)
7910   Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, SpawnErrorMsg)
7911   Вызывает Connection->FlushNet(true)
7912   Вызывает Connection->Close(ENetCloseResult::JoinSplitFailure)
7914 Иначе
7917   Вызывает UE_LOGF(LogNet, Log, "JOINSPLIT: Succeeded: %ls PlayerId: %ls", *ChildConn->PlayerController->PlayerState->GetPlayerName(), *ChildConn->PlayerController->PlayerState->GetUniqueId().ToDebugString())
```

<a id="sym-1361015"></a>

## UWorld::Listen

Source/Runtime/Engine/Private/World.cpp, строка 7923 · function

```
bool UWorld::Listen(FURL & InURL)
```

AST · строки 7923–7997

```
7925 Ветка препроцессора — #if WITH_SERVER_CODE
7926   Вызывает LLM_SCOPE(ELLMTag::Networking)
7928   Если ( NetDriver )
7930     Вызывает GEngine->BroadcastNetworkFailure(this, NetDriver, ENetworkFailure::NetDriverAlreadyExists)
7931     Возвращает false
7935   Объявляет — FName NetDriverDefinition = NAME_GameNetDriver;
7936   Если (InURL.HasOption(TEXT("NetDriverDef=")))
7938     Записывает в NetDriverDefinition значение InURL.GetOption(TEXT("NetDriverDef="), nullptr)
7941   Если (GEngine->CreateNamedNetDriver(this, NAME_GameNetDriver, NetDriverDefinition))
7943     Записывает в NetDriver значение GEngine->FindNamedNetDriver(this, NAME_GameNetDriver)
7944     Вызывает NetDriver->SetWorld(this)
7945     Объявляет — FLevelCollection* const SourceCollection = FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
7946     Если (SourceCollection)
7948       Вызывает SourceCollection->SetNetDriver(NetDriver)
7950     Объявляет — FLevelCollection* const StaticCollection = FindCollectionByType(ELevelCollectionType::StaticLevels);
7951     Если (StaticCollection)
7953       Вызывает StaticCollection->SetNetDriver(NetDriver)
7957   Если (NetDriver == nullptr)
7959     Вызывает GEngine->BroadcastNetworkFailure(this, NULL, ENetworkFailure::NetDriverCreateFailure)
7960     Возвращает false
7963   Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
7964   Объявляет — const bool bReuseAddressAndPort = WorldSettings ? WorldSettings->bReuseAddressAndPort : false;
7966   Объявляет — FString Error;
7967   Если ( !NetDriver->InitListen( this, InURL, bReuseAddressAndPort, Error ) )
7969     Вызывает GEngine->BroadcastNetworkFailure(this, NetDriver, ENetworkFailure::NetDriverListenFailure, Error)
7970     Вызывает UE_LOGF(LogWorld, Log, "Failed to listen: %ls", *Error )
7971     Вызывает GEngine->DestroyNamedNetDriver(this, NetDriver->NetDriverName)
7972     Записывает в NetDriver значение nullptr
7973     Объявляет — FLevelCollection* SourceCollection = FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
7974     Если (SourceCollection)
7976       Вызывает SourceCollection->SetNetDriver(nullptr)
7978     Объявляет — FLevelCollection* StaticCollection = FindCollectionByType(ELevelCollectionType::StaticLevels);
7979     Если (StaticCollection)
7981       Вызывает StaticCollection->SetNetDriver(nullptr)
7983     Возвращает false
7985   Объявляет — static const bool bLanPlay = FParse::Param(FCommandLine::Get(),TEXT("lanplay"));
7986   Объявляет — const bool bLanSpeed = bLanPlay || InURL.HasOption(TEXT("LAN"));
7987   Если ( !bLanSpeed && (NetDriver->MaxInternetClientRate < NetDriver->MaxClientRate) && (NetDriver->MaxInternetClientRate > 2500) )
7989     Записывает в NetDriver->MaxClientRate значение NetDriver->MaxInternetClientRate
7992   Записывает в NextSwitchCountdown значение NetDriver->ServerTravelPause
7993   Возвращает true
7994   Ветка препроцессора — #else
7995     Возвращает false
```

<a id="sym-1361016"></a>

## UWorld::IsPlayingReplay

Source/Runtime/Engine/Private/World.cpp, строка 7999 · function

```
bool UWorld::IsPlayingReplay() const
```

AST · строки 7999–8002

```
8001 Возвращает (DemoNetDriver && DemoNetDriver->IsPlaying())
```

<a id="sym-1361017"></a>

## UWorld::IsRecordingReplay

Source/Runtime/Engine/Private/World.cpp, строка 8004 · function

```
bool UWorld::IsRecordingReplay() const
```

AST · строки 8004–8018

```
8006 Объявляет — const UGameInstance* GameInst = GetGameInstance();
8007 Объявляет — const UReplaySubsystem* ReplaySubsystem = GameInst ? GameInst->GetSubsystem<UReplaySubsystem>() : nullptr;
8009 Если (ReplaySubsystem)
8011   Возвращает ReplaySubsystem->IsRecording()
8013 Иначе
8016   Возвращает (DemoNetDriver && DemoNetDriver->IsServer())
```

<a id="sym-1361018"></a>

## UWorld::PrepareMapChange

Source/Runtime/Engine/Private/World.cpp, строка 8020 · function

```
void UWorld::PrepareMapChange(const TArray<FName> & LevelNames)
```

AST · строки 8020–8027

```
8023 Если ( !GEngine->PrepareMapChange(this, LevelNames) )
8025   Вызывает UE_LOGF(LogWorld, Warning,"Preparing map change via %ls was not successful: %ls", *GetFullName(), *GEngine->GetMapChangeFailureDescription(this) )
```

<a id="sym-1361019"></a>

## UWorld::IsPreparingMapChange

Source/Runtime/Engine/Private/World.cpp, строка 8029 · function

```
bool UWorld::IsPreparingMapChange() const
```

AST · строки 8029–8032

```
8031 Возвращает GEngine->IsPreparingMapChange(const_cast<UWorld*>(this))
```

<a id="sym-1361020"></a>

## UWorld::IsMapChangeReady

Source/Runtime/Engine/Private/World.cpp, строка 8034 · function

```
bool UWorld::IsMapChangeReady() const
```

AST · строки 8034–8037

```
8036 Возвращает GEngine->IsReadyForMapChange(const_cast<UWorld*>(this))
```

<a id="sym-1361021"></a>

## UWorld::CancelPendingMapChange

Source/Runtime/Engine/Private/World.cpp, строка 8039 · function

```
void UWorld::CancelPendingMapChange()
```

Передаёт управление GEngine->CancelPendingMapChange с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 8039–8042

```
8041 Вызывает GEngine->CancelPendingMapChange(this)
```

<a id="sym-1361022"></a>

## UWorld::CommitMapChange

Source/Runtime/Engine/Private/World.cpp, строка 8044 · function

```
void UWorld::CommitMapChange()
```

AST · строки 8044–8054

```
8046 Если ( IsPreparingMapChange() )
8048   Вызывает GEngine->SetShouldCommitPendingMapChange(this, true)
8050 Иначе
8052   Вызывает UE_LOGF(LogWorld, Log, "AWorldSettings::CommitMapChange being called without a pending map change!")
```

<a id="sym-1361023"></a>

## UWorld::GetTimerManager

Source/Runtime/Engine/Private/World.cpp, строка 8056 · function

```
FTimerManager & UWorld::GetTimerManager() const
```

Границы Ctags · строки 8056–8059

```
8058 Возвращает (OwningGameInstance ? OwningGameInstance->GetTimerManager() : *TimerManager)
```

<a id="sym-1361024"></a>

## UWorld::GetLatentActionManager

Source/Runtime/Engine/Private/World.cpp, строка 8061 · function

```
FLatentActionManager & UWorld::GetLatentActionManager()
```

Границы Ctags · строки 8061–8064

```
8063 Возвращает (OwningGameInstance ? OwningGameInstance->GetLatentActionManager() : LatentActionManager)
```

<a id="sym-1361025"></a>

## UWorld::RequestNewWorldOrigin

Source/Runtime/Engine/Private/World.cpp, строка 8066 · function

```
void UWorld::RequestNewWorldOrigin(FIntVector InNewOriginLocation)
```

Выполняет присваивание RequestedOriginLocation из InNewOriginLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8066–8069

```
8068 Записывает в RequestedOriginLocation значение InNewOriginLocation
```

<a id="sym-1361026"></a>

## UWorld::SetNewWorldOrigin

Source/Runtime/Engine/Private/World.cpp, строка 8071 · function

```
bool UWorld::SetNewWorldOrigin(FIntVector InNewOriginLocation)
```

AST · строки 8071–8182

```
8073 Если (OriginLocation == InNewOriginLocation)
8075   Возвращает true
8080 Если (IsVisibilityRequestPending())
8082   Возвращает false
8085 Вызывает UE_LOGF(LogLevel, Log, "WORLD TRANSLATION BEGIN {%d, %d, %d} -> {%d, %d, %d}", OriginLocation.X, OriginLocation.Y, OriginLocation.Z, InNewOriginLocation.X, InNewOriginLocation.Y, InNewOriginLocation.Z)
8088 Объявляет — const double MoveStartTime = FPlatformTime::Seconds();
8091 Вызывает FCoreDelegates::PreWorldOriginOffset.Broadcast(this, OriginLocation, InNewOriginLocation)
8093 Объявляет — FVector Offset(OriginLocation - InNewOriginLocation);
8094 Записывает в OriginOffsetThisFrame значение Offset
8097 Вызывает Scene->ApplyWorldOffset(Offset)
8100 Если (PhysicsScene && FPhysScene::SupportsOriginShifting())
8102   Вызывает PhysicsScene->ApplyWorldOffset(Offset)
8106 Цикл — for(int32 LevelIndex = 0; LevelIndex < Levels.Num(); LevelIndex++)
8108   Объявляет — ULevel* LevelToShift = Levels[LevelIndex];
8112   Если (LevelToShift->bIsVisible || LevelToShift->IsPersistentLevel())
8114     Вызывает LevelToShift->ApplyWorldOffset(Offset, true)
8119 Если (NavigationSystem)
8121   Вызывает NavigationSystem->ApplyWorldOffset(Offset, true)
8126 Объявляет — TArray <UObject*> WorldChildren;
8127 Вызывает GetObjectsWithOuter(this, WorldChildren, EGetObjectsFlags::None)
8129 Перебор — for (UObject* ChildObject : WorldChildren)
8131   Объявляет — UActorComponent* Component = Cast<UActorComponent>(ChildObject);
8132   Если (Component && Component->GetOwner() == nullptr)
8134     Вызывает Component->ApplyWorldOffset(Offset, true)
8139 Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : LineBatchers)
8141   Если (LineBatcher)
8143     Вызывает LineBatcher->ApplyWorldOffset(Offset, true)
8147 Если (PhysicsField)
8149   Вызывает PhysicsField->ApplyWorldOffset(Offset, true)
8152 Объявляет — FIntVector PreviosWorldOriginLocation = OriginLocation;
8154 Записывает в OriginLocation значение InNewOriginLocation
8155 Записывает в RequestedOriginLocation значение InNewOriginLocation
8158 Цикл — for(int32 LevelIndex = 0; LevelIndex < Levels.Num(); LevelIndex++)
8160   Объявляет — ULevel* Level = Levels[LevelIndex];
8161   Если (Level->bIsVisible && Level->LevelScriptActor)
8164     Вызывает Level->LevelScriptActor->WorldOriginLocationChanged(PreviosWorldOriginLocation, OriginLocation)
8168 Если (AISystem != NULL)
8170   Вызывает AISystem->WorldOriginLocationChanged(PreviosWorldOriginLocation, OriginLocation)
8174 Вызывает FCoreDelegates::PostWorldOriginOffset.Broadcast(this, PreviosWorldOriginLocation, OriginLocation)
8176 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
8177 Объявляет — const double TimeTaken = CurrentTime - MoveStartTime;
8178 Вызывает UE_LOGF(LogLevel, Log, "WORLD TRANSLATION END {%d, %d, %d} took %.4f ms", OriginLocation.X, OriginLocation.Y, OriginLocation.Z, TimeTaken * 1000)
8181 Возвращает true
```

<a id="sym-1361027"></a>

## UWorld::NavigateTo

Source/Runtime/Engine/Private/World.cpp, строка 8184 · function

```
void UWorld::NavigateTo(FIntVector InLocation)
```

AST · строки 8184–8191

```
8186 Вызывает check(WorldComposition != NULL)
8188 Вызывает SetNewWorldOrigin(InLocation)
8189 Вызывает WorldComposition->UpdateStreamingState(FVector::ZeroVector)
8190 Вызывает FlushLevelStreaming()
```

<a id="sym-1361028"></a>

## FSeamlessTravelHandler::SetHandlerLoadedData

Source/Runtime/Engine/Private/World.cpp, строка 8197 · function

```
void FSeamlessTravelHandler::SetHandlerLoadedData(UObject * InLevelPackage,UWorld * InLoadedWorld)
```

AST · строки 8197–8206

```
8199 Записывает в LoadedPackage значение InLevelPackage
8200 Записывает в LoadedWorld значение InLoadedWorld
8201 Если (LoadedWorld != NULL)
8203   Вызывает LoadedWorld->AddToRoot()
```

<a id="sym-1361029"></a>

## FSeamlessTravelHandler::SeamlessTravelLoadCallback

Source/Runtime/Engine/Private/World.cpp, строка 8209 · function

```
void FSeamlessTravelHandler::SeamlessTravelLoadCallback(const FName & PackageName,UPackage * LevelPackage,EAsyncLoadingResult::Type Result)
```

AST · строки 8209–8272

```
8212 Объявляет — const FName URLMapFName = FName(*PendingTravelURL.Map);
8213 Вызывает UWorld::WorldTypePreLoadMap.Remove(URLMapFName)
8215 Ветка препроцессора — #if WITH_EDITOR
8216   Если (GIsEditor)
8218     Объявляет — FWorldContext &WorldContext = GEngine->GetWorldContextFromHandleChecked(WorldContextHandle);
8219     Если (WorldContext.WorldType == EWorldType::PIE)
8221       Объявляет — FString URLMapPackageName = UWorld::ConvertToPIEPackageName(PendingTravelURL.Map, WorldContext.PIEInstance);
8222       Вызывает UWorld::WorldTypePreLoadMap.Remove(FName(*URLMapPackageName))
8228 Если (IsInTransition())
8230   Объявляет — UWorld* World = UWorld::FindWorldInPackage(LevelPackage);
8233   Если (!World)
8235     Записывает в World значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
8236     Если (World)
8238       Записывает в LevelPackage значение World->GetOutermost()
8242   Вызывает SetHandlerLoadedData(LevelPackage, World)
8245   Если (World)
8247     Если (World->WorldType == EWorldType::PIE)
8249       Если (LevelPackage->GetPIEInstanceID() != -1)
8251         Записывает в World->StreamingLevelsPrefix значение UWorld::BuildPIEPackagePrefix(LevelPackage->GetPIEInstanceID())
8253       Иначе
8257         Вызывает ensure(!World->StreamingLevelsPrefix.IsEmpty())
8261     Если (World->PersistentLevel)
8263       Вызывает World->PersistentLevel->HandleLegacyMapBuildData()
8266     Вызывает World->AsyncLoadAlwaysLoadedLevelsForSeamlessTravel()
8270 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "StartTravelComplete - " ) + PackageName.ToString() )) )
8271 Вызывает TRACE_BOOKMARK(TEXT("StartTravelComplete - %s"), *PackageName.ToString())
```

<a id="sym-1361030"></a>

## FSeamlessTravelHandler::StartTravel

Source/Runtime/Engine/Private/World.cpp, строка 8274 · function

```
bool FSeamlessTravelHandler::StartTravel(UWorld * InCurrentWorld,const FURL & InURL)
```

AST · строки 8274–8388

```
8276 Объявляет — FWorldContext &Context = GEngine->GetWorldContextFromWorldChecked(InCurrentWorld);
8277 Записывает в WorldContextHandle значение Context.ContextHandle
8279 Записывает в SeamlessTravelStartTime значение FPlatformTime::Seconds()
8281 Если (!InURL.Valid)
8283   Вызывает UE_LOGF(LogWorld, Error, "Invalid travel URL specified")
8284   Возвращает false
8286 Иначе
8288   Вызывает FLoadTimeTracker::Get().ResetRawLoadTimes()
8289   Вызывает UE_LOGF(LogWorld, Log, "SeamlessTravel to: %ls", *InURL.Map)
8290   Объявляет — FString MapName = UWorld::RemovePIEPrefix(InURL.Map);
8291   Если (!FPackageName::DoesPackageExist(MapName))
8293     Вызывает UE_LOGF(LogWorld, Error, "Unable to travel to '%ls' - file not found", *MapName)
8294     Возвращает false
8297   Иначе
8299     Объявляет — bool bCancelledExisting = false;
8300     Если (IsInTransition())
8302       Если (PendingTravelURL.Map == InURL.Map)
8305         Записывает в PendingTravelURL значение InURL
8306         Возвращает true
8308       Вызывает UE_LOGF(LogWorld, Warning, "Cancelling travel to '%ls' to go to '%ls' instead", *PendingTravelURL.Map, *InURL.Map)
8309       Вызывает CancelTravel()
8310       Записывает в bCancelledExisting значение true
8314     Записывает в CurrentWorld значение InCurrentWorld
8316     Вызывает FWorldDelegates::OnSeamlessTravelStart.Broadcast(CurrentWorld, InURL.Map)
8318     Вызывает checkSlow(LoadedPackage == NULL)
8319     Вызывает checkSlow(LoadedWorld == NULL)
8321     Записывает в PendingTravelURL значение InURL
8322     Записывает в bSwitchedToDefaultMap значение false
8323     Записывает в bTransitionInProgress значение true
8324     Записывает в bPauseAtMidpoint значение false
8325     Записывает в bNeedCancelCleanUp значение false
8327     Объявляет — FName CurrentMapName = CurrentWorld->GetOutermost()->GetFName();
8328     Объявляет — FName DestinationMapName = FName(*PendingTravelURL.Map);
8330     Объявляет — FString TransitionMap = GetDefault<UGameMapsSettings>()->TransitionMap.GetLongPackageName();
8331     Объявляет — FName DefaultMapFinalName(*TransitionMap);
8334     Если (DefaultMapFinalName == CurrentMapName || DefaultMapFinalName == DestinationMapName)
8337       Вызывает UE_LOGF(LogWorld, Log, "Already in default map or the default map is the destination, continuing to destination")
8338       Записывает в bSwitchedToDefaultMap значение true
8339       Если (bCancelledExisting)
8342         Записывает в bPauseAtMidpoint значение true
8343         Записывает в bNeedCancelCleanUp значение true
8345       Иначе
8347         Вызывает StartLoadingDestination()
8350     Иначе
8352       Объявляет — UNetDriver* const NetDriver = CurrentWorld->GetNetDriver();
8353       Если (NetDriver)
8355         Цикл — for (int32 ClientIdx = 0; ClientIdx < NetDriver->ClientConnections.Num(); ClientIdx++)
8357           Объявляет — UNetConnection* Connection = NetDriver->ClientConnections[ClientIdx];
8358           Если (Connection)
8362             Вызывает Connection->SetClientWorldPackageName(NAME_None)
8367       Если (TransitionMap.IsEmpty())
8370         Вызывает SetHandlerLoadedData(nullptr, UWorld::CreateWorld(CurrentWorld->WorldType, false))
8372       Иначе
8375         Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "StartTravel - " ) + TransitionMap )) )
8376         Вызывает TRACE_BOOKMARK(TEXT("StartTravel - %s"), *TransitionMap)
8378         Если (!StartLoadingMap(TransitionMap))
8380           Вызывает UE_LOGF(LogWorld, Error, "StartTravel: Invalid TransitionMap \"%ls\"", *TransitionMap)
8385     Возвращает true
```

<a id="sym-1361031"></a>

## FSeamlessTravelHandler::CancelTravel

Source/Runtime/Engine/Private/World.cpp, строка 8391 · function

```
void FSeamlessTravelHandler::CancelTravel()
```

AST · строки 8391–8432

```
8393 Записывает в LoadedPackage значение NULL
8394 Если (LoadedWorld != NULL)
8396   Вызывает LoadedWorld->RemoveFromRoot()
8397   Вызывает LoadedWorld->ClearFlags(RF_Standalone)
8398   Записывает в LoadedWorld значение NULL
8401 Если (bTransitionInProgress)
8403   Объявляет — UPackage* Package = CurrentWorld ? CurrentWorld->GetOutermost() : nullptr;
8404   Если (Package)
8406     Объявляет — FName CurrentPackageName = Package->GetFName();
8407     Объявляет — UNetDriver* const NetDriver = CurrentWorld->GetNetDriver();
8408     Если (NetDriver)
8410       Цикл — for (int32 ClientIdx = 0; ClientIdx < NetDriver->ClientConnections.Num(); ClientIdx++)
8412         Объявляет — UNetConnection* Connection = NetDriver->ClientConnections[ClientIdx];
8413         Если (Connection)
8415           Объявляет — UChildConnection* ChildConnection = Connection->GetUChildConnection();
8416           Если (ChildConnection)
8418             Записывает в Connection значение ChildConnection->Parent
8422           Вызывает Connection->SetClientWorldPackageName(CurrentPackageName)
8428   Записывает в CurrentWorld значение NULL
8429   Записывает в bTransitionInProgress значение false
8430   Вызывает UE_LOGF(LogWorld, Log, "----SeamlessTravel is cancelled!------")
```

<a id="sym-1361032"></a>

## FSeamlessTravelHandler::SetPauseAtMidpoint

Source/Runtime/Engine/Private/World.cpp, строка 8434 · function

```
void FSeamlessTravelHandler::SetPauseAtMidpoint(bool bNowPaused)
```

AST · строки 8434–8453

```
8436 Если (!bTransitionInProgress)
8438   Вызывает UE_LOGF(LogWorld, Warning, "Attempt to pause seamless travel when no transition is in progress")
8440 Иначе
8440   Если (bSwitchedToDefaultMap && bNowPaused)
8442     Вызывает UE_LOGF(LogWorld, Warning, "Attempt to pause seamless travel after started loading final destination")
8444   Иначе
8446     Записывает в bPauseAtMidpoint значение bNowPaused
8447     Если (!bNowPaused && bSwitchedToDefaultMap)
8450       Вызывает StartLoadingDestination()
```

<a id="sym-1361033"></a>

## FSeamlessTravelHandler::StartLoadingMap

Source/Runtime/Engine/Private/World.cpp, строка 8455 · function

```
bool FSeamlessTravelHandler::StartLoadingMap(FString MapPackageToLoadFrom)
```

AST · строки 8455–8504

```
8457 Если (MapPackageToLoadFrom.IsEmpty())
8459   Возвращает false
8463 Объявляет — FString MapPackageName = MapPackageToLoadFrom;
8464 Объявляет — EPackageFlags PackageFlags = PKG_None;
8465 Объявляет — int32 PIEInstanceID = INDEX_NONE;
8467 Ветка препроцессора — #if WITH_EDITOR
8468   Если (GIsEditor)
8470     Объявляет — FWorldContext& WorldContext = GEngine->GetWorldContextFromHandleChecked(WorldContextHandle);
8472     Записывает в PIEInstanceID значение WorldContext.PIEInstance
8473     Записывает в MapPackageName значение UWorld::ConvertToPIEPackageName(MapPackageName, PIEInstanceID)
8475     Если (WorldContext.WorldType == EWorldType::PIE)
8477       Обновляет PackageFlags операцией |= с PKG_PlayInEditor
8480       Вызывает FSoftObjectPath::AddPIEPackageName(FName(*MapPackageName))
8486 Объявляет — FName PackageFName(*MapPackageName);
8487 Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(PackageFName) значение CurrentWorld->WorldType
8489 Объявляет — FPackagePath PackagePath;
8490 Если (FPackagePath::TryFromMountedName(MapPackageToLoadFrom, PackagePath))
8492   Вызывает LoadPackageAsync( PackagePath, PackageFName, FLoadPackageAsyncDelegate::CreateRaw(this, &FSeamlessTravelHandler::SeamlessTravelLoadCallback), PackageFlags, PIEInstanceID )
8500   Возвращает true
8503 Возвращает false
```

<a id="sym-1361034"></a>

## FSeamlessTravelHandler::StartLoadingDestination

Source/Runtime/Engine/Private/World.cpp, строка 8506 · function

```
void FSeamlessTravelHandler::StartLoadingDestination()
```

AST · строки 8506–8524

```
8508 Если (bTransitionInProgress && bSwitchedToDefaultMap)
8510   Вызывает UE_LOGF(LogWorld, Log, "StartLoadingDestination to: %ls", *PendingTravelURL.Map)
8512   Вызывает CurrentWorld->GetGameInstance()->PreloadContentForURL(PendingTravelURL)
8514   Если (!StartLoadingMap(PendingTravelURL.Map))
8516     Вызывает UE_LOGF(LogWorld, Error, "StartLoadingDestination: Invalid destination map \"%ls\"", *PendingTravelURL.Map)
8519 Иначе
8521   Вызывает UE_LOGF(LogWorld, Error, "Called StartLoadingDestination() when not ready! bTransitionInProgress: %u bSwitchedToDefaultMap: %u", bTransitionInProgress, bSwitchedToDefaultMap)
8522   Вызывает checkSlow(0)
```

<a id="sym-1361035"></a>

## FSeamlessTravelHandler::CopyWorldData

Source/Runtime/Engine/Private/World.cpp, строка 8526 · function

```
void FSeamlessTravelHandler::CopyWorldData()
```

AST · строки 8526–8566

```
8528 Вызывает FWorldDelegates::OnCopyWorldData.Broadcast(CurrentWorld, LoadedWorld)
8530 Объявляет — FLevelCollection* const CurrentCollection = CurrentWorld->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
8531 Объявляет — FLevelCollection* const CurrentStaticCollection = CurrentWorld->FindCollectionByType(ELevelCollectionType::StaticLevels);
8532 Объявляет — FLevelCollection* const LoadedCollection = LoadedWorld->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
8533 Объявляет — FLevelCollection* const LoadedStaticCollection = LoadedWorld->FindCollectionByType(ELevelCollectionType::StaticLevels);
8535 Объявляет — UNetDriver* const NetDriver = CurrentWorld->GetNetDriver();
8536 Вызывает LoadedWorld->SetNetDriver(NetDriver)
8538 Если (CurrentCollection && LoadedCollection)
8540   Вызывает LoadedCollection->SetNetDriver(NetDriver)
8541   Вызывает CurrentCollection->SetNetDriver(nullptr)
8543 Если (CurrentStaticCollection && LoadedStaticCollection)
8545   Вызывает LoadedStaticCollection->SetNetDriver(NetDriver)
8546   Вызывает CurrentStaticCollection->SetNetDriver(nullptr)
8549 Если (NetDriver != nullptr)
8551   Вызывает CurrentWorld->SetNetDriver(nullptr)
8552   Вызывает NetDriver->SetWorld(LoadedWorld)
8554 Записывает в LoadedWorld->WorldType значение CurrentWorld->WorldType
8555 Вызывает LoadedWorld->SetGameInstance(CurrentWorld->GetGameInstance())
8557 Записывает в LoadedWorld->TimeSeconds значение CurrentWorld->TimeSeconds
8558 Записывает в LoadedWorld->UnpausedTimeSeconds значение CurrentWorld->UnpausedTimeSeconds
8559 Записывает в LoadedWorld->RealTimeSeconds значение CurrentWorld->RealTimeSeconds
8560 Записывает в LoadedWorld->AudioTimeSeconds значение CurrentWorld->AudioTimeSeconds
8562 Если (NetDriver != nullptr)
8564   Записывает в LoadedWorld->NextSwitchCountdown значение NetDriver->ServerTravelPause
```

<a id="sym-1361036"></a>

## FArchiveReplaceOrClearGarbageReferences::FArchiveReplaceOrClearGarbageReferences

Source/Runtime/Engine/Private/World.cpp, строка 8577 · function

```
FArchiveReplaceOrClearGarbageReferences::FArchiveReplaceOrClearGarbageReferences(UObject * InSearchObject,const TMap<T *,T * > & InReplacementMap,EArchiveReplaceObjectFlags Flags=EArchiveReplaceObjectFlags::None)
```

AST · строки 8577–8587

```
8581 Инициализирует — : TSuper(InSearchObject, InReplacementMap, EArchiveReplaceObjectFlags::DelayStart | Flags)
8583 Если (!(Flags & EArchiveReplaceObjectFlags::DelayStart))
8585   Вызывает this->SerializeSingleSearchObject()
```

<a id="sym-1361037"></a>

## FArchiveReplaceOrClearGarbageReferences::SerializeSingleSearchObject

Source/Runtime/Engine/Private/World.cpp, строка 8589 · function

```
void FArchiveReplaceOrClearGarbageReferences::SerializeSingleSearchObject()
```

AST · строки 8589–8597

```
8591 Вызывает TSuper::ReplacedReferences.Reset()
8594 Вызывает TSuper::SerializedObjects.Add(TSuper::SearchObject)
8595 Записывает в TSuper::SerializingObject значение TSuper::SearchObject
8596 Вызывает TSuper::SerializeObject(TSuper::SearchObject)
```

<a id="sym-1361038"></a>

## FArchiveReplaceOrClearGarbageReferences::operator <<

Source/Runtime/Engine/Private/World.cpp, строка 8599 · function

```
FArchive & FArchiveReplaceOrClearGarbageReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 8599–8611

```
8601 Объявляет — UObject* Resolved = Obj;
8602 Вызывает TSuper::operator<<(Resolved)
8605 Если (Resolved && !IsValid(Resolved))
8607   Записывает в Resolved значение nullptr
8609 Записывает в Obj значение Resolved
8610 Возвращает *this
```

<a id="sym-1361039"></a>

## FSeamlessTravelHandler::Tick

Source/Runtime/Engine/Private/World.cpp, строка 8614 · function

```
UWorld * FSeamlessTravelHandler::Tick()
```

AST с фрагментами · строки 8614–9123

```
8616 Объявляет — bool bWorldChanged = false;
8617 Если (bNeedCancelCleanUp)
8619   Если (!IsAsyncLoading())
8621     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
8622     Записывает в bNeedCancelCleanUp значение false
8623     Вызывает SetPauseAtMidpoint(false)
8630 Вызывает check(CurrentWorld)
8632 Объявляет — UNetDriver* NetDriver = CurrentWorld->GetNetDriver();
8634 Если ( ( LoadedPackage != nullptr || LoadedWorld != nullptr ) && CurrentWorld->NextURL == TEXT( "" ) )
8637   Если (LoadedWorld)
8639     Если (IsAsyncLoading() )
8641       Возвращает nullptr
8646   Если ( CurrentWorld == LoadedWorld )
8649     Объявляет — FString Error = FString::Printf(TEXT("Travel aborted - new world is the same as current world" ) );
8650     Вызывает UE_LOGF(LogWorld, Error, "%ls", *Error)
8652     Вызывает CancelTravel()
8654   Иначе
8654     Если ( LoadedWorld == nullptr || LoadedWorld->PersistentLevel == nullptr)
8657       Объявляет — FString Error = FString::Printf(TEXT("Unable to travel to '%s' - package is not a level"), LoadedPackage ? *LoadedPackage->GetName() : *LoadedWorld->GetName());
8658       Вызывает UE_LOGF(LogWorld, Error, "%ls", *Error)
8660       Вызывает CancelTravel()
8661       Вызывает GEngine->BroadcastTravelFailure(CurrentWorld, ETravelFailure::NoLevel, Error)
8663     Иначе
8666       Вызывает CurrentWorld->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
8668       Если (!GIsEditor && !IsRunningDedicatedServer() && bSwitchedToDefaultMap)
8671         Вызывает LoadedWorld->DuplicateRequestedLevels(LoadedWorld->GetOuter()->GetFName())
8674       Если (CurrentWorld->GetGameState())
8676         Вызывает CurrentWorld->GetGameState()->SeamlessTravelTransitionCheckpoint(!bSwitchedToDefaultMap)
8679       Вызывает CurrentWorld->BeginTearingDown()
8681       Вызывает FWorldDelegates::OnSeamlessTravelTransition.Broadcast(CurrentWorld)
8684       Объявляет — FUObjectAnnotationSparseBool KeepAnnotation;
8685       Объявляет — TArray<AActor*> KeepActors;
8687       Если (AGameModeBase* AuthGameMode = CurrentWorld->GetAuthGameMode())
8689         Вызывает AuthGameMode->GetSeamlessTravelActorList(!bSwitchedToDefaultMap, KeepActors)
8692       Объявляет — const bool bIsClient = (CurrentWorld->GetNetMode() == NM_Client);
8695       Если (bIsClient)
8697         Цикл — for (FLocalPlayerIterator It(GEngine, CurrentWorld); It; ++It)
8699           Если (It->PlayerController != nullptr)
8701             Вызывает KeepAnnotation.Set(It->PlayerController)
8705       Иначе
8707         Цикл — for( FConstControllerIterator Iterator = CurrentWorld->GetControllerIterator(); Iterator; ++Iterator )
8709           Если (AController* Player = Iterator->Get())
8711             Если (Player->ShouldParticipateInSeamlessTravel())
8713               Вызывает KeepAnnotation.Set(Player)
8720       Цикл — for (FLocalPlayerIterator It(GEngine, CurrentWorld); It; ++It)
8722         Если (It->PlayerController != nullptr)
8724           Вызывает It->PlayerController->GetSeamlessTravelActorList(!bSwitchedToDefaultMap, KeepActors)
8728       Перебор — for (AActor* KeepActor : KeepActors)
8730         Если (KeepActor != nullptr)
8732           Вызывает KeepAnnotation.Set(KeepActor)
8736       Объявляет — TArray<AActor*> ActuallyKeptActors;
8737       Вызывает ActuallyKeptActors.Reserve(KeepAnnotation.Num())
8740       Объявляет — auto ProcessActor = [this, &KeepAnnotation, &ActuallyKeptActors, NetDriver](AActor* TheActor) -> bool { const bool bIsInCurrentLevel = TheActor->GetLevel() == CurrentWorld->PersistentLevel; const bool bManuallyMarkedKeep = KeepAnnotation.Get(TheActor); const bool bDormant = TheActor->GetIsReplicated() && (TheActor->NetDormancy > DORM_Awake); const bool bKeepNonOwnedActor = TheActor->GetLocalRole() < ROLE_Authority && !bDormant && !TheActor->IsNetStartupActor(); const bool bForceExcludeActor = TheActor->IsA(ALevelScriptActor::StaticClass()); // Keep if it's in the current level AND it isn't specifically excluded AND it was either marked as should keep OR we don't own this actor
				if (bIsInCurrentLevel && !bForceExcludeActor && (bManuallyMarkedKeep || bKeepNonOwnedActor))
				{
					if (NetDriver != nullptr)
					{
						NetDriver->NotifyActorIsTraveling(TheActor);
					}

					ActuallyKeptActors.Add(TheActor);
					return true;
				}
				else
				{
					if (bManuallyMarkedKeep)
					{
						UE_LOGF(LogWorld, Warning, "Actor '%ls' was indicated to be kept but exists in level '%ls', not the persistent level. Actor will not travel.", *TheActor->GetName(), *TheActor->GetLevel()->GetOutermost()->GetName()); } TheActor->RouteEndPlay(EEndPlayReason::LevelTransition); // otherwise, set to be deleted KeepAnnotation.Clear(TheActor); // close any channels for this actor if (NetDriver != nullptr) { NetDriver->NotifyActorLevelUnloaded(TheActor); } return false; } };
8780       Цикл — for (FActorIterator It(CurrentWorld); It; ++It)
8782         Объявляет — AActor* TheActor = *It;
8783         Если (!TheActor->IsA(APlayerController::StaticClass()))
8785           Вызывает ProcessActor(TheActor)
8789       Цикл — for (FConstPlayerControllerIterator Iterator = CurrentWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
8791         Если (APlayerController* Player = Iterator->Get())
8793           Вызывает ProcessActor(Player)
8797       Если (NetDriver)
8799         Вызывает NetDriver->CleanupWorldForSeamlessTravel()
8802       Объявляет — bool bCreateNewGameMode = !bIsClient;
8803       Объявляет — TArray<AController*> KeptControllers;
8806       Объявляет — AGameModeBase* KeptGameMode = nullptr;
8807       Объявляет — AGameStateBase* KeptGameState = nullptr;
8812       Перебор — for (AActor* const TheActor : ActuallyKeptActors)
8814         Вызывает KeepAnnotation.Clear(TheActor)
8817         Если (AController* Controller = Cast<AController>(TheActor))
8819           Вызывает CurrentWorld->RemoveController(Controller)
8820           Вызывает KeptControllers.Add(Controller)
8822         Иначе
8822           Если (TheActor->IsA<AGameModeBase>())
8824             Записывает в KeptGameMode значение static_cast<AGameModeBase*>(TheActor)
8826           Иначе
8826             Если (TheActor->IsA<AGameStateBase>())
8828               Записывает в KeptGameState значение static_cast<AGameStateBase*>(TheActor)
8831         Вызывает TheActor->Rename(nullptr, LoadedWorld->PersistentLevel)
8833         Записывает в TheActor->bActorSeamlessTraveled значение true
8836       Если (KeptGameMode)
8838         Вызывает LoadedWorld->CopyGameState(KeptGameMode, KeptGameState)
8839         Записывает в bCreateNewGameMode значение false
8842       Вызывает CopyWorldData()
8846       Вызывает CurrentWorld->SetBegunPlay(false)
8847       Вызывает CurrentWorld->CleanupWorld(bSwitchedToDefaultMap)
8848       Вызывает CurrentWorld->RemoveFromRoot()
8849       Вызывает CurrentWorld->ClearFlags(RF_Standalone)
8852       Если (FAudioDevice* AudioDevice = CurrentWorld->GetAudioDeviceRaw())
8854         Вызывает AudioDevice->Flush(CurrentWorld)
8858       Объявляет — bool bHasStandbyCheatTriggered = (CurrentWorld->NetworkManager) ? CurrentWorld->NetworkManager->bHasStandbyCheatTriggered : false;
8861       Вызывает LoadedWorld->AddToRoot()
8864       Объявляет — FWorldContext &CurrentContext = GEngine->GetWorldContextFromWorldChecked(CurrentWorld);
8865       Вызывает CurrentContext.SetCurrentWorld(LoadedWorld)
8867       Записывает в LoadedWorld->WorldType значение CurrentContext.WorldType
8868       Если (CurrentContext.WorldType == EWorldType::PIE)
8870         Объявляет — UPackage * WorldPackage = LoadedWorld->GetOutermost();
8871         Вызывает check(WorldPackage)
8872         Вызывает WorldPackage->SetPackageFlags(PKG_PlayInEditor)
8876       Если (NetDriver)
8878         Вызывает NetDriver->PreSeamlessTravelGarbageCollect()
8881         Если (AGameModeBase* GameMode = LoadedWorld->GetAuthGameMode())
8883           Объявляет — const EReplicationSystem LoadedGameModeRepSystem = GameMode->GetGameNetDriverReplicationSystem();
8884           Объявляет — const EReplicationSystem IrisCmdlineRepSystem = UE::Net::GetUseIrisReplicationCmdlineValue();
8886           Объявляет — const bool bIsNetDriverCompatible = LoadedGameModeRepSystem == EReplicationSystem::Default || IrisCmdlineRepSystem != EReplicationSystem::Default || (LoadedGameModeRepSystem == EReplicationSystem::Iris && NetDriver->IsUsingIrisReplication());
8889           Вызывает ensureMsgf(bIsNetDriverCompatible, TEXT("Seamless travel loaded game mode %s that wants a different replication system than the current NetDriver uses."), *GetNameSafe(GameMode))
8893       Записывает в GWorld значение nullptr
8896       Цикл — for (auto LevelIt(CurrentWorld->GetLevelIterator()); LevelIt; ++LevelIt)
8898         Если (const ULevel* Level = *LevelIt)
8900           Объявляет — UWorld* World = CastChecked<UWorld>(Level->GetOuter());
8901           Если (!World->HasMarkedObjectsPendingKill())
8903             Вызывает World->MarkObjectsPendingKill()
8908       Перебор — for (ULevelStreaming* LevelStreaming : CurrentWorld->GetStreamingLevels())
8911         Если (LevelStreaming->GetLoadedLevel())
8913           Объявляет — UWorld* World = CastChecked<UWorld>(LevelStreaming->GetLoadedLevel()->GetOuter());
8914           Если (!World->HasMarkedObjectsPendingKill())
8916             Вызывает World->MarkObjectsPendingKill()
8921       Записывает в CurrentWorld значение nullptr
8923       Если (!UObjectBaseUtility::IsGarbageEliminationEnabled())
8926         Объявляет — TMap<UObject*, UObject*> ReplacementMap;
8928         Перебор — for (AActor* const TheActor : ActuallyKeptActors)
8930           Объявляет — auto ClearReferences = [ReplacementMap](UObject* Object) { FArchiveReplaceOrClearGarbageReferences<UObject> ReplaceAr(Object, ReplacementMap, EArchiveReplaceObjectFlags::IgnoreOuterRef); };
8936           Вызывает ClearReferences(TheActor)
8937           Вызывает ForEachObjectWithOuter(TheActor, ClearReferences, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
8943       Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS, true )
8945       Если (GIsEditor)
8947         Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS, true )
8950       Вызывает appDefragmentTexturePool()
8951       Вызывает appDumpTextureMemoryStats(TEXT(""))
8953       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
8955         Вызывает GEngine->CheckAndHandleStaleWorldObjectReferences(&CurrentContext)
8958       Если (NetDriver)
8960         Вызывает NetDriver->PostSeamlessTravelGarbageCollect()
8964       Записывает в GWorld значение LoadedWorld
8965       Если (!LoadedWorld->bIsWorldInitialized)
8967         Вызывает LoadedWorld->InitWorld()
8971       Перебор — for (AController* Controller : KeptControllers)
8973         Вызывает LoadedWorld->AddController(Controller)
8976       Записывает в bWorldChanged значение true
8978       Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSessionChange(true, LoadedWorld->URL))
8980       Ветка препроцессора — #if WITH_EDITOR
8982         Если (CurrentContext.PIEWorldFeatureLevel != ERHIFeatureLevel::Num && LoadedWorld->GetFeatureLevel() != CurrentContext.PIEWorldFeatureLevel)
8984           Вызывает LoadedWorld->ShaderPlatformChanged(GShaderPlatformForFeatureLevel[CurrentContext.PIEWorldFeatureLevel])
8988       Вызывает checkSlow((LoadedWorld->GetNetMode() == NM_Client) == bIsClient)
8990       Если (bCreateNewGameMode)
8992         Вызывает LoadedWorld->SetGameMode(PendingTravelURL)
8996       Если (bSwitchedToDefaultMap && !bIsClient)
8998         Если (FAudioDevice* AudioDevice = LoadedWorld->GetAudioDeviceRaw())
9000           Вызывает AudioDevice->SetDefaultBaseSoundMix(LoadedWorld->GetWorldSettings()->DefaultBaseSoundMix)
9005         Если (LoadedWorld->NetworkManager != nullptr)
9007           Записывает в LoadedWorld->NetworkManager->bHasStandbyCheatTriggered значение bHasStandbyCheatTriggered
9013       Вызывает SCOPE_LOG_TIME_IN_SECONDS(TEXT("    SeamlessTravel FlushLevelStreaming "), nullptr)
9014       Вызывает LoadedWorld->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
9018       Вызывает LoadedWorld->CreateAISystem()
9021       Вызывает LoadedWorld->InitializeActorsForPlay(PendingTravelURL, false)
9024       Объявляет — FString TransitionMap = GetDefault<UGameMapsSettings>()->TransitionMap.GetLongPackageName();
9025       Если (TransitionMap.IsEmpty() && !bSwitchedToDefaultMap)
9027         Объявляет — AWorldSettings* WorldSettings = LoadedWorld->GetWorldSettings();
9028         Если (WorldSettings)
9030           Вызывает WorldSettings->SetReplicates(false)
9031           Вызывает LoadedWorld->RemoveNetworkActor(WorldSettings)
9036       Если (bSwitchedToDefaultMap)
9039         Вызывает FNavigationSystem::AddNavigationSystemToWorld(*LoadedWorld, FNavigationSystemRunMode::GameMode)
9042       Объявляет — FName LoadedWorldName = FName(*UWorld::RemovePIEPrefix(LoadedWorld->GetOutermost()->GetName()));
9045       Цикл — for (FLocalPlayerIterator It(GEngine, LoadedWorld); It; ++It)
9047         Вызывает UE_LOGF(LogWorld, Log, "Sending NotifyLoadedWorld for LP: %ls PC: %ls", *It->GetName(), It->PlayerController ? *It->PlayerController->GetName() : TEXT("NoPC"))
9048         Если (It->PlayerController != nullptr)
9050           Ветка препроцессора — #if !UE_BUILD_SHIPPING
9051             Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNet, ELogVerbosity::VeryVerbose)
9052             Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::VeryVerbose)
9053             Вызывает UE_LOGF(LogNet, Verbose, "NotifyLoadedWorld Begin")
9055           Вызывает It->PlayerController->NotifyLoadedWorld(LoadedWorldName, bSwitchedToDefaultMap)
9057           Объявляет — const FName SendLoadedWorldName = It->PlayerController->NetworkRemapPath(LoadedWorldName, false);
9058           Вызывает It->PlayerController->ServerNotifyLoadedWorld(SendLoadedWorldName)
9059           Вызывает It->CleanupViewState()
9060           Ветка препроцессора — #if !UE_BUILD_SHIPPING
9061             Вызывает UE_LOGF(LogNet, Verbose, "NotifyLoadedWorld End")
9064         Иначе
9066           Вызывает UE_LOGF(LogNet, Error, "No Player Controller during seamless travel for LP: %ls.", *It->GetName())
9072       Записывает в LoadedWorld->bWorldWasLoadedThisTick значение true
9074       Если (bSwitchedToDefaultMap)
9079         Записывает в CurrentContext.LastURL значение PendingTravelURL
9084         Записывает в bTransitionInProgress значение false
9086         Объявляет — double TotalSeamlessTravelTime = FPlatformTime::Seconds() - SeamlessTravelStartTime;
9087         Вызывает UE_LOGF(LogWorld, Log, "----SeamlessTravel finished in %.2f seconds ------", TotalSeamlessTravelTime )
9088         Вызывает FLoadTimeTracker::Get().DumpRawLoadTimes()
9090         Объявляет — AGameModeBase* const GameMode = LoadedWorld->GetAuthGameMode();
9091         Если (GameMode)
9094           Вызывает GameMode->PostSeamlessTravel()
9098         Вызывает LoadedWorld->BeginPlay()
9100         Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.Broadcast(LoadedWorld)
9102       Иначе
9104         Записывает в bSwitchedToDefaultMap значение true
9105         Записывает в CurrentWorld значение LoadedWorld
9106         Если (!bPauseAtMidpoint)
9108           Вызывает StartLoadingDestination()
9113 Объявляет — UWorld* OutWorld = nullptr;
9114 Если ( bWorldChanged )
9116   Записывает в OutWorld значение LoadedWorld
9118   Записывает в LoadedPackage значение nullptr
9119   Записывает в LoadedWorld значение nullptr
9122 Возвращает OutWorld
```

<a id="sym-1361040"></a>

## FSeamlessTravelHandler::Tick::__anonfd40e3801f02

Source/Runtime/Engine/Private/World.cpp, строка 8741 · function

```
bool FSeamlessTravelHandler::Tick::__anonfd40e3801f02(AActor* TheActor)
```

Лямбда AST · строки 8741–8777

```
8740 Захват лямбды — [this, &KeepAnnotation, &ActuallyKeptActors, NetDriver]
8742 Объявляет — const bool bIsInCurrentLevel = TheActor->GetLevel() == CurrentWorld->PersistentLevel;
8743 Объявляет — const bool bManuallyMarkedKeep = KeepAnnotation.Get(TheActor);
8744 Объявляет — const bool bDormant = TheActor->GetIsReplicated() && (TheActor->NetDormancy > DORM_Awake);
8745 Объявляет — const bool bKeepNonOwnedActor = TheActor->GetLocalRole() < ROLE_Authority && !bDormant && !TheActor->IsNetStartupActor();
8746 Объявляет — const bool bForceExcludeActor = TheActor->IsA(ALevelScriptActor::StaticClass());
8749 Если (bIsInCurrentLevel && !bForceExcludeActor && (bManuallyMarkedKeep || bKeepNonOwnedActor))
8751   Если (NetDriver != nullptr)
8753     Вызывает NetDriver->NotifyActorIsTraveling(TheActor)
8756   Вызывает ActuallyKeptActors.Add(TheActor)
8757   Возвращает true
8759 Иначе
8761   Если (bManuallyMarkedKeep)
8763     Вызывает UE_LOGF(LogWorld, Warning, "Actor '%ls' was indicated to be kept but exists in level '%ls', not the persistent level.  Actor will not travel.", *TheActor->GetName(), *TheActor->GetLevel()->GetOutermost()->GetName())
8766   Вызывает TheActor->RouteEndPlay(EEndPlayReason::LevelTransition)
8769   Вызывает KeepAnnotation.Clear(TheActor)
8771   Если (NetDriver != nullptr)
8773     Вызывает NetDriver->NotifyActorLevelUnloaded(TheActor)
8775   Возвращает false
```

<a id="sym-1361041"></a>

## FSeamlessTravelHandler::Tick::__anonfd40e3802002

Source/Runtime/Engine/Private/World.cpp, строка 8931 · function

```
FSeamlessTravelHandler::Tick::__anonfd40e3802002(UObject* Object)
```

Лямбда AST · строки 8931–8933

```
8930 Захват лямбды — [ReplacementMap]
8932 Объявляет — FArchiveReplaceOrClearGarbageReferences<UObject> ReplaceAr(Object, ReplacementMap, EArchiveReplaceObjectFlags::IgnoreOuterRef);
```

<a id="sym-1361042"></a>

## UWorld::SeamlessTravel

Source/Runtime/Engine/Private/World.cpp, строка 9135 · function

```
void UWorld::SeamlessTravel(const FString & SeamlessTravelURL,bool bAbsolute)
```

AST · строки 9135–9159

```
9138 Объявляет — FURL NewURL(&GEngine->LastURLFromWorld(this), *SeamlessTravelURL, bAbsolute ? TRAVEL_Absolute : TRAVEL_Relative);
9139 Если (!NewURL.Valid)
9141   Объявляет — const FString Error = FText::Format( NSLOCTEXT("Engine", "InvalidUrl", "Invalid URL: {0}"), FText::FromString( SeamlessTravelURL ) ).ToString();
9142   Вызывает GEngine->BroadcastTravelFailure(this, ETravelFailure::InvalidURL, Error)
9144 Иначе
9146   Если (NewURL.HasOption(TEXT("Restart")))
9149     Записывает в NewURL значение GEngine->LastURLFromWorld(this)
9152   Объявляет — FSeamlessTravelHandler &SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld( this );
9153   Если (!SeamlessTravelHandler.StartTravel(this, NewURL) && !SeamlessTravelHandler.IsInTransition())
9155     Объявляет — const FString Error = FText::Format( NSLOCTEXT("Engine", "InvalidUrl", "Invalid URL: {0}"), FText::FromString( SeamlessTravelURL ) ).ToString();
9156     Вызывает GEngine->BroadcastTravelFailure(this, ETravelFailure::InvalidURL, Error)
```

<a id="sym-1361043"></a>

## UWorld::IsInSeamlessTravel

Source/Runtime/Engine/Private/World.cpp, строка 9162 · function

```
bool UWorld::IsInSeamlessTravel() const
```

AST · строки 9162–9166

```
9164 Объявляет — FSeamlessTravelHandler& SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld(const_cast<UWorld*>(this));
9165 Возвращает SeamlessTravelHandler.IsInTransition()
```

<a id="sym-1361044"></a>

## UWorld::SetSeamlessTravelMidpointPause

Source/Runtime/Engine/Private/World.cpp, строка 9174 · function

```
void UWorld::SetSeamlessTravelMidpointPause(bool bNowPaused)
```

AST · строки 9174–9178

```
9176 Объявляет — FSeamlessTravelHandler &SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld( this );
9177 Вызывает SeamlessTravelHandler.SetPauseAtMidpoint(bNowPaused)
```

<a id="sym-1361045"></a>

## UWorld::GetDetailMode

Source/Runtime/Engine/Private/World.cpp, строка 9180 · function

```
int32 UWorld::GetDetailMode() const
```

AST · строки 9180–9183

```
9182 Возвращает GetCachedScalabilityCVars().DetailMode
```

<a id="sym-1361046"></a>

## UWorld::UpdateConstraintActors

Source/Runtime/Engine/Private/World.cpp, строка 9188 · function

```
void UWorld::UpdateConstraintActors()
```

AST · строки 9188–9202

```
9190 Если ( bAreConstraintsDirty )
9192   Цикл — for( TActorIterator<APhysicsConstraintActor> It(this); It; ++It )
9194     Объявляет — APhysicsConstraintActor* ConstraintActor = *It;
9195     Если ( ConstraintActor->GetConstraintComp())
9197       Вызывает ConstraintActor->GetConstraintComp()->UpdateConstraintFrames()
9200   Записывает в bAreConstraintsDirty значение false
```

<a id="sym-1361047"></a>

## UWorld::GetProgressDenominator

Source/Runtime/Engine/Private/World.cpp, строка 9204 · function

```
int32 UWorld::GetProgressDenominator() const
```

Возвращает результат GetActorCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9204–9207

```
9206 Возвращает GetActorCount()
```

<a id="sym-1361048"></a>

## UWorld::GetActorCount

Source/Runtime/Engine/Private/World.cpp, строка 9209 · function

```
int32 UWorld::GetActorCount() const
```

AST · строки 9209–9218

```
9211 Объявляет — int32 TotalActorCount = 0;
9212 Цикл — for( int32 LevelIndex=0; LevelIndex<GetNumLevels(); LevelIndex++ )
9214   Объявляет — ULevel* Level = GetLevel(LevelIndex);
9215   Обновляет TotalActorCount операцией += с Level->Actors.Num()
9217 Возвращает TotalActorCount
```

<a id="sym-1361049"></a>

## UWorld::GetLevelIterator

Source/Runtime/Engine/Private/World.cpp, строка 9220 · function

```
FConstLevelIterator UWorld::GetLevelIterator() const
```

AST · строки 9220–9223

```
9222 Возвращает ToRawPtrTArrayUnsafe(Levels).CreateConstIterator()
```

<a id="sym-1361050"></a>

## UWorld::GetLevel

Source/Runtime/Engine/Private/World.cpp, строка 9225 · function

```
ULevel * UWorld::GetLevel(int32 InLevelIndex) const
```

AST · строки 9225–9230

```
9227 Вызывает check(InLevelIndex < Levels.Num())
9228 Вызывает check(Levels[InLevelIndex])
9229 Возвращает Levels[ InLevelIndex ]
```

<a id="sym-1361051"></a>

## UWorld::ContainsLevel

Source/Runtime/Engine/Private/World.cpp, строка 9232 · function

```
bool UWorld::ContainsLevel(ULevel * InLevel) const
```

AST · строки 9232–9235

```
9234 Возвращает Levels.Find( InLevel ) != INDEX_NONE
```

<a id="sym-1361052"></a>

## UWorld::GetNumLevels

Source/Runtime/Engine/Private/World.cpp, строка 9237 · function

```
int32 UWorld::GetNumLevels() const
```

Возвращает результат Levels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9237–9240

```
9239 Возвращает Levels.Num()
```

<a id="sym-1361053"></a>

## UWorld::GetLevels

Source/Runtime/Engine/Private/World.cpp, строка 9242 · function

```
const TArray<class ULevel * > & UWorld::GetLevels() const
```

Границы Ctags · строки 9242–9245

```
9244 Возвращает Levels
```

<a id="sym-1361054"></a>

## UWorld::AddLevel

Source/Runtime/Engine/Private/World.cpp, строка 9247 · function

```
bool UWorld::AddLevel(ULevel * InLevel)
```

AST · строки 9247–9257

```
9249 Объявляет — bool bAddedLevel = false;
9250 Если (ensure(InLevel))
9252   Записывает в bAddedLevel значение true
9253   Вызывает Levels.AddUnique( InLevel )
9254   Вызывает BroadcastLevelsChanged()
9256 Возвращает bAddedLevel
```

<a id="sym-1361055"></a>

## UWorld::RemoveLevel

Source/Runtime/Engine/Private/World.cpp, строка 9259 · function

```
bool UWorld::RemoveLevel(ULevel * InLevel)
```

AST · строки 9259–9276

```
9261 Объявляет — bool bRemovedLevel = false;
9262 Если (ContainsLevel( InLevel ) == true )
9264   Записывает в bRemovedLevel значение true
9266   Ветка препроцессора — #if WITH_EDITOR
9267     Если ( IsLevelSelected( InLevel ))
9269       Вызывает DeSelectLevel( InLevel )
9272   Вызывает Levels.Remove( InLevel )
9273   Вызывает BroadcastLevelsChanged()
9275 Возвращает bRemovedLevel
```

<a id="sym-1361056"></a>

## UWorld::GetLocalURL

Source/Runtime/Engine/Private/World.cpp, строка 9279 · function

```
FString UWorld::GetLocalURL() const
```

Возвращает результат URL.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9279–9282

```
9281 Возвращает URL.ToString()
```

<a id="sym-1361057"></a>

## UWorld::IsPlayInEditor

Source/Runtime/Engine/Private/World.cpp, строка 9285 · function

```
bool UWorld::IsPlayInEditor() const
```

Результат определяет оператор == для левого операнда WorldType и правого операнда EWorldType::PIE.

AST · строки 9285–9288

```
9287 Возвращает WorldType == EWorldType::PIE
```

<a id="sym-1361058"></a>

## UWorld::IsPlayInPreview

Source/Runtime/Engine/Private/World.cpp, строка 9290 · function

```
bool UWorld::IsPlayInPreview() const
```

AST · строки 9290–9293

```
9292 Возвращает FParse::Param(FCommandLine::Get(), TEXT("PIEVIACONSOLE"))
```

<a id="sym-1361059"></a>

## UWorld::IsPlayInMobilePreview

Source/Runtime/Engine/Private/World.cpp, строка 9296 · function

```
bool UWorld::IsPlayInMobilePreview() const
```

AST · строки 9296–9311

```
9298 Ветка препроцессора — #if WITH_EDITOR
9299   Если (FParse::Param(FCommandLine::Get(), TEXT("featureleveles31")))
9301     Возвращает true
9304   Объявляет — const FStaticShaderPlatform ShaderPlatform = Scene ? Scene->GetShaderPlatform(): GMaxRHIShaderPlatform;
9305   Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ShaderPlatform) && IsMobilePlatform(ShaderPlatform))
9307     Возвращает true
9310 Возвращает FParse::Param(FCommandLine::Get(), TEXT("simmobile"))
```

<a id="sym-1361060"></a>

## UWorld::IsGameWorld

Source/Runtime/Engine/Private/World.cpp, строка 9313 · function

```
bool UWorld::IsGameWorld() const
```

AST · строки 9313–9316

```
9315 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::PIE || WorldType == EWorldType::GamePreview || WorldType == EWorldType::GameRPC
```

<a id="sym-1361061"></a>

## UWorld::IsEditorWorld

Source/Runtime/Engine/Private/World.cpp, строка 9318 · function

```
bool UWorld::IsEditorWorld() const
```

AST · строки 9318–9321

```
9320 Возвращает WorldType == EWorldType::Editor || WorldType == EWorldType::EditorPreview || WorldType == EWorldType::PIE
```

<a id="sym-1361062"></a>

## UWorld::IsPreviewWorld

Source/Runtime/Engine/Private/World.cpp, строка 9323 · function

```
bool UWorld::IsPreviewWorld() const
```

AST · строки 9323–9326

```
9325 Возвращает WorldType == EWorldType::EditorPreview || WorldType == EWorldType::GamePreview
```

<a id="sym-1361063"></a>

## UWorld::UsesGameHiddenFlags

Source/Runtime/Engine/Private/World.cpp, строка 9328 · function

```
bool UWorld::UsesGameHiddenFlags() const
```

Возвращает результат IsGameWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9328–9331

```
9330 Возвращает IsGameWorld()
```

<a id="sym-1361064"></a>

## UWorld::GetAddressURL

Source/Runtime/Engine/Private/World.cpp, строка 9333 · function

```
FString UWorld::GetAddressURL() const
```

AST · строки 9333–9336

```
9335 Возвращает FString::Printf( TEXT("%s"), *URL.GetHostPortString() )
```

<a id="sym-1361065"></a>

## UWorld::RemovePIEPrefix

Source/Runtime/Engine/Private/World.cpp, строка 9338 · function

```
FString UWorld::RemovePIEPrefix(const FString & Source,int32 * OutPIEInstanceID)
```

AST · строки 9338–9381

```
9341 Объявляет — const FString LookFor = PLAYWORLD_PACKAGE_PREFIX;
9342 Если (OutPIEInstanceID)
9344   Записывает в *OutPIEInstanceID значение INDEX_NONE
9346 Объявляет — int32 idx = Source.Find(LookFor);
9347 Если (idx >= 0)
9349   Объявляет — int32 end = idx + LookFor.Len();
9350   Если ((end >= Source.Len()) || (Source[end] != '_'))
9352     Вызывает UE_LOGF(LogWorld, Warning, "Looks like World path invalid PIE prefix (expected '_' characeter after PIE prefix): %ls", *Source)
9353     Возвращает Source
9355   Объявляет — int32 PIEInstanceIDStartIndex = end + 1;
9356   Цикл — for (++end; (end < Source.Len()) && (Source[end] != '_'); ++end)
9358     Если ((Source[end] < '0') || (Source[end] > '9'))
9360       Вызывает UE_LOGF(LogWorld, Warning, "Looks like World have invalid PIE prefix (PIE instance not number): %ls", *Source)
9361       Возвращает Source
9364   Если (end >= Source.Len())
9366     Вызывает UE_LOGF(LogWorld, Warning, "Looks like World path invalid PIE prefix (can't find end of PIE prefix): %ls", *Source)
9367     Возвращает Source
9369   Если (OutPIEInstanceID && (end > PIEInstanceIDStartIndex))
9371     Объявляет — const int32 PIEInstanceIDCount = end - PIEInstanceIDStartIndex;
9372     Объявляет — const FString PIEInstanceIDStr = Source.Mid(PIEInstanceIDStartIndex, PIEInstanceIDCount);
9373     Вызывает TTypeFromString<int32>::FromString(*OutPIEInstanceID, *PIEInstanceIDStr)
9375   Объявляет — const FString Prefix = Source.Left(idx);
9376   Объявляет — const FString Suffix = Source.Right(Source.Len() - end - 1);
9377   Возвращает Prefix + Suffix
9380 Возвращает Source
```

<a id="sym-1361066"></a>

## UWorld::FindWorldInPackage

Source/Runtime/Engine/Private/World.cpp, строка 9383 · function

```
UWorld * UWorld::FindWorldInPackage(UPackage * Package)
```

AST · строки 9383–9392

```
9385 Объявляет — UWorld* Result = nullptr;
9386 Вызывает ForEachObjectWithPackage(Package, [&Result](UObject* Object) { Result = Cast<UWorld>(Object); return !Result; }, EGetObjectsFlags::None)
9391 Возвращает Result
```

<a id="sym-1361067"></a>

## UWorld::FindWorldInPackage::__anonfd40e3802102

Source/Runtime/Engine/Private/World.cpp, строка 9387 · function

```
UWorld::FindWorldInPackage::__anonfd40e3802102(UObject* Object)
```

Лямбда AST · строки 9387–9390

```
9386 Захват лямбды — [&Result]
9388 Записывает в Result значение Cast<UWorld>(Object)
9389 Возвращает !Result
```

<a id="sym-1361068"></a>

## UWorld::IsWorldOrWorldExternalPackage

Source/Runtime/Engine/Private/World.cpp, строка 9394 · function

```
bool UWorld::IsWorldOrWorldExternalPackage(UPackage * Package)
```

AST · строки 9394–9403

```
9396 Объявляет — bool bResult = false;
9397 Вызывает ForEachObjectWithPackage(Package, [&bResult](UObject* Object) { bResult = !!Cast<UWorld>(Object) || !!Object->GetTypedOuter<UWorld>(); return !bResult; }, EGetObjectsFlags::None)
9402 Возвращает bResult
```

<a id="sym-1361069"></a>

## UWorld::IsWorldOrWorldExternalPackage::__anonfd40e3802202

Source/Runtime/Engine/Private/World.cpp, строка 9398 · function

```
UWorld::IsWorldOrWorldExternalPackage::__anonfd40e3802202(UObject* Object)
```

Лямбда AST · строки 9398–9401

```
9397 Захват лямбды — [&bResult]
9399 Записывает в bResult значение !!Cast<UWorld>(Object) || !!Object->GetTypedOuter<UWorld>()
9400 Возвращает !bResult
```

<a id="sym-1361070"></a>

## UWorld::FollowWorldRedirectorInPackage

Source/Runtime/Engine/Private/World.cpp, строка 9405 · function

```
UWorld * UWorld::FollowWorldRedirectorInPackage(UPackage * Package,UObjectRedirector ** OptionalOutRedirector)
```

AST · строки 9405–9435

```
9407 Объявляет — UWorld* RetVal = nullptr;
9408 Объявляет — TArray<UObject*> PotentialRedirectors;
9409 Вызывает GetObjectsWithPackage(Package, PotentialRedirectors, EGetObjectsFlags::None)
9410 Цикл — for (auto ObjIt = PotentialRedirectors.CreateConstIterator(); ObjIt; ++ObjIt)
9412   Объявляет — UObjectRedirector* Redirector = Cast<UObjectRedirector>(*ObjIt);
9413   Если (Redirector)
9415     Записывает в RetVal значение Cast<UWorld>(Redirector->DestinationObject)
9416     Если ( RetVal )
9419       Объявляет — EWorldType::Type* PreLoadWorldType = UWorld::WorldTypePreLoadMap.Find(Redirector->GetOuter()->GetFName());
9420       Если (PreLoadWorldType)
9422         Записывает в RetVal->WorldType значение *PreLoadWorldType
9425       Если ( OptionalOutRedirector )
9427         Записывает в (*OptionalOutRedirector) значение Redirector
9429       Выходит из ближайшего цикла или switch — break;
9434 Возвращает RetVal
```

<a id="sym-1361071"></a>

## UWorld::BroadcastSelectedLevelsChanged

Source/Runtime/Engine/Private/World.cpp, строка 9440 · function

```
void UWorld::BroadcastSelectedLevelsChanged()
```

AST · строки 9440–9446

```
9442 Если ( bBroadcastSelectionChange )
9444   Вызывает SelectedLevelsChangedEvent.Broadcast()
```

<a id="sym-1361072"></a>

## UWorld::SelectLevel

Source/Runtime/Engine/Private/World.cpp, строка 9449 · function

```
void UWorld::SelectLevel(ULevel * InLevel)
```

AST · строки 9449–9457

```
9451 Вызывает check( InLevel )
9452 Если ( IsLevelSelected( InLevel ) == false )
9454   Вызывает SelectedLevels.AddUnique( InLevel )
9455   Вызывает BroadcastSelectedLevelsChanged()
```

<a id="sym-1361073"></a>

## UWorld::DeSelectLevel

Source/Runtime/Engine/Private/World.cpp, строка 9459 · function

```
void UWorld::DeSelectLevel(ULevel * InLevel)
```

AST · строки 9459–9467

```
9461 Вызывает check( InLevel )
9462 Если ( IsLevelSelected( InLevel ) == true )
9464   Вызывает SelectedLevels.Remove( InLevel )
9465   Вызывает BroadcastSelectedLevelsChanged()
```

<a id="sym-1361074"></a>

## UWorld::IsLevelSelected

Source/Runtime/Engine/Private/World.cpp, строка 9469 · function

```
bool UWorld::IsLevelSelected(ULevel * InLevel) const
```

AST · строки 9469–9472

```
9471 Возвращает SelectedLevels.Find( InLevel ) != INDEX_NONE
```

<a id="sym-1361075"></a>

## UWorld::GetNumSelectedLevels

Source/Runtime/Engine/Private/World.cpp, строка 9474 · function

```
int32 UWorld::GetNumSelectedLevels() const
```

Возвращает результат SelectedLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9474–9477

```
9476 Возвращает SelectedLevels.Num()
```

<a id="sym-1361076"></a>

## UWorld::GetSelectedLevels

Source/Runtime/Engine/Private/World.cpp, строка 9479 · function

```
TArray<TObjectPtr<class ULevel>> & UWorld::GetSelectedLevels()
```

Границы Ctags · строки 9479–9482

```
9481 Возвращает SelectedLevels
```

<a id="sym-1361077"></a>

## UWorld::GetSelectedLevel

Source/Runtime/Engine/Private/World.cpp, строка 9484 · function

```
ULevel * UWorld::GetSelectedLevel(int32 InLevelIndex) const
```

AST · строки 9484–9488

```
9486 Вызывает check(SelectedLevels[ InLevelIndex ])
9487 Возвращает SelectedLevels[ InLevelIndex ]
```

<a id="sym-1361078"></a>

## UWorld::SetSelectedLevels

Source/Runtime/Engine/Private/World.cpp, строка 9490 · function

```
void UWorld::SetSelectedLevels(const TArray<class ULevel * > & InLevels)
```

AST · строки 9490–9503

```
9493 Записывает в bBroadcastSelectionChange значение false
9494 Вызывает SelectedLevels.Empty()
9495 Цикл — for (int32 iSelected = 0; iSelected < InLevels.Num(); iSelected++)
9497   Вызывает SelectLevel( InLevels[ iSelected ])
9500 Записывает в bBroadcastSelectionChange значение true
9502 Вызывает BroadcastSelectedLevelsChanged()
```

<a id="sym-1361079"></a>

## UWorld::AddOnFeatureLevelChangedHandler

Source/Runtime/Engine/Private/World.cpp, строка 9505 · function

```
FDelegateHandle UWorld::AddOnFeatureLevelChangedHandler(const FOnFeatureLevelChanged::FDelegate & InHandler)
```

Возвращает результат OnFeatureLevelChanged.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9505–9508

```
9507 Возвращает OnFeatureLevelChanged.Add(InHandler)
```

<a id="sym-1361080"></a>

## UWorld::RemoveOnFeatureLevelChangedHandler

Source/Runtime/Engine/Private/World.cpp, строка 9510 · function

```
void UWorld::RemoveOnFeatureLevelChangedHandler(FDelegateHandle InHandle)
```

Передаёт управление OnFeatureLevelChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 9510–9513

```
9512 Вызывает OnFeatureLevelChanged.Remove(InHandle)
```

<a id="sym-1361081"></a>

## UWorld::ServerTravel

Source/Runtime/Engine/Private/World.cpp, строка 9525 · function

```
bool UWorld::ServerTravel(const FString & FURL,bool bAbsolute,bool bShouldSkipGameNotify)
```

AST · строки 9525–9558

```
9527 Объявляет — AGameModeBase* GameMode = GetAuthGameMode();
9529 Если (GameMode != nullptr && !GameMode->CanServerTravel(FURL, bAbsolute))
9531   Возвращает false
9535 Записывает в NextTravelType значение bAbsolute ? TRAVEL_Absolute : TRAVEL_Relative
9540 Если (NextURL.IsEmpty() && (!IsInSeamlessTravel() || bShouldSkipGameNotify))
9542   Записывает в NextURL значение FURL
9543   Если (GameMode != NULL)
9546     Если (!bShouldSkipGameNotify)
9548       Вызывает GameMode->ProcessServerTravel(FURL, bAbsolute)
9551   Иначе
9553     Записывает в NextSwitchCountdown значение 0
9557 Возвращает true
```

<a id="sym-1361082"></a>

## UWorld::SetNavigationSystem

Source/Runtime/Engine/Private/World.cpp, строка 9560 · function

```
void UWorld::SetNavigationSystem(UNavigationSystemBase * InNavigationSystem)
```

AST · строки 9560–9569

```
9562 Если (NavigationSystem != NULL && NavigationSystem != InNavigationSystem)
9564   Вызывает NavigationSystem->CleanUp(FNavigationSystem::ECleanupMode::CleanupWithWorld)
9567 Вызывает UE_LOGF(LogNavigation, Verbose, "   %s to %ls", __FUNCTION__, *GetNameSafe(NavigationSystem))
9568 Записывает в NavigationSystem значение InNavigationSystem
```

<a id="sym-1361083"></a>

## UWorld::SetCurrentLevel

Source/Runtime/Engine/Private/World.cpp, строка 9573 · function

```
bool UWorld::SetCurrentLevel(class ULevel * InLevel)
```

AST · строки 9573–9585

```
9575 Объявляет — bool bChanged = false;
9576 Если ( CurrentLevel != InLevel )
9578   Объявляет — ULevel* OldLevel = CurrentLevel;
9579   Записывает в CurrentLevel значение InLevel
9580   Записывает в bChanged значение true
9582   Вызывает FWorldDelegates::OnCurrentLevelChanged.Broadcast(CurrentLevel, OldLevel, this)
9584 Возвращает bChanged
```

<a id="sym-1361084"></a>

## UWorld::GetCurrentLevel

Source/Runtime/Engine/Private/World.cpp, строка 9589 · function

```
ULevel * UWorld::GetCurrentLevel() const
```

AST · строки 9589–9596

```
9591 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9592   Возвращает CurrentLevel
9593   Ветка препроцессора — #else
9594     Возвращает PersistentLevel
```

<a id="sym-1361085"></a>

## UWorld::InternalGetNetMode

Source/Runtime/Engine/Private/World.cpp, строка 9598 · function

```
ENetMode UWorld::InternalGetNetMode() const
```

AST · строки 9598–9623

```
9600 Если (NetDriver != nullptr)
9602   Объявляет — const bool bIsClientOnly = IsRunningClientOnly();
9603   Возвращает bIsClientOnly ? NM_Client : NetDriver->GetNetMode()
9607 Если (DemoNetDriver && (DemoNetDriver->IsPlaying() || (DemoNetDriver->IsRecording() && DemoNetDriver->IsInTick())))
9609   Возвращает DemoNetDriver->GetNetMode()
9612 Объявляет — ENetMode URLNetMode = AttemptDeriveFromURL();
9613 Ветка препроцессора — #if WITH_EDITOR
9614   Если (WorldType == EWorldType::PIE && (URLNetMode == NM_Standalone || PlayInEditorNetMode == NM_DedicatedServer))
9619     Возвращает PlayInEditorNetMode
9622 Возвращает URLNetMode
```

<a id="sym-1361086"></a>

## UWorld::IsRecordingClientReplay

Source/Runtime/Engine/Private/World.cpp, строка 9625 · function

```
bool UWorld::IsRecordingClientReplay() const
```

AST · строки 9625–9636

```
9627 Если (GetNetDriver() != nullptr && !GetNetDriver()->IsServer())
9629   Если (DemoNetDriver != nullptr && DemoNetDriver->IsServer())
9631     Возвращает true
9635 Возвращает false
```

<a id="sym-1361087"></a>

## UWorld::IsPlayingClientReplay

Source/Runtime/Engine/Private/World.cpp, строка 9638 · function

```
bool UWorld::IsPlayingClientReplay() const
```

AST · строки 9638–9641

```
9640 Возвращает (DemoNetDriver != nullptr && DemoNetDriver->IsPlayingClientReplay())
```

<a id="sym-1361088"></a>

## UWorld::AttemptDeriveFromURL

Source/Runtime/Engine/Private/World.cpp, строка 9643 · function

```
ENetMode UWorld::AttemptDeriveFromURL() const
```

AST · строки 9643–9684

```
9645 Если (GEngine != nullptr)
9647   Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(this);
9649   Если (WorldContext != nullptr)
9652     Если (NextURL.Len() > 0)
9654       Объявляет — FURL NextLevelURL(&WorldContext->LastURL, *NextURL, NextTravelType);
9656       Если (NextLevelURL.Valid)
9658         Если (NextLevelURL.HasOption(TEXT("listen")))
9660           Возвращает NM_ListenServer
9662         Иначе
9662           Если (NextLevelURL.Host.Len() > 0)
9664             Возвращает NM_Client
9669     Иначе
9669       Если (WorldContext->PendingNetGame != nullptr && WorldContext->PendingNetGame->URL.Valid)
9671         Если (WorldContext->PendingNetGame->URL.HasOption(TEXT("listen")))
9673           Возвращает NM_ListenServer
9675         Иначе
9675           Если (WorldContext->PendingNetGame->URL.Host.Len() > 0)
9677             Возвращает NM_Client
9683 Возвращает NM_Standalone
```

<a id="sym-1361089"></a>

## UWorld::SetGameState

Source/Runtime/Engine/Private/World.cpp, строка 9686 · function

```
void UWorld::SetGameState(AGameStateBase * NewGameState)
```

AST · строки 9686–9719

```
9688 Если (NewGameState == GameState)
9690   Завершает вызов без значения
9693 Записывает в GameState значение NewGameState
9696 Если (NewGameState != nullptr)
9698   Объявляет — const ULevel* const CachedLevel = NewGameState->GetLevel();
9699   Если (CachedLevel != nullptr)
9701     Объявляет — FLevelCollection* const FoundCollection = CachedLevel->GetCachedLevelCollection();
9702     Если (FoundCollection)
9704       Вызывает FoundCollection->SetGameState(NewGameState)
9707       Если (FoundCollection->GetType() == ELevelCollectionType::DynamicSourceLevels)
9709         Если (FLevelCollection* StaticLevels = FindCollectionByType(ELevelCollectionType::StaticLevels))
9711           Вызывает StaticLevels->SetGameState(NewGameState)
9718 Вызывает GameStateSetEvent.Broadcast(GameState)
```

<a id="sym-1361090"></a>

## UWorld::CopyGameState

Source/Runtime/Engine/Private/World.cpp, строка 9721 · function

```
void UWorld::CopyGameState(AGameModeBase * FromGameMode,AGameStateBase * FromGameState)
```

AST · строки 9721–9725

```
9723 Записывает в AuthorityGameMode значение FromGameMode
9724 Вызывает SetGameState(FromGameState)
```

<a id="sym-1361091"></a>

## UWorld::GetLightMapsAndShadowMaps

Source/Runtime/Engine/Private/World.cpp, строка 9727 · function

```
void UWorld::GetLightMapsAndShadowMaps(ULevel * Level,TArray<UTexture2D * > & OutLightMapsAndShadowMaps,bool bForceLazyLoad)
```

AST · строки 9727–9820

```
9729 Операция — class FFindLightmapsArchive : public FArchiveUObject { /** The array of textures discovered */ TArray<UTexture2D*>& TextureList; bool bForceLazyLoad; public: FFindLightmapsArchive(UObject* InSearch, TArray<UTexture2D*>& OutTextureList, bool bInForceLazyLoad) : TextureList(OutTextureList) , bForceLazyLoad(bInForceLazyLoad) { ArIsObjectReferenceCollector = true; ArIsModifyingWeakAndStrongReferences = true; // While we are not modifying them, we want to follow weak references as well // Don't bother searching through the object's references if there's no objects of the types we're looking for TArray<UObject*> Objects; GetObjectsOfClass(ULightMapTexture2D::StaticClass(), Objects); GetObjectsOfClass(UShadowMapTexture2D::StaticClass(), Objects); GetObjectsOfClass(ULightMapVirtualTexture2D::StaticClass(), Objects); if (Objects.Num()) { for (FThreadSafeObjectIterator It; It; ++It) { It->Mark(OBJECTMARK_TagExp); } *this << InSearch; } } FArchive& operator<<(class UObject*& Obj) { // Don't check null references or objects already visited. Also, skip UWorlds as they will pull in more levels than desired
			// Also skip StaticMesh as it will cause stalls during async compilation and they do not contain any lightmaps anyway.
			if (Obj != NULL && Obj->HasAnyMarks(OBJECTMARK_TagExp) && !Obj->IsA<UWorld>() && !Obj->IsA<UStaticMesh>())
			{
				if (Obj->IsA<ULightMapTexture2D>() ||
					Obj->IsA<UShadowMapTexture2D>() ||
					Obj->IsA<ULightMapVirtualTexture2D>())
				{
					UTexture2D* Tex = Cast<UTexture2D>(Obj);
					if ( ensure(Tex) )
					{
						TextureList.Add(Tex);
					}
				}

				Obj->UnMark(OBJECTMARK_TagExp);
				Obj->Serialize(*this);
			}

			return *this;
		}

		FArchive& operator<<(FObjectPtr& Obj)
		{
			// @TODO: OBJPTR: Could some or all of this behavior be generalized for use in other reference collectors?
			//			Could add another Ar* flag to control whether lazy loads get resolved.  Could add a derivative
			//			of FArchiveUObject that filters references by type.

			// Don't check null references or objects already visited. Also, skip UWorlds as they will pull in more levels than desired // Also skip StaticMesh as it will cause stalls during async compilation and they do not contain any lightmaps anyway. if (Obj && !Obj.IsA<UWorld>() && !Obj.IsA<UStaticMesh>()) { if (Obj.IsA<ULightMapTexture2D>() || Obj.IsA<UShadowMapTexture2D>() || Obj.IsA<ULightMapVirtualTexture2D>()) { UTexture2D* Tex = Cast<UTexture2D>(Obj.Get()); if (ensure(Tex)) { TextureList.Add(Tex); } } else if (IsObjectHandleResolved(Obj.GetHandle()) || bForceLazyLoad) { return FArchiveUObject::operator<<(Obj); } } return *this; } }
9813 Объявляет — UObject* SearchObject = Level;
9814 Если ( !SearchObject )
9816   Записывает в SearchObject значение PersistentLevel
9819 Объявляет — FFindLightmapsArchive FindArchive(SearchObject, OutLightMapsAndShadowMaps, bForceLazyLoad);
```

<a id="sym-1361092"></a>

## UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::FFindLightmapsArchive

Source/Runtime/Engine/Private/World.cpp, строка 9736 · function

```
UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::FFindLightmapsArchive(UObject * InSearch,TArray<UTexture2D * > & OutTextureList,bool bInForceLazyLoad)
```

AST · строки 9736–9758

```
9737 Инициализирует — : TextureList(OutTextureList) , bForceLazyLoad(bInForceLazyLoad)
9740 Записывает в ArIsObjectReferenceCollector значение true
9741 Записывает в ArIsModifyingWeakAndStrongReferences значение true
9744 Объявляет — TArray<UObject*> Objects;
9745 Вызывает GetObjectsOfClass(ULightMapTexture2D::StaticClass(), Objects)
9746 Вызывает GetObjectsOfClass(UShadowMapTexture2D::StaticClass(), Objects)
9747 Вызывает GetObjectsOfClass(ULightMapVirtualTexture2D::StaticClass(), Objects)
9749 Если (Objects.Num())
9751   Цикл — for (FThreadSafeObjectIterator It; It; ++It)
9753     Вызывает It->Mark(OBJECTMARK_TagExp)
9756   Операция — *this << InSearch
```

<a id="sym-1361093"></a>

## UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::operator <<

Source/Runtime/Engine/Private/World.cpp, строка 9760 · function

```
FArchive & UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::operator <<(class UObject * & Obj)
```

Границы Ctags · строки 9760–9782

```
9764 Если (Obj != NULL && Obj->HasAnyMarks(OBJECTMARK_TagExp) && !Obj->IsA<UWorld>() && !Obj->IsA<UStaticMesh>())
9766   Если (Obj->IsA<ULightMapTexture2D>() || Obj->IsA<UShadowMapTexture2D>() || Obj->IsA<ULightMapVirtualTexture2D>())
9770     Объявляет — UTexture2D* Tex = Cast<UTexture2D>(Obj);
9771     Если ( ensure(Tex) )
9773       Вызывает TextureList.Add(Tex)
9777   Вызывает Obj->UnMark(OBJECTMARK_TagExp)
9778   Вызывает Obj->Serialize(*this)
9781 Возвращает *this
```

<a id="sym-1361094"></a>

## UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::operator <<

Source/Runtime/Engine/Private/World.cpp, строка 9784 · function

```
FArchive & UWorld::GetLightMapsAndShadowMaps::FFindLightmapsArchive::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 9784–9810

```
9792 Если (Obj && !Obj.IsA<UWorld>() && !Obj.IsA<UStaticMesh>())
9794   Если (Obj.IsA<ULightMapTexture2D>() || Obj.IsA<UShadowMapTexture2D>() || Obj.IsA<ULightMapVirtualTexture2D>())
9798     Объявляет — UTexture2D* Tex = Cast<UTexture2D>(Obj.Get());
9799     Если (ensure(Tex))
9801       Вызывает TextureList.Add(Tex)
9804   Иначе
9804     Если (IsObjectHandleResolved(Obj.GetHandle()) || bForceLazyLoad)
9806       Возвращает FArchiveUObject::operator<<(Obj)
9809 Возвращает *this
```

<a id="sym-1361095"></a>

## UWorld::CreateFXSystem

Source/Runtime/Engine/Private/World.cpp, строка 9822 · function

```
void UWorld::CreateFXSystem()
```

AST · строки 9822–9833

```
9824 Если ( !IsRunningDedicatedServer() && !IsRunningCommandlet() )
9826   Записывает в FXSystem значение FFXSystemInterface::Create(GetFeatureLevel(), Scene)
9828 Иначе
9830   Записывает в FXSystem значение NULL
9831   Вызывает Scene->SetFXSystem(NULL)
```

<a id="sym-1361096"></a>

## UWorld::FindOrAddCollectionForLevelStreaming

Source/Runtime/Engine/Private/World.cpp, строка 9835 · function

```
FLevelCollection & UWorld::FindOrAddCollectionForLevelStreaming(const ULevelStreaming * Level)
```

Границы Ctags · строки 9835–9844

```
9837 Объявляет — ELevelCollectionType Type = ELevelCollectionType::DynamicSourceLevels;
9838 Если (bCreateStaticLevelCollection && Level->bIsStatic)
9840   Записывает в Type значение ELevelCollectionType::StaticLevels
9843 Возвращает FindOrAddCollectionByType(Type)
```

<a id="sym-1361097"></a>

## UWorld::FindOrAddCollectionByType

Source/Runtime/Engine/Private/World.cpp, строка 9846 · function

```
FLevelCollection & UWorld::FindOrAddCollectionByType(const ELevelCollectionType InType)
```

Границы Ctags · строки 9846–9849

```
9848 Возвращает LevelCollections[FindOrAddCollectionByType_Index(InType)]
```

<a id="sym-1361098"></a>

## UWorld::FindOrAddCollectionByType_Index

Source/Runtime/Engine/Private/World.cpp, строка 9851 · function

```
int32 UWorld::FindOrAddCollectionByType_Index(const ELevelCollectionType InType)
```

AST · строки 9851–9867

```
9853 Объявляет — const int32 FoundIndex = FindCollectionIndexByType(InType);
9855 Если (FoundIndex != INDEX_NONE)
9857   Возвращает FoundIndex
9861 Вызывает ensure(InType != ELevelCollectionType::StaticLevels || bCreateStaticLevelCollection)
9864 Объявляет — FLevelCollection NewLC;
9865 Вызывает NewLC.SetType(InType)
9866 Возвращает LevelCollections.Add(MoveTemp(NewLC))
```

<a id="sym-1361099"></a>

## UWorld::FindCollectionByType

Source/Runtime/Engine/Private/World.cpp, строка 9869 · function

```
FLevelCollection * UWorld::FindCollectionByType(const ELevelCollectionType InType)
```

AST · строки 9869–9872

```
9871 Возвращает const_cast<FLevelCollection*>(const_cast<const UWorld*>(this)->FindCollectionByType(InType))
```

<a id="sym-1361100"></a>

## UWorld::FindCollectionByType

Source/Runtime/Engine/Private/World.cpp, строка 9874 · function

```
const FLevelCollection * UWorld::FindCollectionByType(const ELevelCollectionType InType) const
```

AST · строки 9874–9885

```
9876 Перебор — for (const FLevelCollection& LC : LevelCollections)
9878   Если (LC.GetType() == InType)
9880     Возвращает &LC
9884 Возвращает nullptr
```

<a id="sym-1361101"></a>

## UWorld::FindCollectionIndexByType

Source/Runtime/Engine/Private/World.cpp, строка 9887 · function

```
int32 UWorld::FindCollectionIndexByType(const ELevelCollectionType InType) const
```

AST · строки 9887–9893

```
9889 Возвращает LevelCollections.IndexOfByPredicate([InType](const FLevelCollection& Collection) { return Collection.GetType() == InType; })
```

<a id="sym-1361102"></a>

## UWorld::FindCollectionIndexByType::__anonfd40e3802302

Source/Runtime/Engine/Private/World.cpp, строка 9890 · function

```
UWorld::FindCollectionIndexByType::__anonfd40e3802302(const FLevelCollection& Collection)
```

Лямбда AST · строки 9890–9892

```
9889 Захват лямбды — [InType]
9891 Возвращает Collection.GetType() == InType
```

<a id="sym-1361103"></a>

## UWorld::GetActiveLevelCollection

Source/Runtime/Engine/Private/World.cpp, строка 9895 · function

```
const FLevelCollection * UWorld::GetActiveLevelCollection() const
```

AST · строки 9895–9903

```
9897 Если (LevelCollections.IsValidIndex(ActiveLevelCollectionIndex))
9899   Возвращает &LevelCollections[ActiveLevelCollectionIndex]
9902 Возвращает nullptr
```

<a id="sym-1361104"></a>

## UWorld::SetActiveLevelCollection

Source/Runtime/Engine/Private/World.cpp, строка 9905 · function

```
void UWorld::SetActiveLevelCollection(int32 LevelCollectionIndex)
```

AST · строки 9905–9952

```
9908 Если (LevelCollectionIndex == ActiveLevelCollectionIndex)
9910   Завершает вызов без значения
9913 Записывает в ActiveLevelCollectionIndex значение LevelCollectionIndex
9914 Объявляет — const FLevelCollection* const ActiveLevelCollection = GetActiveLevelCollection();
9916 Если (ActiveLevelCollection == nullptr)
9918   Завершает вызов без значения
9921 Записывает в PersistentLevel значение ActiveLevelCollection->GetPersistentLevel()
9922 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9923   Если (IsGameWorld())
9925     Вызывает SetCurrentLevel(ActiveLevelCollection->GetPersistentLevel())
9928 Записывает в GameState значение ActiveLevelCollection->GetGameState()
9929 Записывает в NetDriver значение ActiveLevelCollection->GetNetDriver()
9930 Записывает в DemoNetDriver значение ActiveLevelCollection->GetDemoNetDriver()
9933 Если (NetDriver && NetDriver->NetDriverName != NAME_None)
9935   Объявляет — UNetDriver* TempNetDriver = GEngine->FindNamedNetDriver(this, NetDriver->NetDriverName);
9936   Если (TempNetDriver != NetDriver)
9938     Вызывает UE_LOGF(LogWorld, Warning, "SetActiveLevelCollection attempted to use an out of date NetDriver: %ls", *(NetDriver->NetDriverName.ToString()))
9939     Записывает в NetDriver значение TempNetDriver
9943 Если (DemoNetDriver && DemoNetDriver->NetDriverName != NAME_None)
9945   Объявляет — UDemoNetDriver* TempDemoNetDriver = Cast<UDemoNetDriver>(GEngine->FindNamedNetDriver(this, DemoNetDriver->NetDriverName));
9946   Если (TempDemoNetDriver != DemoNetDriver)
9948     Вызывает UE_LOGF(LogWorld, Warning, "SetActiveLevelCollection attempted to use an out of date DemoNetDriver: %ls", *(DemoNetDriver->NetDriverName.ToString()))
9949     Записывает в DemoNetDriver значение TempDemoNetDriver
```

<a id="sym-1361105"></a>

## DuplicateLevelWithPrefix

Source/Runtime/Engine/Private/World.cpp, строка 9954 · function

```
ULevel * DuplicateLevelWithPrefix(ULevel * InLevel,int32 InstanceID)
```

AST · строки 9954–10027

```
9956 Если (!InLevel || !InLevel->GetOutermost())
9958   Возвращает nullptr
9961 Объявляет — const double DuplicateStart = FPlatformTime::Seconds();
9963 Объявляет — UWorld* OriginalOwningWorld = CastChecked<UWorld>(InLevel->GetOuter());
9964 Объявляет — UPackage* OriginalPackage = InLevel->GetOutermost();
9966 Объявляет — const FString OriginalPackageName = OriginalPackage->GetName();
9969 Объявляет — const FString PrefixedPackageName = UWorld::ConvertToPIEPackageName( OriginalPackageName, InstanceID );
9972 Объявляет — UPackage* NewPackage = CreatePackage( *PrefixedPackageName );
9973 Вызывает NewPackage->SetPackageFlags( PKG_PlayInEditor )
9974 Вызывает NewPackage->SetPIEInstanceID(InstanceID)
9975 Вызывает NewPackage->SetLoadedPath(OriginalPackage->GetLoadedPath())
9976 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9977   Вызывает NewPackage->SetSavedHash( OriginalPackage->GetSavedHash() )
9979 Вызывает NewPackage->MarkAsFullyLoaded()
9981 Вызывает FSoftObjectPath::AddPIEPackageName(NewPackage->GetFName())
9983 Объявляет — FTemporaryPlayInEditorIDOverride IDHelper(InstanceID);
9987 Объявляет — UWorld* NewWorld = NewObject<UWorld>(NewPackage, OriginalOwningWorld->GetFName());
9988 Вызывает NewWorld->SetFlags(RF_Transactional)
9989 Записывает в NewWorld->WorldType значение EWorldType::Game
9990 Вызывает NewWorld->SetFeatureLevel(ERHIFeatureLevel::Num)
9992 Вызывает ULevel::StreamedLevelsOwningWorld.Add(NewPackage->GetFName(), OriginalOwningWorld)
9994 Объявляет — FObjectDuplicationParameters Parameters( InLevel, NewWorld );
9996 Записывает в Parameters.DestName значение InLevel->GetFName()
9997 Записывает в Parameters.DestClass значение InLevel->GetClass()
9998 Записывает в Parameters.PortFlags значение PPF_DuplicateForPIE
9999 Записывает в Parameters.DuplicateMode значение EDuplicateMode::PIE
10001 Объявляет — ULevel* NewLevel = CastChecked<ULevel>( StaticDuplicateObjectEx( Parameters ) );
10003 Вызывает ULevel::StreamedLevelsOwningWorld.Remove(NewPackage->GetFName())
10008 Если ( NewLevel->Model != NULL && NewLevel->Model == InLevel->Model && NewLevel->ModelComponents.Num() == InLevel->ModelComponents.Num() )
10012   Вызывает NewLevel->Model->ClearLocalMaterialIndexBuffersData()
10013   Цикл — for ( int32 ComponentIndex = 0; ComponentIndex < NewLevel->ModelComponents.Num(); ++ComponentIndex )
10015     Объявляет — UModelComponent* SrcComponent = InLevel->ModelComponents[ComponentIndex];
10016     Объявляет — UModelComponent* DestComponent = NewLevel->ModelComponents[ComponentIndex];
10017     Вызывает DestComponent->CopyElementsFrom( SrcComponent )
10021 Объявляет — const double DuplicateEnd = FPlatformTime::Seconds();
10022 Объявляет — const double TotalSeconds = ( DuplicateEnd - DuplicateStart );
10024 Вызывает UE_LOGF( LogNet, Log, "DuplicateLevelWithPrefix. TotalSeconds: %2.2f", TotalSeconds )
10026 Возвращает NewLevel
```

<a id="sym-1361106"></a>

## UWorld::DuplicateRequestedLevels

Source/Runtime/Engine/Private/World.cpp, строка 10029 · function

```
void UWorld::DuplicateRequestedLevels(const FName MapName)
```

AST · строки 10029–10075

```
10031 Если (GEngine->Experimental_ShouldPreDuplicateMap(MapName))
10033   Если (!IsPartitionedWorld())
10036     Объявляет — FLevelCollection DuplicateLevels;
10037     Вызывает DuplicateLevels.SetType(ELevelCollectionType::DynamicDuplicatedLevels)
10038     Вызывает DuplicateLevels.SetIsVisible(false)
10039     Объявляет — ULevel* const DuplicatePersistentLevel = DuplicateLevelWithPrefix(PersistentLevel, 1);
10040     Если (!DuplicatePersistentLevel)
10042       Вызывает UE_LOGF(LogWorld, Warning, "UWorld::DuplicateRequestedLevels: failed to duplicate persistent level %ls. No duplicate level collection will be created.", *GetFullNameSafe(PersistentLevel))
10044       Завершает вызов без значения
10047     Записывает в DuplicatePersistentLevel->bClientOnlyVisible значение true
10048     Вызывает DuplicateLevels.SetPersistentLevel(DuplicatePersistentLevel)
10049     Вызывает DuplicateLevels.AddLevel(DuplicatePersistentLevel)
10051     Перебор — for (ULevelStreaming* StreamingLevel : StreamingLevels)
10053       Если (StreamingLevel && !StreamingLevel->bIsStatic)
10055         Объявляет — ULevel* DuplicatedLevel = DuplicateLevelWithPrefix(StreamingLevel->GetLoadedLevel(), 1);
10056         Если (!DuplicatedLevel)
10058           Вызывает UE_LOGF(LogWorld, Warning, "UWorld::DuplicateRequestedLevels: failed to duplicate streaming level %ls. No duplicate level collection will be created.", *GetFullNameSafe(StreamingLevel->GetLoadedLevel()))
10060           Завершает вызов без значения
10063         Записывает в DuplicatedLevel->bClientOnlyVisible значение true
10064         Вызывает DuplicateLevels.AddLevel(DuplicatedLevel)
10068     Вызывает LevelCollections.Add(MoveTemp(DuplicateLevels))
10070   Иначе
10072     Вызывает UE_LOGF(LogWorld, Error, "UWorld::DuplicateRequestedLevels: Attempted to duplicate streaming levels for partitioned world. This is not a supported operation.")
```

<a id="sym-1361107"></a>

## UWorld::ChangeFeatureLevel

Source/Runtime/Engine/Private/World.cpp, строка 10079 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWorld::ChangeFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel,bool bShowSlowProgressDialog,bool)
```

Передаёт управление ShaderPlatformChanged с аргументами GShaderPlatformForFeatureLevel[InFeatureLevel], bShowSlowProgressDialog. Сам вызов записан как отдельная инструкция.

AST · строки 10079–10082

```
10081 Вызывает ShaderPlatformChanged(GShaderPlatformForFeatureLevel[InFeatureLevel], bShowSlowProgressDialog)
```

<a id="sym-1361108"></a>

## UWorld::ShaderPlatformChanged

Source/Runtime/Engine/Private/World.cpp, строка 10085 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWorld::ShaderPlatformChanged(EShaderPlatform InShaderPlatform,bool bShowSlowProgressDialog)
```

AST · строки 10085–10132

```
10087 Если (InShaderPlatform == EShaderPlatform::SP_NumPlatforms)
10089   Вызывает UE_LOGF(LogWorld, Warning, "ShaderPlatformChanged called without a valid EShaderPlatform, defaulting to GMaxRHIShaderPlatform (%ls). Please update the call site to pass an explicit EShaderPlatform.", *LexToString(GMaxRHIShaderPlatform))
10090   Записывает в InShaderPlatform значение GMaxRHIShaderPlatform
10093 Если (Scene && Scene->GetShaderPlatform() != InShaderPlatform)
10095   Объявляет — ERHIFeatureLevel::Type InFeatureLevel = GetMaxSupportedFeatureLevel(InShaderPlatform);
10096   Объявляет — FText FriendlyNamePreviewFrom = FDataDrivenShaderPlatformInfo::GetFriendlyName(Scene->GetShaderPlatform());
10097   Объявляет — FText FriendlyNamePreviewTo = FDataDrivenShaderPlatformInfo::GetFriendlyName(InShaderPlatform);
10098   Вызывает UE_LOGF(LogWorld, Log, "Changing Preview Shader Platform from %ls to %ls", *FriendlyNamePreviewFrom.ToString(), *FriendlyNamePreviewTo.ToString())
10099   Объявляет — FScopedSlowTask SlowTask(100.f, NSLOCTEXT("Engine", "ChangingPreviewRenderingLevelMessage", "Changing Preview Shader Platform"), bShowSlowProgressDialog);
10100   Вызывает SlowTask.MakeDialog()
10102   Вызывает SlowTask.EnterProgressFrame(10.0f)
10104   Цикл — for (TObjectIterator<USceneComponent> It; It; ++It)
10106     Объявляет — USceneComponent* SceneComponent = *It;
10107     Если (SceneComponent->GetWorld() == this)
10109       Вызывает SceneComponent->PreFeatureLevelChange(InFeatureLevel)
10113   Вызывает SlowTask.EnterProgressFrame(10.0f)
10114   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
10116   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
10117   Вызывает FlushRenderingCommands()
10119   Вызывает SetFeatureLevel(InFeatureLevel)
10121   Вызывает SlowTask.EnterProgressFrame(10.0f)
10122   Вызывает RecreateScene(InFeatureLevel)
10124   Вызывает InvalidateAllSkyCaptures()
10126   Вызывает OnFeatureLevelChanged.Broadcast(GetFeatureLevel())
10128   Вызывает SlowTask.EnterProgressFrame(10.0f)
10129   Вызывает TriggerStreamingDataRebuild()
```

<a id="sym-1361109"></a>

## UWorld::RecreateScene

Source/Runtime/Engine/Private/World.cpp, строка 10134 · function

```
void UWorld::RecreateScene(ERHIFeatureLevel::Type InFeatureLevel,bool bBroadcastChange)
```

AST · строки 10134–10180

```
10136 Если (Scene)
10138   Вызывает ensure(InFeatureLevel == GetFeatureLevel())
10140   Вызывает FWorldDelegates::OnPreRecreateScene.Broadcast(this)
10142   Перебор — for (ULevel* Level : Levels)
10144     Вызывает Level->ReleaseRenderingResources()
10148   Объявляет — bool bCreateFXSystem = false;
10149   Если (FXSystem)
10151     Записывает в bCreateFXSystem значение true
10152     Вызывает FFXSystemInterface::MarkPendingKill(FXSystem.Get())
10153     Записывает в FXSystem значение nullptr
10154     Вызывает Scene->SetFXSystem(nullptr)
10157   Вызывает ReleaseScene()
10159   Если (bBroadcastChange)
10161     Вызывает FRenderResource::ChangeFeatureLevel(InFeatureLevel)
10164   Объявляет — IRendererModule& RendererModule = GetRendererModule();
10165   Вызывает RendererModule.AllocateScene(this, bRequiresHitProxies, bCreateFXSystem, InFeatureLevel)
10167   Ветка препроцессора — #if WITH_STATE_STREAM
10168     Вызывает StateStreamManager->Game_SetLaneUserData(LaneId, Scene)
10171   Перебор — for (ULevel* Level : Levels)
10173     Вызывает Level->InitializeRenderingResources()
10174     Вызывает Level->PrecomputedVisibilityHandler.UpdateScene(Scene)
10175     Вызывает Level->PrecomputedVolumeDistanceField.UpdateScene(Scene)
10178   Вызывает FWorldDelegates::OnPostRecreateScene.Broadcast(this)
```

<a id="sym-1361110"></a>

## UWorld::PurgeScene

Source/Runtime/Engine/Private/World.cpp, строка 10183 · function

```
void UWorld::PurgeScene()
```

AST · строки 10183–10216

```
10185 Если (CVarPurgeEditorSceneDuringPIE.GetValueOnGameThread() == 0)
10187   Завершает вызов без значения
10190 Если (!bPurgedScene && this->IsEditorWorld())
10193   Если (FSlateApplication::IsInitialized())
10195     Вызывает FSlateApplication::Get().FlushRenderState()
10198   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
10201   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
10202   Вызывает FlushRenderingCommands()
10204   Объявляет — const bool bOldVal = GUsingNullRHI;
10205   Записывает в GUsingNullRHI значение true
10207   Вызывает RecreateScene(GetFeatureLevel(), false /* bBroadcastChange */)
10209   Записывает в GUsingNullRHI значение bOldVal
10211   Вызывает InvalidateAllSkyCaptures()
10212   Вызывает TriggerStreamingDataRebuild()
10214   Записывает в bPurgedScene значение true
```

<a id="sym-1361111"></a>

## UWorld::RestoreScene

Source/Runtime/Engine/Private/World.cpp, строка 10219 · function

```
void UWorld::RestoreScene()
```

AST · строки 10219–10236

```
10221 Если (bPurgedScene)
10223   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
10226   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
10227   Вызывает FlushRenderingCommands()
10229   Вызывает RecreateScene(GetFeatureLevel(), false /* bBroadcastChange */)
10231   Вызывает InvalidateAllSkyCaptures()
10232   Вызывает TriggerStreamingDataRebuild()
10234   Записывает в bPurgedScene значение false
```

<a id="sym-1361112"></a>

## UWorld::OnAddExtraObjectsToDelete

Source/Runtime/Engine/Private/World.cpp, строка 10238 · function

```
void UWorld::OnAddExtraObjectsToDelete(const TArray<UObject * > & InObjectsToDelete,TSet<UObject * > & OutSecondaryObjects)
```

AST · строки 10238–10251

```
10240 Перебор — for (const UObject* Object : InObjectsToDelete)
10242   Если (const UWorld* World = Cast<UWorld>(Object))
10244     Если (World->PersistentLevel && World->PersistentLevel->MapBuildData)
10247       Вызывает OutSecondaryObjects.Add(World->PersistentLevel->MapBuildData)
```

<a id="sym-1361113"></a>

## UWorld::GetAssetRegistryTags

Source/Runtime/Engine/Private/World.cpp, строка 10253 · function

```
void UWorld::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 10253–10334

```
10255 Вызывает Super::GetAssetRegistryTags(Context)
10257 Если (PersistentLevel && PersistentLevel->OwningWorld)
10259   Если (ULevelScriptBlueprint* Blueprint = PersistentLevel->GetLevelScriptBlueprint(true))
10261     Вызывает Blueprint->GetAssetRegistryTags(Context)
10265   Если (UWorldPartition* WorldPartition = GetWorldPartition())
10267     Вызывает WorldPartition->AppendAssetRegistryTags(Context)
10269   Иначе
10271     Объявляет — FBox LevelBounds;
10272     Если (PersistentLevel->LevelBoundsActor.IsValid())
10274       Записывает в LevelBounds значение PersistentLevel->LevelBoundsActor.Get()->GetComponentsBoundingBox()
10276     Иначе
10278       Записывает в LevelBounds значение ALevelBounds::CalculateLevelBounds(PersistentLevel)
10281     Объявляет — FVector LevelBoundsLocation;
10282     Объявляет — FVector LevelBoundsExtent;
10283     Вызывает LevelBounds.GetCenterAndExtents(LevelBoundsLocation, LevelBoundsExtent)
10285     Объявляет — static const FName NAME_LevelBoundsLocation("LevelBoundsLocation");
10286     Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelBoundsLocation, LevelBoundsLocation.ToCompactString(), FAssetRegistryTag::TT_Hidden))
10288     Объявляет — static const FName NAME_LevelBoundsExtent("LevelBoundsExtent");
10289     Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelBoundsExtent, LevelBoundsExtent.ToCompactString(), FAssetRegistryTag::TT_Hidden))
10292   Если (PersistentLevel->IsUsingExternalActors())
10294     Объявляет — static const FName NAME_LevelIsUsingExternalActors("LevelIsUsingExternalActors");
10295     Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelIsUsingExternalActors, TEXT("1"), FAssetRegistryTag::TT_Hidden))
10298   Если (PersistentLevel->IsUsingActorFolders())
10300     Объявляет — static const FName NAME_LevelIsUsingActorFolders("LevelIsUsingActorFolders");
10301     Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelIsUsingActorFolders, TEXT("1"), FAssetRegistryTag::TT_Hidden))
10304   Если (AWorldSettings* WorldSettings = GetWorldSettings(/*bCheckStreamingPersistent*/false, /*bChecked*/false))
10306     Объявляет — FVector LevelInstancePivotOffset = WorldSettings ? WorldSettings->LevelInstancePivotOffset : FVector::ZeroVector;
10307     Если (!LevelInstancePivotOffset.IsNearlyZero())
10309       Объявляет — static const FName NAME_LevelInstancePivotOffset("LevelInstancePivotOffset");
10310       Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelInstancePivotOffset, LevelInstancePivotOffset.ToCompactString(), FAssetRegistryTag::TT_Hidden))
10315 Объявляет — FName DateModifiedTagName("DateModified");
10316 Если (Context.IsSaving() && !Context.IsProceduralSave())
10318   Объявляет — FDateTime AssetDateModified = FDateTime::Now();
10319   Вызывает Context.AddTag(FAssetRegistryTag(DateModifiedTagName, AssetDateModified.ToString(), FAssetRegistryTag::TT_Chronological, FAssetRegistryTag::TD_Date))
10321 Иначе
10326   Если (!Context.FindTag(DateModifiedTagName))
10328     Объявляет — FDateTime ZeroTime = FDateTime::MinValue();
10329     Вызывает Context.AddTag(FAssetRegistryTag(DateModifiedTagName, ZeroTime.ToString(), FAssetRegistryTag::TT_Chronological, FAssetRegistryTag::TD_Date))
10333 Вызывает FWorldDelegates::GetAssetTagsWithContext.Broadcast(this, Context)
```

<a id="sym-1361114"></a>

## UWorld::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Private/World.cpp, строка 10336 · function

```
void UWorld::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 10336–10341

```
10338 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
10340 Вызывает OutMetadata.Add("DateModified").SetDisplayName(LOCTEXT("DateModifiedLabel", "Date Modified"))
```

<a id="sym-1361115"></a>

## UWorld::GetExtendedAssetRegistryTagsForSave

Source/Runtime/Engine/Private/World.cpp, строка 10343 · function

```
void UWorld::GetExtendedAssetRegistryTagsForSave(const ITargetPlatform * TargetPlatform,TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 10343–10366

```
10345 Вызывает Super::GetExtendedAssetRegistryTagsForSave(TargetPlatform, OutTags)
10347 Если (!PersistentLevel->IsUsingExternalActors())
10349   Объявляет — TArray<FString> ActorsMetaData;
10350   Перебор — for (AActor* Actor : PersistentLevel->Actors)
10352     Если (IsValid(Actor) && Actor->SupportsExternalPackaging())
10354       Объявляет — FWorldPartitionActorDescUtils::FActorDescInitParams ActorDescInitParams(Actor);
10355       Вызывает ActorsMetaData.Add(ActorDescInitParams.ToString())
10359   Если (ActorsMetaData.Num())
10361     Объявляет — static FName NAME_ActorsMetaData("ActorsMetaData");
10362     Объявляет — const FString ActorsMetaDataStr = FString::Join(ActorsMetaData, TEXT(";"));
10363     Вызывает OutTags.Add(UObject::FAssetRegistryTag(NAME_ActorsMetaData, ActorsMetaDataStr, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1361116"></a>

## UWorld::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Private/World.cpp, строка 10368 · function

```
void UWorld::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 10368–10374

```
10370 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
10373 Вызывает UBlueprint::PostLoadBlueprintAssetRegistryTags(Context)
```

<a id="sym-1361117"></a>

## UWorld::IsNameStableForNetworking

Source/Runtime/Engine/Private/World.cpp, строка 10376 · function

```
bool UWorld::IsNameStableForNetworking() const
```

AST · строки 10376–10379

```
10378 Возвращает bIsNameStableForNetworking || Super::IsNameStableForNetworking()
```

<a id="sym-1361118"></a>

## UWorld::ResolveSubobject

Source/Runtime/Engine/Private/World.cpp, строка 10382 · function

```
bool UWorld::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

AST · строки 10382–10396

```
10384 Объявляет — FString SubObjectName;
10385 Объявляет — FString SubObjectContext;
10386 Если (FString(SubObjectPath).Split(TEXT("."), &SubObjectContext, &SubObjectName))
10388   Если (UObject* SubObject = StaticFindObject(nullptr, this, *SubObjectContext))
10390     Возвращает SubObject->ResolveSubobject(*SubObjectName, OutObject, bLoadIfExists)
10394 Записывает в OutObject значение nullptr
10395 Возвращает false
```

<a id="sym-1361119"></a>

## UWorld::GetPrimaryAssetId

Source/Runtime/Engine/Private/World.cpp, строка 10398 · function

```
FPrimaryAssetId UWorld::GetPrimaryAssetId() const
```

AST · строки 10398–10411

```
10400 Объявляет — UPackage* Package = GetOutermost();
10401 Объявляет — const bool bIsWorldPartitionRuntime = PersistentLevel ? PersistentLevel->IsWorldPartitionRuntimeCell() : false;
10404 Если (!Package->HasAnyPackageFlags(PKG_PlayInEditor) && !bIsWorldPartitionRuntime)
10407   Возвращает FPrimaryAssetId(UAssetManager::MapType, Package->GetFName())
10410 Возвращает FPrimaryAssetId()
```

<a id="sym-1361120"></a>

## ResolvePPVEntry

Source/Runtime/Engine/Private/World.cpp, строка 10413 · function

```
IInterface_PostProcessVolume * ResolvePPVEntry(const UWorld::FPostProcessVolumeEntry & Entry)
```

AST · строки 10413–10420

```
10415 Если (Entry.IsType<TWeakInterfacePtr<IInterface_PostProcessVolume>>())
10417   Возвращает Entry.Get<TWeakInterfacePtr<IInterface_PostProcessVolume>>().Get()
10419 Возвращает Entry.Get<IInterface_PostProcessVolume*>()
```

<a id="sym-1361121"></a>

## PostProcessVolumeLess

Source/Runtime/Engine/Private/World.cpp, строка 10422 · function

```
bool PostProcessVolumeLess(const FPostProcessVolumeProperties & PropertiesA,const FPostProcessVolumeProperties & PropertiesB,double SizeB)
```

AST · строки 10422–10441

```
10424 Если (PropertiesA.Priority != PropertiesB.Priority)
10426   Возвращает PropertiesA.Priority < PropertiesB.Priority
10428 Если (PropertiesA.bIsUnbound != PropertiesB.bIsUnbound)
10431   Возвращает PropertiesA.bIsUnbound
10433 Если (PropertiesA.Size != SizeB)
10436   Возвращает PropertiesA.Size > SizeB
10440 Возвращает PropertiesA.VolumeGuid < PropertiesB.VolumeGuid
```

<a id="sym-1361122"></a>

## UWorld::FPostProcessVolumeIterator::FIterator::AdvanceToValid

Source/Runtime/Engine/Private/World.cpp, строка 10443 · function

```
void UWorld::FPostProcessVolumeIterator::FIterator::AdvanceToValid()
```

Границы Ctags · строки 10443–10460

```
10445 Записывает в Current значение nullptr
10446 Цикл с условием — while (Index < Entries.Num())
10448   Объявляет — const FPostProcessVolumeEntry& Entry = Entries[Index];
10449   Записывает в Current значение ResolvePPVEntry(Entry)
10451   Если (Current)
10453     Выходит из ближайшего цикла или switch — break;
10455   Иначе
10457     Операция — ++Index
```

<a id="sym-1361123"></a>

## UWorld::InsertPostProcessVolumeEntry

Source/Runtime/Engine/Private/World.cpp, строка 10462 · function

```
void UWorld::InsertPostProcessVolumeEntry(FPostProcessVolumeEntry InVolume)
```

AST с фрагментами · строки 10462–10522

```
10464 Объявляет — IInterface_PostProcessVolume* InVolumeRaw = ResolvePPVEntry(InVolume);
10466 Объявляет — int32 NumVolumes = PostProcessVolumeEntries.Num();
10467 Объявляет — FPostProcessVolumeProperties TargetProperties = InVolumeRaw->GetProperties();
10468 Объявляет — int32 InsertIndex = 0;
10470 Цикл с условием — while (InsertIndex < NumVolumes)
10472   Объявляет — IInterface_PostProcessVolume* CurrentVolume = ResolvePPVEntry(PostProcessVolumeEntries[InsertIndex]);
10473   Если (CurrentVolume == InVolumeRaw)
10475     Завершает вызов без значения
10478   Если (!CurrentVolume)
10480     Вызывает RemovePostProcessVolume(InsertIndex)
10481     Операция — --NumVolumes
10483   Иначе
10485     Объявляет — FPostProcessVolumeProperties CurrentProperties = CurrentVolume->GetProperties();
10487     Если (PostProcessVolumeLess(TargetProperties, CurrentProperties, PostProcessVolumeCachedSizes[InsertIndex]))
10489       Выходит из ближайшего цикла или switch — break;
10491     Операция — ++InsertIndex
10498 Цикл — for (int32 Index = InsertIndex + 1; Index < NumVolumes; )
10500   Объявляет — IInterface_PostProcessVolume* CurrentVolume = ResolvePPVEntry(PostProcessVolumeEntries[Index]);
10501   Если (CurrentVolume == InVolumeRaw)
10503     Завершает вызов без значения
10506   Если (!CurrentVolume)
10508     Вызывает RemovePostProcessVolume(Index)
10509     Операция — --NumVolumes
10511   Иначе
10513     Операция — ++Index
10517 Вызывает PostProcessVolumeEntries.Insert(MoveTemp(InVolume), InsertIndex)
10518 Вызывает PostProcessVolumeCachedSizes.Insert(TargetProperties.Size, InsertIndex)
10519 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PostProcessVolumes.Insert(InVolumeRaw, InsertIndex);
10521 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1361124"></a>

## UWorld::InsertPostProcessVolume

Source/Runtime/Engine/Private/World.cpp, строка 10525 · function

```
void UWorld::InsertPostProcessVolume(IInterface_PostProcessVolume * InVolume)
```

AST · строки 10525–10545

```
10527 Вызывает check(InVolume)
10529 Объявляет — TWeakInterfacePtr<IInterface_PostProcessVolume> WeakInterfacePtr { InVolume };
10530 Объявляет — bool bIsUObject = WeakInterfacePtr.Get() != nullptr;
10531 Если (bIsUObject)
10533   Вызывает AddPostProcessVolume(WeakInterfacePtr)
10535 Иначе
10537   Ветка препроцессора — #if DEBUG_POST_PROCESS_VOLUME_ENABLE
10538     Вызывает UE_LOGF(LogWorld, Warning, "Post process volume %ls does not derive from UObject. This path is deprecated.", *InVolume->GetDebugName())
10541   Объявляет — FPostProcessVolumeEntry Entry;
10542   Вызывает Entry.Set<IInterface_PostProcessVolume*>(InVolume)
10543   Вызывает InsertPostProcessVolumeEntry(MoveTemp(Entry))
```

<a id="sym-1361125"></a>

## UWorld::AddPostProcessVolume

Source/Runtime/Engine/Private/World.cpp, строка 10547 · function

```
void UWorld::AddPostProcessVolume(TWeakInterfacePtr<IInterface_PostProcessVolume> InVolume)
```

AST · строки 10547–10554

```
10549 Вызывает check(InVolume.Get())
10551 Объявляет — FPostProcessVolumeEntry Entry;
10552 Вызывает Entry.Set<TWeakInterfacePtr<IInterface_PostProcessVolume>>(InVolume)
10553 Вызывает InsertPostProcessVolumeEntry(MoveTemp(Entry))
```

<a id="sym-1361126"></a>

## UWorld::RemovePostProcessVolume

Source/Runtime/Engine/Private/World.cpp, строка 10556 · function

```
bool UWorld::RemovePostProcessVolume(IInterface_PostProcessVolume * InVolume)
```

AST · строки 10556–10578

```
10558 Цикл — for (int32 Index = 0, NumVolumes = PostProcessVolumeEntries.Num(); Index < NumVolumes; )
10560   Объявляет — IInterface_PostProcessVolume* CurrentVolume = ResolvePPVEntry(PostProcessVolumeEntries[Index]);
10561   Если (!CurrentVolume)
10563     Вызывает RemovePostProcessVolume(Index)
10564     Операция — --NumVolumes
10566   Иначе
10568     Если (CurrentVolume == InVolume)
10570       Вызывает RemovePostProcessVolume(Index)
10571       Операция — --NumVolumes
10572       Возвращает true
10574     Операция — ++Index
10577 Возвращает false
```

<a id="sym-1361127"></a>

## UWorld::RemovePostProcessVolume

Source/Runtime/Engine/Private/World.cpp, строка 10580 · function

```
void UWorld::RemovePostProcessVolume(int32 Index)
```

AST с фрагментами · строки 10580–10587

```
10582 Вызывает PostProcessVolumeEntries.RemoveAt(Index)
10583 Вызывает PostProcessVolumeCachedSizes.RemoveAt(Index)
10584 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PostProcessVolumes.RemoveAt(Index);
10586 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1361128"></a>

## UWorld::InitializeSubsystems

Source/Runtime/Engine/Private/World.cpp, строка 10589 · function

```
void UWorld::InitializeSubsystems()
```

AST · строки 10589–10593

```
10591 Вызывает check(!SubsystemCollection.IsInitialized())
10592 Вызывает SubsystemCollection.Initialize(this)
```

<a id="sym-1361129"></a>

## UWorld::PostInitializeSubsystems

Source/Runtime/Engine/Private/World.cpp, строка 10595 · function

```
void UWorld::PostInitializeSubsystems()
```

AST · строки 10595–10604

```
10597 Вызывает check(bIsWorldInitialized)
10599 Вызывает SubsystemCollection.ForEachSubsystem([](UWorldSubsystem* WorldSubsystem) { WorldSubsystem->PostInitialize(); WorldSubsystem->EnsureHasCalledPostInitialize(); })
```

<a id="sym-1361130"></a>

## UWorld::PostInitializeSubsystems::__anonfd40e3802402

Source/Runtime/Engine/Private/World.cpp, строка 10600 · function

```
UWorld::PostInitializeSubsystems::__anonfd40e3802402(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 10600–10603

```
10599 Захват лямбды — []
10601 Вызывает WorldSubsystem->PostInitialize()
10602 Вызывает WorldSubsystem->EnsureHasCalledPostInitialize()
```

<a id="sym-1361131"></a>

## __anonfd40e3802502

Source/Runtime/Engine/Private/World.cpp, строка 10615 · function

```
__anonfd40e3802502(IConsoleVariable* CVar)
```

Лямбда AST · строки 10615–10650

```
10614 Захват лямбды — []
10616 Объявляет — FString NewPropertyName = CVar->GetString();
10618 Если (NewPropertyName.IsEmpty())
10620   Записывает в GPostProcessDebugProperty значение nullptr
10622 Иначе
10624   Записывает в GPostProcessDebugProperty значение FindFProperty<FProperty>(FPostProcessSettings::StaticStruct(), FName(NewPropertyName))
10625   Записывает в GPostProcessDebugOverrideProperty значение FindFProperty<FBoolProperty>(FPostProcessSettings::StaticStruct(), FName(TEXT("bOverride_") + NewPropertyName))
10626   Если (GPostProcessDebugProperty)
10628     Объявляет — FString FullName = GPostProcessDebugProperty->GetFullName();
10629     Вызывает UE_LOGF(LogWorld, Display, "Visualizing %ls", *FullName)
10631   Иначе
10633     Объявляет — TStringBuilder<1024> StringBuilder {};
10634     Цикл — for (TFieldIterator<FProperty>It(FPostProcessSettings::StaticStruct(), EFieldIterationFlags::Default); It; ++It)
10636       Если (!It->GetFName().ToString().StartsWith(TEXT("bOverride_")))
10638         Вызывает StringBuilder.Append(It->GetFName().ToString())
10639         Вызывает StringBuilder.Append(TEXT("\n"))
10642     Объявляет — FString ValidPropertyNames = StringBuilder.ToString();
10644     Вызывает UE_LOGF(LogWorld, Error, "Cannot find %ls\n" "Valid property names are:\n%ls", *NewPropertyName, *ValidPropertyNames)
```

<a id="sym-1361132"></a>

## GatherPostProcessVolumeDebugInfo

Source/Runtime/Engine/Private/World.cpp, строка 10654 · function

```
void GatherPostProcessVolumeDebugInfo(IInterface_PostProcessVolume * Volume,float LocalWeight,FPostProcessSettingsDebugInfo & Output)
```

AST · строки 10654–10694

```
10656 Записывает в Output.Name значение Volume->GetDebugName()
10658 Объявляет — FPostProcessVolumeProperties VProperties = Volume->GetProperties();
10659 Записывает в Output.bIsEnabled значение VProperties.bIsEnabled
10660 Записывает в Output.bIsUnbound значение VProperties.bIsUnbound
10661 Записывает в Output.Priority значение VProperties.Priority
10662 Записывает в Output.CurrentBlendWeight значение LocalWeight
10664 Если (GPostProcessDebugProperty != nullptr)
10666   Объявляет — bool bOverrideEnabled = true;
10667   Если (GPostProcessDebugOverrideProperty)
10669     Объявляет — const bool* bOverridePtr = GPostProcessDebugOverrideProperty->ContainerPtrToValuePtr<bool>(VProperties.Settings);
10670     Если (bOverridePtr)
10672       Записывает в bOverrideEnabled значение *bOverridePtr
10676   Если (bOverrideEnabled)
10678     Объявляет — const void* PropData = GPostProcessDebugProperty->ContainerPtrToValuePtr<void>(VProperties.Settings);
10679     Объявляет — FString PropValueAsString;
10680     Если (GPostProcessDebugProperty->ExportText_Direct(PropValueAsString, PropData, PropData, (UObject*)VProperties.Settings, PPF_DebugDump))
10682       Записывает в Output.DebugPropertyValue значение PropValueAsString
10684     Иначе
10686       Записывает в Output.DebugPropertyValue значение TEXT("<failed to print value>")
10689   Иначе
10691     Записывает в Output.DebugPropertyValue значение TEXT("N/A")
```

<a id="sym-1361133"></a>

## DoPostProcessVolume

Source/Runtime/Engine/Private/World.cpp, строка 10697 · function

```
void DoPostProcessVolume(IInterface_PostProcessVolume * Volume,FVector ViewLocation,FSceneView * SceneView)
```

AST · строки 10697–10762

```
10699 Объявляет — const FPostProcessVolumeProperties VolumeProperties = Volume->GetProperties();
10700 Если (!VolumeProperties.bIsEnabled)
10702   Завершает вызов без значения
10705 Объявляет — float DistanceToPoint = 0.0f;
10706 Объявляет — float LocalWeight = FMath::Clamp(VolumeProperties.BlendWeight, 0.0f, 1.0f);
10708 Вызывает ensureMsgf((LocalWeight >= 0 && LocalWeight <= 1.0f), TEXT("Invalid post process blend weight retrieved from volume (%f)"), LocalWeight)
10710 Если (!VolumeProperties.bIsUnbound)
10712   Объявляет — float SquaredBlendRadius = VolumeProperties.BlendRadius * VolumeProperties.BlendRadius;
10713   Вызывает Volume->EncompassesPoint(ViewLocation, 0.0f, &DistanceToPoint)
10715   Если (DistanceToPoint >= 0)
10717     Если (DistanceToPoint > VolumeProperties.BlendRadius)
10720       Записывает в LocalWeight значение 0.0f
10722     Иначе
10725       Если (VolumeProperties.BlendRadius >= 1.0f)
10727         Обновляет LocalWeight операцией *= с 1.0f - DistanceToPoint / VolumeProperties.BlendRadius
10729         Если (!(LocalWeight >= 0 && LocalWeight <= 1.0f))
10732           Вызывает ensureMsgf(false, TEXT("Invalid LocalWeight after post process volume weight calculation (Local: %f, DtP: %f, Radius: %f, SettingsWeight: %f)"), LocalWeight, DistanceToPoint, VolumeProperties.BlendRadius, VolumeProperties.BlendWeight)
10733           Записывает в LocalWeight значение 0.0f
10738   Иначе
10740     Записывает в LocalWeight значение 0
10744 Если (LocalWeight > 0)
10750   Объявляет — const bool bAllowBlendables = !SceneView->IsRuntimeReflectionCapture();
10752   Вызывает SceneView->OverridePostProcessSettings(*VolumeProperties.Settings, LocalWeight, bAllowBlendables)
10755 Ветка препроцессора — #if DEBUG_POST_PROCESS_VOLUME_ENABLE
10756   Если (SceneView->Family && SceneView->Family->EngineShowFlags.VisualizePostProcessStack)
10758     Объявляет — FPostProcessSettingsDebugInfo& PPDebug = SceneView->FinalPostProcessDebugInfo.AddDefaulted_GetRef();
10759     Вызывает GatherPostProcessVolumeDebugInfo(Volume, LocalWeight, PPDebug)
```

<a id="sym-1361134"></a>

## UWorld::AddPostProcessingSettings

Source/Runtime/Engine/Private/World.cpp, строка 10764 · function

```
void UWorld::AddPostProcessingSettings(FVector ViewLocation,FSceneView * SceneView)
```

AST · строки 10764–10779

```
10766 Вызывает SCOPED_NAMED_EVENT(UWorld_AddPostProcessingSettings, FColor::Red)
10768 Вызывает OnBeginPostProcessSettings.Broadcast(ViewLocation, SceneView)
10770 Ветка препроцессора — #if DEBUG_POST_PROCESS_VOLUME_ENABLE
10771   Записывает в SceneView->PostProcessDebugPropertyName значение GPostProcessDebugProperty ? GPostProcessDebugProperty->GetFName() : NAME_None
10772   Вызывает SceneView->FinalPostProcessDebugInfo.Reset()
10775 Перебор — for (IInterface_PostProcessVolume& PPVolume : GetPostProcessVolumeIterator())
10777   Вызывает DoPostProcessVolume(&PPVolume, ViewLocation, SceneView)
```

<a id="sym-1361135"></a>

## UWorld::SetAudioDevice

Source/Runtime/Engine/Private/World.cpp, строка 10781 · function

```
void UWorld::SetAudioDevice(const FAudioDeviceHandle & InHandle)
```

AST · строки 10781–10830

```
10783 Вызывает check(IsInGameThread())
10785 Если (InHandle.GetDeviceID() == AudioDeviceHandle.GetDeviceID())
10787   Завершает вызов без значения
10790 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
10793   Если (InHandle.IsValid())
10795     Вызывает check(InHandle.GetWorld() == this)
10796     Вызывает DeviceManager->RegisterWorld(this, InHandle.GetDeviceID())
10799   Объявляет — const Audio::FDeviceId OldDeviceId = AudioDeviceHandle.GetDeviceID();
10800   Объявляет — const bool bUnregister = AudioDeviceHandle.IsValid();
10802   Записывает в AudioDeviceHandle значение InHandle
10804   Если (bUnregister)
10806     Вызывает DeviceManager->UnregisterWorld(this, OldDeviceId)
10809 Иначе
10811   Вызывает AudioDeviceHandle.Reset()
10814 Если (AudioDeviceHandle.IsValid() && !AudioDeviceDestroyedHandle.IsValid())
10816   Записывает в AudioDeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddLambda([this](const Audio::FDeviceId InDeviceId) { if (InDeviceId == AudioDeviceHandle.GetDeviceID()) { FAudioDeviceHandle EmptyHandle; SetAudioDevice(EmptyHandle); } })
10825 Иначе
10825   Если (!AudioDeviceHandle.IsValid() && AudioDeviceDestroyedHandle.IsValid())
10827     Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(AudioDeviceDestroyedHandle)
10828     Вызывает AudioDeviceDestroyedHandle.Reset()
```

<a id="sym-1361136"></a>

## UWorld::SetAudioDevice::__anonfd40e3802602

Source/Runtime/Engine/Private/World.cpp, строка 10817 · function

```
UWorld::SetAudioDevice::__anonfd40e3802602(const Audio::FDeviceId InDeviceId)
```

Лямбда AST · строки 10817–10823

```
10816 Захват лямбды — [this]
10818 Если (InDeviceId == AudioDeviceHandle.GetDeviceID())
10820   Объявляет — FAudioDeviceHandle EmptyHandle;
10821   Вызывает SetAudioDevice(EmptyHandle)
```

<a id="sym-1361137"></a>

## UWorld::GetAudioDevice

Source/Runtime/Engine/Private/World.cpp, строка 10832 · function

```
FAudioDeviceHandle UWorld::GetAudioDevice() const
```

AST · строки 10832–10846

```
10834 Если (AudioDeviceHandle)
10836   Возвращает AudioDeviceHandle
10838 Иначе
10838   Если (GEngine)
10840     Возвращает GEngine->GetMainAudioDevice()
10842   Иначе
10844     Возвращает FAudioDeviceHandle()
```

<a id="sym-1361138"></a>

## UWorld::GetAudioDeviceRaw

Source/Runtime/Engine/Private/World.cpp, строка 10848 · function

```
FAudioDevice * UWorld::GetAudioDeviceRaw() const
```

AST · строки 10848–10862

```
10850 Если (AudioDeviceHandle)
10852   Возвращает AudioDeviceHandle.GetAudioDevice()
10854 Иначе
10854   Если (GEngine)
10856     Возвращает GEngine->GetMainAudioDeviceRaw()
10858   Иначе
10860     Возвращает nullptr
```

<a id="sym-1361139"></a>

## UWorld::OnTickDispatch

Source/Runtime/Engine/Private/World.cpp, строка 10864 · function

```
TMulticastDelegateRegistration<void (float)> & UWorld::OnTickDispatch()
```

Границы Ctags · строки 10864–10867

```
10866 Возвращает TickDispatchEvent
```

<a id="sym-1361140"></a>

## UWorld::OnPostTickDispatch

Source/Runtime/Engine/Private/World.cpp, строка 10869 · function

```
TMulticastDelegateRegistration<void ()> & UWorld::OnPostTickDispatch()
```

Границы Ctags · строки 10869–10872

```
10871 Возвращает PostTickDispatchEvent
```

<a id="sym-1361141"></a>

## UWorld::OnPreTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10874 · function

```
TMulticastDelegateRegistration<void (float)> & UWorld::OnPreTickFlush()
```

Границы Ctags · строки 10874–10877

```
10876 Возвращает PreTickFlushEvent
```

<a id="sym-1361142"></a>

## UWorld::OnTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10879 · function

```
TMulticastDelegateRegistration<void (float)> & UWorld::OnTickFlush()
```

Границы Ctags · строки 10879–10882

```
10881 Возвращает TickFlushEvent
```

<a id="sym-1361143"></a>

## UWorld::OnPostTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10884 · function

```
TMulticastDelegateRegistration<void ()> & UWorld::OnPostTickFlush()
```

Границы Ctags · строки 10884–10887

```
10886 Возвращает PostTickFlushEvent
```

<a id="sym-1361144"></a>

## UWorld::BroadcastTickDispatch

Source/Runtime/Engine/Private/World.cpp, строка 10889 · function

```
void UWorld::BroadcastTickDispatch(float DeltaTime)
```

Передаёт управление TickDispatchEvent.Broadcast с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 10889–10892

```
10891 Вызывает TickDispatchEvent.Broadcast(DeltaTime)
```

<a id="sym-1361145"></a>

## UWorld::BroadcastPostTickDispatch

Source/Runtime/Engine/Private/World.cpp, строка 10894 · function

```
void UWorld::BroadcastPostTickDispatch()
```

Передаёт управление PostTickDispatchEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10894–10897

```
10896 Вызывает PostTickDispatchEvent.Broadcast()
```

<a id="sym-1361146"></a>

## UWorld::BroadcastPreTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10899 · function

```
void UWorld::BroadcastPreTickFlush(float DeltaTime)
```

Передаёт управление PreTickFlushEvent.Broadcast с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 10899–10902

```
10901 Вызывает PreTickFlushEvent.Broadcast(DeltaTime)
```

<a id="sym-1361147"></a>

## UWorld::BroadcastTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10904 · function

```
void UWorld::BroadcastTickFlush(float DeltaTime)
```

Передаёт управление TickFlushEvent.Broadcast с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 10904–10907

```
10906 Вызывает TickFlushEvent.Broadcast(DeltaTime)
```

<a id="sym-1361148"></a>

## UWorld::BroadcastPostTickFlush

Source/Runtime/Engine/Private/World.cpp, строка 10909 · function

```
void UWorld::BroadcastPostTickFlush(float DeltaTime)
```

Передаёт управление PostTickFlushEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10909–10912

```
10911 Вызывает PostTickFlushEvent.Broadcast()
```

<a id="sym-1361149"></a>

## DumpVisibleActors

Source/Runtime/Engine/Private/World.cpp, строка 10917 · function

```
void DumpVisibleActors(UWorld * InWorld)
```

AST · строки 10917–10929

```
10919 Вызывает UE_LOGF(LogWorld, Log, "------ START DUMP VISIBLE ACTORS ------")
10920 Цикл — for (FActorIterator ActorIterator(InWorld); ActorIterator; ++ActorIterator)
10922   Объявляет — AActor* Actor = *ActorIterator;
10923   Если (Actor && Actor->WasRecentlyRendered(0.05f))
10925     Вызывает UE_LOGF(LogWorld, Log, "Visible Actor : %ls", *Actor->GetFullName())
10928 Вызывает UE_LOGF(LogWorld, Log, "------ END DUMP VISIBLE ACTORS ------")
```

<a id="sym-1361150"></a>

## DumpLevelCollections

Source/Runtime/Engine/Private/World.cpp, строка 10937 · function

```
void DumpLevelCollections(UWorld * InWorld)
```

AST · строки 10937–10957

```
10939 Если (!InWorld)
10941   Завершает вызов без значения
10944 Вызывает UE_LOGF(LogWorld, Log, "--- Dumping LevelCollections ---")
10946 Перебор — for(const FLevelCollection& LC : InWorld->GetLevelCollections())
10948   Вызывает UE_LOGF(LogWorld, Log, "%d: %d levels.", static_cast<int32>(LC.GetType()), LC.GetLevels().Num())
10949   Вызывает UE_LOGF(LogWorld, Log, "  PersistentLevel: %ls", *GetFullNameSafe(LC.GetPersistentLevel()))
10950   Вызывает UE_LOGF(LogWorld, Log, "  GameState: %ls", *GetFullNameSafe(LC.GetGameState()))
10951   Вызывает UE_LOGF(LogWorld, Log, "  Levels:")
10952   Перебор — for (const ULevel* Level : LC.GetLevels())
10954     Вызывает UE_LOGF(LogWorld, Log, "    %ls", *GetFullNameSafe(Level))
```

<a id="sym-1361151"></a>

## FAsyncPreRegisterDDCRequest::~FAsyncPreRegisterDDCRequest

Source/Runtime/Engine/Private/World.cpp, строка 10966 · function

```
FAsyncPreRegisterDDCRequest::~FAsyncPreRegisterDDCRequest()
```

AST · строки 10966–10975

```
10969 Если (Handle != 0)
10971   Вызывает WaitAsynchronousCompletion()
10972   Объявляет — TArray<uint8> Junk;
10973   Вызывает GetAsynchronousResults(Junk)
```

<a id="sym-1361152"></a>

## FAsyncPreRegisterDDCRequest::PollAsynchronousCompletion

Source/Runtime/Engine/Private/World.cpp, строка 10977 · function

```
bool FAsyncPreRegisterDDCRequest::PollAsynchronousCompletion()
```

AST · строки 10977–10984

```
10979 Если (Handle != 0)
10981   Возвращает GetDerivedDataCacheRef().PollAsynchronousCompletion(Handle)
10983 Возвращает true
```

<a id="sym-1361153"></a>

## FAsyncPreRegisterDDCRequest::WaitAsynchronousCompletion

Source/Runtime/Engine/Private/World.cpp, строка 10986 · function

```
void FAsyncPreRegisterDDCRequest::WaitAsynchronousCompletion()
```

AST · строки 10986–10992

```
10988 Если (Handle != 0)
10990   Вызывает GetDerivedDataCacheRef().WaitAsynchronousCompletion(Handle)
```

<a id="sym-1361154"></a>

## FAsyncPreRegisterDDCRequest::GetAsynchronousResults

Source/Runtime/Engine/Private/World.cpp, строка 10994 · function

```
bool FAsyncPreRegisterDDCRequest::GetAsynchronousResults(TArray<uint8> & OutData)
```

AST · строки 10994–11002

```
10996 Вызывает check(Handle != 0)
10997 Объявляет — bool bResult = GetDerivedDataCacheRef().GetAsynchronousResults(Handle, OutData);
10999 Записывает в Handle значение 0
11000 Записывает в DDCKey значение TEXT("")
11001 Возвращает bResult
```

<a id="sym-1361155"></a>

## ToString

Source/Runtime/Engine/Private/World.cpp, строка 11005 · function

```
FString ToString(ENetMode NetMode)
```

AST · строки 11005–11015

```
11007 Выбор ветви — switch (NetMode)
11009   Ветка NM_Standalone
11009     Возвращает TEXT("Standalone")
11010   Ветка NM_DedicatedServer
11010     Возвращает TEXT("Dedicated Server")
11011   Ветка NM_ListenServer
11011     Возвращает TEXT("Listen Server")
11012   Ветка NM_Client
11012     Возвращает TEXT("Client")
11013   Ветка default
11013     Возвращает TEXT("Invalid")
```

<a id="sym-1361156"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldComposition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1361157"></a>

## UWorldComposition::UWorldComposition

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 32 · function

```
UWorldComposition::UWorldComposition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–43

```
33 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bTemporallyDisableOriginTracking(false) , bTemporarilyDisableOriginTracking(false) #endif , TilesStreamingTimeThreshold(1.0) , bLoadAllTilesDuringCinematic(false) , bRebaseOriginIn3DSpace(false) , RebaseOriginDistance(UE_OLD_HALF_WORLD_MAX1*0.5f)
42 Пустое тело функции.
```

<a id="sym-1361158"></a>

## UWorldComposition::Serialize

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 45 · function

```
void UWorldComposition::Serialize(FArchive & Ar)
```

AST · строки 45–59

```
47 Вызывает Super::Serialize(Ar)
51 Объявляет — const bool bIsPIE = Ar.GetPortFlags() & PPF_DuplicateForPIE;
52 Объявляет — const bool bIsCooked = Ar.IsCooking() || (Ar.IsLoading() && FPlatformProperties::RequiresCookedData());
53 Если (bIsPIE || bIsCooked)
55   Операция — Ar << WorldRoot
56   Операция — Ar << Tiles
57   Операция — Ar << TilesStreaming
```

<a id="sym-1361159"></a>

## UWorldComposition::PostDuplicate

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 61 · function

```
void UWorldComposition::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 61–74

```
63 Вызывает Super::PostDuplicate(bDuplicateForPIE)
65 Ветка препроцессора — #if WITH_EDITOR
67   Записывает в bRescanned значение true
70 Если (bDuplicateForPIE)
72   Вызывает FixupForPIE(GetOutermost()->GetPIEInstanceID())
```

<a id="sym-1361160"></a>

## UWorldComposition::PostLoad

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 76 · function

```
void UWorldComposition::PostLoad()
```

AST · строки 76–95

```
78 Вызывает Super::PostLoad()
80 Если (FPlatformProperties::RequiresCookedData())
83   Вызывает PopulateStreamingLevels()
85   Вызывает CaclulateTilesAbsolutePositions()
88 Объявляет — UWorld* World = GetWorld();
90 Если (World->IsGameWorld())
93   Вызывает World->SetStreamingLevels(TilesStreaming)
```

<a id="sym-1361161"></a>

## UWorldComposition::FixupForPIE

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 97 · function

```
void UWorldComposition::FixupForPIE(int32 PIEInstanceID)
```

AST · строки 97–113

```
99 Цикл — for (int32 TileIdx = 0; TileIdx < Tiles.Num(); ++TileIdx)
101   Объявляет — FWorldCompositionTile& Tile = Tiles[TileIdx];
103   Объявляет — FString PIEPackageName = UWorld::ConvertToPIEPackageName(Tile.PackageName.ToString(), PIEInstanceID);
104   Записывает в Tile.PackageName значение FName(*PIEPackageName)
105   Вызывает FSoftObjectPath::AddPIEPackageName(Tile.PackageName)
106   Перебор — for (FName& LODPackageName : Tile.LODPackageNames)
108     Объявляет — FString PIELODPackageName = UWorld::ConvertToPIEPackageName(LODPackageName.ToString(), PIEInstanceID);
109     Записывает в LODPackageName значение FName(*PIELODPackageName)
110     Вызывает FSoftObjectPath::AddPIEPackageName(LODPackageName)
```

<a id="sym-1361162"></a>

## UWorldComposition::GetWorldRoot

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 115 · function

```
FString UWorldComposition::GetWorldRoot() const
```

AST · строки 115–118

```
117 Возвращает WorldRoot
```

<a id="sym-1361163"></a>

## UWorldComposition::GetWorld

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 120 · function

```
UWorld * UWorldComposition::GetWorld() const
```

AST · строки 120–123

```
122 Возвращает Cast<UWorld>(GetOuter())
```

<a id="sym-1361164"></a>

## FWorldTilesGatherer::Visit

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 149 · function

```
bool FWorldTilesGatherer::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST с фрагментами · строки 149–168

```
152 Если (!bIsDirectory)
154   Объявляет — FString FullPath = FilenameOrDirectory;
156   Если (FPaths::GetExtension(FullPath, true) == FPackageName::GetMapPackageExtension() #if WITH_EDITOR // Make sure we don't gather partitioned levels in World Composition && !ULevel::GetIsLevelPartitionedFromPackage(FName(FPackageName::FilenameToLongPackageName(FullPath))) #endif )
163     Вызывает MapFilesToConsider.Emplace(MoveTemp(FullPath))
167 Возвращает true
```

<a id="sym-1361165"></a>

## FWorldTilesGatherer::BuildTileCollection

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 170 · function

```
void FWorldTilesGatherer::BuildTileCollection(const FString & WorldRootFilename)
```

AST · строки 170–204

```
172 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectoryRecursively(*WorldRootFilename, *this)
174 Объявляет — IAssetRegistry& AssetRegistry = UAssetManager::Get().GetAssetRegistry();
175 Вызывает AssetRegistry.ScanFilesSynchronous(MapFilesToConsider)
177 Перебор — for (const FString& FullPath : MapFilesToConsider)
179   Объявляет — FString TilePackageName = FPackageName::FilenameToLongPackageName(FullPath);
180   Объявляет — const FSoftObjectPath TilePackagePath(FTopLevelAssetPath(FName(*TilePackageName), FName(*FPackageName::GetLongPackageAssetName(TilePackageName))));
182   Объявляет — const FAssetData MapAssetData = AssetRegistry.GetAssetByObjectPath(TilePackagePath);
184   Если (MapAssetData.IsValid() && !MapAssetData.IsRedirector())
186     Объявляет — FPackageNameAndLODIndex PackageNameLOD = BreakToNameAndLODIndex(TilePackageName);
188     Если (PackageNameLOD.LODIndex != INDEX_NONE)
190       Если (PackageNameLOD.LODIndex == 0)
193         Вызывает TilesCollection.Emplace(MoveTemp(TilePackageName))
195       Иначе
198         Объявляет — FString TileShortName = FPackageName::GetShortName(PackageNameLOD.PackageName);
199         Вызывает TilesLODCollection.Add(MoveTemp(TileShortName), MoveTemp(PackageNameLOD))
```

<a id="sym-1361166"></a>

## FWorldTilesGatherer::BreakToNameAndLODIndex

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 206 · function

```
FPackageNameAndLODIndex FWorldTilesGatherer::BreakToNameAndLODIndex(const FString & PackageName) const
```

AST · строки 206–234

```
209 Объявляет — FPackageNameAndLODIndex Result = {PackageName, 0};
211 Объявляет — int32 SuffixPos = PackageName.Find(WORLDTILE_LOD_PACKAGE_SUFFIX, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
212 Если (SuffixPos != INDEX_NONE)
215   Объявляет — FString PackageNameWithoutSuffix = PackageName.LeftChop(PackageName.Len() - SuffixPos);
217   Объявляет — FString LODIndexStr = PackageName.RightChop(SuffixPos + FString(WORLDTILE_LOD_PACKAGE_SUFFIX).Len());
219   Объявляет — int32 LODIndex = FCString::Atoi(*LODIndexStr);
221   Если (LODIndex > 0 && LODIndex <= WORLDTILE_LOD_MAX_INDEX)
223     Записывает в Result.PackageName значение PackageNameWithoutSuffix
224     Записывает в Result.LODIndex значение LODIndex
226   Иначе
229     Записывает в Result.LODIndex значение INDEX_NONE
233 Возвращает Result
```

<a id="sym-1361167"></a>

## UWorldComposition::Rescan

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 237 · function

```
void UWorldComposition::Rescan(bool bForce)
```

AST · строки 237–334

```
239 Вызывает checkfSlow(!FPlatformProperties::RequiresCookedData(), TEXT("Rescan should not be called in a cooked game with serialized tile info."))
241 Ветка препроцессора — #if WITH_EDITOR
242   Если (bRescanned && !bForce)
244     Завершает вызов без значения
249 Объявляет — FTilesList SavedTileList = Tiles;
251 Вызывает Reset()
253 Объявляет — UWorld* OwningWorld = GetWorld();
255 Объявляет — FString RootPackageName = GetOutermost()->GetName();
256 Записывает в RootPackageName значение UWorld::StripPIEPrefixFromPackageName(RootPackageName, OwningWorld->StreamingLevelsPrefix)
257 Если (!FPackageName::DoesPackageExist(RootPackageName))
259   Завершает вызов без значения
262 Записывает в WorldRoot значение FPaths::GetPath(RootPackageName) + TEXT("/")
265 Объявляет — FWorldTilesGatherer Gatherer;
266 Объявляет — FString WorldRootFilename = FPackageName::LongPackageNameToFilename(WorldRoot);
267 Вызывает Gatherer.BuildTileCollection(WorldRootFilename)
270 Объявляет — FString PersistentLevelPackageName = UWorld::StripPIEPrefixFromPackageName(OwningWorld->GetOutermost()->GetName(), OwningWorld->StreamingLevelsPrefix);
273 Перебор — for (const FString& TilePackageName : Gatherer.TilesCollection)
276   Если (TilePackageName == PersistentLevelPackageName)
278     Переходит к следующей итерации — continue;
281   Объявляет — FWorldTileInfo Info;
282   Объявляет — FString TileFilename = FPackageName::LongPackageNameToFilename(TilePackageName, FPackageName::GetMapPackageExtension());
283   Если (!FWorldTileInfo::Read(TileFilename, Info))
285     Переходит к следующей итерации — continue;
288   Объявляет — FWorldCompositionTile Tile;
289   Записывает в Tile.PackageName значение FName(*TilePackageName)
290   Записывает в Tile.Info значение Info
293   Объявляет — FString TileShortName = FPackageName::GetShortName(TilePackageName);
294   Объявляет — TArray<FPackageNameAndLODIndex> TileLODList;
295   Вызывает Gatherer.TilesLODCollection.MultiFind(TileShortName, TileLODList)
296   Если (TileLODList.Num())
298     Вызывает Tile.LODPackageNames.SetNum(WORLDTILE_LOD_MAX_INDEX)
299     Объявляет — FString TilePath = FPackageName::GetLongPackagePath(TilePackageName) + TEXT("/");
300     Перебор — for (const FPackageNameAndLODIndex& TileLOD : TileLODList)
304       Если (TileLOD.PackageName.StartsWith(TilePath))
306         Записывает в Tile.LODPackageNames[TileLOD.LODIndex-1] значение FName(*FString::Printf(TEXT("%s_LOD%d"), *TileLOD.PackageName, TileLOD.LODIndex))
311     Объявляет — int32 NullEntryIdx;
312     Если (Tile.LODPackageNames.Find(FName(), NullEntryIdx))
314       Вызывает Tile.LODPackageNames.SetNum(NullEntryIdx)
318   Вызывает Tiles.Add(Tile)
321 Ветка препроцессора — #if WITH_EDITOR
322   Вызывает RestoreDirtyTilesInfo(SavedTileList)
326 Вызывает PopulateStreamingLevels()
329 Вызывает CaclulateTilesAbsolutePositions()
331 Ветка препроцессора — #if WITH_EDITOR
332   Записывает в bRescanned значение true
```

<a id="sym-1361168"></a>

## UWorldComposition::ReinitializeForPIE

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 336 · function

```
void UWorldComposition::ReinitializeForPIE()
```

AST · строки 336–340

```
338 Вызывает FixupForPIE(GetOutermost()->GetPIEInstanceID())
339 Вызывает GetWorld()->SetStreamingLevels(TilesStreaming)
```

<a id="sym-1361169"></a>

## UWorldComposition::DoesTileExists

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 342 · function

```
bool UWorldComposition::DoesTileExists(const FName & InTilePackageName) const
```

AST · строки 342–352

```
344 Перебор — for (const FWorldCompositionTile& Tile : Tiles)
346   Если (Tile.PackageName == InTilePackageName)
348     Возвращает true
351 Возвращает false
```

<a id="sym-1361170"></a>

## UWorldComposition::CreateStreamingLevel

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 354 · function

```
ULevelStreaming * UWorldComposition::CreateStreamingLevel(const FWorldCompositionTile & InTile) const
```

AST · строки 354–367

```
356 Объявляет — UWorld* OwningWorld = GetWorld();
357 Объявляет — ULevelStreamingDynamic* StreamingLevel = NewObject<ULevelStreamingDynamic>(OwningWorld, NAME_None, RF_Transient);
360 Вызывает StreamingLevel->SetWorldAssetByPackageName(InTile.PackageName)
361 Записывает в StreamingLevel->PackageNameToLoad значение InTile.PackageName
364 Записывает в StreamingLevel->LODPackageNames значение InTile.LODPackageNames
366 Возвращает StreamingLevel
```

<a id="sym-1361171"></a>

## UWorldComposition::CaclulateTilesAbsolutePositions

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 369 · function

```
void UWorldComposition::CaclulateTilesAbsolutePositions()
```

AST · строки 369–398

```
371 Перебор — for (FWorldCompositionTile& Tile : Tiles)
373   Объявляет — TSet<FName> VisitedParents;
375   Записывает в Tile.Info.AbsolutePosition значение FIntVector::ZeroValue
376   Объявляет — FWorldCompositionTile* ParentTile = &Tile;
378   Тело цикла — do
381     Обновляет Tile.Info.AbsolutePosition операцией += с ParentTile->Info.Position
382     Вызывает VisitedParents.Add(ParentTile->PackageName)
384     Объявляет — FName NextParentTileName = FName(*ParentTile->Info.ParentTilePackageName);
386     Объявляет — FWorldCompositionTile* NextParentTile = FindTileByName(NextParentTileName);
387     Если (NextParentTile && VisitedParents.Find(NextParentTileName) != nullptr)
389       Вызывает UE_LOGF(LogWorldComposition, Warning, "World composition tile (%ls) has a cycled parent (%ls)", *Tile.PackageName.ToString(), *NextParentTileName.ToString())
390       Записывает в NextParentTile значение nullptr
391       Записывает в ParentTile->Info.ParentTilePackageName значение FName(NAME_None).ToString()
394     Записывает в ParentTile значение NextParentTile
378   Условие продолжения — (ParentTile)
```

<a id="sym-1361172"></a>

## UWorldComposition::Reset

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 400 · function

```
void UWorldComposition::Reset()
```

AST · строки 400–405

```
402 Вызывает WorldRoot.Empty()
403 Вызывает Tiles.Empty()
404 Вызывает TilesStreaming.Empty()
```

<a id="sym-1361173"></a>

## UWorldComposition::FindTileIndexByName

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 407 · function

```
int32 UWorldComposition::FindTileIndexByName(const FName & InPackageName) const
```

AST · строки 407–429

```
409 Цикл — for (int32 TileIdx = 0; TileIdx < Tiles.Num(); ++TileIdx)
411   Объявляет — const FWorldCompositionTile& Tile = Tiles[TileIdx];
413   Если (Tile.PackageName == InPackageName)
415     Возвращает TileIdx
419   Перебор — for (const FName& LODPackageName : Tile.LODPackageNames)
421     Если (LODPackageName == InPackageName)
423       Возвращает TileIdx
428 Возвращает INDEX_NONE
```

<a id="sym-1361174"></a>

## UWorldComposition::FindTileByName

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 431 · function

```
FWorldCompositionTile * UWorldComposition::FindTileByName(const FName & InPackageName) const
```

AST · строки 431–442

```
433 Объявляет — int32 TileIdx = FindTileIndexByName(InPackageName);
434 Если (TileIdx != INDEX_NONE)
436   Возвращает const_cast<FWorldCompositionTile*>(&Tiles[TileIdx])
438 Иначе
440   Возвращает nullptr
```

<a id="sym-1361175"></a>

## UWorldComposition::GetTilesList

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 444 · function

```
UWorldComposition::FTilesList & UWorldComposition::GetTilesList()
```

Границы Ctags · строки 444–447

```
446 Возвращает Tiles
```

<a id="sym-1361176"></a>

## UWorldComposition::GetTileInfo

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 451 · function

```
FWorldTileInfo UWorldComposition::GetTileInfo(const FName & InPackageName) const
```

AST · строки 451–460

```
453 Объявляет — FWorldCompositionTile* Tile = FindTileByName(InPackageName);
454 Если (Tile)
456   Возвращает Tile->Info
459 Возвращает FWorldTileInfo()
```

<a id="sym-1361177"></a>

## UWorldComposition::OnTileInfoUpdated

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 462 · function

```
void UWorldComposition::OnTileInfoUpdated(const FName & InPackageName,const FWorldTileInfo & InInfo)
```

AST · строки 462–505

```
464 Объявляет — FWorldCompositionTile* Tile = FindTileByName(InPackageName);
465 Объявляет — bool PackageDirty = false;
467 Если (Tile)
469   Записывает в PackageDirty значение !(Tile->Info == InInfo)
470   Записывает в Tile->Info значение InInfo
472 Иначе
474   Записывает в PackageDirty значение true
475   Объявляет — UWorld* OwningWorld = GetWorld();
477   Объявляет — FWorldCompositionTile NewTile;
478   Записывает в NewTile.PackageName значение InPackageName
479   Записывает в NewTile.Info значение InInfo
481   Вызывает Tiles.Add(NewTile)
482   Вызывает TilesStreaming.Add(CreateStreamingLevel(NewTile))
483   Записывает в Tile значение &Tiles.Last()
487 Объявляет — UPackage* LevelPackage = Cast<UPackage>(StaticFindObjectFast(UPackage::StaticClass(), NULL, Tile->PackageName));
488 Если (LevelPackage)
490   Если (!LevelPackage->GetWorldTileInfo())
492     Вызывает LevelPackage->SetWorldTileInfo(MakeUnique<FWorldTileInfo>(Tile->Info))
493     Записывает в PackageDirty значение true
495   Иначе
497     Записывает в *(LevelPackage->GetWorldTileInfo()) значение Tile->Info
500   Если (PackageDirty)
502     Вызывает LevelPackage->MarkPackageDirty()
```

<a id="sym-1361178"></a>

## UWorldComposition::RestoreDirtyTilesInfo

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 507 · function

```
void UWorldComposition::RestoreDirtyTilesInfo(const FTilesList & TilesPrevState)
```

AST · строки 507–530

```
509 Если (!TilesPrevState.Num())
511   Завершает вызов без значения
514 Перебор — for (FWorldCompositionTile& Tile : Tiles)
516   Объявляет — UPackage* LevelPackage = Cast<UPackage>(StaticFindObjectFast(UPackage::StaticClass(), NULL, Tile.PackageName));
517   Если (LevelPackage && LevelPackage->IsDirty())
519     Объявляет — const FWorldCompositionTile* FoundTile = TilesPrevState.FindByPredicate([=](const FWorldCompositionTile& TilePrev) { return TilePrev.PackageName == Tile.PackageName; });
524     Если (FoundTile)
526       Записывает в Tile.Info значение FoundTile->Info
```

<a id="sym-1361179"></a>

## UWorldComposition::RestoreDirtyTilesInfo::__anoncebee1940102

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 520 · function

```
UWorldComposition::RestoreDirtyTilesInfo::__anoncebee1940102(const FWorldCompositionTile& TilePrev)
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [=]
521 Возвращает TilePrev.PackageName == Tile.PackageName
```

<a id="sym-1361180"></a>

## UWorldComposition::CollectTilesToCook

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 532 · function

```
void UWorldComposition::CollectTilesToCook(TArray<FString> & PackageNames)
```

AST · строки 532–546

```
535 Вызывает Rescan()
537 Перебор — for (const FWorldCompositionTile& Tile : Tiles)
539   Вызывает PackageNames.AddUnique(Tile.PackageName.ToString())
541   Перебор — for (const FName& TileLODName : Tile.LODPackageNames)
543     Вызывает PackageNames.AddUnique(TileLODName.ToString())
```

<a id="sym-1361181"></a>

## UWorldComposition::PopulateStreamingLevels

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 550 · function

```
void UWorldComposition::PopulateStreamingLevels()
```

AST · строки 550–558

```
552 Вызывает TilesStreaming.Empty(Tiles.Num())
554 Перебор — for (const FWorldCompositionTile& Tile : Tiles)
556   Вызывает TilesStreaming.Add(CreateStreamingLevel(Tile))
```

<a id="sym-1361182"></a>

## UWorldComposition::GetDistanceVisibleLevels

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 560 · function

```
void UWorldComposition::GetDistanceVisibleLevels(const FVector & InLocation,TArray<FDistanceVisibleLevel> & OutVisibleLevels,TArray<FDistanceVisibleLevel> & OutHiddenLevels) const
```

Передаёт управление GetDistanceVisibleLevels с аргументами &InLocation, 1, OutVisibleLevels, OutHiddenLevels. Сам вызов записан как отдельная инструкция.

AST · строки 560–566

```
565 Вызывает GetDistanceVisibleLevels(&InLocation, 1, OutVisibleLevels, OutHiddenLevels)
```

<a id="sym-1361183"></a>

## UWorldComposition::GetDistanceVisibleLevels

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 568 · function

```
void UWorldComposition::GetDistanceVisibleLevels(const FVector * InLocations,int32 NumLocations,TArray<FDistanceVisibleLevel> & OutVisibleLevels,TArray<FDistanceVisibleLevel> & OutHiddenLevels) const
```

AST · строки 568–653

```
574 Объявляет — const UWorld* OwningWorld = GetWorld();
576 Объявляет — FIntPoint WorldOriginLocationXY = FIntPoint(OwningWorld->OriginLocation.X, OwningWorld->OriginLocation.Y);
578 Цикл — for (int32 TileIdx = 0; TileIdx < Tiles.Num(); TileIdx++)
580   Объявляет — const FWorldCompositionTile& Tile = Tiles[TileIdx];
583   Если (!IsDistanceDependentLevel(TileIdx))
585     Переходит к следующей итерации — continue;
588   Объявляет — FDistanceVisibleLevel VisibleLevel = { TileIdx, TilesStreaming[TileIdx], INDEX_NONE };
595   Объявляет — bool bIsVisible = false;
597   Если (OwningWorld->IsNetMode(NM_DedicatedServer))
600     Записывает в bIsVisible значение true
602   Иначе
602     Если (IsRunningCommandlet())
605       Записывает в bIsVisible значение true
607     Иначе
612       Объявляет — FIntPoint LevelPositionXY = FIntPoint(Tile.Info.AbsolutePosition.X, Tile.Info.AbsolutePosition.Y);
613       Объявляет — FIntPoint LevelOffsetXY = LevelPositionXY - WorldOriginLocationXY;
614       Объявляет — FBox LevelBounds = Tile.Info.Bounds.ShiftBy(FVector(LevelOffsetXY));
616       Записывает в LevelBounds.Min.Z значение -WORLD_MAX
617       Записывает в LevelBounds.Max.Z значение +WORLD_MAX
619       Объявляет — int32 NumAvailableLOD = FMath::Min(Tile.Info.LODList.Num(), Tile.LODPackageNames.Num());
622       Цикл — for (int32 LODIdx = INDEX_NONE; LODIdx < NumAvailableLOD; ++LODIdx)
624         Если (bIsVisible && LODIdx > VisibleLevel.LODIndex)
627           Выходит из ближайшего цикла или switch — break;
630         Объявляет — int32 TileStreamingDistance = Tile.Info.GetStreamingDistance(LODIdx);
631         Цикл — for (int32 LocationIdx = 0; LocationIdx < NumLocations; ++LocationIdx)
633           Объявляет — FSphere QuerySphere(InLocations[LocationIdx], TileStreamingDistance);
634           Если (FMath::SphereAABBIntersection(QuerySphere, LevelBounds))
636             Записывает в VisibleLevel.LODIndex значение LODIdx
637             Записывает в bIsVisible значение true
638             Выходит из ближайшего цикла или switch — break;
644   Если (bIsVisible)
646     Вызывает OutVisibleLevels.Add(VisibleLevel)
648   Иначе
650     Вызывает OutHiddenLevels.Add(VisibleLevel)
```

<a id="sym-1361184"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 655 · function

```
void UWorldComposition::UpdateStreamingState(const FVector & InLocation)
```

Передаёт управление UpdateStreamingState с аргументами &InLocation, 1. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает UpdateStreamingState(&InLocation, 1)
```

<a id="sym-1361185"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 660 · function

```
void UWorldComposition::UpdateStreamingState(const FVector * InLocations,int32 Num)
```

AST · строки 660–683

```
662 Объявляет — UWorld* OwningWorld = GetWorld();
665 Объявляет — TArray<FDistanceVisibleLevel> DistanceVisibleLevels;
666 Объявляет — TArray<FDistanceVisibleLevel> DistanceHiddenLevels;
667 Вызывает GetDistanceVisibleLevels(InLocations, Num, DistanceVisibleLevels, DistanceHiddenLevels)
670 Объявляет — bool bShouldBlock = (OwningWorld->GetNetMode() == NM_DedicatedServer);
673 Перебор — for (const FDistanceVisibleLevel& Level : DistanceHiddenLevels)
675   Вызывает CommitTileStreamingState(OwningWorld, Level.TileIdx, false, false, bShouldBlock, Level.LODIndex)
679 Перебор — for (const FDistanceVisibleLevel& Level : DistanceVisibleLevels)
681   Вызывает CommitTileStreamingState(OwningWorld, Level.TileIdx, true, true, bShouldBlock, Level.LODIndex)
```

<a id="sym-1361186"></a>

## UWorldComposition::UpdateStreamingStateCinematic

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 685 · function

```
void UWorldComposition::UpdateStreamingStateCinematic(const FVector * InLocations,int32 Num)
```

AST · строки 685–716

```
687 Если (!bLoadAllTilesDuringCinematic)
689   Вызывает UpdateStreamingState(InLocations, Num)
690   Завершает вызов без значения
694 Объявляет — bool bShouldBlock = true;
695 Объявляет — bool bStreamingStateChanged = false;
698 Цикл — for (int32 TileIdx = 0; TileIdx < Tiles.Num(); TileIdx++)
700   Объявляет — FWorldCompositionTile& Tile = Tiles[TileIdx];
702   Если (!IsDistanceDependentLevel(TileIdx))
704     Переходит к следующей итерации — continue;
707   Записывает в Tile.StreamingLevelStateChangeTime значение 0.0
709   Обновляет bStreamingStateChanged операцией |= с CommitTileStreamingState(GetWorld(), TileIdx, true, true, bShouldBlock, INDEX_NONE)
712 Если (bStreamingStateChanged)
714   Вызывает GetWorld()->FlushLevelStreaming(EFlushLevelStreamingType::Full)
```

<a id="sym-1361187"></a>

## UWorldComposition::UpdateStreamingState

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 718 · function

```
void UWorldComposition::UpdateStreamingState()
```

AST · строки 718–773

```
720 Объявляет — UWorld* PlayWorld = GetWorld();
721 Вызывает check(PlayWorld)
724 Если (IsRunningCommandlet() || PlayWorld->GetNetMode() == NM_DedicatedServer)
726   Вызывает UpdateStreamingState(FVector::ZeroVector)
727   Завершает вызов без значения
730 Объявляет — int32 NumPlayers = GEngine->GetNumGamePlayers(PlayWorld);
731 Если (NumPlayers == 0)
733   Завершает вызов без значения
737 Объявляет — bool bCinematic = false;
738 Объявляет — FVector CentroidLocation = FVector::ZeroVector;
739 Объявляет — TArray<FVector, TInlineAllocator<16>> Locations;
741 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < NumPlayers; ++PlayerIndex)
743   Объявляет — ULocalPlayer* Player = GEngine->GetGamePlayer(PlayWorld, PlayerIndex);
744   Если (Player && Player->PlayerController)
746     Объявляет — FVector ViewLocation;
747     Объявляет — FRotator ViewRotation;
748     Вызывает Player->PlayerController->GetPlayerViewPoint(ViewLocation, ViewRotation)
749     Вызывает Locations.Add(ViewLocation)
750     Обновляет CentroidLocation операцией += с ViewLocation
751     Обновляет bCinematic операцией |= с Player->PlayerController->bCinematicMode
756 Если (Locations.Num())
758   Обновляет CentroidLocation операцией /= с Locations.Num()
759   Если (PlayWorld->GetWorldSettings()->bEnableWorldOriginRebasing && PlayWorld->OriginOffsetThisFrame.IsZero())
761     Вызывает EvaluateWorldOriginLocation(CentroidLocation)
764   Если (bCinematic)
766     Вызывает UpdateStreamingStateCinematic(Locations.GetData(), Locations.Num())
768   Иначе
770     Вызывает UpdateStreamingState(Locations.GetData(), Locations.Num())
```

<a id="sym-1361188"></a>

## UWorldComposition::GetDistanceDependentLayers

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 776 · function

```
TArray<FWorldTileLayer> UWorldComposition::GetDistanceDependentLayers() const
```

AST · строки 776–787

```
778 Объявляет — TArray<FWorldTileLayer> Layers;
779 Перебор — for (const FWorldCompositionTile& Tile : Tiles)
781   Если (IsDistanceDependentLevel(Tile.PackageName))
783     Вызывает Layers.AddUnique(Tile.Info.Layer)
786 Возвращает Layers
```

<a id="sym-1361189"></a>

## UWorldComposition::UpdateEditorStreamingState

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 789 · function

```
bool UWorldComposition::UpdateEditorStreamingState(const FVector & InLocation)
```

AST · строки 789–831

```
791 Объявляет — UWorld* OwningWorld = GetWorld();
792 Объявляет — bool bStateChanged = false;
795 Если (!OwningWorld->IsGameWorld() && !OwningWorld->IsVisibilityRequestPending())
799   Объявляет — TArray<FDistanceVisibleLevel> DistanceVisibleLevels;
800   Объявляет — TArray<FDistanceVisibleLevel> DistanceHiddenLevels;
801   Вызывает GetDistanceVisibleLevels(InLocation, DistanceVisibleLevels, DistanceHiddenLevels)
804   Перебор — for (const FDistanceVisibleLevel& Level : DistanceHiddenLevels)
806     Объявляет — ULevelStreaming* EditorStreamingLevel = OwningWorld->GetLevelStreamingForPackageName(TilesStreaming[Level.TileIdx]->GetWorldAssetPackageFName());
807     Если (EditorStreamingLevel && EditorStreamingLevel->IsLevelLoaded() && EditorStreamingLevel->GetShouldBeVisibleInEditor())
811       Вызывает EditorStreamingLevel->SetShouldBeVisibleInEditor(false)
812       Записывает в bStateChanged значение true
817   Перебор — for (const FDistanceVisibleLevel& Level : DistanceVisibleLevels)
819     Объявляет — ULevelStreaming* EditorStreamingLevel = OwningWorld->GetLevelStreamingForPackageName(TilesStreaming[Level.TileIdx]->GetWorldAssetPackageFName());
820     Если (EditorStreamingLevel && EditorStreamingLevel->IsLevelLoaded() && !EditorStreamingLevel->GetShouldBeVisibleInEditor())
824       Вызывает EditorStreamingLevel->SetShouldBeVisibleInEditor(true)
825       Записывает в bStateChanged значение true
830 Возвращает bStateChanged
```

<a id="sym-1361190"></a>

## UWorldComposition::EvaluateWorldOriginLocation

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 834 · function

```
void UWorldComposition::EvaluateWorldOriginLocation(const FVector & ViewLocation)
```

AST · строки 834–851

```
836 Объявляет — UWorld* OwningWorld = GetWorld();
838 Объявляет — FVector Location = ViewLocation;
840 Если (!bRebaseOriginIn3DSpace)
843   Записывает в Location.Z значение 0.f
847 Если (Location.SizeSquared() > FMath::Square(RebaseOriginDistance))
849   Вызывает OwningWorld->RequestNewWorldOrigin(FIntVector(Location.X, Location.Y, Location.Z) + OwningWorld->OriginLocation)
```

<a id="sym-1361191"></a>

## UWorldComposition::IsDistanceDependentLevel

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 853 · function

```
bool UWorldComposition::IsDistanceDependentLevel(int32 TileIdx) const
```

AST · строки 853–863

```
855 Если (TileIdx != INDEX_NONE)
857   Возвращает (Tiles[TileIdx].Info.Layer.DistanceStreamingEnabled && !TilesStreaming[TileIdx]->bDisableDistanceStreaming)
859 Иначе
861   Возвращает false
```

<a id="sym-1361192"></a>

## UWorldComposition::IsDistanceDependentLevel

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 865 · function

```
bool UWorldComposition::IsDistanceDependentLevel(FName PackageName) const
```

AST · строки 865–869

```
867 Объявляет — int32 TileIdx = FindTileIndexByName(PackageName);
868 Возвращает IsDistanceDependentLevel(TileIdx)
```

<a id="sym-1361193"></a>

## UWorldComposition::CommitTileStreamingState

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 871 · function

```
bool UWorldComposition::CommitTileStreamingState(UWorld * PersistentWorld,int32 TileIdx,bool bShouldBeLoaded,bool bShouldBeVisible,bool bShouldBlock,int32 LODIdx)
```

AST · строки 871–912

```
873 Если (!Tiles.IsValidIndex(TileIdx))
875   Возвращает false
878 Объявляет — FWorldCompositionTile& Tile = Tiles[TileIdx];
879 Объявляет — ULevelStreaming* StreamingLevel = TilesStreaming[TileIdx];
882 Если (StreamingLevel->bShouldBlockOnLoad == bShouldBlock && StreamingLevel->GetLevelLODIndex() == LODIdx && StreamingLevel->GetShouldBeVisibleFlag() == bShouldBeVisible && StreamingLevel->ShouldBeLoaded() == bShouldBeLoaded )
888   Возвращает false
892 Объявляет — const bool bUseStreamingStateCooldown = (PersistentWorld->IsGameWorld() && PersistentWorld->FlushLevelStreamingType == EFlushLevelStreamingType::None);
893 Если (bUseStreamingStateCooldown && TilesStreamingTimeThreshold > 0.0)
895   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
896   Объявляет — const double TimePassed = CurrentTime - Tile.StreamingLevelStateChangeTime;
897   Если (TimePassed < TilesStreamingTimeThreshold)
899     Возвращает false
903   Записывает в Tile.StreamingLevelStateChangeTime значение CurrentTime
907 Записывает в StreamingLevel->bShouldBlockOnLoad значение bShouldBlock
908 Вызывает StreamingLevel->SetShouldBeLoaded(bShouldBeLoaded)
909 Вызывает StreamingLevel->SetShouldBeVisible(bShouldBeVisible)
910 Вызывает StreamingLevel->SetLevelLODIndex(LODIdx)
911 Возвращает true
```

<a id="sym-1361194"></a>

## UWorldComposition::OnLevelAddedToWorld

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 914 · function

```
void UWorldComposition::OnLevelAddedToWorld(ULevel * InLevel)
```

AST · строки 914–926

```
916 Ветка препроцессора — #if WITH_EDITOR
917   Если (bTemporarilyDisableOriginTracking)
919     Завершает вызов без значения
924 Объявляет — FIntVector LevelOffset = GetLevelOffset(InLevel);
925 Вызывает InLevel->ApplyWorldOffset(FVector(LevelOffset), false)
```

<a id="sym-1361195"></a>

## UWorldComposition::OnLevelRemovedFromWorld

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 928 · function

```
void UWorldComposition::OnLevelRemovedFromWorld(ULevel * InLevel)
```

AST · строки 928–940

```
930 Ветка препроцессора — #if WITH_EDITOR
931   Если (bTemporarilyDisableOriginTracking)
933     Завершает вызов без значения
938 Объявляет — FIntVector LevelOffset = GetLevelOffset(InLevel);
939 Вызывает InLevel->ApplyWorldOffset(-FVector(LevelOffset), false)
```

<a id="sym-1361196"></a>

## UWorldComposition::OnLevelPostLoad

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 942 · function

```
void UWorldComposition::OnLevelPostLoad(ULevel * InLevel)
```

AST · строки 942–977

```
944 Объявляет — UPackage* LevelPackage = InLevel->GetOutermost();
945 Если (LevelPackage && InLevel->OwningWorld)
947   Объявляет — FWorldTileInfo Info;
948   Объявляет — UWorld* World = InLevel->OwningWorld;
950   Если (World->WorldComposition)
953     Объявляет — FWorldCompositionTile* Tile = World->WorldComposition->FindTileByName(LevelPackage->GetFName());
954     Если (Tile)
956       Записывает в Info значение Tile->Info
959   Иначе
959     Если (!World->IsPartitionedWorld())
961       Ветка препроцессора — #if WITH_EDITOR
963         Объявляет — FString PackageFilename;
964         Если (FPackageName::TryConvertLongPackageNameToFilename(LevelPackage->GetName(), PackageFilename, FPackageName::GetMapPackageExtension()))
966           Вызывает FWorldTileInfo::Read(PackageFilename, Info)
971   Объявляет — const bool bIsDefault = (Info == FWorldTileInfo());
972   Если (!bIsDefault)
974     Вызывает LevelPackage->SetWorldTileInfo(MakeUnique<FWorldTileInfo>(Info))
```

<a id="sym-1361197"></a>

## UWorldComposition::OnLevelPreSave

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 979 · function

```
void UWorldComposition::OnLevelPreSave(ULevel * InLevel)
```

AST · строки 979–985

```
981 Если (InLevel->bIsVisible == true)
983   Вызывает OnLevelRemovedFromWorld(InLevel)
```

<a id="sym-1361198"></a>

## UWorldComposition::OnLevelPostSave

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 987 · function

```
void UWorldComposition::OnLevelPostSave(ULevel * InLevel)
```

AST · строки 987–993

```
989 Если (InLevel->bIsVisible == true)
991   Вызывает OnLevelAddedToWorld(InLevel)
```

<a id="sym-1361199"></a>

## UWorldComposition::GetLevelOffset

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 995 · function

```
FIntVector UWorldComposition::GetLevelOffset(ULevel * InLevel) const
```

AST · строки 995–1007

```
997 Объявляет — UWorld* OwningWorld = GetWorld();
998 Объявляет — UPackage* LevelPackage = InLevel->GetOutermost();
1000 Объявляет — FIntVector LevelPosition = FIntVector::ZeroValue;
1001 Если (LevelPackage->GetWorldTileInfo())
1003   Записывает в LevelPosition значение LevelPackage->GetWorldTileInfo()->AbsolutePosition
1006 Возвращает LevelPosition - OwningWorld->OriginLocation
```

<a id="sym-1361200"></a>

## UWorldComposition::GetLevelBounds

Source/Runtime/Engine/Private/WorldComposition.cpp, строка 1009 · function

```
FBox UWorldComposition::GetLevelBounds(ULevel * InLevel) const
```

AST · строки 1009–1021

```
1011 Объявляет — UWorld* OwningWorld = GetWorld();
1012 Объявляет — UPackage* LevelPackage = InLevel->GetOutermost();
1014 Объявляет — FBox LevelBBox(ForceInit);
1015 Если (LevelPackage->GetWorldTileInfo())
1017   Записывает в LevelBBox значение LevelPackage->GetWorldTileInfo()->Bounds.ShiftBy(FVector(GetLevelOffset(InLevel)))
1020 Возвращает LevelBBox
```

<a id="sym-1361201"></a>

## REGISTER_COOKPACKAGE_SPLITTER

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 10 · prototype

```
REGISTER_COOKPACKAGE_SPLITTER(FWorldCookPackageSplitter,UWorld)
```

[Одноимённые определения макроса](macros.md#macro-1718)

<a id="sym-1361202"></a>

## FWorldCookPackageSplitter::~FWorldCookPackageSplitter

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 14 · function

```
FWorldCookPackageSplitter::~FWorldCookPackageSplitter()
```

Передаёт управление check с аргументами !ReferencedWorld. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает check(!ReferencedWorld)
```

<a id="sym-1361203"></a>

## FWorldCookPackageSplitter::RegisterCookPackageSubSplitterFactory

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 19 · function

```
void FWorldCookPackageSplitter::RegisterCookPackageSubSplitterFactory(UClass * Class,FWorldCookPackageSplitter::FSubSplitterFactory Factory)
```

AST · строки 19–23

```
21 Вызывает check(!RegisteredCookPackageSubSplitterFactories.Contains(Class))
22 Вызывает RegisteredCookPackageSubSplitterFactories.Emplace(Class, MoveTemp(Factory))
```

<a id="sym-1361204"></a>

## FWorldCookPackageSplitter::UnregisterCookPackageSubSplitterFactory

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 25 · function

```
void FWorldCookPackageSplitter::UnregisterCookPackageSubSplitterFactory(UClass * Class)
```

AST · строки 25–29

```
27 Вызывает check(RegisteredCookPackageSubSplitterFactories.Contains(Class))
28 Вызывает RegisteredCookPackageSubSplitterFactories.Remove(Class)
```

<a id="sym-1361205"></a>

## FWorldCookPackageSplitter::OnWorldCleanup

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 31 · function

```
void FWorldCookPackageSplitter::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 31–34

```
33 Вызывает checkf(InWorld != ReferencedWorld, TEXT("[Cook] %s is being cleaned up while still referenced by a package splitter."), *GetFullNameSafe(InWorld))
```

<a id="sym-1361206"></a>

## FWorldCookPackageSplitter::AddReferencedObjects

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 36 · function

```
void FWorldCookPackageSplitter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ReferencedWorld. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Collector.AddReferencedObject(ReferencedWorld)
```

<a id="sym-1361207"></a>

## FWorldCookPackageSplitter::GetReferencerName

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 41 · function

```
FString FWorldCookPackageSplitter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWorldCookPackageSplitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FWorldCookPackageSplitter")
```

<a id="sym-1361208"></a>

## FWorldCookPackageSplitter::ShouldSplit

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 46 · function

```
bool FWorldCookPackageSplitter::ShouldSplit(UObject * SplitData)
```

AST · строки 46–59

```
48 Объявляет — bool bResult = false;
49 Если (UWorld* World = Cast<UWorld>(SplitData))
51   Вызывает ForEachRegisteredCookPackageSubSplitterFactories( [&bResult, World](const FWorldCookPackageSplitter::FSubSplitterFactory& WorldCookPackageSplitterFactory) { bResult = WorldCookPackageSplitterFactory.ShouldSplit(World); return !bResult; })
58 Возвращает bResult
```

<a id="sym-1361209"></a>

## FWorldCookPackageSplitter::ShouldSplit::__anonc0137c8f0102

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 53 · function

```
FWorldCookPackageSplitter::ShouldSplit::__anonc0137c8f0102(const FWorldCookPackageSplitter::FSubSplitterFactory& WorldCookPackageSplitterFactory)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&bResult, World]
54 Записывает в bResult значение WorldCookPackageSplitterFactory.ShouldSplit(World)
55 Возвращает !bResult
```

<a id="sym-1361210"></a>

## FWorldCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 61 · function

```
bool FWorldCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-1361211"></a>

## FWorldCookPackageSplitter::DoesGeneratedRequireGenerator

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 66 · function

```
ICookPackageSplitter::EGeneratedRequiresGenerator FWorldCookPackageSplitter::DoesGeneratedRequireGenerator()
```

AST · строки 66–69

```
68 Возвращает EGeneratedRequiresGenerator::Populate
```

<a id="sym-1361212"></a>

## FWorldCookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 71 · function

```
bool FWorldCookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-1361213"></a>

## FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 76 · function

```
bool FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

AST · строки 76–94

```
78 Объявляет — TOptional<bool> Result;
80 Вызывает ForEachCookPackageSubSplitters( [Package, &Result](FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter) { TOptional<bool> SubResult = WorldCookPackageSplitter->RequiresEmptyPackageBeforePopulate(Package); check(!SubResult.IsSet() || !Result.IsSet()); Result = SubResult; })
88 Если (Result.IsSet())
90   Возвращает *Result
93 Возвращает ICookPackageSplitter::RequiresEmptyPackageBeforePopulate(Package)
```

<a id="sym-1361214"></a>

## FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate::__anonc0137c8f0202

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 82 · function

```
FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate::__anonc0137c8f0202(FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [Package, &Result]
83 Объявляет — TOptional<bool> SubResult = WorldCookPackageSplitter->RequiresEmptyPackageBeforePopulate(Package);
84 Вызывает check(!SubResult.IsSet() || !Result.IsSet())
85 Записывает в Result значение SubResult
```

<a id="sym-1361215"></a>

## FWorldCookPackageSplitter::ReportGenerationManifest

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 96 · function

```
ICookPackageSplitter::FGenerationManifest FWorldCookPackageSplitter::ReportGenerationManifest(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

AST · строки 96–164

```
99 Объявляет — TNotNull<const UWorld*> OwnerWorld = CastChecked<const UWorld>(OwnerObject);
101 Записывает в ReferencedWorld значение const_cast<UWorld*>(NotNullGet(OwnerWorld))
103 Вызывает check(!bInitializedPhysicsSceneForSave && !bForceInitializedWorld)
104 Записывает в bInitializedPhysicsSceneForSave значение GEditor->InitializePhysicsSceneForSaveIfNecessary(ReferencedWorld, bForceInitializedWorld)
106 Вызывает check(!CookPackageSubSplitters.Num())
107 Вызывает ForEachRegisteredCookPackageSubSplitterFactories( [this, OwnerWorld](const FWorldCookPackageSplitter::FSubSplitterFactory& WorldCookPackageSplitterFactory) { if (WorldCookPackageSplitterFactory.ShouldSplit(OwnerWorld)) { CookPackageSubSplitters.Add({ &WorldCookPackageSplitterFactory, WorldCookPackageSplitterFactory.MakeInstance(OwnerWorld) }); } })
115 Вызывает check(CookPackageSubSplitters.Num())
117 Объявляет — ICookPackageSplitter::FGenerationManifest Manifest;
118 Объявляет — TOptional<bool> SkipSaveGeneratorPackage;
120 Вызывает ForEachCookPackageSubSplitters( [this, &Manifest, &SkipSaveGeneratorPackage, OwnerPackage, OwnerWorld](FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter) { const TArray<ICookPackageSplitter::FGeneratedPackage> GenerateList = WorldCookPackageSplitter->GetGenerateList(OwnerPackage); Manifest.GeneratedPackages.Reserve(Manifest.GeneratedPackages.Num() + GenerateList.Num()); for (const ICookPackageSplitter::FGeneratedPackage& GeneratePackage : GenerateList) { ICookPackageSplitter::FGeneratedPackage LocalGeneratePackage(GeneratePackage); if (LocalGeneratePackage.GeneratedRootPath.IsEmpty()) { LocalGeneratePackage.GeneratedRootPath = OwnerPackage->GetName(); } Manifest.GeneratedPackages.Add(LocalGeneratePackage); const TPair<FName, FName> FullPackageName = { *LocalGeneratePackage.GeneratedRootPath, *LocalGeneratePackage.RelativePath }; check(!SplittersGenerateListMap.Contains(FullPackageName)); SplittersGenerateListMap.Add(FullPackageName, WorldCookPackageSplitter); } // Any sub-splitter can disable save of the map TOptional<bool> SkipSave = WorldCookPackageSplitter->SkipSaveGeneratorPackage(OwnerPackage); if (SkipSave.IsSet()) { if (SkipSaveGeneratorPackage.IsSet() && SkipSave.GetValue() != SkipSaveGeneratorPackage.GetValue()) { UE_LOGF(LogWorldPartition, Error, "[Cook][ReportGenerationManifest] At least 2 sub-splitters disagree on whether to skip the generator package save, which also means 2 sub-splitters are attempting to handle the same package. It will stay enabled as a consequence."); SkipSaveGeneratorPackage = false; // Do not skip, as this will avoid missing packages and be easier to debug for unconcerned users. } else { SkipSaveGeneratorPackage = SkipSave.GetValue(); } } })
159 Записывает в Manifest.bCookSaveGeneratorPackage значение !SkipSaveGeneratorPackage.Get(false)
161 Вызывает FWorldDelegates::OnWorldCleanup.AddRaw(this, &FWorldCookPackageSplitter::OnWorldCleanup)
163 Возвращает Manifest
```

<a id="sym-1361216"></a>

## FWorldCookPackageSplitter::ReportGenerationManifest::__anonc0137c8f0302

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 109 · function

```
FWorldCookPackageSplitter::ReportGenerationManifest::__anonc0137c8f0302(const FWorldCookPackageSplitter::FSubSplitterFactory& WorldCookPackageSplitterFactory)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [this, OwnerWorld]
110 Если (WorldCookPackageSplitterFactory.ShouldSplit(OwnerWorld))
112   Вызывает CookPackageSubSplitters.Add({ &WorldCookPackageSplitterFactory, WorldCookPackageSplitterFactory.MakeInstance(OwnerWorld) })
```

<a id="sym-1361217"></a>

## FWorldCookPackageSplitter::ReportGenerationManifest::__anonc0137c8f0402

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 122 · function

```
FWorldCookPackageSplitter::ReportGenerationManifest::__anonc0137c8f0402(FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter)
```

Лямбда AST · строки 122–156

```
121 Захват лямбды — [this, &Manifest, &SkipSaveGeneratorPackage, OwnerPackage, OwnerWorld]
123 Объявляет — const TArray<ICookPackageSplitter::FGeneratedPackage> GenerateList = WorldCookPackageSplitter->GetGenerateList(OwnerPackage);
125 Вызывает Manifest.GeneratedPackages.Reserve(Manifest.GeneratedPackages.Num() + GenerateList.Num())
126 Перебор — for (const ICookPackageSplitter::FGeneratedPackage& GeneratePackage : GenerateList)
128   Объявляет — ICookPackageSplitter::FGeneratedPackage LocalGeneratePackage(GeneratePackage);
130   Если (LocalGeneratePackage.GeneratedRootPath.IsEmpty())
132     Записывает в LocalGeneratePackage.GeneratedRootPath значение OwnerPackage->GetName()
135   Вызывает Manifest.GeneratedPackages.Add(LocalGeneratePackage)
137   Объявляет — const TPair<FName, FName> FullPackageName = { *LocalGeneratePackage.GeneratedRootPath, *LocalGeneratePackage.RelativePath };
138   Вызывает check(!SplittersGenerateListMap.Contains(FullPackageName))
139   Вызывает SplittersGenerateListMap.Add(FullPackageName, WorldCookPackageSplitter)
143 Объявляет — TOptional<bool> SkipSave = WorldCookPackageSplitter->SkipSaveGeneratorPackage(OwnerPackage);
144 Если (SkipSave.IsSet())
146   Если (SkipSaveGeneratorPackage.IsSet() && SkipSave.GetValue() != SkipSaveGeneratorPackage.GetValue())
148     Вызывает UE_LOGF(LogWorldPartition, Error, "[Cook][ReportGenerationManifest] At least 2 sub-splitters disagree on whether to skip the generator package save, which also means 2 sub-splitters are attempting to handle the same package. It will stay enabled as a consequence.")
149     Записывает в SkipSaveGeneratorPackage значение false
151   Иначе
153     Записывает в SkipSaveGeneratorPackage значение SkipSave.GetValue()
```

<a id="sym-1361218"></a>

## FWorldCookPackageSplitter::PopulateGeneratedPackage

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 166 · function

```
bool FWorldCookPackageSplitter::PopulateGeneratedPackage(FPopulateContext & PopulateContext)
```

AST · строки 166–172

```
168 Объявляет — const ICookPackageSplitter::FGeneratedPackageForPopulate* TargetGeneratedPackage = PopulateContext.GetTargetGeneratedPackage();
169 Объявляет — const TPair<FName, FName> FullPackageName = { *TargetGeneratedPackage->GeneratedRootPath, *TargetGeneratedPackage->RelativePath };
170 Объявляет — ISubSplitter* SubSplitter = SplittersGenerateListMap.FindChecked(FullPackageName);
171 Возвращает SubSplitter->PopulateGeneratedPackage(PopulateContext)
```

<a id="sym-1361219"></a>

## FWorldCookPackageSplitter::PopulateGeneratorPackage

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 174 · function

```
bool FWorldCookPackageSplitter::PopulateGeneratorPackage(FPopulateContext & PopulateContext)
```

AST · строки 174–184

```
176 Объявляет — bool bResult = false;
177 Вызывает ForEachCookPackageSubSplitters( [&bResult, &PopulateContext](FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter) { bResult = WorldCookPackageSplitter->PopulateGeneratorPackage(PopulateContext); return bResult; })
183 Возвращает bResult
```

<a id="sym-1361220"></a>

## FWorldCookPackageSplitter::PopulateGeneratorPackage::__anonc0137c8f0502

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 179 · function

```
FWorldCookPackageSplitter::PopulateGeneratorPackage::__anonc0137c8f0502(FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter)
```

Лямбда AST · строки 179–182

```
178 Захват лямбды — [&bResult, &PopulateContext]
180 Записывает в bResult значение WorldCookPackageSplitter->PopulateGeneratorPackage(PopulateContext)
181 Возвращает bResult
```

<a id="sym-1361221"></a>

## FWorldCookPackageSplitter::OnOwnerReloaded

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 186 · function

```
void FWorldCookPackageSplitter::OnOwnerReloaded(UPackage * OwnerPackage,UObject * OwnerObject)
```

Передаёт управление check с аргументами !ReferencedWorld. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает check(!ReferencedWorld)
```

<a id="sym-1361222"></a>

## FWorldCookPackageSplitter::Teardown

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 191 · function

```
void FWorldCookPackageSplitter::Teardown(ICookPackageSplitter::ETeardown Status)
```

AST · строки 191–217

```
193 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
195 Вызывает ForEachCookPackageSubSplitters( [Status](FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter) { WorldCookPackageSplitter->Teardown(Status); })
201 Вызывает SplittersGenerateListMap.Empty()
203 Перебор — for (const TPair<const FWorldCookPackageSplitter::FSubSplitterFactory*, ISubSplitter*>& CookPackageSubSplitterPair : CookPackageSubSplitters)
205   Вызывает CookPackageSubSplitterPair.Key->ReleaseInstance(ReferencedWorld, CookPackageSubSplitterPair.Value)
207 Вызывает CookPackageSubSplitters.Empty()
209 Если (bInitializedPhysicsSceneForSave)
211   Вызывает GEditor->CleanupPhysicsSceneThatWasInitializedForSave(ReferencedWorld, bForceInitializedWorld)
212   Записывает в bInitializedPhysicsSceneForSave значение false
213   Записывает в bForceInitializedWorld значение false
216 Записывает в ReferencedWorld значение nullptr
```

<a id="sym-1361223"></a>

## FWorldCookPackageSplitter::Teardown::__anonc0137c8f0602

Source/Runtime/Engine/Private/WorldCookPackageSplitter.cpp, строка 197 · function

```
FWorldCookPackageSplitter::Teardown::__anonc0137c8f0602(FWorldCookPackageSplitter::ISubSplitter* WorldCookPackageSplitter)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [Status]
198 Вызывает WorldCookPackageSplitter->Teardown(Status)
```

<a id="sym-1361224"></a>

## FWorldGridPreviewer::FWorldGridPreviewer

Source/Runtime/Engine/Private/WorldGridPreviewer.cpp, строка 11 · function

```
FWorldGridPreviewer::FWorldGridPreviewer()
```

AST · строки 11–17

```
12 Инициализирует — : CellSize(0) , LoadingRange(0) , GridColor(ForceInit) , GridOffset(ForceInit) , World(nullptr)
17 Пустое тело функции.
```

<a id="sym-1361225"></a>

## FWorldGridPreviewer::FWorldGridPreviewer

Source/Runtime/Engine/Private/WorldGridPreviewer.cpp, строка 19 · function

```
FWorldGridPreviewer::FWorldGridPreviewer(UWorld * InWorld,bool bInIs2D)
```

AST · строки 19–59

```
20 Инициализирует — : FWorldGridPreviewer()
22 Записывает в World значение InWorld
24 Если (!World)
26   Завершает вызов без значения
29 Объявляет — FActorSpawnParameters SpawnParameters;
30 Обновляет SpawnParameters.ObjectFlags операцией |= с RF_Transient
31 Обновляет SpawnParameters.ObjectFlags операцией &= с ~RF_Transactional
33 Записывает в PostProcessVolume значение World->SpawnActor<APostProcessVolume>(SpawnParameters)
34 Записывает в Material значение PostProcessVolume.IsValid() ? LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/WorldGridPreviewMaterial")) : nullptr
35 Записывает в MaterialInstance значение NewObject<UMaterialInstanceConstant>()
36 Записывает в MaterialInstance->Parent значение Material
38 Если (MaterialInstance)
40   Объявляет — FStaticParameterSet StaticParams;
41   Вызывает MaterialInstance->GetStaticParameterValues(StaticParams)
43   Объявляет — static FName NAME_IsGrid2D("Is_Grid_2D");
44   Цикл — for (int ParamIdx = 0; ParamIdx < StaticParams.StaticSwitchParameters.Num(); ParamIdx++)
46     Если (StaticParams.StaticSwitchParameters[ParamIdx].ParameterInfo.Name == NAME_IsGrid2D)
48       Вызывает MaterialInstance->SetStaticSwitchParameterValueEditorOnly(StaticParams.StaticSwitchParameters[ParamIdx].ParameterInfo, bInIs2D)
49       Выходит из ближайшего цикла или switch — break;
53   Вызывает MaterialInstance->UpdateStaticPermutation()
55   Вызывает PostProcessVolume->Settings.WeightedBlendables.Array.Emplace(1.0f, MaterialInstance)
56   Записывает в PostProcessVolume->bUnbound значение true
57   Записывает в PostProcessVolume->bEnabled значение true
```

<a id="sym-1361226"></a>

## FWorldGridPreviewer::~FWorldGridPreviewer

Source/Runtime/Engine/Private/WorldGridPreviewer.cpp, строка 61 · function

```
FWorldGridPreviewer::~FWorldGridPreviewer()
```

AST · строки 61–67

```
63 Если (PostProcessVolume.IsValid())
65   Вызывает World->DestroyActor(PostProcessVolume.Get())
```

<a id="sym-1361227"></a>

## FWorldGridPreviewer::AddReferencedObjects

Source/Runtime/Engine/Private/WorldGridPreviewer.cpp, строка 69 · function

```
void FWorldGridPreviewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 69–73

```
71 Вызывает InCollector.AddReferencedObject(Material)
72 Вызывает InCollector.AddReferencedObject(MaterialInstance)
```

<a id="sym-1361228"></a>

## FWorldGridPreviewer::Update

Source/Runtime/Engine/Private/WorldGridPreviewer.cpp, строка 75 · function

```
void FWorldGridPreviewer::Update()
```

AST · строки 75–85

```
77 Если (MaterialInstance)
79   Вызывает MaterialInstance->SetScalarParameterValueEditorOnly(TEXT("Grid_CellSize"), (float)CellSize)
80   Вызывает MaterialInstance->SetScalarParameterValueEditorOnly(TEXT("Grid_LoadingRange"), (float)LoadingRange)
81   Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(TEXT("Grid_Color"), GridColor)
83   Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(TEXT("Grid_Offset"), FLinearColor(GridOffset + CellSize * 0.5f))
```

<a id="sym-1361229"></a>

## FDeletedObjectPlaceholderAnnotation::FDeletedObjectPlaceholderAnnotation

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 29 · function

```
FDeletedObjectPlaceholderAnnotation::FDeletedObjectPlaceholderAnnotation(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder,const FString & InActorDescContainerName)
```

AST · строки 29–33

```
30 Инициализирует — : DeletedObjectPlaceholder(InDeletedObjectPlaceholder) , ActorDescContainerName(InActorDescContainerName)
32 Пустое тело функции.
```

<a id="sym-1361230"></a>

## FDeletedObjectPlaceholderAnnotation::GetActorDescContainer

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 35 · function

```
UActorDescContainer * FDeletedObjectPlaceholderAnnotation::GetActorDescContainer() const
```

AST · строки 35–40

```
37 Объявляет — UActorDescContainerSubsystem* ActorDescContainerSubsystem = UActorDescContainerSubsystem::Get();
38 Объявляет — UActorDescContainer* ActorDescContainer = ActorDescContainerSubsystem ? ActorDescContainerSubsystem->GetActorDescContainer(ActorDescContainerName) : nullptr;
39 Возвращает ActorDescContainer
```

<a id="sym-1361231"></a>

## UActorDescContainer::UActorDescContainer

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 44 · function

```
UActorDescContainer::UActorDescContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–50

```
45 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bContainerInitialized(false) , bRegisteredDelegates(false)
50 Пустое тело функции.
```

<a id="sym-1361232"></a>

## UActorDescContainer::Initialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 53 · function

```
void UActorDescContainer::Initialize(const FInitializeParams & InitParams)
```

AST с фрагментами · строки 53–316

```
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainer::Initialize)
56 Вызывает check(!bContainerInitialized)
57 Если (InitParams.PreInitialize)
59   Вызывает InitParams.PreInitialize(this)
62 Записывает в ContainerPackageName значение InitParams.PackageName
63 Если (InitParams.ExternalDataLayerAsset)
65   Вызывает ensure(!InitParams.ContentBundleGuid.IsValid())
66   Записывает в ExternalDataLayerAsset значение InitParams.ExternalDataLayerAsset
68 Иначе
68   Если (InitParams.ContentBundleGuid.IsValid())
70     Записывает в ContentBundleGuid значение InitParams.ContentBundleGuid
73 Объявляет — TArray<FAssetData> ExternalAssets;
74 Объявляет — TArray<FString> InternalAssets;
75 Если (!ContainerPackageName.IsNone() && !FPackageName::IsTempPackage(ContainerPackageName.ToString()))
77   Объявляет — const FString ContainerExternalActorsPath = GetExternalActorPath();
79   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
83   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScanSynchronous)
84   Вызывает AssetRegistry.ScanSynchronous({ ContainerExternalActorsPath }, TArray<FString>())
89   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetExternalAssets)
91   Объявляет — FARFilter Filter;
92   Записывает в Filter.bRecursivePaths значение true
93   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
94   Вызывает Filter.PackagePaths.Add(*ContainerExternalActorsPath)
96   Вызывает FExternalPackageHelper::GetSortedAssets(Filter, ExternalAssets)
100   Если (InitParams.bShouldGatherInternalActors)
102     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetInternalAssets)
104     Объявляет — FARFilter Filter;
105     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
106     Вызывает Filter.PackageNames.Add(ContainerPackageName)
108     Объявляет — TArray<FAssetData> WorldAssetData;
109     Вызывает AssetRegistry.GetAssets(Filter, WorldAssetData)
112     Объявляет — static FName NAME_ActorsMetaData("ActorsMetaData");
113     Перебор — for (const FAssetData& AssetData : WorldAssetData)
115       Объявляет — FString ActorsMetaDataStr;
116       Если (AssetData.GetTagValue(NAME_ActorsMetaData, ActorsMetaDataStr))
118         Объявляет — TArray<FString> ActorsMetaData;
119         Если (ActorsMetaDataStr.ParseIntoArray(ActorsMetaData, TEXT(";")))
121           Вызывает InternalAssets.Append(ActorsMetaData)
128 Вызывает UE_LOGF(LogWorldPartition, Verbose, "Parsed actor descriptor container package '%ls': %d external actors, %d internal actors", *InitParams.PackageName.ToString(), ExternalAssets.Num(), InternalAssets.Num())
130 Объявляет — TSet<FTopLevelAssetPath> ClassPathsToPrefetch;
131 Объявляет — FWorldPartitionClassDescRegistry& ClassDescRegistry = FWorldPartitionClassDescRegistry::Get();
133 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherDescriptorsClass)
135 Перебор — for (const FAssetData& Asset : ExternalAssets)
137   Вызывает ClassPathsToPrefetch.Add(Asset.AssetClassPath)
140 Перебор — for (const FString& InternalAsset : InternalAssets)
142   Объявляет — FWorldPartitionActorDescUtils::FActorDescInitParams ActorDescInitParams(InternalAsset);
144   Если (!ActorDescInitParams.BaseClassName.IsNone())
146     Вызывает ClassPathsToPrefetch.Emplace(ActorDescInitParams.BaseClassName.ToString())
148   Иначе
150     Вызывает ClassPathsToPrefetch.Emplace(ActorDescInitParams.NativeClassName.ToString())
154 Вызывает ClassDescRegistry.PrefetchClassDescs(ClassPathsToPrefetch.Array())
157 Объявляет — TMap<FGuid, TUniquePtr<FWorldPartitionActorDesc>> ValidActorDescs;
159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateDescriptors)
161 Объявляет — TMap<FName, FWorldPartitionActorDesc*> ActorDescsByPackage;
162 Перебор — for (const FAssetData& Asset : ExternalAssets)
164   Объявляет — TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(Asset);
166   Если (!ActorDesc.IsValid())
168     Вызывает UE_LOGF(LogWorldPartition, Warning, "Invalid actor descriptor for actor '%ls' from package '%ls'", *Asset.GetObjectPathString(), *Asset.PackageName.ToString())
169     Вызывает InvalidActors.Emplace(Asset)
171   Иначе
171     Если (!ActorDesc->GetNativeClass().IsValid())
173       Вызывает UE_LOGF(LogWorldPartition, Warning, "Invalid actor native class: Actor: '%ls' (guid '%ls') from package '%ls'", *ActorDesc->GetActorNameString(), *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorPackage().ToString())
177       Вызывает InvalidActors.Emplace(Asset)
179     Иначе
179       Если (ActorDesc->GetBaseClass().IsValid() && !ClassDescRegistry.IsRegisteredClass(ActorDesc->GetBaseClass()))
181         Вызывает UE_LOGF(LogWorldPartition, Warning, "Unknown actor base class `%ls`: Actor: '%ls' (guid '%ls') from package '%ls'", *ActorDesc->GetBaseClass().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorPackage().ToString())
186         Вызывает InvalidActors.Emplace(Asset)
188       Иначе
188         Если (InitParams.FilterActorDesc && !InitParams.FilterActorDesc(ActorDesc.Get()))
190           Вызывает InvalidActors.Emplace(Asset)
194         Иначе
194           Если (FWorldPartitionActorDesc* ExistingDescPackage = ActorDescsByPackage.FindRef(ActorDesc->GetActorPackage()))
196             Вызывает UE_LOGF(LogWorldPartition, Warning, "Duplicate actor descriptor in package `%ls`: Actor: '%ls' -> Existing actor '%ls'", *ActorDesc->GetActorPackage().ToString(), *ActorDesc->GetActorNameString(), *ExistingDescPackage->GetActorNameString())
202             Если (ValidActorDescs.Contains(ActorDesc->GetGuid()))
204               Вызывает InvalidActors.Emplace(Asset)
205               Вызывает ValidActorDescs.Remove(ActorDesc->GetGuid())
208           Иначе
208             Если (TUniquePtr<FWorldPartitionActorDesc>* ExistingActorDescPtr = ValidActorDescs.Find(ActorDesc->GetGuid()))
210               Объявляет — const FWorldPartitionActorDesc* ExistingActorDesc = ExistingActorDescPtr->Get();
211               Вызывает check(ExistingActorDesc->GetGuid() == ActorDesc->GetGuid())
212               Вызывает UE_LOGF(LogWorldPartition, Warning, "Duplicate actor descriptor guid `%ls`: Actor: '%ls' from package '%ls' -> Existing actor '%ls' from package '%ls'", *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetActorPackage().ToString(), *ExistingActorDesc->GetActorNameString(), *ExistingActorDesc->GetActorPackage().ToString())
218               Вызывает InvalidActors.Emplace(Asset)
220             Иначе
222               Вызывает ActorDescsByPackage.Add(ActorDesc->GetActorPackage(), ActorDesc.Get())
223               Вызывает ValidActorDescs.Add(ActorDesc->GetGuid(), MoveTemp(ActorDesc))
227 Перебор — for (const FString& InternalAsset : InternalAssets)
229   Объявляет — FWorldPartitionActorDescUtils::FActorDescInitParams ActorDescInitParams(InternalAsset);
231   Объявляет — TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromInitParams(ActorDescInitParams, ContainerPackageName);
233   Если (!ActorDesc.IsValid())
235     Вызывает UE_LOGF(LogWorldPartition, Warning, "Invalid actor descriptor for actor '%ls' from package '%ls'", *ActorDescInitParams.PathName.ToString(), *InitParams.PackageName.ToString())
237   Иначе
237     Если (!ActorDesc->GetNativeClass().IsValid())
239       Вызывает UE_LOGF(LogWorldPartition, Warning, "Invalid actor native class: Actor: '%ls' (guid '%ls') from package '%ls'", *ActorDesc->GetActorNameString(), *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorPackage().ToString())
244     Иначе
244       Если (ActorDesc->GetBaseClass().IsValid() && !ClassDescRegistry.IsRegisteredClass(ActorDesc->GetBaseClass()) && ClassPathsToPrefetch.Contains(ActorDesc->GetBaseClass()))
246         Вызывает UE_LOGF(LogWorldPartition, Warning, "Unknown actor base class `%ls`: Actor: '%ls' (guid '%ls') from package '%ls'", *ActorDesc->GetBaseClass().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorPackage().ToString())
252       Иначе
252         Если (!InitParams.FilterActorDesc || InitParams.FilterActorDesc(ActorDesc.Get()))
256           Если (TUniquePtr<FWorldPartitionActorDesc>* ExistingActorDescPtr = ValidActorDescs.Find(ActorDesc->GetGuid()))
258             Объявляет — const FWorldPartitionActorDesc* ExistingActorDesc = ExistingActorDescPtr->Get();
259             Вызывает check(ExistingActorDesc->GetGuid() == ActorDesc->GetGuid())
260             Вызывает UE_LOGF(LogWorldPartition, Warning, "Duplicate actor descriptor guid `%ls`: Actor: '%ls' from package '%ls' -> Existing actor '%ls' from package '%ls'", *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetActorPackage().ToString(), *ExistingActorDesc->GetActorNameString(), *ExistingActorDesc->GetActorPackage().ToString())
267           Иначе
269             Вызывает ActorDescsByPackage.Add(ActorDesc->GetActorPackage(), ActorDesc.Get())
270             Вызывает ValidActorDescs.Add(ActorDesc->GetGuid(), MoveTemp(ActorDesc))
275 Если (UActorDescContainerSubsystem* ActorDescContainerSubsystem = UActorDescContainerSubsystem::Get())
277   Вызывает InvalidActors.Append(ActorDescContainerSubsystem->InvalidMapAssets.FindRef(ContainerPackageName).Array())
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RegisterDescriptors)
283 Перебор — for (auto& [ActorGuid, ActorDesc] : ValidActorDescs)
285   Вызывает AddChildActorToParentMap(ActorDesc.Get())
286   Вызывает RegisterActorDescriptor(ActorDesc.Release())
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateActorToWorld)
292 Цикл — for (FActorDescList::TIterator<> ActorDescIterator(this); ActorDescIterator; ++ActorDescIterator)
295   Если (ActorDescIterator->GetParentActor().IsValid() == false)
297     Вызывает ActorDescIterator->UpdateActorToWorld()
298     Вызывает PropagateActorToWorldUpdate(*ActorDescIterator)
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnActorDescContainerInitialized)
305 Вызывает OnActorDescContainerInitialized.Broadcast(this)
308 Записывает в bRegisteredDelegates значение InitParams.bShouldRegisterEditorDeletages && ShouldRegisterDelegates()
310 Если (bRegisteredDelegates)
312   Вызывает RegisterEditorDelegates()
315 Записывает в bContainerInitialized значение true
```

<a id="sym-1361233"></a>

## UActorDescContainer::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 318 · function

```
void UActorDescContainer::Uninitialize()
```

AST · строки 318–338

```
320 Если (bContainerInitialized)
322   Если (bRegisteredDelegates)
324     Вызывает UnregisterEditorDelegates()
325     Записывает в bRegisteredDelegates значение false
327   Записывает в bContainerInitialized значение false
330 Перебор — for (TUniquePtr<FWorldPartitionActorDesc>& ActorDescPtr : ActorDescList)
332   Если (FWorldPartitionActorDesc* ActorDesc = ActorDescPtr.Get())
334     Вызывает UnregisterActorDescriptor(ActorDesc)
336   Вызывает ActorDescPtr.Reset()
```

<a id="sym-1361234"></a>

## UActorDescContainer::BeginDestroy

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 340 · function

```
void UActorDescContainer::BeginDestroy()
```

AST · строки 340–345

```
342 Вызывает Super::BeginDestroy()
344 Вызывает Uninitialize()
```

<a id="sym-1361235"></a>

## UActorDescContainer::GetExternalActorPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 347 · function

```
FString UActorDescContainer::GetExternalActorPath() const
```

AST · строки 347–350

```
349 Возвращает ULevel::GetExternalActorsPath(ContainerPackageName.ToString())
```

<a id="sym-1361236"></a>

## UActorDescContainer::GetExternalObjectPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 352 · function

```
FString UActorDescContainer::GetExternalObjectPath() const
```

AST · строки 352–355

```
354 Возвращает FExternalPackageHelper::GetExternalObjectsPath(ContainerPackageName.ToString())
```

<a id="sym-1361237"></a>

## UActorDescContainer::HasExternalContent

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 357 · function

```
bool UActorDescContainer::HasExternalContent() const
```

AST · строки 357–361

```
359 Вызывает check(!ExternalDataLayerAsset || ExternalDataLayerAsset->GetUID().IsValid())
360 Возвращает ExternalDataLayerAsset ? true : GetContentBundleGuid().IsValid()
```

<a id="sym-1361238"></a>

## UActorDescContainer::IsActorDescHandled

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 363 · function

```
bool UActorDescContainer::IsActorDescHandled(const AActor * InActor,bool bInUseLoadedPath) const
```

AST · строки 363–388

```
367 Объявляет — const bool bIsCandidateActor = InActor->IsA<AWorldDataLayers>() || (!HasExternalContent() && !InActor->HasExternalContent()) || (ExternalDataLayerAsset && (ExternalDataLayerAsset == InActor->GetExternalDataLayerAsset())) || (ContentBundleGuid.IsValid() && (ContentBundleGuid == InActor->GetContentBundleGuid()));
372 Если (bIsCandidateActor)
374   Объявляет — const FName LoadedPackageName = InActor->GetPackage()->GetLoadedPath().GetPackageFName();
375   Объявляет — const FString ActorPackageName = bInUseLoadedPath && !LoadedPackageName.IsNone() ? LoadedPackageName.ToString() : InActor->GetPackage()->GetName();
377   Если (InActor->GetExternalPackage())
379     Объявляет — const FString ExternalActorPath = GetExternalActorPath() / TEXT("");
380     Возвращает ActorPackageName.StartsWith(ExternalActorPath)
382   Иначе
382     Если (InActor->HasAllFlags(RF_Transient))
384       Возвращает ActorPackageName == LoadedPackageName.ToString()
387 Возвращает false
```

<a id="sym-1361239"></a>

## UActorDescContainer::ReassignActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 390 · function

```
void UActorDescContainer::ReassignActorDesc(TUniquePtr<FWorldPartitionActorDesc> & DescToUpdate,TFunctionRef<void (TUniquePtr<FWorldPartitionActorDesc> & ActorDesc)> UpdateAction)
```

AST · строки 390–400

```
393 Вызывает OnActorDescPreUpdate(DescToUpdate.Get())
395 Вызывает UpdateAction(DescToUpdate)
397 Вызывает OnActorDescUpdating(DescToUpdate.Get())
399 Вызывает OnActorDescUpdated(DescToUpdate.Get())
```

<a id="sym-1361240"></a>

## UActorDescContainer::UpdateActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 402 · function

```
void UActorDescContainer::UpdateActorDesc(FWorldPartitionActorDesc * ActorDesc,TFunctionRef<void (FWorldPartitionActorDesc * ActorDesc)> UpdateAction)
```

AST · строки 402–410

```
405 Вызывает OnActorDescPreUpdate(ActorDesc)
407 Вызывает UpdateAction(ActorDesc)
409 Вызывает OnActorDescUpdated(ActorDesc)
```

<a id="sym-1361241"></a>

## UActorDescContainer::IsActorDescHandled

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 412 · function

```
bool UActorDescContainer::IsActorDescHandled(const AActor * InActor) const
```

Возвращает результат IsActorDescHandled с аргументами InActor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает IsActorDescHandled(InActor, false)
```

<a id="sym-1361242"></a>

## UActorDescContainer::RegisterActorDescriptor

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 417 · function

```
void UActorDescContainer::RegisterActorDescriptor(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 417–426

```
419 Вызывает FActorDescList::AddActorDescriptor(InActorDesc)
421 Вызывает InActorDesc->SetContainer(this)
423 Вызывает ActorsByName.Add(InActorDesc->GetActorName(), ActorsByGuid.FindChecked(InActorDesc->GetGuid()))
425 Вызывает UE_LOGF(LogWorldPartition, Verbose, "\tRegistered actor descriptor '%ls'", *InActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::Verbose))
```

<a id="sym-1361243"></a>

## UActorDescContainer::UnregisterActorDescriptor

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 428 · function

```
void UActorDescContainer::UnregisterActorDescriptor(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 428–449

```
430 Вызывает FActorDescList::RemoveActorDescriptor(InActorDesc)
431 Вызывает InActorDesc->SetContainer(nullptr)
433 Если (!ActorsByName.Remove(InActorDesc->GetActorName()))
435   Объявляет — bool bRemoved = false;
436   Перебор — for (auto& [ActorName, ActorDesc] : ActorsByName)
438     Если ((*ActorDesc)->GetGuid() == InActorDesc->GetGuid())
440       Вызывает UE_LOGF(LogWorldPartition, Log, "Removed actor '%ls' from container '%ls' with unexpected name `%ls`", *InActorDesc->GetActorNameString(), *ContainerPackageName.ToString(), *ActorName.ToString())
441       Вызывает ActorsByName.Remove(ActorName)
442       Записывает в bRemoved значение true
443       Выходит из ближайшего цикла или switch — break;
447   Вызывает UE_CLOGF(!bRemoved, LogWorldPartition, Log, "Missing actor '%ls' from container '%ls'", *InActorDesc->GetActorNameString(), *ContainerPackageName.ToString())
```

<a id="sym-1361244"></a>

## UActorDescContainer::ShouldHandleActorEvent

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 451 · function

```
bool UActorDescContainer::ShouldHandleActorEvent(const AActor * Actor,bool bInUseLoadedPath) const
```

AST · строки 451–454

```
453 Возвращает Actor && IsActorDescHandled(Actor, bInUseLoadedPath) && Actor->IsMainPackageActor() && Actor->GetLevel()
```

<a id="sym-1361245"></a>

## UActorDescContainer::ShouldHandleActorEvent

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 456 · function

```
bool UActorDescContainer::ShouldHandleActorEvent(const AActor * Actor)
```

Возвращает результат ShouldHandleActorEvent с аргументами Actor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает ShouldHandleActorEvent(Actor, false)
```

<a id="sym-1361246"></a>

## UActorDescContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 461 · function

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByPath(const FString & ActorPath) const
```

AST · строки 461–471

```
463 Объявляет — FStringView ActorName;
464 Объявляет — FStringView ActorContext;
465 Если (!UE::String::SplitLastChar(FStringView(ActorPath), TEXT('.'), ActorContext, ActorName, ESearchCase::CaseSensitive))
467   Записывает в ActorName значение ActorPath
470 Возвращает GetActorDescByName(FName(ActorName))
```

<a id="sym-1361247"></a>

## UActorDescContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 473 · function

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByPath(const FSoftObjectPath & ActorPath) const
```

AST · строки 473–476

```
475 Возвращает GetActorDescByPath(ActorPath.ToString())
```

<a id="sym-1361248"></a>

## UActorDescContainer::GetActorDescByName

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 478 · function

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByName(FName ActorName) const
```

AST · строки 478–486

```
480 Если (const TUniquePtr<FWorldPartitionActorDesc>* const* ActorDesc = ActorsByName.Find(ActorName))
482   Возвращает (*ActorDesc)->Get()
485 Возвращает nullptr
```

<a id="sym-1361249"></a>

## UActorDescContainer::ShouldHandleDeletedObjectPlaceholderEvent

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 488 · function

```
bool UActorDescContainer::ShouldHandleDeletedObjectPlaceholderEvent(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder) const
```

AST · строки 488–498

```
490 Объявляет — const FExternalDataLayerUID ContainerExternalDataLayerUID = ExternalDataLayerAsset ? ExternalDataLayerAsset->GetUID() : FExternalDataLayerUID();
491 Если (ContainerExternalDataLayerUID == InDeletedObjectPlaceholder->GetExternalDataLayerUID())
493   Объявляет — const FString PackageName = InDeletedObjectPlaceholder->GetPackage()->GetName();
494   Объявляет — const FString ContainerExternalActorPath = GetExternalActorPath() / TEXT("");
495   Возвращает PackageName.StartsWith(ContainerExternalActorPath)
497 Возвращает false
```

<a id="sym-1361250"></a>

## UActorDescContainer::OnDeletedObjectPlaceholderCreated

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 500 · function

```
void UActorDescContainer::OnDeletedObjectPlaceholderCreated(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder)
```

AST · строки 500–513

```
502 Объявляет — const UObject* OriginalObject = InDeletedObjectPlaceholder->GetOriginalObject();
503 Если (const AActor* Actor = Cast<AActor>(OriginalObject))
505   Если (ShouldHandleDeletedObjectPlaceholderEvent(InDeletedObjectPlaceholder))
507     Если (GetActorDescriptor(Actor->GetActorGuid()))
509       Вызывает DeletedObjectPlaceholdersAnnotation.AddAnnotation(Actor, FDeletedObjectPlaceholderAnnotation(InDeletedObjectPlaceholder, GetContainerName()))
```

<a id="sym-1361251"></a>

## UActorDescContainer::OnObjectPreSave

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 515 · function

```
void UActorDescContainer::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 515–571

```
517 Если (!SaveContext.IsProceduralSave() && !SaveContext.IsFromAutoSave())
519   Если (const AActor* Actor = Cast<AActor>(Object))
521     Если (ShouldHandleActorEvent(Actor))
523       Вызывает check(IsValidChecked(Actor))
528       Если (FDeletedObjectPlaceholderAnnotation Annotation = DeletedObjectPlaceholdersAnnotation.GetAndRemoveAnnotation(Actor); Annotation.IsValid())
533         Объявляет — UActorDescContainer* ActorDescContainer = Annotation.GetActorDescContainer();
534         Если (ActorDescContainer && ActorDescContainer->ShouldHandleDeletedObjectPlaceholderEvent(Annotation.GetDeletedObjectPlaceholder()))
536           Вызывает check(Annotation.GetDeletedObjectPlaceholder()->GetOriginalObject() == Actor)
537           Вызывает verify(ActorDescContainer->RemoveActor(Actor->GetActorGuid()))
541       Если (TUniquePtr<FWorldPartitionActorDesc>* ExistingActorDesc = GetActorDescriptor(Actor->GetActorGuid()))
544         Вызывает RemoveChildActorFromParentMap(ExistingActorDesc->Get())
546         Вызывает ReassignActorDesc(*ExistingActorDesc, [Actor](TUniquePtr<FWorldPartitionActorDesc>& ActorDesc) { // This changes the actor desc pointer FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActor(Actor, ActorDesc); } )
554         Вызывает AddChildActorToParentMap(ExistingActorDesc->Get())
556         Вызывает PropagateActorToWorldUpdate(ExistingActorDesc->Get())
558       Иначе
561         Объявляет — FWorldPartitionActorDesc* AddedActorDesc = Actor->CreateActorDesc().Release();
562         Вызывает RegisterActorDescriptor(AddedActorDesc)
563         Вызывает OnActorDescAdded(AddedActorDesc)
564         Вызывает AddChildActorToParentMap(AddedActorDesc)
566         Вызывает PropagateActorToWorldUpdate(AddedActorDesc)
```

<a id="sym-1361252"></a>

## UActorDescContainer::OnObjectPreSave::__anon8dcf17c40102

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 548 · function

```
UActorDescContainer::OnObjectPreSave::__anon8dcf17c40102(TUniquePtr<FWorldPartitionActorDesc>& ActorDesc)
```

Лямбда AST · строки 548–551

```
547 Захват лямбды — [Actor]
550 Вызывает FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActor(Actor, ActorDesc)
```

<a id="sym-1361253"></a>

## UActorDescContainer::OnObjectsReplaced

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 573 · function

```
void UActorDescContainer::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewObjectMap)
```

Передаёт управление OnObjectsReplacedEvent.Broadcast с аргументами InOldToNewObjectMap. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает OnObjectsReplacedEvent.Broadcast(InOldToNewObjectMap)
```

<a id="sym-1361254"></a>

## UActorDescContainer::OnPackageDeleted

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 578 · function

```
void UActorDescContainer::OnPackageDeleted(UPackage * Package)
```

AST · строки 578–603

```
580 Если (const AActor* Actor = AActor::FindActorInPackage(Package))
582   Если (ShouldHandleActorEvent(Actor))
584     Вызывает RemoveActor(Actor->GetActorGuid())
587 Иначе
587   Если (UDeletedObjectPlaceholder* DeletedObjectPlaceholder = UDeletedObjectPlaceholder::FindInPackage(Package))
589     Если (ShouldHandleDeletedObjectPlaceholderEvent(DeletedObjectPlaceholder))
592       Если (const AActor* OriginalActor = Cast<AActor>(DeletedObjectPlaceholder->GetOriginalObject()))
594         Если (FDeletedObjectPlaceholderAnnotation Annotation = DeletedObjectPlaceholdersAnnotation.GetAndRemoveAnnotation(OriginalActor); Annotation.IsValid())
596           Вызывает check(Annotation.GetDeletedObjectPlaceholder() == DeletedObjectPlaceholder)
597           Вызывает check(Annotation.GetActorDescContainer() == this)
598           Вызывает verify(RemoveActor(OriginalActor->GetActorGuid()))
```

<a id="sym-1361255"></a>

## UActorDescContainer::OnEditorActorReplaced

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 605 · function

```
void UActorDescContainer::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

Передаёт управление OnEditorActorReplacedEvent.Broadcast с аргументами InOldActor, InNewActor. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает OnEditorActorReplacedEvent.Broadcast(InOldActor, InNewActor)
```

<a id="sym-1361256"></a>

## UActorDescContainer::OnClassDescriptorUpdated

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 610 · function

```
void UActorDescContainer::OnClassDescriptorUpdated(const FWorldPartitionActorDesc * InClassDesc)
```

AST · строки 610–661

```
612 Объявляет — FWorldPartitionClassDescRegistry& ClassDescRegistry = FWorldPartitionClassDescRegistry::Get();
614 Объявляет — TArray<FString> ActorPackages;
615 Цикл — for (FActorDescList::TIterator<> ActorDescIterator(this); ActorDescIterator; ++ActorDescIterator)
617   Если (ActorDescIterator->GetBaseClass().IsValid())
619     Если (const FWorldPartitionActorDesc* ActorClassDesc = ClassDescRegistry.GetClassDescDefaultForActor(ActorDescIterator->GetBaseClass()))
621       Если (ClassDescRegistry.IsDerivedFrom(ActorClassDesc, InClassDesc))
623         Вызывает ActorPackages.Add(ActorDescIterator->GetActorPackage().ToString())
629 Если (ActorPackages.Num())
631   Объявляет — FARFilter Filter;
632   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
633   Вызывает Filter.PackageNames.Reserve(ActorPackages.Num())
634   Вызывает Algo::Transform(ActorPackages, Filter.PackageNames, [](const FString& ActorPath) { return *ActorPath; })
636   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
637   Вызывает AssetRegistry.ScanSynchronous(TArray<FString>(), ActorPackages)
639   Объявляет — TArray<FAssetData> Assets;
640   Вызывает AssetRegistry.GetAssets(Filter, Assets)
642   Перебор — for (const FAssetData& Asset : Assets)
644     Объявляет — TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(Asset);
646     Если (NewActorDesc.IsValid() && NewActorDesc->GetNativeClass().IsValid())
648       Если (TUniquePtr<FWorldPartitionActorDesc>* ExistingActorDesc = GetActorDescriptor(NewActorDesc->GetGuid()))
650         Вызывает ReassignActorDesc(*ExistingActorDesc, [&NewActorDesc](TUniquePtr<FWorldPartitionActorDesc>& ActorDesc) { // This changes the actor desc pointer FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActorDescriptor(NewActorDesc, ActorDesc); } )
```

<a id="sym-1361257"></a>

## UActorDescContainer::OnClassDescriptorUpdated::__anon8dcf17c40202

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 634 · function

```
UActorDescContainer::OnClassDescriptorUpdated::__anon8dcf17c40202(const FString& ActorPath)
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — []
634 Возвращает *ActorPath
```

<a id="sym-1361258"></a>

## UActorDescContainer::OnClassDescriptorUpdated::__anon8dcf17c40302

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 652 · function

```
UActorDescContainer::OnClassDescriptorUpdated::__anon8dcf17c40302(TUniquePtr<FWorldPartitionActorDesc>& ActorDesc)
```

Лямбда AST · строки 652–655

```
651 Захват лямбды — [&NewActorDesc]
654 Вызывает FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActorDescriptor(NewActorDesc, ActorDesc)
```

<a id="sym-1361259"></a>

## UActorDescContainer::RemoveActor

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 663 · function

```
bool UActorDescContainer::RemoveActor(const FGuid & ActorGuid)
```

AST · строки 663–675

```
665 Если (TUniquePtr<FWorldPartitionActorDesc>* ExistingActorDesc = GetActorDescriptor(ActorGuid))
667   Вызывает RemoveChildActorFromParentMap(ExistingActorDesc->Get())
668   Вызывает OnActorDescRemoved(ExistingActorDesc->Get())
669   Вызывает UnregisterActorDescriptor(ExistingActorDesc->Get())
670   Вызывает ExistingActorDesc->Reset()
671   Возвращает true
674 Возвращает false
```

<a id="sym-1361260"></a>

## UActorDescContainer::ShouldRegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 677 · function

```
bool UActorDescContainer::ShouldRegisterDelegates() const
```

AST · строки 677–680

```
679 Возвращает GEditor && !IsTemplate() && !IsRunningCookCommandlet()
```

<a id="sym-1361261"></a>

## UActorDescContainer::RegisterEditorDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 682 · function

```
void UActorDescContainer::RegisterEditorDelegates()
```

AST · строки 682–695

```
684 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainer::RegisterEditorDelegates)
686 Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &UActorDescContainer::OnObjectPreSave)
687 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UActorDescContainer::OnObjectsReplaced)
688 Вызывает FEditorDelegates::OnPackageDeleted.AddUObject(this, &UActorDescContainer::OnPackageDeleted)
689 Вызывает FEditorDelegates::OnEditorActorReplaced.AddUObject(this, &UActorDescContainer::OnEditorActorReplaced)
691 Объявляет — FWorldPartitionClassDescRegistry& ClassDescRegistry = FWorldPartitionClassDescRegistry::Get();
692 Вызывает ClassDescRegistry.OnClassDescriptorUpdated().AddUObject(this, &UActorDescContainer::OnClassDescriptorUpdated)
694 Вызывает UDeletedObjectPlaceholder::OnObjectCreated.AddUObject(this, &UActorDescContainer::OnDeletedObjectPlaceholderCreated)
```

<a id="sym-1361262"></a>

## UActorDescContainer::UnregisterEditorDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 697 · function

```
void UActorDescContainer::UnregisterEditorDelegates()
```

AST · строки 697–712

```
699 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainer::UnregisterEditorDelegates)
701 Вызывает FCoreUObjectDelegates::OnObjectPreSave.RemoveAll(this)
702 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
703 Вызывает FEditorDelegates::OnPackageDeleted.RemoveAll(this)
704 Вызывает FEditorDelegates::OnEditorActorReplaced.RemoveAll(this)
706 Вызывает FEditorDelegates::OnPackageDeleted.RemoveAll(this)
708 Объявляет — FWorldPartitionClassDescRegistry& ClassDescRegistry = FWorldPartitionClassDescRegistry::Get();
709 Вызывает ClassDescRegistry.OnClassDescriptorUpdated().RemoveAll(this)
711 Вызывает UDeletedObjectPlaceholder::OnObjectCreated.RemoveAll(this)
```

<a id="sym-1361263"></a>

## UActorDescContainer::OnActorDescAdded

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 714 · function

```
void UActorDescContainer::OnActorDescAdded(FWorldPartitionActorDesc * NewActorDesc)
```

Передаёт управление OnActorDescAddedEvent.Broadcast с аргументами NewActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает OnActorDescAddedEvent.Broadcast(NewActorDesc)
```

<a id="sym-1361264"></a>

## UActorDescContainer::OnActorDescRemoved

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 719 · function

```
void UActorDescContainer::OnActorDescRemoved(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescRemovedEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает OnActorDescRemovedEvent.Broadcast(ActorDesc)
```

<a id="sym-1361265"></a>

## UActorDescContainer::OnActorDescPreUpdate

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 724 · function

```
void UActorDescContainer::OnActorDescPreUpdate(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescPreUpdateEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 724–728

```
727 Вызывает OnActorDescPreUpdateEvent.Broadcast(ActorDesc)
```

<a id="sym-1361266"></a>

## UActorDescContainer::OnActorDescUpdating

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 730 · function

```
void UActorDescContainer::OnActorDescUpdating(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescUpdatingEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 730–734

```
733 Вызывает OnActorDescUpdatingEvent.Broadcast(ActorDesc)
```

<a id="sym-1361267"></a>

## UActorDescContainer::OnActorDescUpdated

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 736 · function

```
void UActorDescContainer::OnActorDescUpdated(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescUpdatedEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 736–740

```
739 Вызывает OnActorDescUpdatedEvent.Broadcast(ActorDesc)
```

<a id="sym-1361268"></a>

## UActorDescContainer::AddChildActorToParentMap

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 742 · function

```
void UActorDescContainer::AddChildActorToParentMap(FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 742–749

```
744 Объявляет — FGuid ParentActorGuid = ActorDesc->GetParentActor();
745 Если (ParentActorGuid.IsValid())
747   Вызывает ParentActorToChildrenMap.FindOrAdd(ParentActorGuid).Add(ActorDesc->GetGuid())
```

<a id="sym-1361269"></a>

## UActorDescContainer::RemoveChildActorFromParentMap

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 751 · function

```
void UActorDescContainer::RemoveChildActorFromParentMap(FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 751–765

```
753 Объявляет — FGuid ParentActorGuid = ActorDesc->GetParentActor();
754 Если (ParentActorGuid.IsValid())
756   Если (TSet<FGuid>* ChildActors = ParentActorToChildrenMap.Find(ParentActorGuid))
758     Вызывает ChildActors->Remove(ActorDesc->GetGuid())
759     Если (ChildActors->IsEmpty())
761       Вызывает ParentActorToChildrenMap.Remove(ParentActorGuid)
```

<a id="sym-1361270"></a>

## UActorDescContainer::ForEachChildActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 767 · function

```
void UActorDescContainer::ForEachChildActorDesc(const FGuid & InActorGuid,TFunctionRef<void (const FGuid &)> InFunc)
```

AST · строки 767–799

```
769 Объявляет — TSet<FGuid> CycleDetector;
771 Объявляет — TFunction<void(const FGuid&)> ForEachChildActorDescInternal = [&ForEachChildActorDescInternal, Func = InFunc, &CycleDetector, this](const FGuid& ActorGuid) { bool bAlreadyVisited = false; CycleDetector.Add(ActorGuid, &bAlreadyVisited); if (bAlreadyVisited) { // Each actor can have at most one parent, which means that it can appear on at most one Children list in ParentActorToChildrenMap. // Because of that, reaching the same actor twice, in one series of PropagateActorToWorldUpdate calls, means that we found a cycle. // That can happen when the actor currently being saved becomes a descendant of one of its ex-descendants // and that ex-descendant actor is not saved yet. In that case we can break the cycle here and stop propagating updates. // They'll be properly propagated once the "ex-descendant" actor mentioned above gets saved. return; } if (const TSet<FGuid>* Children = ParentActorToChildrenMap.Find(ActorGuid)) { for (const FGuid& ChildGuid : *Children) { if (ensure(ChildGuid.IsValid())) { Func(ChildGuid); ForEachChildActorDescInternal(ChildGuid); } } } };
798 Вызывает ForEachChildActorDescInternal(InActorGuid)
```

<a id="sym-1361271"></a>

## UActorDescContainer::ForEachChildActorDesc::__anon8dcf17c40402

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 772 · function

```
UActorDescContainer::ForEachChildActorDesc::__anon8dcf17c40402(const FGuid& ActorGuid)
```

Лямбда AST · строки 772–796

```
771 Захват лямбды — [&ForEachChildActorDescInternal, Func = InFunc, &CycleDetector, this]
773 Объявляет — bool bAlreadyVisited = false;
774 Вызывает CycleDetector.Add(ActorGuid, &bAlreadyVisited)
775 Если (bAlreadyVisited)
782   Завершает вызов без значения
785 Если (const TSet<FGuid>* Children = ParentActorToChildrenMap.Find(ActorGuid))
787   Перебор — for (const FGuid& ChildGuid : *Children)
789     Если (ensure(ChildGuid.IsValid()))
791       Вызывает Func(ChildGuid)
792       Вызывает ForEachChildActorDescInternal(ChildGuid)
```

<a id="sym-1361272"></a>

## UActorDescContainer::PropagateActorToWorldUpdate

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 801 · function

```
void UActorDescContainer::PropagateActorToWorldUpdate(FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 801–815

```
803 Вызывает ForEachChildActorDesc(ActorDesc->GetGuid(), [this](const FGuid& ChildActorGuid) { if (FWorldPartitionActorDesc* ChildActor = GetActorDesc(ChildActorGuid)) { UpdateActorDesc(ChildActor, [](FWorldPartitionActorDesc* ActorDesc) { ActorDesc->UpdateActorToWorld(); } ); } })
```

<a id="sym-1361273"></a>

## UActorDescContainer::PropagateActorToWorldUpdate::__anon8dcf17c40502

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 804 · function

```
UActorDescContainer::PropagateActorToWorldUpdate::__anon8dcf17c40502(const FGuid& ChildActorGuid)
```

Лямбда AST · строки 804–814

```
803 Захват лямбды — [this]
805 Если (FWorldPartitionActorDesc* ChildActor = GetActorDesc(ChildActorGuid))
807   Вызывает UpdateActorDesc(ChildActor, [](FWorldPartitionActorDesc* ActorDesc) { ActorDesc->UpdateActorToWorld(); } )
```

<a id="sym-1361274"></a>

## UActorDescContainer::PropagateActorToWorldUpdate::__anon8dcf17c40502::__anon8dcf17c40602

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainer.cpp, строка 809 · function

```
UActorDescContainer::PropagateActorToWorldUpdate::__anon8dcf17c40502::__anon8dcf17c40602(FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 809–811

```
808 Захват лямбды — []
810 Вызывает ActorDesc->UpdateActorToWorld()
```

<a id="sym-1361275"></a>

## UActorDescContainerInstance::GetContainerPackageNameFromWorld

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 22 · function

```
FName UActorDescContainerInstance::GetContainerPackageNameFromWorld(UWorld * InWorld)
```

AST · строки 22–31

```
24 Вызывает check(InWorld)
27 Объявляет — UPackage* ContainerPackage = InWorld->PersistentLevel->GetOutermost();
30 Возвращает ContainerPackage->GetLoadedPath().GetPackageFName().IsNone() ? ContainerPackage->GetFName() : ContainerPackage->GetLoadedPath().GetPackageFName()
```

<a id="sym-1361276"></a>

## UActorDescContainerInstance::RegisterContainer

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 33 · function

```
void UActorDescContainerInstance::RegisterContainer(const FInitializeParams & InParams)
```

AST · строки 33–46

```
35 Объявляет — UActorDescContainer::FInitializeParams ContainerInitParams(InParams.ContainerPackageName);
36 Записывает в ContainerInitParams.FilterActorDesc значение [&InParams](const FWorldPartitionActorDesc* InActorDesc) -> bool { return !InParams.FilterActorDescFunc || InParams.FilterActorDescFunc(InActorDesc); }
40 Записывает в ContainerInitParams.ContentBundleGuid значение InParams.ContentBundleGuid
41 Записывает в ContainerInitParams.ExternalDataLayerAsset значение InParams.ExternalDataLayerAsset
42 Записывает в ContainerInitParams.bShouldRegisterEditorDeletages значение InParams.bShouldRegisterEditorDeletages
43 Записывает в ContainerInitParams.bShouldGatherInternalActors значение InParams.bShouldGatherInternalActors
45 Вызывает SetContainer(UActorDescContainerSubsystem::GetChecked().RegisterContainer(ContainerInitParams))
```

<a id="sym-1361277"></a>

## UActorDescContainerInstance::RegisterContainer::__anon9399c8f90102

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 37 · function

```
bool UActorDescContainerInstance::RegisterContainer::__anon9399c8f90102(const FWorldPartitionActorDesc* InActorDesc)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&InParams]
38 Возвращает !InParams.FilterActorDescFunc || InParams.FilterActorDescFunc(InActorDesc)
```

<a id="sym-1361278"></a>

## UActorDescContainerInstance::UnregisterContainer

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 48 · function

```
void UActorDescContainerInstance::UnregisterContainer()
```

AST · строки 48–55

```
50 Если (!IsEngineExitRequested())
52   Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(Container)
54 Записывает в Container значение nullptr
```

<a id="sym-1361279"></a>

## UActorDescContainerInstance::OnContainerReplaced

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 57 · function

```
void UActorDescContainerInstance::OnContainerReplaced(UActorDescContainer * InOldContainer,UActorDescContainer * InNewContainer)
```

AST · строки 57–73

```
59 Если (ChildContainerInstances.Num())
61   Объявляет — TMap<FGuid, TObjectPtr<UActorDescContainerInstance>> CopyChildContainerInstances(ChildContainerInstances);
62   Перебор — for (auto& [ContainerGuid, ContainerInstance] : CopyChildContainerInstances)
64     Если (ContainerInstance->GetContainer() == InOldContainer)
66       Объявляет — FWorldPartitionActorDescInstance* ContainerDescInstance = GetActorDescInstance(ContainerGuid);
67       Вызывает check(ContainerDescInstance)
68       Вызывает ContainerDescInstance->UpdateChildContainerInstance()
69       Вызывает check(ContainerDescInstance->GetChildContainerInstance()->GetContainer() == InNewContainer)
```

<a id="sym-1361280"></a>

## UActorDescContainerInstance::Initialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 75 · function

```
void UActorDescContainerInstance::Initialize(const FInitializeParams & InParams)
```

AST · строки 75–189

```
77 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainerInstance::Initialize)
79 Объявляет — FName OuterWorldContainerPackageName;
81 Записывает в Transform значение InParams.Transform
82 Записывает в ContainerActorGuid значение InParams.ContainerActorGuid
84 Если (InParams.ContainerActorGuid.IsValid())
88   Записывает в ContainerID значение FActorContainerID(InParams.ParentContainerInstance ? InParams.ParentContainerInstance->GetContainerID() : FActorContainerID(), InParams.ContainerActorGuid)
89   Записывает в ParentContainerInstance значение InParams.ParentContainerInstance
93 Объявляет — UWorld* OuterWorld = GetOuterWorldPartition() ? GetTypedOuter<UWorld>() : nullptr;
94 Объявляет — bool bIsInstanced = false;
95 Объявляет — FString SourceWorldPath, RemappedWorldPath;
97 Объявляет — const FString OuterWorldPackageNameStr = OuterWorld ? OuterWorld->GetPackage()->GetFName().ToString() : FString();
99 Если (OuterWorld)
102   Записывает в OuterWorldContainerPackageName значение GetContainerPackageNameFromWorld(OuterWorld)
109   Записывает в bIsInstanced значение OuterWorld->GetSoftObjectPathMapping(SourceWorldPath, RemappedWorldPath)
111   Если (bIsInstanced)
113     Записывает в SourceWorldContainerPath значение SourceWorldPath
114     Записывает в WorldContainerPath значение RemappedWorldPath
116     Записывает в InstancingContext значение FLinkerInstancingContext()
117     Вызывает InstancingContext->AddPackageMapping(OuterWorldContainerPackageName, OuterWorld->GetPackage()->GetFName())
120     Вызывает InstancingContext->AddPathMapping( FSoftObjectPath(*FString::Format(TEXT("{0}.{1}"), { OuterWorldContainerPackageName.ToString(), FPackageName::GetShortName(OuterWorldContainerPackageName) })), FSoftObjectPath(OuterWorld) )
127 Вызывает RegisterContainer(InParams)
128 Вызывает check(Container)
131 Если (bIsInstanced)
135   Перебор — for (const FAssetData& InvalidActor : Container->InvalidActors)
137     Вызывает InstancingContext->AddPackageMapping(InvalidActor.PackageName, NAME_None)
142 Цикл — for (FActorDescList::TIterator<> It(Container); It; ++It)
144   Объявляет — FWorldPartitionActorDescInstance ActorDescInstance = CreateActorDescInstance(*It);
145   Если (bIsInstanced)
147     Объявляет — const FString LongActorPackageName = It->GetActorPackage().ToString();
148     Объявляет — const FString InstancedName = ULevel::GetExternalActorPackageInstanceName(OuterWorldPackageNameStr, LongActorPackageName);
150     Если (LongActorPackageName != OuterWorldContainerPackageName)
152       Вызывает InstancingContext->AddPackageMapping(*LongActorPackageName, *InstancedName)
154     Записывает в ActorDescInstance.ActorPath значение It->GetActorSoftPath().ToString().Replace(*SourceWorldPath, *RemappedWorldPath)
157   Вызывает AddActorDescInstance(MoveTemp(ActorDescInstance))
160 Если (InParams.OnInitializedFunc)
162   Вызывает InParams.OnInitializedFunc(this)
165 Вызывает OnActorDescContainerInstanceInitialized.Broadcast(this)
168 Если (InParams.bCreateContainerInstanceHierarchy)
170   Записывает в bCreateChildContainerHierarchy значение true
171   Цикл — for (UActorDescContainerInstance::TIterator<> It(this); It; ++It)
173     Если (It->IsChildContainerInstance())
175       Вызывает It->RegisterChildContainerInstance()
181 Записывает в bRegisteredDelegates значение InParams.bShouldRegisterEditorDeletages && ShouldRegisterDelegates()
183 Если (bRegisteredDelegates)
185   Вызывает RegisterDelegates()
188 Записывает в bIsInitialized значение true
```

<a id="sym-1361281"></a>

## UActorDescContainerInstance::OnRegisterChildContainerInstance

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 191 · function

```
void UActorDescContainerInstance::OnRegisterChildContainerInstance(const FGuid & InActorGuid,UActorDescContainerInstance * InChildContainerInstance)
```

AST · строки 191–196

```
193 Вызывает check(bCreateChildContainerHierarchy)
194 Вызывает check(!ChildContainerInstances.Contains(InActorGuid))
195 Вызывает ChildContainerInstances.Add(InActorGuid, InChildContainerInstance)
```

<a id="sym-1361282"></a>

## UActorDescContainerInstance::OnUnregisterChildContainerInstance

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 198 · function

```
void UActorDescContainerInstance::OnUnregisterChildContainerInstance(const FGuid & InActorGuid)
```

AST · строки 198–203

```
200 Вызывает check(bCreateChildContainerHierarchy)
201 Вызывает check(ChildContainerInstances.Contains(InActorGuid))
202 Вызывает ChildContainerInstances.Remove(InActorGuid)
```

<a id="sym-1361283"></a>

## UActorDescContainerInstance::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 205 · function

```
void UActorDescContainerInstance::Uninitialize()
```

AST · строки 205–241

```
209 Вызывает check(!FWorldPartitionLoadingContext::IsDeferringRawObjects())
211 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
213 Записывает в bIsInitialized значение false
215 Если (bRegisteredDelegates)
217   Вызывает UnregisterDelegates()
218   Записывает в bRegisteredDelegates значение false
221 Перебор — for (TUniquePtr<FWorldPartitionActorDescInstance>& ActorDescInstancePtr : ActorDescList)
223   Если (ActorDescInstancePtr.IsValid())
225     Если (ActorDescInstancePtr->GetHardRefCount())
227       Если (OuterWorld && !OuterWorld->IsBeingCleanedUp())
230         Объявляет — FWorldPartitionReference LastReference(ActorDescInstancePtr.Get());
234     Вызывает RemoveActorDescInstance(&ActorDescInstancePtr)
237 Вызывает check(ChildContainerInstances.IsEmpty())
239 Вызывает UnregisterContainer()
240 Записывает в Container значение nullptr
```

<a id="sym-1361284"></a>

## UActorDescContainerInstance::ShouldRegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 243 · function

```
bool UActorDescContainerInstance::ShouldRegisterDelegates() const
```

AST · строки 243–249

```
246 Объявляет — const UWorldPartition* WorldPartition = GetOuterWorldPartition();
247 Объявляет — const UWorld* OwningWorld = WorldPartition ? WorldPartition->GetWorld() : nullptr;
248 Возвращает (!OwningWorld || !OwningWorld->IsGameWorld()) && !IsRunningCookCommandlet()
```

<a id="sym-1361285"></a>

## UActorDescContainerInstance::RegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 251 · function

```
void UActorDescContainerInstance::RegisterDelegates()
```

AST · строки 251–283

```
253 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainerInstance::RegisterDelegates)
255 Вызывает check(Container)
258 Если (GetOuterWorldPartition())
260   Вызывает Container->OnObjectsReplacedEvent.AddUObject(this, &UActorDescContainerInstance::OnObjectsReplaced)
261   Вызывает Container->OnEditorActorReplacedEvent.AddUObject(this, &UActorDescContainerInstance::OnEditorActorReplaced)
265 Если (bCreateChildContainerHierarchy)
267   Вызывает UActorDescContainerSubsystem::GetChecked().ContainerReplaced().AddUObject(this, &UActorDescContainerInstance::OnContainerReplaced)
271 Если (!GetInstancingContext())
273   Вызывает Container->OnActorDescAddedEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescAdded)
278 Вызывает Container->OnActorDescRemovedEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescRemoved)
280 Вызывает Container->OnActorDescPreUpdateEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescPreUpdate)
281 Вызывает Container->OnActorDescUpdatingEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescUpdating)
282 Вызывает Container->OnActorDescUpdatedEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescUpdated)
```

<a id="sym-1361286"></a>

## UActorDescContainerInstance::UnregisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 285 · function

```
void UActorDescContainerInstance::UnregisterDelegates()
```

AST · строки 285–302

```
287 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorDescContainerInstance::UnregisterDelegates)
289 Вызывает check(Container)
290 Вызывает Container->OnObjectsReplacedEvent.RemoveAll(this)
291 Вызывает Container->OnEditorActorReplacedEvent.RemoveAll(this)
292 Вызывает Container->OnActorDescAddedEvent.RemoveAll(this)
293 Вызывает Container->OnActorDescRemovedEvent.RemoveAll(this)
294 Вызывает Container->OnActorDescPreUpdateEvent.RemoveAll(this)
295 Вызывает Container->OnActorDescUpdatingEvent.RemoveAll(this)
296 Вызывает Container->OnActorDescUpdatedEvent.RemoveAll(this)
298 Если (UActorDescContainerSubsystem* ActorDescContainerSubsystem = UActorDescContainerSubsystem::Get())
300   Вызывает ActorDescContainerSubsystem->ContainerReplaced().RemoveAll(this)
```

<a id="sym-1361287"></a>

## UActorDescContainerInstance::GetActorDescInstancePtr

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 304 · function

```
TUniquePtr<FWorldPartitionActorDescInstance> * UActorDescContainerInstance::GetActorDescInstancePtr(const FGuid & InActorGuid) const
```

AST · строки 304–312

```
306 Если (TUniquePtr<FWorldPartitionActorDescInstance>* const* ActorDescInstancePtr = ActorsByGuid.Find(InActorGuid))
308   Возвращает *ActorDescInstancePtr
311 Возвращает nullptr
```

<a id="sym-1361288"></a>

## UActorDescContainerInstance::GetActorDescInstance

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 314 · function

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstance(const FGuid & InActorGuid) const
```

AST · строки 314–322

```
316 Если (TUniquePtr<FWorldPartitionActorDescInstance>* ActorDescInstancePtr = GetActorDescInstancePtr(InActorGuid))
318   Возвращает ActorDescInstancePtr->Get()
321 Возвращает nullptr
```

<a id="sym-1361289"></a>

## UActorDescContainerInstance::GetActorDescInstanceChecked

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 324 · function

```
FWorldPartitionActorDescInstance & UActorDescContainerInstance::GetActorDescInstanceChecked(const FGuid & InActorGuid) const
```

Границы Ctags · строки 324–329

```
326 Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = GetActorDescInstance(InActorGuid);
327 Вызывает check(ActorDescInstance)
328 Возвращает *ActorDescInstance
```

<a id="sym-1361290"></a>

## UActorDescContainerInstance::GetActorDescInstanceByPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 331 · function

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByPath(const FString & ActorPath) const
```

AST · строки 331–339

```
333 Если (const FWorldPartitionActorDesc* ActorDesc = GetContainer()->GetActorDescByPath(ActorPath))
335   Возвращает GetActorDescInstance(ActorDesc->GetGuid())
338 Возвращает nullptr
```

<a id="sym-1361291"></a>

## UActorDescContainerInstance::GetActorDescInstanceByPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 341 · function

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByPath(const FSoftObjectPath & ActorPath) const
```

AST · строки 341–349

```
343 Если (const FWorldPartitionActorDesc* ActorDesc = GetContainer()->GetActorDescByPath(ActorPath))
345   Возвращает GetActorDescInstance(ActorDesc->GetGuid())
348 Возвращает nullptr
```

<a id="sym-1361292"></a>

## UActorDescContainerInstance::GetActorDescInstanceByName

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 351 · function

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByName(FName ActorName) const
```

AST · строки 351–359

```
353 Если (const FWorldPartitionActorDesc* ActorDesc = GetContainer()->GetActorDescByName(ActorName))
355   Возвращает GetActorDescInstance(ActorDesc->GetGuid())
358 Возвращает nullptr
```

<a id="sym-1361293"></a>

## UActorDescContainerInstance::IsActorDescHandled

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 361 · function

```
bool UActorDescContainerInstance::IsActorDescHandled(const AActor * Actor) const
```

AST · строки 361–380

```
363 Если (Container->IsActorDescHandled(Actor))
365   Возвращает true
369 Если (!Actor->GetContentBundleGuid().IsValid() && !GetContentBundleGuid().IsValid() && GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated) && GetPackage()->GetName() != GetContainerPackage())
374   Объявляет — const FString ActorPackageName = Actor->GetPackage()->GetName();
375   Объявляет — const FString ExternalActorPath = ULevel::GetExternalActorsPath(GetPackage()->GetName()) / TEXT("");
376   Возвращает ActorPackageName.StartsWith(ExternalActorPath)
379 Возвращает false
```

<a id="sym-1361294"></a>

## UActorDescContainerInstance::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 382 · function

```
FWorldPartitionActorDesc * UActorDescContainerInstance::GetActorDesc(const FGuid & InActorGuid) const
```

Возвращает результат Container->GetActorDesc с аргументами InActorGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Container->GetActorDesc(InActorGuid)
```

<a id="sym-1361295"></a>

## UActorDescContainerInstance::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 387 · function

```
FWorldPartitionActorDesc * UActorDescContainerInstance::GetActorDescChecked(const FGuid & InActorGuid) const
```

AST · строки 387–392

```
389 Объявляет — FWorldPartitionActorDesc* ActorDesc = Container->GetActorDesc(InActorGuid);
390 Вызывает check(ActorDesc)
391 Возвращает ActorDesc
```

<a id="sym-1361296"></a>

## UActorDescContainerInstance::SetContainerPackage

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 394 · function

```
void UActorDescContainerInstance::SetContainerPackage(FName InContainerPackageName)
```

AST · строки 394–408

```
396 Если (GetInstancingContext())
398   Вызывает InstancingContext.Reset()
401   Если (bRegisteredDelegates)
403     Вызывает Container->OnActorDescAddedEvent.AddUObject(this, &UActorDescContainerInstance::OnActorDescAdded)
407 Вызывает UActorDescContainerSubsystem::GetChecked().SetContainerPackage(Container, InContainerPackageName)
```

<a id="sym-1361297"></a>

## UActorDescContainerInstance::GetContainerPackage

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 410 · function

```
FName UActorDescContainerInstance::GetContainerPackage() const
```

Возвращает результат Container->GetContainerPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает Container->GetContainerPackage()
```

<a id="sym-1361298"></a>

## UActorDescContainerInstance::GetContentBundleGuid

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 415 · function

```
FGuid UActorDescContainerInstance::GetContentBundleGuid() const
```

Возвращает результат Container->GetContentBundleGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает Container->GetContentBundleGuid()
```

<a id="sym-1361299"></a>

## UActorDescContainerInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 420 · function

```
const UExternalDataLayerAsset * UActorDescContainerInstance::GetExternalDataLayerAsset() const
```

Возвращает результат Container->GetExternalDataLayerAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает Container->GetExternalDataLayerAsset()
```

<a id="sym-1361300"></a>

## UActorDescContainerInstance::HasExternalContent

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 425 · function

```
bool UActorDescContainerInstance::HasExternalContent() const
```

Возвращает результат Container->HasExternalContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает Container->HasExternalContent()
```

<a id="sym-1361301"></a>

## UActorDescContainerInstance::GetExternalActorPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 430 · function

```
FString UActorDescContainerInstance::GetExternalActorPath() const
```

Возвращает результат Container->GetExternalActorPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Container->GetExternalActorPath()
```

<a id="sym-1361302"></a>

## UActorDescContainerInstance::GetExternalObjectPath

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 435 · function

```
FString UActorDescContainerInstance::GetExternalObjectPath() const
```

Возвращает результат Container->GetExternalObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает Container->GetExternalObjectPath()
```

<a id="sym-1361303"></a>

## UActorDescContainerInstance::AddActor

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 440 · function

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::AddActor(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 440–446

```
443 Вызывает check(!InstancingContext.IsSet())
445 Возвращает AddActorDescInstance(CreateActorDescInstance(InActorDesc))
```

<a id="sym-1361304"></a>

## UActorDescContainerInstance::AddActorDescInstance

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 448 · function

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::AddActorDescInstance(FWorldPartitionActorDescInstance && InActorDescInstance)
```

AST · строки 448–460

```
450 Вызывает check(InActorDescInstance.GetActorDesc())
452 Объявляет — FWorldPartitionActorDescInstance* NewActorDescInstance = new FWorldPartitionActorDescInstance(MoveTemp(InActorDescInstance));
453 Вызывает check(NewActorDescInstance->IsValid())
455 Вызывает AddActorDescriptor(NewActorDescInstance)
457 Вызывает OnActorDescInstanceAddedToContainer.Broadcast(this, NewActorDescInstance)
459 Возвращает NewActorDescInstance
```

<a id="sym-1361305"></a>

## UActorDescContainerInstance::RemoveActor

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 462 · function

```
void UActorDescContainerInstance::RemoveActor(const FGuid & InActorGuid)
```

AST · строки 462–474

```
464 Если (TUniquePtr<FWorldPartitionActorDescInstance>* ActorDescInstance = GetActorDescriptor(InActorGuid))
466   Если (UWorldPartition* WorldPartition = GetOuterWorldPartition())
468     Вызывает WorldPartition->OnActorDescInstanceRemoved(ActorDescInstance->Get())
471   Вызывает OnActorDescInstanceRemovedEvent.Broadcast(ActorDescInstance->Get())
472   Вызывает RemoveActorDescInstance(ActorDescInstance)
```

<a id="sym-1361306"></a>

## UActorDescContainerInstance::RemoveActorDescInstance

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 476 · function

```
void UActorDescContainerInstance::RemoveActorDescInstance(TUniquePtr<FWorldPartitionActorDescInstance> * InActorDescInstance)
```

AST · строки 476–498

```
478 Вызывает check(InActorDescInstance && InActorDescInstance->IsValid())
480 Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = InActorDescInstance->Get();
482 Вызывает OnActorDescInstanceRemovedFromContainer.Broadcast(this, ActorDescInstance)
484 Если (bCreateChildContainerHierarchy && ActorDescInstance->IsChildContainerInstance())
486   Вызывает ActorDescInstance->UnregisterChildContainerInstance()
487   Вызывает check(!ChildContainerInstances.Contains(ActorDescInstance->GetGuid()))
492 Вызывает FWorldPartitionLoadingContext::CancelOperationIfAny(ActorDescInstance)
494 Вызывает RemoveActorDescriptor(ActorDescInstance)
496 Вызывает InActorDescInstance->Get()->Invalidate()
497 Вызывает InActorDescInstance->Reset()
```

<a id="sym-1361307"></a>

## UActorDescContainerInstance::GetInstancingContext

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 500 · function

```
const FLinkerInstancingContext * UActorDescContainerInstance::GetInstancingContext() const
```

Возвращает результат InstancingContext.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает InstancingContext.GetPtrOrNull()
```

<a id="sym-1361308"></a>

## UActorDescContainerInstance::GetTransform

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 505 · function

```
const FTransform & UActorDescContainerInstance::GetTransform() const
```

Границы Ctags · строки 505–522

```
508 Если (UWorldPartition* WorldPartition = GetOuterWorldPartition())
511   Если (GetWorld()->IsGameWorld())
513     Вызывает check(GetContainerID().IsMainContainer())
514     Возвращает FTransform::Identity
517   Возвращает WorldPartition->GetInstanceTransform()
521 Возвращает Transform.IsSet() ? Transform.GetValue() : FTransform::Identity
```

<a id="sym-1361309"></a>

## UActorDescContainerInstance::GetTopWorldPartition

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 524 · function

```
UWorldPartition * UActorDescContainerInstance::GetTopWorldPartition() const
```

AST · строки 524–527

```
526 Возвращает GetTypedOuter<UWorldPartition>()
```

<a id="sym-1361310"></a>

## UActorDescContainerInstance::GetOuterWorldPartition

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 529 · function

```
UWorldPartition * UActorDescContainerInstance::GetOuterWorldPartition() const
```

AST · строки 529–532

```
531 Возвращает Cast<UWorldPartition>(GetOuter())
```

<a id="sym-1361311"></a>

## UActorDescContainerInstance::LoadAllActors

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 534 · function

```
void UActorDescContainerInstance::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

AST · строки 534–542

```
536 Объявляет — FWorldPartitionLoadingContext::FDeferred LoadingContext;
537 Вызывает OutReferences.Reserve(OutReferences.Num() + ActorsByGuid.Num())
538 Цикл — for (UActorDescContainerInstance::TIterator<> Iterator(this); Iterator; ++Iterator)
540   Вызывает OutReferences.Emplace(this, Iterator->GetGuid())
```

<a id="sym-1361312"></a>

## UActorDescContainerInstance::OnObjectsReplaced

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 544 · function

```
void UActorDescContainerInstance::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewObjectMap)
```

AST · строки 544–554

```
547 Перебор — for (auto [OldObject, NewObject] : InOldToNewObjectMap)
549   Если (AActor* OldActor = Cast<AActor>(OldObject))
551     Вызывает OnEditorActorReplaced(OldActor, Cast<AActor>(NewObject))
```

<a id="sym-1361313"></a>

## UActorDescContainerInstance::OnEditorActorReplaced

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 556 · function

```
void UActorDescContainerInstance::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

AST · строки 556–569

```
559 Если (Container->ShouldHandleActorEvent(InOldActor, InstancingContext.GetPtrOrNull() != nullptr))
563   Если (FWorldPartitionActorDescInstance* ActorDescInstance = GetActorDescInstance(InOldActor->GetActorGuid()); ActorDescInstance && ActorDescInstance->ActorPtr == InOldActor)
565     Вызывает FWorldPartitionActorDescUtils::ReplaceActorDescriptorPointerFromActor(InOldActor, InNewActor, ActorDescInstance)
566     Вызывает OnActorReplacedEvent.Broadcast(ActorDescInstance)
```

<a id="sym-1361314"></a>

## UActorDescContainerInstance::OnActorDescAdded

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 571 · function

```
void UActorDescContainerInstance::OnActorDescAdded(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 571–593

```
573 Объявляет — FWorldPartitionActorDescInstance* NewActorDescInstance = AddActor(InActorDesc);
575 Если (bCreateChildContainerHierarchy && NewActorDescInstance->IsChildContainerInstance())
577   Вызывает NewActorDescInstance->RegisterChildContainerInstance()
580 Если (UWorldPartition* WorldPartition = GetOuterWorldPartition())
582   Вызывает WorldPartition->OnActorDescInstanceAdded(NewActorDescInstance)
584 Иначе
584   Если (UWorldPartition* TopWorldPartition = GetTopWorldPartition())
586     Если (const UDataLayerManager* ResolvingDataLayerManager = TopWorldPartition->GetResolvingDataLayerManager())
588       Вызывает ResolvingDataLayerManager->ResolveActorDescInstanceDataLayers(NewActorDescInstance)
592 Вызывает OnActorDescInstanceAddedEvent.Broadcast(NewActorDescInstance)
```

<a id="sym-1361315"></a>

## UActorDescContainerInstance::OnActorDescRemoved

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 595 · function

```
void UActorDescContainerInstance::OnActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 595–598

```
597 Вызывает RemoveActor(InActorDesc->GetGuid())
```

<a id="sym-1361316"></a>

## UActorDescContainerInstance::OnActorDescPreUpdate

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 600 · function

```
void UActorDescContainerInstance::OnActorDescPreUpdate(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 600–624

```
605 Если (TUniquePtr<FWorldPartitionActorDescInstance>* ActorDescInstanceUniquePtr = GetActorDescInstancePtr(InActorDesc->GetGuid()))
607   Вызывает check(ActorDescInstanceUniquePtr->IsValid())
608   Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = ActorDescInstanceUniquePtr->Get();
610   Если (bCreateChildContainerHierarchy && ActorDescInstance->IsChildContainerInstance())
612     Вызывает ActorDescInstance->UnregisterChildContainerInstance()
615   Если (UWorldPartition* WorldPartition = GetOuterWorldPartition())
617     Вызывает WorldPartition->OnActorDescInstanceUpdating(ActorDescInstance)
620   Вызывает ActorDescInstance->OnPreUpdate()
622   Вызывает OnActorDescInstanceUpdatingEvent.Broadcast(ActorDescInstance)
```

<a id="sym-1361317"></a>

## UActorDescContainerInstance::OnActorDescUpdating

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 626 · function

```
void UActorDescContainerInstance::OnActorDescUpdating(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 626–636

```
629 Если (TUniquePtr<FWorldPartitionActorDescInstance>* ActorDescInstance = GetActorDescInstancePtr(InActorDesc->GetGuid()))
631   Вызывает check(ActorDescInstance->IsValid())
634   Вызывает ActorDescInstance->Get()->UpdateActorDesc(InActorDesc)
```

<a id="sym-1361318"></a>

## UActorDescContainerInstance::OnActorDescUpdated

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerInstance.cpp, строка 638 · function

```
void UActorDescContainerInstance::OnActorDescUpdated(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 638–665

```
641 Если (TUniquePtr<FWorldPartitionActorDescInstance>* ActorDescInstance = GetActorDescInstancePtr(InActorDesc->GetGuid()))
643   Вызывает check(ActorDescInstance->IsValid())
646   Если (bCreateChildContainerHierarchy && ActorDescInstance->Get()->IsChildContainerInstance())
648     Вызывает ActorDescInstance->Get()->RegisterChildContainerInstance()
651   Если (UWorldPartition* WorldPartition = GetOuterWorldPartition())
653     Вызывает WorldPartition->OnActorDescInstanceUpdated(ActorDescInstance->Get())
655   Иначе
655     Если (UWorldPartition* TopWorldPartition = GetTopWorldPartition())
657       Если (const UDataLayerManager* ResolvingDataLayerManager = TopWorldPartition->GetResolvingDataLayerManager())
659         Вызывает ResolvingDataLayerManager->ResolveActorDescInstanceDataLayers(ActorDescInstance->Get())
663   Вызывает OnActorDescInstanceUpdatedEvent.Broadcast(ActorDescInstance->Get())
```

<a id="sym-1361319"></a>

## UActorDescContainerSubsystem::Get

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 11 · function

```
UActorDescContainerSubsystem * UActorDescContainerSubsystem::Get()
```

AST · строки 11–19

```
13 Если (!IsEngineExitRequested() && GEngine)
15   Возвращает GEngine->GetEngineSubsystem<UActorDescContainerSubsystem>()
18 Возвращает nullptr
```

<a id="sym-1361320"></a>

## UActorDescContainerSubsystem::GetChecked

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 21 · function

```
UActorDescContainerSubsystem & UActorDescContainerSubsystem::GetChecked()
```

Границы Ctags · строки 21–26

```
23 Объявляет — UActorDescContainerSubsystem* ContainerSubsystem = Get();
24 Вызывает checkf(ContainerSubsystem, TEXT("Failed to get ActorDescContainerSubsystem: IsEngineExitRequested=%d, GEngine=%s"), IsEngineExitRequested() ? 1 : 0, *GetNameSafe(GEngine))
25 Возвращает *Get()
```

<a id="sym-1361321"></a>

## UActorDescContainerSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 28 · function

```
void UActorDescContainerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 28–40

```
30 Вызывает Super::Initialize(Collection)
32 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(FName("AssetRegistry")))
34   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
35   Если (AssetRegistry)
37     Вызывает AssetRegistry->OnAssetCollision_Private().AddUObject(this, &UActorDescContainerSubsystem::OnAssetCollision)
```

<a id="sym-1361322"></a>

## UActorDescContainerSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 42 · function

```
void UActorDescContainerSubsystem::Deinitialize()
```

AST · строки 42–54

```
44 Вызывает Super::Deinitialize()
46 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(FName("AssetRegistry")))
48   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
49   Если (AssetRegistry)
51     Вызывает AssetRegistry->OnAssetCollision_Private().RemoveAll(this)
```

<a id="sym-1361323"></a>

## UActorDescContainerSubsystem::OnAssetCollision

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 56 · function

```
void UActorDescContainerSubsystem::OnAssetCollision(FAssetData & A,FAssetData & B,FAssetData * & Keep)
```

AST · строки 56–84

```
58 Если (A.PackagePath.ToString().Contains(ULevel::GetExternalActorsFolderName()))
60   Объявляет — auto IsMatching = [](const FAssetData& Asset, EActorPackagingScheme PackagingScheme) { const FString AssetPath = ULevel::GetActorPackageName(TEXT(""), PackagingScheme, Asset.GetSoftObjectPath().ToString()); return Asset.PackageName.ToString().EndsWith(AssetPath); };
66   Если (IsMatching(A, EActorPackagingScheme::Reduced) || IsMatching(A, EActorPackagingScheme::Original))
68     Записывает в Keep значение &A
69     Объявляет — FSoftObjectPath ObjectPathB(B.GetOptionalOuterPathName().ToString());
70     Вызывает InvalidMapAssets.FindOrAdd(ObjectPathB.GetAssetPath().GetPackageName()).Add(B)
71     Завершает вызов без значения
74   Если (IsMatching(B, EActorPackagingScheme::Reduced) || IsMatching(A, EActorPackagingScheme::Original))
76     Записывает в Keep значение &B
77     Объявляет — FSoftObjectPath ObjectPathA(A.GetOptionalOuterPathName().ToString());
78     Вызывает InvalidMapAssets.FindOrAdd(ObjectPathA.GetAssetPath().GetPackageName()).Add(A)
79     Завершает вызов без значения
83 Записывает в Keep значение nullptr
```

<a id="sym-1361324"></a>

## UActorDescContainerSubsystem::OnAssetCollision::__anon41e6c4730102

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 61 · function

```
UActorDescContainerSubsystem::OnAssetCollision::__anon41e6c4730102(const FAssetData& Asset, EActorPackagingScheme PackagingScheme)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — []
62 Объявляет — const FString AssetPath = ULevel::GetActorPackageName(TEXT(""), PackagingScheme, Asset.GetSoftObjectPath().ToString());
63 Возвращает Asset.PackageName.ToString().EndsWith(AssetPath)
```

<a id="sym-1361325"></a>

## UActorDescContainerSubsystem::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 86 · function

```
void UActorDescContainerSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 86–93

```
88 Вызывает Super::AddReferencedObjects(InThis, Collector)
90 Объявляет — UActorDescContainerSubsystem* This = CastChecked<UActorDescContainerSubsystem>(InThis);
92 Вызывает This->ContainerManager.AddReferencedObjects(Collector)
```

<a id="sym-1361326"></a>

## UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 95 · function

```
void UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Container. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 95–98

```
97 Вызывает Collector.AddReferencedObject(Container)
```

<a id="sym-1361327"></a>

## UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::UpdateBounds

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 100 · function

```
void UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::UpdateBounds()
```

Границы Ctags · строки 100–123

```
102 Вызывает EditorBounds.Init()
103 Вызывает Bounds.Init()
104 Цикл — for (FActorDescList::TIterator<> ActorDescIt(Container); ActorDescIt; ++ActorDescIt)
106   Если (ActorDescIt->IsMainWorldOnly())
108     Переходит к следующей итерации — continue;
111   Объявляет — FWorldPartitionActorDesc* ActorDesc = Container->GetActorDesc(ActorDescIt->GetGuid());
112   Объявляет — const FBox RuntimeBounds = ActorDesc->GetRuntimeBounds();
113   Если (RuntimeBounds.IsValid)
115     Обновляет Bounds операцией += с RuntimeBounds
117   Объявляет — const FBox ActorDescEditorBounds = ActorDesc->GetEditorBounds();
118   Если (ActorDescEditorBounds.IsValid)
120     Обновляет EditorBounds операцией += с ActorDescEditorBounds
```

<a id="sym-1361328"></a>

## UActorDescContainerSubsystem::FContainerManager::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 125 · function

```
void UActorDescContainerSubsystem::FContainerManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 125–131

```
127 Перебор — for (auto& [Name, ContainerInstance] : RegisteredContainers)
129   Вызывает ContainerInstance.AddReferencedObjects(Collector)
```

<a id="sym-1361329"></a>

## UActorDescContainerSubsystem::FContainerManager::UnregisterContainer

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 133 · function

```
void UActorDescContainerSubsystem::FContainerManager::UnregisterContainer(UActorDescContainer * Container)
```

Границы Ctags · строки 133–143

```
135 Объявляет — FString ContainerName = Container->GetContainerName();
136 Объявляет — FRegisteredContainer& RegisteredContainer = RegisteredContainers.FindChecked(ContainerName);
138 Если (--RegisteredContainer.RefCount == 0)
140   Вызывает RegisteredContainer.Container->Uninitialize()
141   Вызывает RegisteredContainers.FindAndRemoveChecked(ContainerName)
```

<a id="sym-1361330"></a>

## UActorDescContainerSubsystem::FContainerManager::GetContainerBounds

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 145 · function

```
FBox UActorDescContainerSubsystem::FContainerManager::GetContainerBounds(const FString & ContainerName,bool bIsEditorBounds) const
```

Границы Ctags · строки 145–152

```
147 Если (const FRegisteredContainer* RegisteredContainer = RegisteredContainers.Find(ContainerName))
149   Возвращает bIsEditorBounds ? RegisteredContainer->EditorBounds : RegisteredContainer->Bounds
151 Возвращает FBox(ForceInit)
```

<a id="sym-1361331"></a>

## UActorDescContainerSubsystem::FContainerManager::UpdateContainerBounds

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 154 · function

```
void UActorDescContainerSubsystem::FContainerManager::UpdateContainerBounds(const FString & ContainerName)
```

Границы Ctags · строки 154–160

```
156 Если (FRegisteredContainer* RegisteredContainer = RegisteredContainers.Find(ContainerName))
158   Вызывает RegisteredContainer->UpdateBounds()
```

<a id="sym-1361332"></a>

## UActorDescContainerSubsystem::FContainerManager::UpdateContainerBoundsFromPackage

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 162 · function

```
void UActorDescContainerSubsystem::FContainerManager::UpdateContainerBoundsFromPackage(FName ContainerPackage)
```

Границы Ctags · строки 162–171

```
164 Перебор — for (auto& [ContainerName, RegisteredContainer] : RegisteredContainers)
166   Если (RegisteredContainer.Container->GetContainerPackage() == ContainerPackage)
168     Вызывает RegisteredContainer.UpdateBounds()
```

<a id="sym-1361333"></a>

## UActorDescContainerSubsystem::FContainerManager::SetContainerPackage

Source/Runtime/Engine/Private/WorldPartition/ActorDescContainerSubsystem.cpp, строка 173 · function

```
void UActorDescContainerSubsystem::FContainerManager::SetContainerPackage(UActorDescContainer * Container,FName PackageName)
```

Границы Ctags · строки 173–202

```
176 Объявляет — FRegisteredContainer RegisteredContainer;
177 Объявляет — const bool bRegistered = RegisteredContainers.RemoveAndCopyValue(Container->GetContainerName(), RegisteredContainer);
180 Вызывает Container->SetContainerPackage(PackageName)
182 Если (bRegistered)
185   Объявляет — FRegisteredContainer ReplacedContainer;
186   Если (RegisteredContainers.RemoveAndCopyValue(Container->GetContainerName(), ReplacedContainer))
189     Объявляет — FString ReplacePackageName = PackageName.ToString() + TEXT("_Replaced_") + FGuid::NewGuid().ToString();
190     Вызывает ReplacedContainer.Container->SetContainerPackage(*ReplacePackageName)
191     Вызывает RegisteredContainers.Add(ReplacedContainer.Container->GetContainerName(), ReplacedContainer)
194   Вызывает check(RegisteredContainer.Container == Container)
195   Вызывает RegisteredContainers.Add(Container->GetContainerName(), RegisteredContainer)
197   Если (ReplacedContainer.Container)
199     Вызывает Owner->NotifyContainerReplaced(ReplacedContainer.Container, RegisteredContainer.Container)
```

<a id="sym-1361334"></a>

## FActorDescList::AddActor

Source/Runtime/Engine/Private/WorldPartition/ActorDescList.cpp, строка 6 · function

```
FWorldPartitionActorDesc * FActorDescList::AddActor(const AActor * InActor)
```

AST · строки 6–14

```
8 Объявляет — FWorldPartitionActorDesc* NewActorDesc = InActor->CreateActorDesc().Release();
9 Вызывает check(NewActorDesc)
11 Вызывает AddActorDescriptor(NewActorDesc)
13 Возвращает NewActorDesc
```

<a id="sym-1361335"></a>

## FActorDescList::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescList.cpp, строка 16 · function

```
const FWorldPartitionActorDesc * FActorDescList::GetActorDesc(const FGuid & Guid) const
```

AST · строки 16–20

```
18 Объявляет — const TUniquePtr<FWorldPartitionActorDesc>* ActorDesc = GetActorDescriptor(Guid);
19 Возвращает ActorDesc ? ActorDesc->Get() : nullptr
```

<a id="sym-1361336"></a>

## FActorDescList::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorDescList.cpp, строка 22 · function

```
FWorldPartitionActorDesc * FActorDescList::GetActorDesc(const FGuid & Guid)
```

AST · строки 22–26

```
24 Объявляет — TUniquePtr<FWorldPartitionActorDesc>* ActorDesc = GetActorDescriptor(Guid);
25 Возвращает ActorDesc ? ActorDesc->Get() : nullptr
```

<a id="sym-1361337"></a>

## FActorDescList::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/ActorDescList.cpp, строка 28 · function

```
const FWorldPartitionActorDesc & FActorDescList::GetActorDescChecked(const FGuid & Guid) const
```

Границы Ctags · строки 28–32

```
30 Объявляет — const TUniquePtr<FWorldPartitionActorDesc>* ActorDesc = GetActorDescriptorChecked(Guid);
31 Возвращает *ActorDesc->Get()
```

<a id="sym-1361338"></a>

## FActorDescList::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/ActorDescList.cpp, строка 34 · function

```
FWorldPartitionActorDesc & FActorDescList::GetActorDescChecked(const FGuid & Guid)
```

Границы Ctags · строки 34–38

```
36 Объявляет — TUniquePtr<FWorldPartitionActorDesc>* ActorDesc = GetActorDescriptorChecked(Guid);
37 Возвращает *ActorDesc->Get()
```

<a id="sym-1361339"></a>

## FLevelInstanceGuid::IsDefault

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 17 · function

```
bool FLevelInstanceGuid::IsDefault()
```

AST · строки 17–20

```
19 Возвращает bIsDefault
```

<a id="sym-1361340"></a>

## FActorInstanceGuid::ReleaseLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 26 · function

```
void FActorInstanceGuid::ReleaseLevelInstanceGuid(ULevel * Level)
```

Передаёт управление GLevelInstanceGuids.RemoveAnnotation с аргументами Level. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает GLevelInstanceGuids.RemoveAnnotation(Level)
```

<a id="sym-1361341"></a>

## FActorInstanceGuid::SetLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 31 · function

```
void FActorInstanceGuid::SetLevelInstanceGuid(ULevel * Level,ULevel * OwnerLevel,const FGuid & Guid,const FGuid & ResolvedGuid)
```

AST · строки 31–64

```
33 Объявляет — auto NewOrIdenticalRegistration = [Level, OwnerLevel, &Guid] () -> bool { FLevelInstanceGuid LevelGuids = GLevelInstanceGuids.GetAnnotation(Level); if (!LevelGuids.IsDefault()) { return (LevelGuids.Level == Level) && (LevelGuids.OwnerLevel == OwnerLevel) && (LevelGuids.LevelInstanceGuid == Guid); } return true; };
50 Вызывает ensure(NewOrIdenticalRegistration())
52 Объявляет — FLevelInstanceGuid LIGuid;
54 Записывает в LIGuid.Level значение Level
55 Записывает в LIGuid.OwnerLevel значение OwnerLevel
56 Записывает в LIGuid.LevelInstanceGuid значение Guid
57 Записывает в LIGuid.ResolvedLevelInstanceGuid значение ResolvedGuid
58 Записывает в LIGuid.bIsDefault значение false
60 Вызывает GLevelInstanceGuids.AddAnnotation(Level, LIGuid)
63 Вызывает GetLevelInstanceGuid(Level)
```

<a id="sym-1361342"></a>

## FActorInstanceGuid::SetLevelInstanceGuid::__anona9145ff30102

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 34 · function

```
bool FActorInstanceGuid::SetLevelInstanceGuid::__anona9145ff30102()
```

Лямбда AST · строки 34–45

```
33 Захват лямбды — [Level, OwnerLevel, &Guid]
35 Объявляет — FLevelInstanceGuid LevelGuids = GLevelInstanceGuids.GetAnnotation(Level);
37 Если (!LevelGuids.IsDefault())
39   Возвращает (LevelGuids.Level == Level) && (LevelGuids.OwnerLevel == OwnerLevel) && (LevelGuids.LevelInstanceGuid == Guid)
44 Возвращает true
```

<a id="sym-1361343"></a>

## FActorInstanceGuid::GetLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 66 · function

```
FGuid FActorInstanceGuid::GetLevelInstanceGuid(ULevel * Level)
```

AST · строки 66–112

```
68 Если (!Level)
70   Возвращает FGuid()
73 Объявляет — FLevelInstanceGuid LevelGuids = GLevelInstanceGuids.GetAnnotation(Level);
75 Если (LevelGuids.IsDefault())
78   Если (ULevel* OwningLevel = ULevelInstanceSubsystem::GetOwningLevel(Level))
80     Записывает в LevelGuids значение GLevelInstanceGuids.GetAnnotation(OwningLevel)
81     Если (!LevelGuids.IsDefault())
84       Вызывает check(LevelGuids.ResolvedLevelInstanceGuid.IsValid() || !LevelGuids.LevelInstanceGuid.IsValid())
85       Вызывает GLevelInstanceGuids.AddAnnotation(Level, LevelGuids)
91 Если (LevelGuids.IsDefault())
93   Вызывает SetLevelInstanceGuid(Level, nullptr, FGuid())
96 Если (!LevelGuids.ResolvedLevelInstanceGuid.IsValid() && LevelGuids.LevelInstanceGuid.IsValid())
98   Объявляет — FGuid OwnerLevelGuid;
100   Если (LevelGuids.OwnerLevel.IsValid())
102     Записывает в OwnerLevelGuid значение GetLevelInstanceGuid(LevelGuids.OwnerLevel.Get())
105   Записывает в LevelGuids.ResolvedLevelInstanceGuid значение FGuid::Combine(OwnerLevelGuid, LevelGuids.LevelInstanceGuid)
108   Вызывает GLevelInstanceGuids.AddAnnotation(Level, LevelGuids)
111 Возвращает LevelGuids.ResolvedLevelInstanceGuid
```

<a id="sym-1361344"></a>

## FActorInstanceGuid::InitializeFrom

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 115 · function

```
void FActorInstanceGuid::InitializeFrom(const AActor & InActor)
```

AST · строки 115–125

```
117 Записывает в ActorGuid значение InActor.GetActorGuid()
118 Записывает в ActorInstanceGuid значение InActor.GetActorInstanceGuid()
120 Если (ActorInstanceGuid == ActorGuid)
123   Вызывает ActorInstanceGuid.Invalidate()
```

<a id="sym-1361345"></a>

## FActorInstanceGuid::IsDefault

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 128 · function

```
bool FActorInstanceGuid::IsDefault()
```

AST · строки 128–131

```
130 Возвращает !ActorGuid.IsValid() && !ActorInstanceGuid.IsValid()
```

<a id="sym-1361346"></a>

## FActorInstanceGuid::GetActorGuids

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 133 · function

```
FActorInstanceGuid FActorInstanceGuid::GetActorGuids(const AActor & InActor)
```

AST · строки 133–166

```
135 Объявляет — FActorInstanceGuid Guids;
137 Ветка препроцессора — #if WITH_EDITOR
138   Вызывает Guids.InitializeFrom(InActor)
139   Ветка препроцессора — #else
140     Записывает в Guids значение GActorGuids.GetAnnotation(&InActor)
146 Если (!Guids.ActorInstanceGuid.IsValid())
149   Объявляет — FGuid LevelInstanceGuid = GetLevelInstanceGuid(InActor.GetLevel());
151   Если (LevelInstanceGuid.IsValid())
153     Записывает в Guids.ActorInstanceGuid значение FGuid::Combine(LevelInstanceGuid, Guids.ActorGuid)
155   Иначе
157     Записывает в Guids.ActorInstanceGuid значение Guids.ActorGuid
160   Ветка препроцессора — #if !WITH_EDITOR
161     Вызывает GActorGuids.AddAnnotation(&InActor, Guids)
165 Возвращает Guids
```

<a id="sym-1361347"></a>

## FActorInstanceGuid::GetActorInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 168 · function

```
FGuid FActorInstanceGuid::GetActorInstanceGuid(const AActor & InActor)
```

AST · строки 168–173

```
170 Объявляет — FActorInstanceGuid Guids = GetActorGuids(InActor);
172 Возвращает Guids.ActorInstanceGuid
```

<a id="sym-1361348"></a>

## FActorInstanceGuid::ReleaseActorInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 175 · function

```
void FActorInstanceGuid::ReleaseActorInstanceGuid(const AActor & InActor)
```

AST · строки 175–182

```
178 Если (InActor.HasAnyFlags(RF_WasLoaded))
180   Вызывает GActorGuids.RemoveAnnotation(&InActor)
```

<a id="sym-1361349"></a>

## operator <<

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 184 · function

```
FArchive & operator <<(FArchive & Ar,FActorInstanceGuid & InActorInstanceGuids)
```

Границы Ctags · строки 184–190

```
186 Операция — Ar << InActorInstanceGuids.ActorGuid
187 Операция — Ar << InActorInstanceGuids.ActorInstanceGuid
189 Возвращает Ar
```

<a id="sym-1361350"></a>

## FActorInstanceGuid::Serialize

Source/Runtime/Engine/Private/WorldPartition/ActorInstanceGuids.cpp, строка 192 · function

```
void FActorInstanceGuid::Serialize(FArchive & Ar,AActor & InActor)
```

AST · строки 192–206

```
194 Объявляет — FActorInstanceGuid Guids;
196 Ветка препроцессора — #if WITH_EDITOR
197   Вызывает Guids.InitializeFrom(InActor)
200 Операция — Ar << Guids
202 Если (Ar.IsLoadingFromCookedPackage())
204   Вызывает GActorGuids.AddAnnotation(&InActor, MoveTemp(Guids))
```

<a id="sym-1361351"></a>

## FPartitionActorDesc::FPartitionActorDesc

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 10 · function

```
FPartitionActorDesc::FPartitionActorDesc()
```

AST · строки 10–16

```
11 Инициализирует — : GridSize(0) , GridIndexX(0) , GridIndexY(0) , GridIndexZ(0)
15 Пустое тело функции.
```

<a id="sym-1361352"></a>

## FPartitionActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 18 · function

```
void FPartitionActorDesc::Init(const AActor * InActor)
```

AST · строки 18–35

```
20 Вызывает FWorldPartitionActorDesc::Init(InActor)
22 Объявляет — const APartitionActor* PartitionActor = CastChecked<APartitionActor>(InActor);
24 Записывает в GridSize значение PartitionActor->GetGridSize()
26 Если (!bIsDefaultActorDesc)
28   Записывает в GridGuid значение PartitionActor->GetGridGuid()
30   Объявляет — const FVector ActorLocation = InActor->GetActorLocation();
31   Вызывает SetGridIndices(ActorLocation.X, ActorLocation.Y, ActorLocation.Z)
33   Вызывает SetEditorBounds(UActorPartitionSubsystem::FCellCoord::GetCellBounds({ GridIndexX, GridIndexY, GridIndexZ, 0 }, GridSize))
```

<a id="sym-1361353"></a>

## FPartitionActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 37 · function

```
void FPartitionActorDesc::Serialize(FArchive & Ar)
```

AST · строки 37–58

```
39 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
40 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
42 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
44 Если (!bIsDefaultActorDesc)
46   Операция — Ar << GridSize << GridIndexX << GridIndexY << GridIndexZ
48   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionActorDescSerializeEditorBounds)
50     Вызывает SetEditorBounds(UActorPartitionSubsystem::FCellCoord::GetCellBounds({ GridIndexX, GridIndexY, GridIndexZ, 0 }, GridSize))
53   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::PartitionActorDescSerializeGridGuid)
55     Операция — Ar << GridGuid
```

<a id="sym-1361354"></a>

## FPartitionActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 60 · function

```
bool FPartitionActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 60–75

```
62 Если (FWorldPartitionActorDesc::Equals(Other))
64   Объявляет — const FPartitionActorDesc* PartitionActorDesc = (FPartitionActorDesc*)Other;
66   Возвращает GridSize == PartitionActorDesc->GridSize && GridIndexX == PartitionActorDesc->GridIndexX && GridIndexY == PartitionActorDesc->GridIndexY && GridIndexZ == PartitionActorDesc->GridIndexZ && GridGuid == PartitionActorDesc->GridGuid
74 Возвращает false
```

<a id="sym-1361355"></a>

## FPartitionActorDesc::TransferWorldData

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 77 · function

```
void FPartitionActorDesc::TransferWorldData(const FWorldPartitionActorDesc * From)
```

AST · строки 77–87

```
79 Вызывает FWorldPartitionActorDesc::TransferWorldData(From)
83 Объявляет — const FPartitionActorDesc* FromPartitionActorDesc = (FPartitionActorDesc*)From;
84 Записывает в GridIndexX значение FromPartitionActorDesc->GridIndexX
85 Записывает в GridIndexY значение FromPartitionActorDesc->GridIndexY
86 Записывает в GridIndexZ значение FromPartitionActorDesc->GridIndexZ
```

<a id="sym-1361356"></a>

## FPartitionActorDesc::SetGridIndices

Source/Runtime/Engine/Private/WorldPartition/ActorPartition/PartitionActorDesc.cpp, строка 89 · function

```
void FPartitionActorDesc::SetGridIndices(double X,double Y,double Z)
```

AST · строки 89–101

```
91 Если (GridSize > 0)
93   Записывает в GridIndexX значение FMath::FloorToInt(X / GridSize)
94   Записывает в GridIndexY значение FMath::FloorToInt(Y / GridSize)
95   Записывает в GridIndexZ значение FMath::FloorToInt(Z / GridSize)
97 Иначе
99   Записывает в GridIndexX значение GridIndexY = GridIndexZ = 0
```

<a id="sym-1361357"></a>

## FContentBundle::FContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 17 · function

```
FContentBundle::FContentBundle(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

AST · строки 17–23

```
18 Инициализирует — : FContentBundleBase(InClient, InWorld) , ExternalStreamingObjectPackage(nullptr) , ExternalStreamingObject(nullptr)
21 Пустое тело функции.
```

<a id="sym-1361358"></a>

## FContentBundle::DoInitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 25 · function

```
void FContentBundle::DoInitialize()
```

AST · строки 25–59

```
27 Ветка препроцессора — #if WITH_EDITOR
28   Вызывает InitializeForPIE()
29   Ветка препроцессора — #else
30     Объявляет — const FString ExternalStreamingObjectPackagePath = GetExternalStreamingObjectPackagePath();
31     Если (FPackageName::DoesPackageExist(ExternalStreamingObjectPackagePath))
33       Записывает в ExternalStreamingObjectPackage значение LoadPackage(nullptr, *ExternalStreamingObjectPackagePath, LOAD_None)
34       Если (ExternalStreamingObjectPackage != nullptr)
36         Записывает в ExternalStreamingObject значение Cast<URuntimeHashExternalStreamingObjectBase>((UObject*)FindObjectWithOuter(ExternalStreamingObjectPackage, URuntimeHashExternalStreamingObjectBase::StaticClass()))
38         Если (ExternalStreamingObject)
40           Вызывает ExternalStreamingObject->OnStreamingObjectLoaded(GetInjectedWorld())
42         Иначе
44           Вызывает UE_LOGF(LogContentBundle, Error, "%ls No streaming object found in package %ls. No content will be injected.", *ContentBundle::Log::MakeDebugInfoString(*this), *GetExternalStreamingObjectPackagePath())
47       Иначе
49         Вызывает UE_LOGF(LogContentBundle, Error, "%ls Streaming package %ls failed to load. No content will be injected.", *ContentBundle::Log::MakeDebugInfoString(*this), *GetExternalStreamingObjectPackagePath())
52     Иначе
54       Вызывает UE_LOGF(LogContentBundle, Log, "%ls Has no content for the current World (this can happen if the ContentBundle has no Actors for the current World, or if the GameFeaturePlugin containing the CB is not yet mounted).", *ContentBundle::Log::MakeDebugInfoString(*this))
58 Вызывает SetStatus(EContentBundleStatus::Registered)
```

<a id="sym-1361359"></a>

## FContentBundle::DoUninitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 61 · function

```
void FContentBundle::DoUninitialize()
```

AST · строки 61–67

```
63 Вызывает SetStatus(EContentBundleStatus::Unknown)
65 Записывает в ExternalStreamingObject значение nullptr
66 Записывает в ExternalStreamingObjectPackage значение nullptr
```

<a id="sym-1361360"></a>

## FContentBundle::DoInjectContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 69 · function

```
void FContentBundle::DoInjectContent()
```

AST · строки 69–89

```
71 Если (ExternalStreamingObject != nullptr)
73   Если (GetInjectedWorld()->GetWorldPartition()->InjectExternalStreamingObject(ExternalStreamingObject))
75     Вызывает UE_LOGF(LogContentBundle, Log, "%ls Streaming Object Injected.", *ContentBundle::Log::MakeDebugInfoString(*this))
76     Вызывает SetStatus(EContentBundleStatus::ContentInjected)
78   Иначе
80     Вызывает UE_LOGF(LogContentBundle, Error, "%ls Failed to inject streaming object.", *ContentBundle::Log::MakeDebugInfoString(*this))
81     Вызывает SetStatus(EContentBundleStatus::FailedToInject)
84 Иначе
86   Вызывает UE_LOGF(LogContentBundle, Log, "%ls No streaming object to inject.", *ContentBundle::Log::MakeDebugInfoString(*this))
87   Вызывает SetStatus(EContentBundleStatus::ContentInjected)
```

<a id="sym-1361361"></a>

## FContentBundle::DoRemoveContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 91 · function

```
void FContentBundle::DoRemoveContent()
```

AST · строки 91–102

```
93 Если (ExternalStreamingObject != nullptr)
95   Если (!GetInjectedWorld()->GetWorldPartition()->RemoveExternalStreamingObject(ExternalStreamingObject))
97     Вызывает UE_LOGF(LogContentBundle, Error, "%ls Error while removing streaming object.", *ContentBundle::Log::MakeDebugInfoString(*this))
101 Вызывает SetStatus(EContentBundleStatus::Registered)
```

<a id="sym-1361362"></a>

## FContentBundle::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 104 · function

```
void FContentBundle::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 104–110

```
106 Вызывает FContentBundleBase::AddReferencedObjects(Collector)
108 Вызывает Collector.AddReferencedObject(ExternalStreamingObjectPackage)
109 Вызывает Collector.AddReferencedObject(ExternalStreamingObject)
```

<a id="sym-1361363"></a>

## FContentBundle::IsValid

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 112 · function

```
bool FContentBundle::IsValid() const
```

AST · строки 112–115

```
114 Возвращает GetDescriptor()->IsValid()
```

<a id="sym-1361364"></a>

## FContentBundle::HasContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 117 · function

```
bool FContentBundle::HasContent() const
```

AST · строки 117–120

```
119 Возвращает !!ExternalStreamingObject
```

<a id="sym-1361365"></a>

## FContentBundle::InitializeForPIE

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundle.cpp, строка 123 · function

```
void FContentBundle::InitializeForPIE()
```

AST · строки 123–134

```
125 Объявляет — UContentBundleManager* ContentBundleManager = GetInjectedWorld()->ContentBundleManager;
126 Если (UContentBundleDuplicateForPIEHelper* PIEHelper = ContentBundleManager->GetPIEDuplicateHelper())
128   Записывает в ExternalStreamingObject значение PIEHelper->RetrieveContentBundleStreamingObject(*this)
129   Если (ExternalStreamingObject == nullptr)
131     Вызывает UE_LOGF(LogContentBundle, Log, "%ls No streaming object found. There are %u existing streaming objects.", *ContentBundle::Log::MakeDebugInfoString(*this), PIEHelper->GetStreamingObjectCount())
```

<a id="sym-1361366"></a>

## FContentBundleBase::FContentBundleBase

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 11 · function

```
FContentBundleBase::FContentBundleBase(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

AST · строки 11–16

```
12 Инициализирует — : Client(InClient) , InjectedWorld(InWorld) , Descriptor(InClient->GetDescriptor()) , Status(EContentBundleStatus::Unknown)
16 Пустое тело функции.
```

<a id="sym-1361367"></a>

## FContentBundleBase::~FContentBundleBase

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 18 · function

```
FContentBundleBase::~FContentBundleBase()
```

AST · строки 18–21

```
20 Вызывает check(GetStatus() == EContentBundleStatus::Unknown)
```

<a id="sym-1361368"></a>

## FContentBundleBase::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 23 · function

```
void FContentBundleBase::Initialize()
```

AST · строки 23–37

```
25 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleBase::Initialize)
27 Вызывает check(GetStatus() == EContentBundleStatus::Unknown)
29 Вызывает DoInitialize()
31 Вызывает check(GetStatus() == EContentBundleStatus::Registered)
33 Если (TSharedPtr<FContentBundleClient> PinnedClient = Client.Pin())
35   Вызывает PinnedClient->OnContentRegisteredInWorld(GetStatus(), GetInjectedWorld())
```

<a id="sym-1361369"></a>

## FContentBundleBase::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 39 · function

```
void FContentBundleBase::Uninitialize()
```

AST · строки 39–53

```
41 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleBase::Uninitialize)
43 Вызывает check(GetStatus() != EContentBundleStatus::Unknown)
45 Если (GetStatus() == EContentBundleStatus::ReadyToInject || GetStatus() == EContentBundleStatus::ContentInjected)
47   Вызывает RemoveContent()
50 Вызывает DoUninitialize()
52 Вызывает check(GetStatus() == EContentBundleStatus::Unknown)
```

<a id="sym-1361370"></a>

## FContentBundleBase::InjectContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 55 · function

```
void FContentBundleBase::InjectContent()
```

AST · строки 55–69

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleBase::InjectContent)
59 Вызывает check(GetStatus() == EContentBundleStatus::Registered)
61 Вызывает DoInjectContent()
63 Вызывает check(GetStatus() == EContentBundleStatus::ReadyToInject || GetStatus() == EContentBundleStatus::ContentInjected || GetStatus() == EContentBundleStatus::FailedToInject)
65 Если (TSharedPtr<FContentBundleClient> PinnedClient = Client.Pin())
67   Вызывает PinnedClient->OnContentInjectedInWorld(GetStatus(), GetInjectedWorld())
```

<a id="sym-1361371"></a>

## FContentBundleBase::RemoveContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 71 · function

```
void FContentBundleBase::RemoveContent()
```

AST · строки 71–88

```
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleBase::RemoveContent)
75 Вызывает check(GetStatus() == EContentBundleStatus::ReadyToInject || GetStatus() == EContentBundleStatus::ContentInjected || GetStatus() == EContentBundleStatus::FailedToInject)
77 Если (GetStatus() == EContentBundleStatus::ContentInjected || GetStatus() == EContentBundleStatus::ReadyToInject)
79   Вызывает DoRemoveContent()
82 Вызывает check(GetStatus() == EContentBundleStatus::Registered)
84 Если (TSharedPtr<FContentBundleClient> PinnedClient = Client.Pin())
86   Вызывает PinnedClient->OnContentRemovedFromWorld(GetStatus(), GetInjectedWorld())
```

<a id="sym-1361372"></a>

## FContentBundleBase::GetClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 90 · function

```
const TWeakPtr<FContentBundleClient> & FContentBundleBase::GetClient() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Client
```

<a id="sym-1361373"></a>

## FContentBundleBase::GetDescriptor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 95 · function

```
const UContentBundleDescriptor * FContentBundleBase::GetDescriptor() const
```

AST · строки 95–98

```
97 Возвращает Descriptor
```

<a id="sym-1361374"></a>

## FContentBundleBase::GetExternalStreamingObjectPackageName

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 100 · function

```
FString FContentBundleBase::GetExternalStreamingObjectPackageName() const
```

AST · строки 100–103

```
102 Возвращает TEXT("StreamingObject_") + GetDescriptor()->GetGuid().ToString(EGuidFormats::Base36Encoded)
```

<a id="sym-1361375"></a>

## FContentBundleBase::GetExternalStreamingObjectPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 105 · function

```
FString FContentBundleBase::GetExternalStreamingObjectPackagePath() const
```

AST · строки 105–108

```
107 Возвращает ContentBundlePaths::GetCookedContentBundleLevelFolder(*this) + ContentBundlePaths::GetGeneratedFolderName() + TEXT("/") + GetExternalStreamingObjectPackageName()
```

<a id="sym-1361376"></a>

## FContentBundleBase::GetInjectedWorld

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 110 · function

```
UWorld * FContentBundleBase::GetInjectedWorld() const
```

AST · строки 110–113

```
112 Возвращает InjectedWorld
```

<a id="sym-1361377"></a>

## FContentBundleBase::GetDisplayName

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 115 · function

```
const FString & FContentBundleBase::GetDisplayName() const
```

Границы Ctags · строки 115–118

```
117 Возвращает GetDescriptor()->GetDisplayName()
```

<a id="sym-1361378"></a>

## FContentBundleBase::GetDebugColor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 120 · function

```
const FColor & FContentBundleBase::GetDebugColor() const
```

Границы Ctags · строки 120–123

```
122 Возвращает GetDescriptor()->GetDebugColor()
```

<a id="sym-1361379"></a>

## FContentBundleBase::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 125 · function

```
void FContentBundleBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Descriptor. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Collector.AddReferencedObject(Descriptor)
```

<a id="sym-1361380"></a>

## FContentBundleBase::SetStatus

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleBase.cpp, строка 130 · function

```
void FContentBundleBase::SetStatus(EContentBundleStatus NewStatus)
```

AST · строки 130–138

```
132 Вызывает check(NewStatus != Status)
134 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls State changing from %ls to %ls", *ContentBundle::Log::MakeDebugInfoString(*this), *UEnum::GetDisplayValueAsText(Status).ToString(), *UEnum::GetDisplayValueAsText(NewStatus).ToString())
137 Записывает в Status значение NewStatus
```

<a id="sym-1361381"></a>

## FContentBundleClient::CreateClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 13 · function

```
TSharedPtr<FContentBundleClient> FContentBundleClient::CreateClient(const UContentBundleDescriptor * InContentBundleDescriptor,FString const & InDisplayName)
```

AST · строки 13–18

```
15 Объявляет — TSharedPtr<FContentBundleClient> ContentBundleClient = GEngine->GetEngineSubsystem<UContentBundleEngineSubsystem>()->RegisterContentBundle(InContentBundleDescriptor, InDisplayName);
16 Вызывает UE_CLOGF(ContentBundleClient == nullptr, LogContentBundle, Error, "FContentBundleClient::CreateClient failed to create a content bundle client for %ls using %ls", *InDisplayName, *InContentBundleDescriptor->GetDisplayName())
17 Возвращает ContentBundleClient
```

<a id="sym-1361382"></a>

## FContentBundleClient::FContentBundleClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 20 · function

```
FContentBundleClient::FContentBundleClient(const UContentBundleDescriptor * InContentBundleDescriptor,FString const & InDisplayName)
```

AST · строки 20–27

```
21 Инициализирует — :ContentBundleDescriptor(InContentBundleDescriptor) , DisplayName(InDisplayName) , State(EContentBundleClientState::Unregistered)
25 Вызывает UE_LOGF(LogContentBundle, Verbose, "[CB: %ls] Client Created", *GetDescriptor()->GetDisplayName())
26 Вызывает SetState(EContentBundleClientState::Registered)
```

<a id="sym-1361383"></a>

## FContentBundleClient::RequestContentInjection

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 29 · function

```
void FContentBundleClient::RequestContentInjection()
```

AST · строки 29–40

```
31 Если (State == EContentBundleClientState::Registered)
33   Вызывает SetState(EContentBundleClientState::ContentInjectionRequested)
34   Вызывает GEngine->GetEngineSubsystem<UContentBundleEngineSubsystem>()->RequestContentInjection(*this)
36 Иначе
38   Вызывает UE_LOGF(LogContentBundle, Log, "[CB: %ls] Client failed to request content injection. Its state is %ls", *GetDescriptor()->GetDisplayName(), *UEnum::GetDisplayValueAsText(State).ToString())
```

<a id="sym-1361384"></a>

## FContentBundleClient::RequestRemoveContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 42 · function

```
void FContentBundleClient::RequestRemoveContent()
```

AST · строки 42–63

```
44 Если (State == EContentBundleClientState::Unregistered)
46   Вызывает check(!HasContentToRemove())
47   Вызывает UE_LOGF(LogContentBundle, Warning, "[CB: %ls] Requesting content removal on an unregistered client.", *GetDescriptor()->GetDisplayName())
48   Завершает вызов без значения
51 Вызывает SetState(EContentBundleClientState::ContentRemovalRequested)
53 Если (HasContentToRemove())
55   Вызывает GEngine->GetEngineSubsystem<UContentBundleEngineSubsystem>()->RequestContentRemoval(*this)
57 Иначе
61   Вызывает SetState(EContentBundleClientState::Registered)
```

<a id="sym-1361385"></a>

## FContentBundleClient::RequestUnregister

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 65 · function

```
void FContentBundleClient::RequestUnregister()
```

AST · строки 65–77

```
67 Если (State != EContentBundleClientState::Unregistered)
69   Вызывает DoOnClientToUnregister()
70   Вызывает GEngine->GetEngineSubsystem<UContentBundleEngineSubsystem>()->UnregisterContentBundle(*this)
71   Вызывает SetState(EContentBundleClientState::Unregistered)
73 Иначе
75   Вызывает UE_LOGF(LogContentBundle, Log, "[CB: %ls] Client failed to request unregister. Its state is %ls", *GetDescriptor()->GetDisplayName(), *UEnum::GetDisplayValueAsText(State).ToString())
```

<a id="sym-1361386"></a>

## FContentBundleClient::ShouldInjectContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 79 · function

```
bool FContentBundleClient::ShouldInjectContent(UWorld * World) const
```

AST · строки 79–82

```
81 Возвращает GetState() == EContentBundleClientState::ContentInjectionRequested && GetWorldContentState(World) == EWorldContentState::NoContent
```

<a id="sym-1361387"></a>

## FContentBundleClient::ShouldRemoveContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 84 · function

```
bool FContentBundleClient::ShouldRemoveContent(UWorld * World) const
```

AST · строки 84–87

```
86 Возвращает GetState() != EContentBundleClientState::ContentInjectionRequested && GetWorldContentState(World) != EWorldContentState::NoContent
```

<a id="sym-1361388"></a>

## FContentBundleClient::OnContentRegisteredInWorld

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 89 · function

```
void FContentBundleClient::OnContentRegisteredInWorld(EContentBundleStatus ContentBundleStatus,UWorld * World)
```

AST · строки 89–94

```
91 Вызывает check(ContentBundleStatus == EContentBundleStatus::Registered)
93 Вызывает DoOnContentRegisteredInWorld(World)
```

<a id="sym-1361389"></a>

## FContentBundleClient::OnContentInjectedInWorld

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 96 · function

```
void FContentBundleClient::OnContentInjectedInWorld(EContentBundleStatus InjectionStatus,UWorld * InjectedWorld)
```

AST · строки 96–106

```
98 Вызывает check(ShouldInjectContent(InjectedWorld))
99 Вызывает check(InjectionStatus == EContentBundleStatus::ContentInjected || InjectionStatus == EContentBundleStatus::ReadyToInject || InjectionStatus == EContentBundleStatus::FailedToInject)
103 Вызывает SetWorldContentState(InjectedWorld, EWorldContentState::ContentBundleInjected)
105 Вызывает DoOnContentInjectedInWorld(InjectionStatus, InjectedWorld)
```

<a id="sym-1361390"></a>

## FContentBundleClient::OnContentRemovedFromWorld

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 108 · function

```
void FContentBundleClient::OnContentRemovedFromWorld(EContentBundleStatus RemovalStatus,UWorld * InjectedWorld)
```

AST · строки 108–125

```
111 Вызывает check(ShouldRemoveContent(InjectedWorld) || !InjectedWorld->ContentBundleManager->CanInject())
112 Вызывает check(RemovalStatus == EContentBundleStatus::Registered)
114 Вызывает SetWorldContentState(InjectedWorld, EWorldContentState::NoContent)
116 Вызывает DoOnContentRemovedFromWorld(InjectedWorld)
120 Объявляет — bool bHasProcessAllRemoveRequest = !HasContentToRemove() && GetState() == EContentBundleClientState::ContentRemovalRequested;
121 Если (bHasProcessAllRemoveRequest)
123   Вызывает SetState(EContentBundleClientState::Registered)
```

<a id="sym-1361391"></a>

## FContentBundleClient::SetWorldContentState

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 127 · function

```
void FContentBundleClient::SetWorldContentState(UWorld * World,EWorldContentState NewState)
```

AST · строки 127–138

```
129 Если (EWorldContentState* OldState = WorldContentStates.Find(World))
131   Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Client WorldState changing from %ls to %ls", *ContentBundle::Log::MakeDebugInfoString(*this, World), *UEnum::GetDisplayValueAsText(*OldState).ToString(), *UEnum::GetDisplayValueAsText(NewState).ToString())
132   Записывает в *OldState значение NewState
133   Завершает вызов без значения
136 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Client WorldState changing to %ls", *ContentBundle::Log::MakeDebugInfoString(*this, World), *UEnum::GetDisplayValueAsText(NewState).ToString())
137 Вызывает WorldContentStates.Add(World, NewState)
```

<a id="sym-1361392"></a>

## FContentBundleClient::GetWorldContentState

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 140 · function

```
EWorldContentState FContentBundleClient::GetWorldContentState(UWorld * World) const
```

AST · строки 140–149

```
142 Объявляет — const EWorldContentState* WorldState = WorldContentStates.Find(World);
143 Если (WorldState != nullptr)
145   Возвращает *WorldState
148 Возвращает EWorldContentState::NoContent
```

<a id="sym-1361393"></a>

## FContentBundleClient::HasContentToRemove

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 151 · function

```
bool FContentBundleClient::HasContentToRemove() const
```

AST · строки 151–162

```
153 Перебор — for (auto& WorldState : WorldContentStates)
155   Если (ShouldRemoveContent(WorldState.Key.Get()))
157     Возвращает true
161 Возвращает false
```

<a id="sym-1361394"></a>

## FContentBundleClient::SetState

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleClient.cpp, строка 164 · function

```
void FContentBundleClient::SetState(EContentBundleClientState NewState)
```

AST · строки 164–172

```
166 Вызывает check(NewState != State)
168 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Client State changing from %ls to %ls", *ContentBundle::Log::MakeDebugInfoString(*this), *UEnum::GetDisplayValueAsText(State).ToString(), *UEnum::GetDisplayValueAsText(NewState).ToString())
171 Записывает в State значение NewState
```

<a id="sym-1361395"></a>

## FContentBundleContainer::FContentBundleContainer

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 13 · function

```
FContentBundleContainer::FContentBundleContainer(UWorld * WorldToInjectIn)
```

AST · строки 13–15

```
14 Инициализирует — : InjectedWorld(WorldToInjectIn)
15 Пустое тело функции.
```

<a id="sym-1361396"></a>

## FContentBundleContainer::~FContentBundleContainer

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 17 · function

```
FContentBundleContainer::~FContentBundleContainer()
```

AST · строки 17–28

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (UseEditorContentBundle())
22     Вызывает check(GetEditorContentBundles().IsEmpty())
23     Завершает вызов без значения
27 Вызывает check(GetGameContentBundles().IsEmpty())
```

<a id="sym-1361397"></a>

## FContentBundleContainer::GetInjectedWorld

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 30 · function

```
UWorld * FContentBundleContainer::GetInjectedWorld() const
```

AST · строки 30–33

```
32 Возвращает InjectedWorld
```

<a id="sym-1361398"></a>

## FContentBundleContainer::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 35 · function

```
void FContentBundleContainer::Initialize()
```

AST · строки 35–63

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleContainer::Initialize)
38 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Creating new container.", *ContentBundle::Log::MakeDebugInfoString(*this))
40 Ветка препроцессора — #if WITH_EDITOR
41   Если (UseEditorContentBundle())
43     Вызывает ContentBundlesVariant.Emplace<ContentBundleEditorArray>(ContentBundleEditorArray())
45   Иначе
47     Вызывает ContentBundlesVariant.Emplace<ContentBundleGameArray>(ContentBundleGameArray())
51 Вызывает InitializeContentBundlesForegisteredClients()
52 Вызывает RegisterContentBundleClientEvents()
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (UseEditorContentBundle())
57     Объявляет — UWorldPartition* WorldPartition = GetInjectedWorld()->GetWorldPartition();
58     Вызывает WorldPartition->OnPreGenerateStreaming.AddRaw(this, &FContentBundleContainer::OnPreGenerateStreaming)
59     Вызывает WorldPartition->OnBeginCook.AddRaw(this, &FContentBundleContainer::OnBeginCook)
60     Вызывает WorldPartition->OnEndCook.AddRaw(this, &FContentBundleContainer::OnEndCook)
```

<a id="sym-1361399"></a>

## FContentBundleContainer::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 65 · function

```
void FContentBundleContainer::Deinitialize()
```

AST · строки 65–86

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleContainer::Deinitialize)
69 Если (GetInjectedWorld())
71   Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Deleting container.", *ContentBundle::Log::MakeDebugInfoString(*this))
73   Ветка препроцессора — #if WITH_EDITOR
74     Если (UseEditorContentBundle())
76       Объявляет — UWorldPartition* WorldPartition = GetInjectedWorld()->GetWorldPartition();
77       Вызывает WorldPartition->OnPreGenerateStreaming.RemoveAll(this)
78       Вызывает WorldPartition->OnBeginCook.RemoveAll(this)
79       Вызывает WorldPartition->OnEndCook.RemoveAll(this)
84 Вызывает UnregisterContentBundleClientEvents()
85 Вызывает DeinitializeContentBundles()
```

<a id="sym-1361400"></a>

## FContentBundleContainer::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 88 · function

```
void FContentBundleContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 88–91

```
90 Вызывает ForEachContentBundle([&Collector](FContentBundleBase* ContentBundle) { ContentBundle->AddReferencedObjects(Collector); })
```

<a id="sym-1361401"></a>

## FContentBundleContainer::AddReferencedObjects::__anon2c8b1b450102

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 90 · function

```
FContentBundleContainer::AddReferencedObjects::__anon2c8b1b450102(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&Collector]
90 Вызывает ContentBundle->AddReferencedObjects(Collector)
```

<a id="sym-1361402"></a>

## FContentBundleContainer::GetNumContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 93 · function

```
uint32 FContentBundleContainer::GetNumContentBundles() const
```

AST · строки 93–103

```
95 Ветка препроцессора — #if WITH_EDITOR
96   Если (UseEditorContentBundle())
98     Возвращает GetEditorContentBundles().Num()
102 Возвращает GetGameContentBundles().Num()
```

<a id="sym-1361403"></a>

## FContentBundleContainer::GetGameContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 105 · function

```
const TArray<TUniquePtr<FContentBundle>> & FContentBundleContainer::GetGameContentBundles() const
```

Границы Ctags · строки 105–113

```
107 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает check(!UseEditorContentBundle())
109   Возвращает ContentBundlesVariant.Get<ContentBundleGameArray>()
110   Ветка препроцессора — #else
111     Возвращает ContentBundles
```

<a id="sym-1361404"></a>

## FContentBundleContainer::GetGameContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 115 · function

```
TArray<TUniquePtr<FContentBundle>> & FContentBundleContainer::GetGameContentBundles()
```

Границы Ctags · строки 115–118

```
117 Возвращает const_cast<TArray<TUniquePtr<FContentBundle>>&>(const_cast<const FContentBundleContainer*>(this)->GetGameContentBundles())
```

<a id="sym-1361405"></a>

## FContentBundleContainer::GetEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 122 · function

```
TSharedPtr<FContentBundleEditor> FContentBundleContainer::GetEditorContentBundle(const UContentBundleDescriptor * Descriptor) const
```

AST · строки 122–133

```
124 Перебор — for (const TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
126   Если (ContentBundle->GetDescriptor() == Descriptor)
128     Возвращает ContentBundle
132 Возвращает nullptr
```

<a id="sym-1361406"></a>

## FContentBundleContainer::GetEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 135 · function

```
TSharedPtr<FContentBundleEditor> FContentBundleContainer::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 135–146

```
137 Перебор — for (const TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
139   Если (ContentBundle->GetDescriptor()->GetGuid() == ContentBundleGuid)
141     Возвращает ContentBundle
145 Возвращает nullptr
```

<a id="sym-1361407"></a>

## FContentBundleContainer::GetEditorContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 148 · function

```
const TArray<TSharedPtr<FContentBundleEditor>> & FContentBundleContainer::GetEditorContentBundles() const
```

Границы Ctags · строки 148–152

```
150 Вызывает check(UseEditorContentBundle())
151 Возвращает ContentBundlesVariant.Get<ContentBundleEditorArray>()
```

<a id="sym-1361408"></a>

## FContentBundleContainer::GetEditorContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 154 · function

```
TArray<TSharedPtr<FContentBundleEditor>> & FContentBundleContainer::GetEditorContentBundles()
```

Границы Ctags · строки 154–157

```
156 Возвращает const_cast<TArray<TSharedPtr<FContentBundleEditor>>&>(const_cast<const FContentBundleContainer*>(this)->GetEditorContentBundles())
```

<a id="sym-1361409"></a>

## FContentBundleContainer::UseEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 159 · function

```
bool FContentBundleContainer::UseEditorContentBundle() const
```

AST · строки 159–162

```
161 Возвращает !GetInjectedWorld()->IsGameWorld() || IsRunningCookCommandlet()
```

<a id="sym-1361410"></a>

## FContentBundleContainer::ForEachContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 166 · function

```
void FContentBundleContainer::ForEachContentBundle(TFunctionRef<void (FContentBundleBase *)> Func) const
```

AST · строки 166–183

```
168 Ветка препроцессора — #if WITH_EDITOR
169   Если (UseEditorContentBundle())
171     Перебор — for (const TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
173       Вызывает Func(ContentBundle.Get())
175     Завершает вызов без значения
179 Перебор — for (const TUniquePtr<FContentBundle>& ContentBundle : GetGameContentBundles())
181   Вызывает Func(ContentBundle.Get())
```

<a id="sym-1361411"></a>

## FContentBundleContainer::ForEachContentBundleBreakable

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 185 · function

```
void FContentBundleContainer::ForEachContentBundleBreakable(TFunctionRef<bool (FContentBundleBase *)> Func) const
```

AST · строки 185–208

```
187 Ветка препроцессора — #if WITH_EDITOR
188   Если (UseEditorContentBundle())
190     Перебор — for (const TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
192       Если (!Func(ContentBundle.Get()))
194         Завершает вызов без значения
197     Завершает вызов без значения
201 Перебор — for (const TUniquePtr<FContentBundle>& ContentBundle : GetGameContentBundles())
203   Если (!Func(ContentBundle.Get()))
205     Завершает вызов без значения
```

<a id="sym-1361412"></a>

## FContentBundleContainer::GetContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 210 · function

```
FContentBundleBase * FContentBundleContainer::GetContentBundle(const FContentBundleClient & ContentBundleClient)
```

AST · строки 210–229

```
212 Объявляет — FContentBundleBase* ContentBundlePtr = nullptr;
213 Вызывает ForEachContentBundleBreakable([&ContentBundleClient, &ContentBundlePtr] (FContentBundleBase* ContentBundle) { if (ContentBundle->GetDescriptor() == ContentBundleClient.GetDescriptor()) { ContentBundlePtr = ContentBundle; return false; } return true; })
223 Если (ContentBundlePtr != nullptr)
225   Возвращает ContentBundlePtr
228 Возвращает nullptr
```

<a id="sym-1361413"></a>

## FContentBundleContainer::GetContentBundle::__anon2c8b1b450202

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 214 · function

```
FContentBundleContainer::GetContentBundle::__anon2c8b1b450202(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 214–221

```
213 Захват лямбды — [&ContentBundleClient, &ContentBundlePtr]
215 Если (ContentBundle->GetDescriptor() == ContentBundleClient.GetDescriptor())
217   Записывает в ContentBundlePtr значение ContentBundle
218   Возвращает false
220 Возвращает true
```

<a id="sym-1361414"></a>

## FContentBundleContainer::InitializeContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 231 · function

```
FContentBundleBase & FContentBundleContainer::InitializeContentBundle(TSharedPtr<FContentBundleClient> & ContentBundleClient)
```

Границы Ctags · строки 231–261

```
233 Вызывает check(InjectedWorld->GetWorldPartition()->IsInitialized())
234 Вызывает check(GetContentBundle(*ContentBundleClient) == nullptr)
236 Объявляет — FContentBundleBase* ContentBundle = nullptr;
238 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Creating new content bundle from client %ls with client state %ls.", *ContentBundle::Log::MakeDebugInfoString(*ContentBundleClient , GetInjectedWorld()), *ContentBundleClient->GetDisplayName(), *UEnum::GetDisplayValueAsText(ContentBundleClient->GetState()).ToString())
241 Ветка препроцессора — #if WITH_EDITOR
242   Если (UseEditorContentBundle())
244     Если (TSharedPtr<FContentBundleEditor> CBE = GetEditorContentBundle(ContentBundleClient->GetDescriptor()->GetGuid()))
246       Вызывает UE_LOGF(LogContentBundle, Error, "Found duplicate content bundle GUIDs: %ls for content bundles %ls AND %ls", *ContentBundleClient->GetDescriptor()->GetGuid().ToString(), *CBE->GetDescriptor()->GetPackage()->GetPathName(), *ContentBundleClient->GetDescriptor()->GetPackage()->GetPathName())
249     Записывает в ContentBundle значение GetEditorContentBundles().Emplace_GetRef(MakeShared<FContentBundleEditor>(ContentBundleClient, GetInjectedWorld())).Get()
251   Иначе
253     Записывает в ContentBundle значение GetGameContentBundles().Emplace_GetRef(MakeUnique<FContentBundle>(ContentBundleClient, GetInjectedWorld())).Get()
255   Ветка препроцессора — #else
256     Записывает в ContentBundle значение GetGameContentBundles().Emplace_GetRef(MakeUnique<FContentBundle>(ContentBundleClient, GetInjectedWorld())).Get()
259 Вызывает ContentBundle->Initialize()
260 Возвращает *ContentBundle
```

<a id="sym-1361415"></a>

## FContentBundleContainer::DeinitializeContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 263 · function

```
void FContentBundleContainer::DeinitializeContentBundle(FContentBundleBase & ContentBundle)
```

AST · строки 263–279

```
265 Вызывает ContentBundle.Uninitialize()
267 Ветка препроцессора — #if WITH_EDITOR
268   Если (UseEditorContentBundle())
270     Объявляет — uint32 Index = GetEditorContentBundles().IndexOfByPredicate([&ContentBundle](const TSharedPtr<FContentBundleEditor>& Other) { return Other.Get() == &ContentBundle; });
271     Вызывает check(Index != INDEX_NONE)
272     Вызывает GetEditorContentBundles().RemoveAtSwap(Index)
273     Завершает вызов без значения
277 Объявляет — uint32 Index = GetGameContentBundles().IndexOfByPredicate([&ContentBundle](const TUniquePtr<FContentBundle>& Other) { return Other.Get() == &ContentBundle; });
278 Вызывает GetGameContentBundles().RemoveAtSwap(Index)
```

<a id="sym-1361416"></a>

## FContentBundleContainer::DeinitializeContentBundle::__anon2c8b1b450302

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 270 · function

```
FContentBundleContainer::DeinitializeContentBundle::__anon2c8b1b450302(const TSharedPtr<FContentBundleEditor>& Other)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [&ContentBundle]
270 Возвращает Other.Get() == &ContentBundle
```

<a id="sym-1361417"></a>

## FContentBundleContainer::DeinitializeContentBundle::__anon2c8b1b450402

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 277 · function

```
FContentBundleContainer::DeinitializeContentBundle::__anon2c8b1b450402(const TUniquePtr<FContentBundle>& Other)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [&ContentBundle]
277 Возвращает Other.Get() == &ContentBundle
```

<a id="sym-1361418"></a>

## FContentBundleContainer::InjectContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 281 · function

```
bool FContentBundleContainer::InjectContentBundle(FContentBundleClient & ContentBundleClient)
```

AST · строки 281–291

```
283 Если (FContentBundleBase* ContentBundle = GetContentBundle(ContentBundleClient))
285   Возвращает InjectContentBundle(*ContentBundle)
288 Вызывает UE_LOGF(LogContentBundle, Log, "%ls Failed to inject content bundle from client %ls. It was not found in world.", *ContentBundle::Log::MakeDebugInfoString(ContentBundleClient, InjectedWorld), *ContentBundleClient.GetDisplayName())
290 Возвращает false
```

<a id="sym-1361419"></a>

## FContentBundleContainer::InjectContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 293 · function

```
bool FContentBundleContainer::InjectContentBundle(FContentBundleBase & ContentBundle)
```

AST · строки 293–306

```
295 Если (ContentBundle.GetStatus() == EContentBundleStatus::Registered)
297   Объявляет — TSharedPtr<FContentBundleClient> ContentBundleClient = ContentBundle.GetClient().Pin();
298   Если (ContentBundleClient != nullptr && ContentBundleClient->ShouldInjectContent(InjectedWorld))
300     Вызывает ContentBundle.InjectContent()
301     Возвращает true
305 Возвращает false
```

<a id="sym-1361420"></a>

## FContentBundleContainer::RemoveContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 308 · function

```
bool FContentBundleContainer::RemoveContentBundle(FContentBundleClient & ContentBundleClient)
```

AST · строки 308–318

```
310 Если (FContentBundleBase* ContentBundle = GetContentBundle(ContentBundleClient))
312   Возвращает RemoveContentBundle(*ContentBundle)
315 Вызывает UE_LOGF(LogContentBundle, Log, "%ls Failed to remove content bundle from client %ls. It was not found in world.", *ContentBundle::Log::MakeDebugInfoString(ContentBundleClient, InjectedWorld), *ContentBundleClient.GetDisplayName())
317 Возвращает false
```

<a id="sym-1361421"></a>

## FContentBundleContainer::RemoveContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 320 · function

```
bool FContentBundleContainer::RemoveContentBundle(FContentBundleBase & ContentBundle)
```

AST · строки 320–338

```
322 Если ((ContentBundle.GetStatus() == EContentBundleStatus::ContentInjected || ContentBundle.GetStatus() == EContentBundleStatus::ReadyToInject))
324   Объявляет — TSharedPtr<FContentBundleClient> ContentBundleClient = ContentBundle.GetClient().Pin();
325   Если (ContentBundleClient == nullptr || ContentBundleClient->ShouldRemoveContent(InjectedWorld) || !InjectedWorld->ContentBundleManager->CanInject())
327     Вызывает ContentBundle.RemoveContent()
328     Возвращает true
330   Иначе
332     Вызывает UE_LOGF(LogContentBundle, Log, "%ls Client %ls determined content bundle will not be removed from world.", *ContentBundle::Log::MakeDebugInfoString(ContentBundle), *ContentBundleClient->GetDisplayName())
337 Возвращает false
```

<a id="sym-1361422"></a>

## FContentBundleContainer::OnContentBundleClientRegistered

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 340 · function

```
void FContentBundleContainer::OnContentBundleClientRegistered(TSharedPtr<FContentBundleClient> & ContentBundleClient)
```

AST · строки 340–344

```
342 Объявляет — FContentBundleBase& ContentBundle = InitializeContentBundle(ContentBundleClient);
343 Вызывает InjectContentBundle(ContentBundle)
```

<a id="sym-1361423"></a>

## FContentBundleContainer::OnContentBundleClientUnregistered

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 346 · function

```
void FContentBundleContainer::OnContentBundleClientUnregistered(FContentBundleClient & ContentBundleClient)
```

AST · строки 346–352

```
348 Если (FContentBundleBase* ContentBundle = GetContentBundle(ContentBundleClient))
350   Вызывает DeinitializeContentBundle(*ContentBundle)
```

<a id="sym-1361424"></a>

## FContentBundleContainer::OnContentBundleClientContentInjectionRequested

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 354 · function

```
void FContentBundleContainer::OnContentBundleClientContentInjectionRequested(FContentBundleClient & ContentBundleClient)
```

Передаёт управление InjectContentBundle с аргументами ContentBundleClient. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает InjectContentBundle(ContentBundleClient)
```

<a id="sym-1361425"></a>

## FContentBundleContainer::OnContentBundleClientContentRemovalRequested

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 359 · function

```
void FContentBundleContainer::OnContentBundleClientContentRemovalRequested(FContentBundleClient & ContentBundleClient)
```

Передаёт управление RemoveContentBundle с аргументами ContentBundleClient. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает RemoveContentBundle(ContentBundleClient)
```

<a id="sym-1361426"></a>

## FContentBundleContainer::RegisterContentBundleClientEvents

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 364 · function

```
void FContentBundleContainer::RegisterContentBundleClientEvents()
```

AST · строки 364–371

```
366 Объявляет — UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get();
367 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRegistered.AddRaw(this, &FContentBundleContainer::OnContentBundleClientRegistered)
368 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientUnregistered.AddRaw(this, &FContentBundleContainer::OnContentBundleClientUnregistered)
369 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRequestedContentInjection.AddRaw(this, &FContentBundleContainer::OnContentBundleClientContentInjectionRequested)
370 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRequestedContentRemoval.AddRaw(this, &FContentBundleContainer::OnContentBundleClientContentRemovalRequested)
```

<a id="sym-1361427"></a>

## FContentBundleContainer::UnregisterContentBundleClientEvents

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 373 · function

```
void FContentBundleContainer::UnregisterContentBundleClientEvents()
```

AST · строки 373–380

```
375 Объявляет — UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get();
376 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRegistered.RemoveAll(this)
377 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientUnregistered.RemoveAll(this)
378 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRequestedContentInjection.RemoveAll(this)
379 Вызывает ContentBundleEngineSubsystem->OnContentBundleClientRequestedContentRemoval.RemoveAll(this)
```

<a id="sym-1361428"></a>

## FContentBundleContainer::InitializeContentBundlesForegisteredClients

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 382 · function

```
void FContentBundleContainer::InitializeContentBundlesForegisteredClients()
```

AST · строки 382–398

```
384 Объявляет — UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get();
385 Объявляет — TArrayView<TSharedPtr<FContentBundleClient>> ContentBundleClients = ContentBundleEngineSubsystem->GetContentBundleClients();
387 Если (!ContentBundleClients.IsEmpty())
389   Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Begin initializing ContentBundles from %u registered clients.", *ContentBundle::Log::MakeDebugInfoString(*this), ContentBundleClients.Num())
391   Перебор — for (TSharedPtr<FContentBundleClient>& ContentBundleClient : ContentBundleClients)
393     Вызывает OnContentBundleClientRegistered(ContentBundleClient)
396   Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls End initializing ContentBundles.", *ContentBundle::Log::MakeDebugInfoString(*this))
```

<a id="sym-1361429"></a>

## FContentBundleContainer::DeinitializeContentBundles

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 400 · function

```
void FContentBundleContainer::DeinitializeContentBundles()
```

AST · строки 400–413

```
402 Вызывает ForEachContentBundle([](FContentBundleBase* ContentBundle) { ContentBundle->Uninitialize(); })
404 Ветка препроцессора — #if WITH_EDITOR
405   Если (UseEditorContentBundle())
407     Вызывает GetEditorContentBundles().Empty()
408     Завершает вызов без значения
412 Вызывает GetGameContentBundles().Empty()
```

<a id="sym-1361430"></a>

## FContentBundleContainer::DeinitializeContentBundles::__anon2c8b1b450502

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 402 · function

```
FContentBundleContainer::DeinitializeContentBundles::__anon2c8b1b450502(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — []
402 Вызывает ContentBundle->Uninitialize()
```

<a id="sym-1361431"></a>

## FContentBundleContainer::OnPreGenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 417 · function

```
void FContentBundleContainer::OnPreGenerateStreaming(TArray<FString> * OutPackageToGenerate)
```

AST · строки 417–436

```
419 Вызывает UE_LOGF(LogContentBundle, Log, "%ls Generating Streaming for %u Content Bundles.", *ContentBundle::Log::MakeDebugInfoString(*this), GetEditorContentBundles().Num())
421 Если (IsRunningCookCommandlet())
426   Завершает вызов без значения
429 Вызывает GetInjectedWorld()->ContentBundleManager->GetPIEDuplicateHelper()->Clear()
431 Объявляет — const bool bIsPIE = true;
432 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
434   Вызывает ContentBundle->GenerateStreaming(OutPackageToGenerate, bIsPIE)
```

<a id="sym-1361432"></a>

## FContentBundleContainer::OnBeginCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 438 · function

```
void FContentBundleContainer::OnBeginCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 438–444

```
440 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
442   Вызывает ContentBundle->OnBeginCook(CookContext)
```

<a id="sym-1361433"></a>

## FContentBundleContainer::OnEndCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleContainer.cpp, строка 446 · function

```
void FContentBundleContainer::OnEndCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 446–452

```
448 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
450   Вызывает ContentBundle->OnEndCook(CookContext)
```

<a id="sym-1361434"></a>

## UContentBundleDescriptor::UContentBundleDescriptor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 10 · function

```
UContentBundleDescriptor::UContentBundleDescriptor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : DebugColor(FColor::Black)
12 Пустое тело функции.
```

<a id="sym-1361435"></a>

## UContentBundleDescriptor::GetPackageRoot

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 16 · function

```
FString UContentBundleDescriptor::GetPackageRoot() const
```

AST · строки 16–19

```
18 Возвращает FPackageName::GetPackageMountPoint(GetPackage()->GetName()).ToString()
```

<a id="sym-1361436"></a>

## UContentBundleDescriptor::IsValid

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 21 · function

```
bool UContentBundleDescriptor::IsValid() const
```

AST · строки 21–24

```
23 Возвращает Guid.IsValid() && !DisplayName.IsEmpty()
```

<a id="sym-1361437"></a>

## UContentBundleDescriptor::GetContentBundleCompactString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 26 · function

```
FString UContentBundleDescriptor::GetContentBundleCompactString(const FGuid & InContentBundleID)
```

AST с фрагментами · строки 26–30

```
28 Вызывает UE_CLOGF(!InContentBundleID.IsValid(), LogContentBundle, Log, "Called UContentBundleDescriptor::GetContentBundleCompactString with an invalid Content Bundle guid.")
29 Возвращает FString::Printf(TEXT("%X"), GetTypeHash(InContentBundleID))
```

<a id="sym-1361438"></a>

## UContentBundleDescriptor::InitializeObject

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 33 · function

```
void UContentBundleDescriptor::InitializeObject(const FString & InContentBundleName)
```

AST · строки 33–38

```
35 Записывает в Guid значение FGuid::NewGuid()
36 Записывает в DisplayName значение InContentBundleName
37 Вызывает InitDebugColor()
```

<a id="sym-1361439"></a>

## UContentBundleDescriptor::PostLoad

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 40 · function

```
void UContentBundleDescriptor::PostLoad()
```

AST · строки 40–45

```
42 Вызывает InitDebugColor()
44 Вызывает Super::PostLoad()
```

<a id="sym-1361440"></a>

## UContentBundleDescriptor::PostDuplicate

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 48 · function

```
void UContentBundleDescriptor::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 48–57

```
50 Вызывает Super::PostDuplicate(bDuplicateForPIE)
52 Если (!bDuplicateForPIE)
54   Записывает в Guid значение FGuid::NewGuid()
55   Вызывает InitDebugColor()
```

<a id="sym-1361441"></a>

## UContentBundleDescriptor::InitDebugColor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleDescriptor.cpp, строка 60 · function

```
void UContentBundleDescriptor::InitDebugColor()
```

AST · строки 60–67

```
63 Если (DebugColor == FColor::Black)
65   Записывает в DebugColor значение FColor::MakeRandomSeededColor(GetTypeHash(Guid))
```

<a id="sym-1361442"></a>

## FContentBundleEditor::FContentBundleEditor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 25 · function

```
FContentBundleEditor::FContentBundleEditor(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

AST · строки 25–32

```
26 Инициализирует — : FContentBundleBase(InClient, InWorld) , UnsavedActorMonitor(nullptr) , ExternalStreamingObject(nullptr) , TreeItemID(FGuid::NewGuid()) , bIsBeingEdited(false) , bIsInCook(false)
32 Пустое тело функции.
```

<a id="sym-1361443"></a>

## FContentBundleEditor::~FContentBundleEditor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 34 · function

```
FContentBundleEditor::~FContentBundleEditor()
```

Передаёт управление check с аргументами !bIsInCook. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает check(!bIsInCook)
```

<a id="sym-1361444"></a>

## FContentBundleEditor::DoInitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 39 · function

```
void FContentBundleEditor::DoInitialize()
```

AST · строки 39–47

```
41 Вызывает SetStatus(EContentBundleStatus::Registered)
43 Если (IContentBundleEditorSubsystemInterface* EditorSubsystem = IContentBundleEditorSubsystemInterface::Get())
45   Вызывает EditorSubsystem->NotifyContentBundleAdded(this)
```

<a id="sym-1361445"></a>

## FContentBundleEditor::DoUninitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 49 · function

```
void FContentBundleEditor::DoUninitialize()
```

AST · строки 49–57

```
51 Если (IContentBundleEditorSubsystemInterface* EditorSubsystem = IContentBundleEditorSubsystemInterface::Get())
53   Вызывает EditorSubsystem->NotifyContentBundleRemoved(this)
56 Вызывает SetStatus(EContentBundleStatus::Unknown)
```

<a id="sym-1361446"></a>

## FContentBundleEditor::DoInjectContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 59 · function

```
void FContentBundleEditor::DoInjectContent()
```

AST · строки 59–128

```
61 Объявляет — FString ActorDescContainerPackage;
62 Объявляет — bool bCreatedContainerPath = ContentBundlePaths::BuildActorDescContainerPackagePath(GetDescriptor()->GetPackageRoot(), GetDescriptor()->GetGuid(), GetInjectedWorld()->GetPackage()->GetName(), ActorDescContainerPackage);
63 Если (bCreatedContainerPath)
65   Объявляет — UWorldPartition* WorldPartition = GetInjectedWorld()->GetWorldPartition();
66   Объявляет — UActorDescContainerInstance::FInitializeParams InitParams(*ActorDescContainerPackage);
68   Объявляет — const FTopLevelAssetPath InjectedWorldAssetPath = FSoftObjectPath(GetInjectedWorld()).GetAssetPath();
69   Записывает в InitParams.ContentBundleGuid значение GetDescriptor()->GetGuid()
70   Записывает в InitParams.FilterActorDescFunc значение [&](const FWorldPartitionActorDesc* ActorDesc) { if (ActorDesc->GetActorSoftPath().GetAssetPath() != InjectedWorldAssetPath) { UE_LOGF(LogContentBundle, Display, "%ls Container '%ls' : Actor '%ls' object path doesn't match injected world path '%ls'", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescContainerPackage, *ActorDesc->GetActorSoftPath().ToString(), *InjectedWorldAssetPath.ToString()); return false; } return true; }
85   Записывает в InitParams.OnInitializedFunc значение [this](UActorDescContainerInstance* InActorDescContainerInstance) { check(InActorDescContainerInstance->GetContentBundleGuid() == GetDescriptor()->GetGuid()); }
90   Записывает в ActorDescContainerInstance значение WorldPartition->RegisterActorDescContainerInstance(InitParams)
91   Если (ActorDescContainerInstance.IsValid() && ActorDescContainerInstance->IsInitialized())
93     Вызывает UE_CLOGF(ActorDescContainerInstance->GetActorDescInstanceCount() > 0, LogContentBundle, Log, "%ls ExternalActors in %ls found. %u actors were injected", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescContainerInstance->GetExternalActorPath(), ActorDescContainerInstance->GetActorDescInstanceCount())
95     Вызывает check(GetDescriptor()->GetGuid().IsValid())
97     Если (!ActorDescContainerInstance->GetContainer()->IsEmpty())
99       Записывает в WorldDataLayersActorReference значение FWorldDataLayersReference(ActorDescContainerInstance.Get(), BuildWorlDataLayersName())
100       Вызывает SetStatus(EContentBundleStatus::ContentInjected)
102     Иначе
104       Вызывает SetStatus(EContentBundleStatus::ReadyToInject)
107     Записывает в UnsavedActorMonitor значение NewObject<UContentBundleUnsavedActorMonitor>(GetTransientPackage(), NAME_None, RF_Transactional)
108     Вызывает UnsavedActorMonitor->Initialize(*this)
110     Вызывает RegisterDelegates()
112   Иначе
114     Вызывает UE_LOGF(LogContentBundle, Error, "%ls Failed to register actor desc container with %ls", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescContainerPackage)
115     Вызывает SetStatus(EContentBundleStatus::FailedToInject)
118 Иначе
120   Вызывает UE_LOGF(LogContentBundle, Error, "%ls Failed to build Container Package Path using %ls", *ContentBundle::Log::MakeDebugInfoString(*this), *GetInjectedWorld()->GetPackage()->GetName())
121   Вызывает SetStatus(EContentBundleStatus::FailedToInject)
124 Если (IContentBundleEditorSubsystemInterface* EditorSubsystem = IContentBundleEditorSubsystemInterface::Get())
126   Вызывает EditorSubsystem->NotifyContentBundleInjectedContent(this)
```

<a id="sym-1361447"></a>

## FContentBundleEditor::DoInjectContent::__anondae1f1e90102

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 71 · function

```
FContentBundleEditor::DoInjectContent::__anondae1f1e90102(const FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [&]
72 Если (ActorDesc->GetActorSoftPath().GetAssetPath() != InjectedWorldAssetPath)
74   Вызывает UE_LOGF(LogContentBundle, Display, "%ls Container '%ls' : Actor '%ls' object path doesn't match injected world path '%ls'", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescContainerPackage, *ActorDesc->GetActorSoftPath().ToString(), *InjectedWorldAssetPath.ToString())
79   Возвращает false
82 Возвращает true
```

<a id="sym-1361448"></a>

## FContentBundleEditor::DoInjectContent::__anondae1f1e90202

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 86 · function

```
FContentBundleEditor::DoInjectContent::__anondae1f1e90202(UActorDescContainerInstance* InActorDescContainerInstance)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает check(InActorDescContainerInstance->GetContentBundleGuid() == GetDescriptor()->GetGuid())
```

<a id="sym-1361449"></a>

## FContentBundleEditor::DoRemoveContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 130 · function

```
void FContentBundleEditor::DoRemoveContent()
```

AST · строки 130–161

```
132 Вызывает UnreferenceAllActors()
134 Если (IContentBundleEditorSubsystemInterface* EditorSubsystem = IContentBundleEditorSubsystemInterface::Get())
136   Вызывает EditorSubsystem->NotifyContentBundleRemovedContent(this)
140 Вызывает check(!IsBeingEdited())
142 Вызывает WorldDataLayersActorReference.Reset()
144 Вызывает UnsavedActorMonitor->Uninitialize()
147 Если (UActorDescContainerInstance* ContainerInstance = ActorDescContainerInstance.Get(); ContainerInstance && ContainerInstance->IsInitialized())
149   Вызывает UnregisterDelegates()
151   Вызывает GetInjectedWorld()->GetWorldPartition()->UnregisterActorDescContainerInstance(ActorDescContainerInstance.Get())
153 Записывает в ActorDescContainerInstance значение nullptr
155 Записывает в ExternalStreamingObject значение nullptr
156 Вызывает CookPackageIdsToCell.Empty()
158 Вызывает SetStatus(EContentBundleStatus::Registered)
160 Вызывает BroadcastChanged()
```

<a id="sym-1361450"></a>

## FContentBundleEditor::IsValid

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 163 · function

```
bool FContentBundleEditor::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-1361451"></a>

## FContentBundleEditor::HasContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 168 · function

```
bool FContentBundleEditor::HasContent() const
```

AST · строки 168–171

```
170 Возвращает !!ExternalStreamingObject
```

<a id="sym-1361452"></a>

## FContentBundleEditor::AddActor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 173 · function

```
bool FContentBundleEditor::AddActor(AActor * InActor)
```

AST · строки 173–209

```
175 Вызывает check(GetStatus() == EContentBundleStatus::ContentInjected || GetStatus() == EContentBundleStatus::ReadyToInject)
177 Если (InActor->GetWorld() != GetInjectedWorld() || InActor->HasAllFlags(RF_Transient) || !InActor->IsMainPackageActor())
179   Возвращает false
182 Если (InActor->IsA<AWorldDataLayers>())
184   Возвращает false
187 Если (GetStatus() == EContentBundleStatus::ReadyToInject)
189   Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Adding first actor to content bundle.", *ContentBundle::Log::MakeDebugInfoString(*this))
190   Вызывает SetStatus(EContentBundleStatus::ContentInjected)
193 Вызывает check(GetStatus() == EContentBundleStatus::ContentInjected)
196 Вызывает check(!InActor->GetContentBundleGuid().IsValid())
197 Вызывает check(GetDescriptor()->GetGuid().IsValid())
198 Объявляет — FSetActorContentBundleGuid SetActorContentBundleGuid(InActor, GetDescriptor()->GetGuid());
201 Объявляет — FString ActorPackageNameInContentBundle = ContentBundlePaths::MakeExternalActorPackagePath(ActorDescContainerInstance->GetExternalActorPath(), InActor->GetName());
202 Вызывает verify(InActor->GetPackage()->Rename(*ActorPackageNameInContentBundle))
204 Вызывает UnsavedActorMonitor->MonitorActor(InActor)
206 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Added new actor %ls, ActorCount:  %u. Package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *InActor->GetActorNameOrLabel(), GetActorCount(), *InActor->GetPackage()->GetName())
208 Возвращает true
```

<a id="sym-1361453"></a>

## FContentBundleEditor::ContainsActor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 211 · function

```
bool FContentBundleEditor::ContainsActor(const AActor * InActor) const
```

AST · строки 211–219

```
213 Если (InActor != nullptr)
215   Возвращает ActorDescContainerInstance->GetActorDescInstance(InActor->GetActorGuid()) != nullptr || UnsavedActorMonitor->IsMonitoring(InActor)
218 Возвращает false
```

<a id="sym-1361454"></a>

## FContentBundleEditor::GetActors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 221 · function

```
bool FContentBundleEditor::GetActors(TArray<AActor * > & Actors)
```

AST · строки 221–251

```
223 Вызывает Actors.Reserve(GetActorCount())
225 Если (ActorDescContainerInstance.IsValid())
227   Цикл — for (UActorDescContainerInstance::TIterator<> It(ActorDescContainerInstance.Get()); It; ++It)
229     Если (AActor* Actor = It->GetActor())
231       Если (Actor != WorldDataLayersActorReference.Get())
233         Вызывает Actors.Add(Actor)
239 Если (UnsavedActorMonitor)
241   Перебор — for (auto UnsavedActor : UnsavedActorMonitor->GetUnsavedActors())
243     Если (UnsavedActor.IsValid())
245       Вызывает Actors.Add(UnsavedActor.Get())
250 Возвращает !Actors.IsEmpty()
```

<a id="sym-1361455"></a>

## FContentBundleEditor::HasUserPlacedActors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 253 · function

```
bool FContentBundleEditor::HasUserPlacedActors() const
```

AST · строки 253–258

```
256 Объявляет — bool bActorDescContHasUserPlacedActors = ActorDescContainerInstance.IsValid() && ActorDescContainerInstance->GetActorDescInstanceCount() > 1;
257 Возвращает (bActorDescContHasUserPlacedActors || UnsavedActorMonitor->IsMonitoringActors())
```

<a id="sym-1361456"></a>

## FContentBundleEditor::GetActorCount

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 260 · function

```
uint32 FContentBundleEditor::GetActorCount() const
```

AST · строки 260–269

```
262 Если (GetStatus() == EContentBundleStatus::ContentInjected)
264   Объявляет — uint32 UnsavedWorldDataLayerCount = WorldDataLayersActorReference.IsValid() && ActorDescContainerInstance.IsValid() && ActorDescContainerInstance->IsEmpty() ? 1 : 0;
265   Возвращает ActorDescContainerInstance->GetActorDescInstanceCount() + UnsavedActorMonitor->GetActorCount() + UnsavedWorldDataLayerCount
268 Возвращает 0
```

<a id="sym-1361457"></a>

## FContentBundleEditor::GetUnsavedActorAcount

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 271 · function

```
uint32 FContentBundleEditor::GetUnsavedActorAcount() const
```

AST · строки 271–279

```
273 Если (GetStatus() == EContentBundleStatus::ContentInjected)
275   Возвращает UnsavedActorMonitor->GetActorCount()
278 Возвращает 0
```

<a id="sym-1361458"></a>

## FContentBundleEditor::ReferenceAllActors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 281 · function

```
void FContentBundleEditor::ReferenceAllActors()
```

AST · строки 281–287

```
283 Если (ActorDescContainerInstance.IsValid())
285   Вызывает ActorDescContainerInstance->LoadAllActors(ForceLoadedActors)
```

<a id="sym-1361459"></a>

## FContentBundleEditor::UnreferenceAllActors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 289 · function

```
void FContentBundleEditor::UnreferenceAllActors()
```

Передаёт управление ForceLoadedActors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает ForceLoadedActors.Empty()
```

<a id="sym-1361460"></a>

## FContentBundleEditor::StartEditing

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 294 · function

```
void FContentBundleEditor::StartEditing()
```

AST · строки 294–301

```
296 Вызывает check(GetStatus() == EContentBundleStatus::ReadyToInject || GetStatus() == EContentBundleStatus::ContentInjected)
298 Вызывает UnsavedActorMonitor->StartListenOnActorEvents()
300 Записывает в bIsBeingEdited значение true
```

<a id="sym-1361461"></a>

## FContentBundleEditor::StopEditing

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 303 · function

```
void FContentBundleEditor::StopEditing()
```

AST · строки 303–310

```
305 Вызывает check(GetStatus() == EContentBundleStatus::ReadyToInject || GetStatus() == EContentBundleStatus::ContentInjected)
307 Вызывает UnsavedActorMonitor->StopListeningOnActorEvents()
309 Записывает в bIsBeingEdited значение false
```

<a id="sym-1361462"></a>

## FContentBundleEditor::InjectBaseContent

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 312 · function

```
void FContentBundleEditor::InjectBaseContent()
```

AST · строки 312–330

```
314 Вызывает check(GetStatus() == EContentBundleStatus::ReadyToInject)
315 Вызывает UE_LOGF(LogContentBundle, Log, "%ls Injecting Base Content", *ContentBundle::Log::MakeDebugInfoString(*this))
317 Объявляет — FActorSpawnParameters SpawnParameters;
318 Записывает в SpawnParameters.Name значение BuildWorlDataLayersName()
319 Записывает в SpawnParameters.OverrideLevel значение GetInjectedWorld()->PersistentLevel
320 Записывает в SpawnParameters.OverridePackage значение CreateActorPackage(SpawnParameters.Name)
321 Записывает в SpawnParameters.bCreateActorPackage значение false
323 Записывает в WorldDataLayersActorReference значение FWorldDataLayersReference(SpawnParameters)
325 Вызывает WorldDataLayersActorReference->SetActorLabel(GetDisplayName())
327 Вызывает SetStatus(EContentBundleStatus::ContentInjected)
329 Вызывает BroadcastChanged()
```

<a id="sym-1361463"></a>

## FContentBundleEditor::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 332 · function

```
void FContentBundleEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 332–338

```
334 Вызывает FContentBundleBase::AddReferencedObjects(Collector)
336 Вызывает Collector.AddReferencedObject(ExternalStreamingObject)
337 Вызывает Collector.AddReferencedObject(UnsavedActorMonitor)
```

<a id="sym-1361464"></a>

## FContentBundleEditor::GenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 340 · function

```
void FContentBundleEditor::GenerateStreaming(TArray<FString> * OutPackageToGenerate,bool bIsPIE)
```

AST · строки 340–389

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FContentBundleEditor::GenerateStreaming)
345 Если (GetStatus() != EContentBundleStatus::ContentInjected)
347   Завершает вызов без значения
350 Объявляет — FActorDescContainerInstanceCollection Collection({ TObjectPtr<UActorDescContainerInstance>(ActorDescContainerInstance.Get()) });
351 Объявляет — UWorldPartition::FGenerateStreamingParams Params = UWorldPartition::FGenerateStreamingParams() .SetContainerInstanceCollection(Collection, FStreamingGenerationContainerInstanceCollection::ECollectionType::BaseAsContentBundle);
355 Если (!bIsPIE && !IsRunningCookCommandlet())
357   Вызывает Params.SetOutputLogType(TEXT(""))
360 Объявляет — UWorldPartition::FGenerateStreamingContext Context = UWorldPartition::FGenerateStreamingContext() .SetLevelPackagesToGenerate(OutPackageToGenerate);
363 Объявляет — UWorldPartition* WorldPartition = GetInjectedWorld()->GetWorldPartition();
364 Вызывает WorldPartition->GenerateContainerStreaming(Params, Context)
366 Записывает в ExternalStreamingObject значение WorldPartition->FlushStreamingToExternalStreamingObject()
367 Вызывает ExternalStreamingObject->SetPackagePathToCreate(GetExternalStreamingObjectPackagePath())
369 Объявляет — uint32 CellCount = 0;
370 Вызывает ExternalStreamingObject->ForEachStreamingCells([&CellCount](const UWorldPartitionRuntimeCell& Cell) { CellCount++; return true; })
375 Вызывает UE_LOGF(LogContentBundle, Log, "%ls Generated streaming cells. %u cells were generated", *ContentBundle::Log::MakeDebugInfoString(*this), CellCount)
377 Если (bIsPIE)
379   Объявляет — UContentBundleManager* ContentBundleManager = GetInjectedWorld()->ContentBundleManager;
380   Объявляет — UContentBundleDuplicateForPIEHelper* DuplicateForPIEHelper = ContentBundleManager->GetPIEDuplicateHelper();
381   Если (!DuplicateForPIEHelper->StoreContentBundleStreamingObect(*this, ExternalStreamingObject))
383     Вызывает UE_LOGF(LogContentBundle, Error, "%ls Failed to store streaming object. PIE duplication will not work.", *ContentBundle::Log::MakeDebugInfoString(*this))
387   Записывает в ExternalStreamingObject значение nullptr
```

<a id="sym-1361465"></a>

## FContentBundleEditor::GenerateStreaming::__anondae1f1e90302

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 371 · function

```
FContentBundleEditor::GenerateStreaming::__anondae1f1e90302(const UWorldPartitionRuntimeCell& Cell)
```

Лямбда AST · строки 371–374

```
370 Захват лямбды — [&CellCount]
372 Операция — CellCount++
373 Возвращает true
```

<a id="sym-1361466"></a>

## FContentBundleEditor::OnBeginCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 391 · function

```
void FContentBundleEditor::OnBeginCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 391–396

```
393 Вызывает check(!bIsInCook)
394 Вызывает CookContext.RegisterPackageCookPackageGenerator(this)
395 Записывает в bIsInCook значение true
```

<a id="sym-1361467"></a>

## FContentBundleEditor::OnEndCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 398 · function

```
void FContentBundleEditor::OnEndCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 398–403

```
400 Вызывает check(bIsInCook)
401 Вызывает CookContext.UnregisterPackageCookPackageGenerator(this)
402 Записывает в bIsInCook значение false
```

<a id="sym-1361468"></a>

## FContentBundleEditor::GatherPackagesToCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 405 · function

```
bool FContentBundleEditor::GatherPackagesToCook(class IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 405–441

```
407 Объявляет — TArray<FString> PackageToGenerate;
408 Объявляет — const bool bIsPIE = false;
409 Вызывает GenerateStreaming(&PackageToGenerate, bIsPIE)
411 Вызывает CookPackageIdsToCell.Empty()
413 Объявляет — bool bIsSuccess = true;
416 Если (HasCookedContent() && UWorldPartitionSettings::GetEDLCookFilters().IsEmpty())
418   Вызывает ExternalStreamingObject->ForEachStreamingCells([this, &bIsSuccess, &CookContext](UWorldPartitionRuntimeCell& RuntimeCell) { if (const FWorldPartitionCookPackage* CookPackage = CookContext.AddPackageToGenerate(this, &RuntimeCell, ContentBundlePaths::GetCookedContentBundleLevelFolder(*this), RuntimeCell.GetPackageNameToCreate())) { CookPackageIdsToCell.Emplace(CookPackage->PackageId, &RuntimeCell); } else { UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to add cell package %ls in cook context.", *ContentBundle::Log::MakeDebugInfoString(*this), *RuntimeCell.GetPackageNameToCreate()); bIsSuccess = false; } })
431   Объявляет — const FWorldPartitionCookPackage* CookPackage = CookContext.AddPackageToGenerate(this, ExternalStreamingObject, ContentBundlePaths::GetCookedContentBundleLevelFolder(*this), GetExternalStreamingObjectPackageName());
432   Если (CookPackage == nullptr)
434     Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to add streaming object package in cook context.", *ContentBundle::Log::MakeDebugInfoString(*this))
435     Записывает в bIsSuccess значение false
440 Возвращает bIsSuccess
```

<a id="sym-1361469"></a>

## FContentBundleEditor::GatherPackagesToCook::__anondae1f1e90402

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 419 · function

```
FContentBundleEditor::GatherPackagesToCook::__anondae1f1e90402(UWorldPartitionRuntimeCell& RuntimeCell)
```

Лямбда AST · строки 419–429

```
418 Захват лямбды — [this, &bIsSuccess, &CookContext]
420 Если (const FWorldPartitionCookPackage* CookPackage = CookContext.AddPackageToGenerate(this, &RuntimeCell, ContentBundlePaths::GetCookedContentBundleLevelFolder(*this), RuntimeCell.GetPackageNameToCreate()))
422   Вызывает CookPackageIdsToCell.Emplace(CookPackage->PackageId, &RuntimeCell)
424 Иначе
426   Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to add cell package %ls in cook context.", *ContentBundle::Log::MakeDebugInfoString(*this), *RuntimeCell.GetPackageNameToCreate())
427   Записывает в bIsSuccess значение false
```

<a id="sym-1361470"></a>

## FContentBundleEditor::PopulateGeneratorPackageForCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 443 · function

```
bool FContentBundleEditor::PopulateGeneratorPackageForCook(class IWorldPartitionCookPackageContext & CookContext,const TArray<FWorldPartitionCookPackage * > & PackagesToCook,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 443–480

```
445 Объявляет — bool bIsSuccess = true;
447 Если (HasCookedContent())
449   Вызывает UE_LOGF(LogContentBundle, Log, "%ls[Cook] Populating Generator Package. %u Packages", *ContentBundle::Log::MakeDebugInfoString(*this), PackagesToCook.Num())
451   Перебор — for (const FWorldPartitionCookPackage* CookPackage : PackagesToCook)
453     Если (CookPackage->Type == FWorldPartitionCookPackage::EType::Level)
455       Объявляет — UWorldPartitionRuntimeCell** MatchingCell = const_cast<UWorldPartitionRuntimeCell**>(CookPackageIdsToCell.Find(CookPackage->PackageId));
456       Если (UWorldPartitionRuntimeCell* Cell = MatchingCell ? *MatchingCell : nullptr)
459         Вызывает check(Cell->GetOuter() == ExternalStreamingObject)
461         Если (!Cell->OnPopulateGeneratorPackageForCook(CookContext, CookPackage->GetPackage()))
463           Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to prepare cell with package %ls for cook.", *ContentBundle::Log::MakeDebugInfoString(*this), *CookPackage->RelativePath)
464           Записывает в bIsSuccess значение false
467       Иначе
469         Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Could not find cell for package %ls while populating generator packages.", *ContentBundle::Log::MakeDebugInfoString(*this), *CookPackage->RelativePath)
470         Записывает в bIsSuccess значение false
475   Вызывает ExternalStreamingObject->OnPopulateGeneratorPackageForCook(CookContext, nullptr)
479 Возвращает bIsSuccess
```

<a id="sym-1361471"></a>

## FContentBundleEditor::PopulateGeneratedPackageForCook

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 482 · function

```
bool FContentBundleEditor::PopulateGeneratedPackageForCook(class IWorldPartitionCookPackageContext & CookContext,const FWorldPartitionCookPackage & PackageToCook,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 482–550

```
484 Объявляет — bool bIsSuccess = true;
486 Вызывает UE_LOGF(LogContentBundle, Log, "%ls[Cook] Populating Generated Package %ls", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
488 Если (PackageToCook.Type == FWorldPartitionCookPackage::EType::Level)
490   Если (UWorldPartitionRuntimeCell** MatchingCell = const_cast<UWorldPartitionRuntimeCell**>(CookPackageIdsToCell.Find(PackageToCook.PackageId)))
492     Объявляет — UWorldPartitionRuntimeCell* Cell = *MatchingCell;
493     Если (ensure(Cell))
495       Если (!Cell->IsAlwaysLoaded())
497         Объявляет — TArray<UPackage*> ModifiedPackages;
498         Если (Cell->OnPopulateGeneratedPackageForCook(CookContext, PackageToCook.GetPackage(), OutModifiedPackages))
500           Объявляет — UWorld* CellWorld = FindObject<UWorld>(PackageToCook.GetPackage(), *GetInjectedWorld()->GetName());
501           Если (CellWorld != nullptr)
508             Если (!FWorldPartitionLevelHelper::RemapLevelCellPathInContentBundle(CellWorld->PersistentLevel, this, Cell))
510               Вызывает UE_LOGF(LogContentBundle, Warning, "%ls[Cook] Failed to Remap cell in level for package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
511               Записывает в bIsSuccess значение false
514           Иначе
516             Вызывает UE_LOGF(LogContentBundle, Warning, "%ls[Cook] Failed to retrieve cell world from package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
517             Записывает в bIsSuccess значение false
520         Иначе
522           Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to populate cell package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
523           Записывает в bIsSuccess значение false
526       Иначе
528         Вызывает UE_LOGF(LogContentBundle, Warning, "%ls[Cook] Cell %ls is flagged always loaded. Content Bundles cells should never be always loaded. It will not be populated and be empty at runtime.", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
530         Записывает в bIsSuccess значение false
534   Иначе
536     Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Could not find cell for package %ls while populating generated pacakges.", *ContentBundle::Log::MakeDebugInfoString(*this), *PackageToCook.RelativePath)
537     Записывает в bIsSuccess значение false
540 Иначе
542   Если (!ExternalStreamingObject->OnPopulateGeneratedPackageForCook(CookContext, PackageToCook.GetPackage(), OutModifiedPackages))
544     Вызывает UE_LOGF(LogContentBundle, Error, "%ls[Cook] Failed to rename streaming object package.", *ContentBundle::Log::MakeDebugInfoString(*this))
545     Записывает в bIsSuccess значение false
549 Возвращает bIsSuccess
```

<a id="sym-1361472"></a>

## FContentBundleEditor::GetCellForPackage

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 552 · function

```
UWorldPartitionRuntimeCell * FContentBundleEditor::GetCellForPackage(const FWorldPartitionCookPackage & PackageToCook) const
```

AST · строки 552–556

```
554 Объявляет — UWorldPartitionRuntimeCell** MatchingCell = const_cast<UWorldPartitionRuntimeCell**>(CookPackageIdsToCell.Find(PackageToCook.PackageId));
555 Возвращает MatchingCell ? *MatchingCell : nullptr
```

<a id="sym-1361473"></a>

## FContentBundleEditor::BroadcastChanged

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 558 · function

```
void FContentBundleEditor::BroadcastChanged()
```

AST · строки 558–564

```
560 Если (IContentBundleEditorSubsystemInterface* EditorSubsystem = IContentBundleEditorSubsystemInterface::Get())
562   Вызывает EditorSubsystem->NotifyContentBundleChanged(this)
```

<a id="sym-1361474"></a>

## FContentBundleEditor::CreateActorPackage

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 566 · function

```
UPackage * FContentBundleEditor::CreateActorPackage(const FName & ActorName) const
```

AST · строки 566–574

```
568 Объявляет — FString ActorPackagePath = ULevel::GetActorPackageName(ActorDescContainerInstance->GetExternalActorPath(), EActorPackagingScheme::Reduced, ActorName.ToString());
569 Объявляет — UPackage* ActorPackage = CreatePackage(*ActorPackagePath);
571 Вызывает ActorPackage->SetDirtyFlag(true)
573 Возвращает ActorPackage
```

<a id="sym-1361475"></a>

## FContentBundleEditor::BuildWorlDataLayersName

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 576 · function

```
FName FContentBundleEditor::BuildWorlDataLayersName() const
```

AST · строки 576–579

```
578 Возвращает *GetDescriptor()->GetGuid().ToString()
```

<a id="sym-1361476"></a>

## FContentBundleEditor::RegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 581 · function

```
void FContentBundleEditor::RegisterDelegates()
```

AST · строки 581–585

```
583 Вызывает ActorDescContainerInstance->OnActorDescInstanceAddedEvent.AddRaw(this, &FContentBundleEditor::OnActorDescInstanceAdded)
584 Вызывает ActorDescContainerInstance->OnActorDescInstanceRemovedEvent.AddRaw(this, &FContentBundleEditor::OnActorDescInstanceRemoved)
```

<a id="sym-1361477"></a>

## FContentBundleEditor::UnregisterDelegates

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 587 · function

```
void FContentBundleEditor::UnregisterDelegates()
```

AST · строки 587–591

```
589 Вызывает ActorDescContainerInstance->OnActorDescInstanceAddedEvent.RemoveAll(this)
590 Вызывает ActorDescContainerInstance->OnActorDescInstanceRemovedEvent.RemoveAll(this)
```

<a id="sym-1361478"></a>

## FContentBundleEditor::OnActorDescInstanceAdded

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 593 · function

```
void FContentBundleEditor::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 593–600

```
595 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Added actor %ls to container, ActorCount: %u. Package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescInstance->GetActorLabelOrName().ToString(), GetActorCount(), *ActorDescInstance->GetActorPackage().ToString())
598 Объявляет — AActor* Actor = ActorDescInstance->GetActor();
599 Вызывает UnsavedActorMonitor->StopMonitoringActor(Actor)
```

<a id="sym-1361479"></a>

## FContentBundleEditor::OnActorDescInstanceRemoved

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 602 · function

```
void FContentBundleEditor::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 602–617

```
604 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Removed actor %ls from container, ActorCount:  %u. Package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *ActorDescInstance->GetActorLabelOrName().ToString(), GetActorCount(), *ActorDescInstance->GetActorPackage().ToString())
607 Если (!HasUserPlacedActors())
609   Если (GetStatus() == EContentBundleStatus::ContentInjected)
611     Вызывает SetStatus(EContentBundleStatus::ReadyToInject)
615 Объявляет — AActor* ActorInWorld = ActorDescInstance->GetActor(false, false);
616 Вызывает check(ActorInWorld == nullptr || !UnsavedActorMonitor->IsMonitoring(ActorInWorld))
```

<a id="sym-1361480"></a>

## FContentBundleEditor::OnUnsavedActorDeleted

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 619 · function

```
void FContentBundleEditor::OnUnsavedActorDeleted(AActor * Actor)
```

AST · строки 619–628

```
621 Вызывает UE_LOGF(LogContentBundle, Verbose, "%ls Removed unsaved actor %ls, ActorCount: %u. Package %ls.", *ContentBundle::Log::MakeDebugInfoString(*this), *Actor->GetActorNameOrLabel(), GetActorCount(), *Actor->GetPackage()->GetName())
624 Если (!HasUserPlacedActors())
626   Вызывает SetStatus(EContentBundleStatus::ReadyToInject)
```

<a id="sym-1361481"></a>

## UContentBundleUnsavedActorMonitor::~UContentBundleUnsavedActorMonitor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 632 · function

```
UContentBundleUnsavedActorMonitor::~UContentBundleUnsavedActorMonitor()
```

AST · строки 632–638

```
634 Ветка препроцессора — #if WITH_EDITOR
635   Вызывает check(UnsavedActors.IsEmpty())
636   Вызывает check(ContentBundle == nullptr)
```

<a id="sym-1361482"></a>

## UContentBundleUnsavedActorMonitor::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 642 · function

```
void UContentBundleUnsavedActorMonitor::Initialize(FContentBundleEditor & InContentBundleEditor)
```

AST · строки 642–645

```
644 Записывает в ContentBundle значение &InContentBundleEditor
```

<a id="sym-1361483"></a>

## UContentBundleUnsavedActorMonitor::StartListenOnActorEvents

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 647 · function

```
void UContentBundleUnsavedActorMonitor::StartListenOnActorEvents()
```

AST · строки 647–650

```
649 Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &UContentBundleUnsavedActorMonitor::OnActorDeleted)
```

<a id="sym-1361484"></a>

## UContentBundleUnsavedActorMonitor::StopListeningOnActorEvents

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 652 · function

```
void UContentBundleUnsavedActorMonitor::StopListeningOnActorEvents()
```

AST · строки 652–655

```
654 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-1361485"></a>

## UContentBundleUnsavedActorMonitor::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 657 · function

```
void UContentBundleUnsavedActorMonitor::Uninitialize()
```

AST · строки 657–672

```
659 Вызывает StopListeningOnActorEvents()
661 Перебор — for (TWeakObjectPtr<AActor>& ActorPtr : UnsavedActors)
664   Если (AActor* Actor = ActorPtr.Get())
666     Вызывает ContentBundle->GetInjectedWorld()->DestroyActor(Actor)
669 Вызывает UnsavedActors.Empty()
671 Записывает в ContentBundle значение nullptr
```

<a id="sym-1361486"></a>

## UContentBundleUnsavedActorMonitor::MonitorActor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 674 · function

```
void UContentBundleUnsavedActorMonitor::MonitorActor(AActor * InActor)
```

AST · строки 674–678

```
676 Вызывает Modify()
677 Вызывает UnsavedActors.Add(InActor)
```

<a id="sym-1361487"></a>

## UContentBundleUnsavedActorMonitor::StopMonitoringActor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 680 · function

```
bool UContentBundleUnsavedActorMonitor::StopMonitoringActor(AActor * InActor)
```

AST · строки 680–692

```
682 Объявляет — uint32 Idx = UnsavedActors.IndexOfByKey(InActor);
683 Если (Idx != INDEX_NONE)
685   Вызывает Modify()
686   Вызывает UnsavedActors.Remove(InActor)
687   Вызывает check(UnsavedActors.IndexOfByKey(InActor) == INDEX_NONE)
688   Возвращает true
691 Возвращает false
```

<a id="sym-1361488"></a>

## UContentBundleUnsavedActorMonitor::IsMonitoring

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 694 · function

```
bool UContentBundleUnsavedActorMonitor::IsMonitoring(const AActor * Actor) const
```

Возвращает результат UnsavedActors.Contains с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает UnsavedActors.Contains(Actor)
```

<a id="sym-1361489"></a>

## UContentBundleUnsavedActorMonitor::OnActorDeleted

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditor.cpp, строка 699 · function

```
void UContentBundleUnsavedActorMonitor::OnActorDeleted(AActor * InActor)
```

AST · строки 699–705

```
701 Если (StopMonitoringActor(InActor))
703   Вызывает ContentBundle->OnUnsavedActorDeleted(InActor)
```

<a id="sym-1361490"></a>

## IContentBundleEditorSubsystemInterface::SetInstance

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.cpp, строка 9 · function

```
void IContentBundleEditorSubsystemInterface::SetInstance(IContentBundleEditorSubsystemInterface * InInstance)
```

AST · строки 9–13

```
11 Вызывает check(InInstance == nullptr || Instance == nullptr)
12 Записывает в Instance значение InInstance
```

<a id="sym-1361491"></a>

## UContentBundleEngineSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 13 · function

```
void UContentBundleEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 13–27

```
15 Вызывает Super::Initialize(Collection)
17 Объявляет — UClass* ContentBundlTypeFactoryClassValue = ContentBundleTypeFactoryClass.Get();
18 Если (!ContentBundlTypeFactoryClassValue)
20   Записывает в ContentBundlTypeFactoryClassValue значение UContentBundleTypeFactory::StaticClass()
22 Записывает в ContentBundleTypeFactory значение NewObject<UContentBundleTypeFactory>(this, ContentBundlTypeFactoryClassValue)
23 Вызывает check(ContentBundleTypeFactory)
25 Вызывает FWorldDelegates::OnPreWorldInitialization.AddUObject(this, &UContentBundleEngineSubsystem::OnPreWorldInitialization)
26 Вызывает FWorldDelegates::OnPostWorldCleanup.AddUObject(this, &UContentBundleEngineSubsystem::OnWorldPostCleanup)
```

<a id="sym-1361492"></a>

## UContentBundleEngineSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 29 · function

```
void UContentBundleEngineSubsystem::Deinitialize()
```

AST · строки 29–37

```
31 Вызывает ContentBundleClients.Empty()
33 Вызывает FWorldDelegates::OnPreWorldInitialization.RemoveAll(this)
34 Вызывает FWorldDelegates::OnPostWorldCleanup.RemoveAll(this)
36 Записывает в ContentBundleTypeFactory значение nullptr
```

<a id="sym-1361493"></a>

## UContentBundleEngineSubsystem::RegisterContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 39 · function

```
TSharedPtr<FContentBundleClient> UContentBundleEngineSubsystem::RegisterContentBundle(const UContentBundleDescriptor * Descriptor,const FString & ClientDisplayName)
```

AST · строки 39–63

```
41 Если (Descriptor != nullptr)
43   Объявляет — TSharedPtr<FContentBundleClient>* RegisteredClient = FindRegisteredClient(Descriptor);
44   Если (RegisteredClient == nullptr)
46     Вызывает check(FindRegisteredClient(Descriptor) == nullptr)
46     Операция — ;
48     Объявляет — TSharedPtr<FContentBundleClient>& ContentBundleClient = ContentBundleClients.Add_GetRef(ContentBundleTypeFactory->CreateClient(Descriptor, ClientDisplayName));
50     Вызывает UE_LOGF(LogContentBundle, Log, "[Client] New client registered. Client: %ls, Descriptor: %ls", *ContentBundleClient->GetDisplayName(), *ContentBundleClient->GetDescriptor()->GetDisplayName())
52     Вызывает OnContentBundleClientRegistered.Broadcast(ContentBundleClient)
54     Возвращает ContentBundleClient
56   Иначе
58     Вызывает UE_LOGF(LogContentBundle, Error, "[Client] Content bundle descriptor %ls is already registered by client %ls", *Descriptor->GetDisplayName(), *(*RegisteredClient)->GetDisplayName())
62 Возвращает nullptr
```

<a id="sym-1361494"></a>

## UContentBundleEngineSubsystem::UnregisterContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 65 · function

```
void UContentBundleEngineSubsystem::UnregisterContentBundle(FContentBundleClient & InClient)
```

AST · строки 65–84

```
67 Объявляет — uint32 Index = ContentBundleClients.IndexOfByPredicate([&InClient](const TSharedPtr<FContentBundleClient>& Client) {return Client.Get() == &InClient;});
68 Если (Index != INDEX_NONE)
70   Объявляет — const UContentBundleDescriptor* DescriptorBackup = InClient.GetDescriptor();
71   Вызывает check(FindRegisteredClient(DescriptorBackup) != nullptr)
73   Вызывает UE_LOGF(LogContentBundle, Log, "[Client] Unregistered Client. Client: %ls, Descriptor: %ls", *InClient.GetDisplayName(), *InClient.GetDescriptor()->GetDisplayName())
75   Вызывает OnContentBundleClientUnregistered.Broadcast(*ContentBundleClients[Index])
76   Вызывает ContentBundleClients.RemoveAtSwap(Index)
78   Вызывает check(FindRegisteredClient(DescriptorBackup) == nullptr)
80 Иначе
82   Вызывает UE_LOGF(LogContentBundle, Error, "[Client] Cannot unregister client %ls. It was not registered", *InClient.GetDisplayName())
```

<a id="sym-1361495"></a>

## UContentBundleEngineSubsystem::UnregisterContentBundle::__anonf3ac6de70102

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 67 · function

```
UContentBundleEngineSubsystem::UnregisterContentBundle::__anonf3ac6de70102(const TSharedPtr<FContentBundleClient>& Client)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [&InClient]
67 Возвращает Client.Get() == &InClient
```

<a id="sym-1361496"></a>

## UContentBundleEngineSubsystem::RequestContentInjection

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 86 · function

```
void UContentBundleEngineSubsystem::RequestContentInjection(FContentBundleClient & InClient)
```

AST · строки 86–98

```
88 Если (TSharedPtr<FContentBundleClient>* Client = FindRegisteredClient(InClient.GetDescriptor()))
90   Вызывает UE_LOGF(LogContentBundle, Log, "[Client] Client requested content injection. Client: %ls, Descriptor: %ls", *InClient.GetDisplayName(), *InClient.GetDescriptor()->GetDisplayName())
92   Вызывает OnContentBundleClientRequestedContentInjection.Broadcast(**Client)
94 Иначе
96   Вызывает UE_LOGF(LogContentBundle, Error, "[Client] Cannot inject client %ls\'s content. It was not registered", *InClient.GetDisplayName())
```

<a id="sym-1361497"></a>

## UContentBundleEngineSubsystem::RequestContentRemoval

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 100 · function

```
void UContentBundleEngineSubsystem::RequestContentRemoval(FContentBundleClient & InClient)
```

AST · строки 100–112

```
102 Если (TSharedPtr<FContentBundleClient>* Client = FindRegisteredClient(InClient.GetDescriptor()))
104   Вызывает UE_LOGF(LogContentBundle, Log, "[Client] Client requested content removal. Client: %ls, Descriptor: %ls", *InClient.GetDisplayName(), *InClient.GetDescriptor()->GetDisplayName())
106   Вызывает OnContentBundleClientRequestedContentRemoval.Broadcast(**Client)
108 Иначе
110   Вызывает UE_LOGF(LogContentBundle, Error, "[Client] Cannot inject client %ls\'s content. It was not registered", *InClient.GetDisplayName())
```

<a id="sym-1361498"></a>

## UContentBundleEngineSubsystem::GetContentBundleDescriptor

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 114 · function

```
const UContentBundleDescriptor * UContentBundleEngineSubsystem::GetContentBundleDescriptor(const FGuid & ContentBundleGuid) const
```

AST · строки 114–126

```
116 Перебор — for (const TSharedPtr<FContentBundleClient>& Client : ContentBundleClients)
118   Объявляет — const UContentBundleDescriptor* Descriptor = Client->GetDescriptor();
119   Если (Descriptor->GetGuid() == ContentBundleGuid)
121     Возвращает Descriptor
125 Возвращает nullptr
```

<a id="sym-1361499"></a>

## UContentBundleEngineSubsystem::Get

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 128 · function

```
UContentBundleEngineSubsystem * UContentBundleEngineSubsystem::Get()
```

AST · строки 128–136

```
130 Если (GEngine)
132   Возвращает GEngine->GetEngineSubsystem<UContentBundleEngineSubsystem>()
134 Вызывает check(0)
135 Возвращает nullptr
```

<a id="sym-1361500"></a>

## UContentBundleEngineSubsystem::FindRegisteredClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 138 · function

```
TSharedPtr<FContentBundleClient> * UContentBundleEngineSubsystem::FindRegisteredClient(const UContentBundleDescriptor * Descriptor)
```

AST · строки 138–141

```
140 Возвращает ContentBundleClients.FindByPredicate([Descriptor](const TSharedPtr<FContentBundleClient>& Client) { return Client->GetDescriptor() == Descriptor; })
```

<a id="sym-1361501"></a>

## UContentBundleEngineSubsystem::FindRegisteredClient::__anonf3ac6de70202

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 140 · function

```
UContentBundleEngineSubsystem::FindRegisteredClient::__anonf3ac6de70202(const TSharedPtr<FContentBundleClient>& Client)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [Descriptor]
140 Возвращает Client->GetDescriptor() == Descriptor
```

<a id="sym-1361502"></a>

## UContentBundleEngineSubsystem::FindRegisteredClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 143 · function

```
TSharedPtr<FContentBundleClient> * UContentBundleEngineSubsystem::FindRegisteredClient(FContentBundleClient & InClient)
```

AST · строки 143–148

```
145 Объявляет — TSharedPtr<FContentBundleClient>* RegisteredClient = FindRegisteredClient(InClient.GetDescriptor());
146 Вызывает check(RegisteredClient == nullptr || RegisteredClient->Get() == &InClient)
147 Возвращает RegisteredClient
```

<a id="sym-1361503"></a>

## UContentBundleEngineSubsystem::OnPreWorldInitialization

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 150 · function

```
void UContentBundleEngineSubsystem::OnPreWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 150–165

```
152 Если (World->GetWorldPartition() && World->ContentBundleManager == nullptr)
154   Записывает в World->ContentBundleManager значение NewObject<UContentBundleManager>(World)
156 Иначе
156   Если (!World->GetWorldPartition() && World->ContentBundleManager != nullptr)
158     Записывает в World->ContentBundleManager значение nullptr
161 Если (World->ContentBundleManager != nullptr)
163   Вызывает World->ContentBundleManager->Initialize()
```

<a id="sym-1361504"></a>

## UContentBundleEngineSubsystem::OnWorldPostCleanup

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.cpp, строка 167 · function

```
void UContentBundleEngineSubsystem::OnWorldPostCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 167–173

```
169 Если (World->ContentBundleManager != nullptr)
171   Вызывает World->ContentBundleManager->Deinitialize()
```

<a id="sym-1361505"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogContentBundle)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1361506"></a>

## ContentBundle::LogPrivate::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 19 · function

```
FString ContentBundle::LogPrivate::MakeDebugInfoString(const UContentBundleDescriptor & ContentBundleDescriptor)
```

AST · строки 19–22

```
21 Возвращает FString::Printf(TEXT("[CB: %s]"), *ContentBundleDescriptor.GetDisplayName())
```

<a id="sym-1361507"></a>

## ContentBundle::LogPrivate::MakeWorldDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 24 · function

```
FString ContentBundle::LogPrivate::MakeWorldDebugInfoString(UWorld * World)
```

AST · строки 24–27

```
26 Возвращает FString::Printf(TEXT("[%s(%s)]"), *World->GetName(), *GetDebugStringForWorld(World))
```

<a id="sym-1361508"></a>

## ContentBundle::LogPrivate::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 29 · function

```
FString ContentBundle::LogPrivate::MakeDebugInfoString(const UContentBundleDescriptor & ContentBundleDescriptor,UWorld * World)
```

AST · строки 29–32

```
31 Возвращает FString::Printf(TEXT("%s%s"), *MakeDebugInfoString(ContentBundleDescriptor), *MakeWorldDebugInfoString(World))
```

<a id="sym-1361509"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 36 · function

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleBase & ContentBundle)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if !NO_LOGGING
39   Возвращает LogPrivate::MakeDebugInfoString(*ContentBundle.GetDescriptor(), ContentBundle.GetInjectedWorld())
40   Ветка препроцессора — #else
41     Возвращает FString()
```

<a id="sym-1361510"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 45 · function

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleClient & ContentBundleClient)
```

AST · строки 45–52

```
47 Ветка препроцессора — #if !NO_LOGGING
48   Возвращает LogPrivate::MakeDebugInfoString(*ContentBundleClient.GetDescriptor())
49   Ветка препроцессора — #else
50     Возвращает FString()
```

<a id="sym-1361511"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 54 · function

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleContainer & ContentBundleContainer)
```

AST · строки 54–61

```
56 Ветка препроцессора — #if !NO_LOGGING
57   Возвращает LogPrivate::MakeWorldDebugInfoString(ContentBundleContainer.GetInjectedWorld())
58   Ветка препроцессора — #else
59     Возвращает FString()
```

<a id="sym-1361512"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleLog.cpp, строка 63 · function

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleClient & ContentBundleClient,UWorld * World)
```

AST · строки 63–70

```
65 Ветка препроцессора — #if !NO_LOGGING
66   Возвращает LogPrivate::MakeDebugInfoString(*ContentBundleClient.GetDescriptor(), World)
67   Ветка препроцессора — #else
68     Возвращает FString()
```

<a id="sym-1361513"></a>

## ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 19 · function

```
FName ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag()
```

AST · строки 19–24

```
21 Объявляет — static FName ContentBundleAssetRegistryTag(ContentBundleAssetRegistryTagString);
23 Возвращает ContentBundleAssetRegistryTag
```

<a id="sym-1361514"></a>

## ContentBundlePaths::AddRegistryTags

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 26 · function

```
void ContentBundlePaths::AddRegistryTags(FAssetRegistryTagsContext Context,TArray<FGuid> & ContentBundleGuids)
```

AST · строки 26–33

```
28 Если (ContentBundleGuids.Num() > 0)
30   Объявляет — FString ContentBundleGuidsStr = FString::JoinBy(ContentBundleGuids, TEXT(","), [&](const FGuid& Guid) { return Guid.ToString(); });
31   Вызывает Context.AddTag(UObject::FAssetRegistryTag(ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag(), ContentBundleGuidsStr, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1361515"></a>

## ContentBundlePaths::AddRegistryTags::__anone2b732e20102

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 30 · function

```
ContentBundlePaths::AddRegistryTags::__anone2b732e20102(const FGuid& Guid)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [&]
30 Возвращает Guid.ToString()
```

<a id="sym-1361516"></a>

## ContentBundlePaths::ParseContentBundleGuids

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 35 · function

```
TArray<FGuid> ContentBundlePaths::ParseContentBundleGuids(const FAssetData & AssetData)
```

AST · строки 35–46

```
37 Объявляет — FString ContentBundleGuidsStr;
38 Если (AssetData.GetTagValue(ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag(), ContentBundleGuidsStr))
40   Возвращает ParseContentBundleGuids(ContentBundleGuidsStr)
42 Иначе
44   Возвращает TArray<FGuid>()
```

<a id="sym-1361517"></a>

## ContentBundlePaths::ParseContentBundleGuids

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 48 · function

```
TArray<FGuid> ContentBundlePaths::ParseContentBundleGuids(const FString & ContentBundleGuidsStr)
```

AST · строки 48–64

```
50 Объявляет — TArray<FGuid> ContentBundleGuids;
51 Объявляет — TArray<FString> ContentBundleGuidsStrArray;
53 Вызывает ContentBundleGuidsStr.ParseIntoArray(ContentBundleGuidsStrArray, TEXT(","))
54 Перебор — for (const FString& GuidStr : ContentBundleGuidsStrArray)
56   Объявляет — FGuid ContentBundleGuid;
57   Если (FGuid::Parse(GuidStr, ContentBundleGuid))
59     Вызывает ContentBundleGuids.Add(ContentBundleGuid)
63 Возвращает ContentBundleGuids
```

<a id="sym-1361518"></a>

## ContentBundlePaths::GetCookedContentBundleLevelFolder

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 66 · function

```
FString ContentBundlePaths::GetCookedContentBundleLevelFolder(const FContentBundleBase & ContentBundle)
```

AST · строки 66–78

```
68 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> GeneratedContentBundleLevelFolder;
69 Обновляет GeneratedContentBundleLevelFolder операцией += с TEXT("/")
70 Обновляет GeneratedContentBundleLevelFolder операцией += с ContentBundle.GetDescriptor()->GetPackageRoot()
71 Обновляет GeneratedContentBundleLevelFolder операцией += с TEXT("/CB/")
72 Обновляет GeneratedContentBundleLevelFolder операцией += с GetRelativeLevelFolder(ContentBundle)
73 Обновляет GeneratedContentBundleLevelFolder операцией += с TEXT("/")
75 Объявляет — FString Result = *GeneratedContentBundleLevelFolder;
76 Вызывает FPaths::RemoveDuplicateSlashes(Result)
77 Возвращает Result
```

<a id="sym-1361519"></a>

## ContentBundlePaths::GetRelativeLevelFolder

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 80 · function

```
FString ContentBundlePaths::GetRelativeLevelFolder(const FContentBundleBase & ContentBundle)
```

AST · строки 80–96

```
82 Объявляет — const UWorld* InjectedWorld = ContentBundle.GetInjectedWorld();
83 Объявляет — FString WorldPackageName = InjectedWorld->GetPackage()->GetName();
85 Вызывает UE_CLOGF(!FPackageName::IsValidPath(WorldPackageName), LogContentBundle, Warning, "Invalid world package name '%ls' (maybe not yet mounted), Content Bundle won't work as expected", *WorldPackageName)
87 Объявляет — FString PackageRoot, PackagePath, PackageName;
88 Вызывает FPackageName::SplitPackageName(WorldPackageName, &PackageRoot, &PackagePath, &PackageName)
90 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> RelativeLevelFolder;
91 Обновляет RelativeLevelFolder операцией += с PackagePath
92 Обновляет RelativeLevelFolder операцией += с PackageName
93 Обновляет RelativeLevelFolder операцией += с TEXT("/")
95 Возвращает *RelativeLevelFolder
```

<a id="sym-1361520"></a>

## ContentBundlePaths::MakeExternalActorPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 100 · function

```
FString ContentBundlePaths::MakeExternalActorPackagePath(const FString & ContentBundleExternalActorFolder,const FString & ActorName)
```

AST · строки 100–105

```
102 Объявляет — const FString ContentBundleExternalActor = ULevel::GetActorPackageName(ContentBundleExternalActorFolder, EActorPackagingScheme::Reduced, *ActorName);
103 Вызывает check(IsAContentBundleExternalActorPackagePath(ContentBundleExternalActor))
104 Возвращает ContentBundleExternalActor
```

<a id="sym-1361521"></a>

## ContentBundlePaths::IsAContentBundleExternalActorPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 107 · function

```
bool ContentBundlePaths::IsAContentBundleExternalActorPackagePath(FStringView InPackagePath)
```

AST · строки 107–110

```
109 Возвращает GetContentBundleGuidFromExternalActorPackagePath(InPackagePath).IsValid()
```

<a id="sym-1361522"></a>

## ContentBundlePaths::GetRelativeExternalActorPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 112 · function

```
FStringView ContentBundlePaths::GetRelativeExternalActorPackagePath(FStringView InContentBundleExternalActorPackagePath)
```

AST · строки 112–126

```
114 Объявляет — FStringView RelativeContentBundlePath = GetActorPathRelativeToExternalActors(InContentBundleExternalActorPackagePath);
115 Если (!RelativeContentBundlePath.IsEmpty())
117   Вызывает check(RelativeContentBundlePath.Left(GetContentBundleFolder().Len()).Equals(GetContentBundleFolder()))
118   Записывает в RelativeContentBundlePath значение RelativeContentBundlePath.RightChop(GetContentBundleFolder().Len())
119   Если (!RelativeContentBundlePath.IsEmpty())
121     Возвращает RelativeContentBundlePath.RightChop(RelativeContentBundlePath.Find(TEXT("/")))
125 Возвращает FStringView()
```

<a id="sym-1361523"></a>

## ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 128 · function

```
FGuid ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath(FStringView InContentBundleExternalActorPackagePath)
```

AST · строки 128–145

```
130 Объявляет — FGuid Result;
132 Объявляет — FStringView RelativeContentBundlePath = GetActorPathRelativeToExternalActors(InContentBundleExternalActorPackagePath);
133 Если (!RelativeContentBundlePath.IsEmpty())
135   Вызывает check(RelativeContentBundlePath.Left(GetContentBundleFolder().Len()).Equals(GetContentBundleFolder()))
136   Записывает в RelativeContentBundlePath значение RelativeContentBundlePath.RightChop(GetContentBundleFolder().Len())
137   Если (!RelativeContentBundlePath.IsEmpty())
139     Записывает в RelativeContentBundlePath значение RelativeContentBundlePath.LeftChop(RelativeContentBundlePath.Len() - RelativeContentBundlePath.Find(TEXT("/")))
140     Вызывает verify(FGuid::Parse(FString(RelativeContentBundlePath), Result))
144 Возвращает Result
```

<a id="sym-1361524"></a>

## ContentBundlePaths::GetActorPathRelativeToExternalActors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 147 · function

```
FStringView ContentBundlePaths::GetActorPathRelativeToExternalActors(FStringView InContentBundleExternalActorPackagePath)
```

AST · строки 147–159

```
149 Объявляет — uint32 ExternalActorIdx = UE::String::FindFirst(InContentBundleExternalActorPackagePath, FPackagePath::GetExternalActorsFolderName(), ESearchCase::IgnoreCase);
150 Если (ExternalActorIdx != INDEX_NONE)
152   Объявляет — FStringView RelativeContentBundlePath = InContentBundleExternalActorPackagePath.RightChop(ExternalActorIdx + FCString::Strlen(FPackagePath::GetExternalActorsFolderName()));
153   Если (RelativeContentBundlePath.Left(GetContentBundleFolder().Len()).Equals(GetContentBundleFolder()))
155     Возвращает RelativeContentBundlePath
158 Возвращает FStringView()
```

<a id="sym-1361525"></a>

## ContentBundlePaths::BuildContentBundleExternalActorPath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 161 · function

```
bool ContentBundlePaths::BuildContentBundleExternalActorPath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,FString & OutContentBundleRootPath)
```

AST · строки 161–178

```
163 Если (InContenBundleMountPoint.IsEmpty() || !InContentBundleGuid.IsValid())
165   Возвращает false
168 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ContentBundleRootPathBuilder;
169 Обновляет ContentBundleRootPathBuilder операцией += с TEXT("/")
170 Обновляет ContentBundleRootPathBuilder операцией += с InContenBundleMountPoint
171 Обновляет ContentBundleRootPathBuilder операцией += с GetContentBundleFolder()
172 Обновляет ContentBundleRootPathBuilder операцией += с InContentBundleGuid.ToString()
173 Обновляет ContentBundleRootPathBuilder операцией += с TEXT("/")
175 Записывает в OutContentBundleRootPath значение *ContentBundleRootPathBuilder
177 Возвращает true
```

<a id="sym-1361526"></a>

## ContentBundlePaths::BuildContentBundleActorsRootPath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 180 · function

```
bool ContentBundlePaths::BuildContentBundleActorsRootPath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,FString & OutContentBundleRootPath)
```

AST · строки 180–198

```
182 Если (InContenBundleMountPoint.IsEmpty() || !InContentBundleGuid.IsValid())
184   Возвращает false
187 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ContentBundleRootPathBuilder;
188 Обновляет ContentBundleRootPathBuilder операцией += с TEXT("/")
189 Обновляет ContentBundleRootPathBuilder операцией += с InContenBundleMountPoint
190 Обновляет ContentBundleRootPathBuilder операцией += с TEXT("/")
191 Обновляет ContentBundleRootPathBuilder операцией += с FPackagePath::GetExternalActorsFolderName()
192 Обновляет ContentBundleRootPathBuilder операцией += с GetContentBundleFolder()
193 Обновляет ContentBundleRootPathBuilder операцией += с InContentBundleGuid.ToString()
195 Записывает в OutContentBundleRootPath значение *ContentBundleRootPathBuilder
197 Возвращает true
```

<a id="sym-1361527"></a>

## ContentBundlePaths::BuildActorDescContainerPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 200 · function

```
bool ContentBundlePaths::BuildActorDescContainerPackagePath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,const FString & InLevelPackagePath,FString & OutContainerPackagePath)
```

AST · строки 200–221

```
202 Объявляет — FString ContentBundleRootPath;
203 Если (!BuildContentBundleExternalActorPath(InContenBundleMountPoint, InContentBundleGuid, ContentBundleRootPath))
205   Возвращает false
208 Объявляет — FString LevelRoot, LevelPackagePath, LevelName;
209 Если (FPackageName::SplitLongPackageName(InLevelPackagePath, LevelRoot, LevelPackagePath, LevelName))
211   Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ContentBundleActorDescContainerPackage;
212   Обновляет ContentBundleActorDescContainerPackage операцией += с ContentBundleRootPath
213   Обновляет ContentBundleActorDescContainerPackage операцией += с LevelPackagePath
214   Обновляет ContentBundleActorDescContainerPackage операцией += с LevelName
216   Записывает в OutContainerPackagePath значение UPackageTools::SanitizePackageName(*ContentBundleActorDescContainerPackage)
217   Возвращает true
220 Возвращает false
```

<a id="sym-1361528"></a>

## ContentBundlePaths::GetRelativePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 223 · function

```
FStringView ContentBundlePaths::GetRelativePath(FStringView InContentBundlePath)
```

AST · строки 223–236

```
225 Объявляет — uint32 ContentBundleFolderIdx = UE::String::FindFirst(InContentBundlePath, GetContentBundleFolder(), ESearchCase::IgnoreCase);
226 Если (ContentBundleFolderIdx != INDEX_NONE)
228   Объявляет — FStringView RelativeContentBundlePath = InContentBundlePath.RightChop(ContentBundleFolderIdx + GetContentBundleFolder().Len());
229   Объявляет — uint32 ContentBundleGuidEndIdx = UE::String::FindFirst(RelativeContentBundlePath, TEXT("/"), ESearchCase::IgnoreCase);
230   Если (ContentBundleGuidEndIdx != INDEX_NONE)
232     Возвращает RelativeContentBundlePath.RightChop(ContentBundleGuidEndIdx + 1)
235 Возвращает FStringView()
```

<a id="sym-1361529"></a>

## ContentBundlePaths::IsAContentBundlePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 238 · function

```
bool ContentBundlePaths::IsAContentBundlePath(FStringView InContentBundlePath)
```

AST · строки 238–241

```
240 Возвращает GetRelativePath(InContentBundlePath).Len() > 0
```

<a id="sym-1361530"></a>

## ContentBundlePaths::ForEachContentBundleLevelPackagePath

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundlePaths.cpp, строка 243 · function

```
void ContentBundlePaths::ForEachContentBundleLevelPackagePath(const FString & InLevelPackageName,TFunctionRef<void (const FString &)> Func)
```

AST · строки 243–279

```
245 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ContentBundlePaths::ForEachContentBundleLevelPackagePath)
247 Объявляет — UClass* GameFeatureDataClass = FindObject<UClass>(nullptr, TEXT("/Script/GameFeatures.GameFeatureData"));
248 Если (GameFeatureDataClass)
250   Объявляет — TArray<FAssetData> AssetsData;
252   Объявляет — FARFilter Filter;
253   Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
254   Записывает в Filter.ClassPaths значение { GameFeatureDataClass->GetClassPathName() }
255   Записывает в Filter.bRecursiveClasses значение true
256   Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
257   Вызывает FExternalPackageHelper::GetSortedAssets(Filter, AssetsData)
259   Перебор — for (const FAssetData& AssetData : AssetsData)
261     Объявляет — TArray<FGuid> ContentBundleGuids;
262     Записывает в ContentBundleGuids значение ParseContentBundleGuids(AssetData)
264     Если (ContentBundleGuids.Num())
266       Объявляет — const FString MountPoint = FPackageName::GetPackageMountPoint(AssetData.PackagePath.ToString()).ToString();
268       Перебор — for (const FGuid& ContentBundleGuid : ContentBundleGuids)
270         Объявляет — FString ContentBundleExternalActorPath;
271         Если (ContentBundlePaths::BuildActorDescContainerPackagePath(MountPoint, ContentBundleGuid, InLevelPackageName, ContentBundleExternalActorPath))
273           Вызывает Func(ContentBundleExternalActorPath)
```

<a id="sym-1361531"></a>

## UContentBundleTypeFactory::CreateClient

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleTypeFactory.cpp, строка 8 · function

```
TSharedPtr<FContentBundleClient> UContentBundleTypeFactory::CreateClient(const UContentBundleDescriptor * Descriptor,const FString & ClientDisplayName)
```

AST · строки 8–11

```
10 Возвращает MakeShared<FContentBundleClient>(Descriptor, ClientDisplayName)
```

<a id="sym-1361532"></a>

## UContentBundleManager::UContentBundleManager

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 24 · function

```
UContentBundleManager::UContentBundleManager()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-1361533"></a>

## UContentBundleManager::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 29 · function

```
void UContentBundleManager::Initialize()
```

AST · строки 29–41

```
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (!GetWorld()->IsGameWorld())
34     Записывает в PIEDuplicateHelper значение NewObject<UContentBundleDuplicateForPIEHelper>(this)
35     Вызывает PIEDuplicateHelper->Initialize()
39 Вызывает GetWorld()->OnWorldPartitionInitialized().AddUObject(this, &UContentBundleManager::OnWorldPartitionInitialized)
40 Вызывает GetWorld()->OnWorldPartitionUninitialized().AddUObject(this, &UContentBundleManager::OnWorldPartitionUninitialized)
```

<a id="sym-1361534"></a>

## UContentBundleManager::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 43 · function

```
void UContentBundleManager::Deinitialize()
```

AST · строки 43–61

```
45 Вызывает GetWorld()->OnWorldPartitionInitialized().RemoveAll(this)
46 Вызывает GetWorld()->OnWorldPartitionUninitialized().RemoveAll(this)
48 Перебор — for (TUniquePtr<FContentBundleContainer>& ContentBundleContainer : ContentBundleContainers)
50   Вызывает ContentBundleContainer->Deinitialize()
52 Вызывает ContentBundleContainers.Empty()
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (PIEDuplicateHelper != nullptr)
57     Вызывает PIEDuplicateHelper->Deinitialize()
58     Записывает в PIEDuplicateHelper значение nullptr
```

<a id="sym-1361535"></a>

## UContentBundleManager::CanInject

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 63 · function

```
bool UContentBundleManager::CanInject() const
```

AST · строки 63–71

```
65 Если (UWorldPartition* WorldPartition = GetTypedOuter<UWorld>()->GetWorldPartition())
67   Возвращает WorldPartition->IsInitialized()
70 Возвращает false
```

<a id="sym-1361536"></a>

## UContentBundleManager::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 73 · function

```
void UContentBundleManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 73–82

```
75 Вызывает Super::AddReferencedObjects(InThis, Collector)
77 Объявляет — UContentBundleManager* Subsystem = CastChecked<UContentBundleManager>(InThis);
78 Перебор — for (TUniquePtr<FContentBundleContainer>& ContentBundleContainer : Subsystem->ContentBundleContainers)
80   Вызывает ContentBundleContainer->AddReferencedObjects(Collector)
```

<a id="sym-1361537"></a>

## UContentBundleManager::DrawContentBundlesStatus

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 84 · function

```
void UContentBundleManager::DrawContentBundlesStatus(const UWorld * InWorld,UCanvas * Canvas,FVector2D & Offset) const
```

AST · строки 84–119

```
86 Если (const TUniquePtr<FContentBundleContainer>* ContentBundleContainer = GetContentBundleContainer(InWorld))
88   Если ((*ContentBundleContainer)->GetNumContentBundles())
90     Объявляет — FVector2D Pos = Offset;
91     Объявляет — float MaxTextWidth = 0.f;
93     Объявляет — bool bHasInjectedContentBundle = false;
94     Вызывает (*ContentBundleContainer)->ForEachContentBundleBreakable([&bHasInjectedContentBundle](FContentBundleBase* ContentBundle) { if (ContentBundle->GetStatus() == EContentBundleStatus::ContentInjected) { bHasInjectedContentBundle = true; } return !bHasInjectedContentBundle; })
103     Если (bHasInjectedContentBundle)
105       Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, TEXT("Injected Content Bundles"), GEngine->GetSmallFont(), FColor::Green, Pos, &MaxTextWidth)
107       Вызывает (*ContentBundleContainer)->ForEachContentBundle([&Offset, &Canvas, &Pos, &MaxTextWidth](FContentBundleBase* ContentBundle) { if (ContentBundle->HasContent()) { FWorldPartitionDebugHelper::DrawLegendItem(Canvas, *FString::Printf(TEXT("%s [%s]"), *ContentBundle->GetDisplayName(), *UContentBundleDescriptor::GetContentBundleCompactString(ContentBundle->GetDescriptor()->GetGuid())), GEngine->GetSmallFont(), ContentBundle->GetDebugColor(), FColor::White, Pos, &MaxTextWidth); } })
116     Обновляет Offset.X операцией += с MaxTextWidth + 10
```

<a id="sym-1361538"></a>

## UContentBundleManager::DrawContentBundlesStatus::__anonb8cf97190102

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 95 · function

```
UContentBundleManager::DrawContentBundlesStatus::__anonb8cf97190102(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [&bHasInjectedContentBundle]
96 Если (ContentBundle->GetStatus() == EContentBundleStatus::ContentInjected)
98   Записывает в bHasInjectedContentBundle значение true
100 Возвращает !bHasInjectedContentBundle
```

<a id="sym-1361539"></a>

## UContentBundleManager::DrawContentBundlesStatus::__anonb8cf97190202

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 108 · function

```
UContentBundleManager::DrawContentBundlesStatus::__anonb8cf97190202(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — [&Offset, &Canvas, &Pos, &MaxTextWidth]
109 Если (ContentBundle->HasContent())
111   Вызывает FWorldPartitionDebugHelper::DrawLegendItem(Canvas, *FString::Printf(TEXT("%s [%s]"), *ContentBundle->GetDisplayName(), *UContentBundleDescriptor::GetContentBundleCompactString(ContentBundle->GetDescriptor()->GetGuid())), GEngine->GetSmallFont(), ContentBundle->GetDebugColor(), FColor::White, Pos, &MaxTextWidth)
```

<a id="sym-1361540"></a>

## UContentBundleManager::GetContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 121 · function

```
const FContentBundleBase * UContentBundleManager::GetContentBundle(const UWorld * InWorld,const FGuid & Guid) const
```

AST · строки 121–137

```
123 Объявляет — const FContentBundleBase* FoundContentBundle = nullptr;
124 Если (const TUniquePtr<FContentBundleContainer>* ContentBundleContainer = GetContentBundleContainer(InWorld))
126   Вызывает (*ContentBundleContainer)->ForEachContentBundleBreakable([&FoundContentBundle, &Guid](FContentBundleBase* ContentBundle) { if (ContentBundle->GetDescriptor()->GetGuid() == Guid) { FoundContentBundle = ContentBundle; return false; } return true; })
136 Возвращает FoundContentBundle
```

<a id="sym-1361541"></a>

## UContentBundleManager::GetContentBundle::__anonb8cf97190302

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 127 · function

```
UContentBundleManager::GetContentBundle::__anonb8cf97190302(FContentBundleBase* ContentBundle)
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — [&FoundContentBundle, &Guid]
128 Если (ContentBundle->GetDescriptor()->GetGuid() == Guid)
130   Записывает в FoundContentBundle значение ContentBundle
131   Возвращает false
133 Возвращает true
```

<a id="sym-1361542"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 141 · function

```
bool UContentBundleManager::GetEditorContentBundle(TArray<TSharedPtr<FContentBundleEditor>> & OutContentBundles)
```

AST · строки 141–149

```
143 Перебор — for (TUniquePtr<FContentBundleContainer>& ContentBundleContainer : ContentBundleContainers)
145   Вызывает OutContentBundles.Append(ContentBundleContainer->GetEditorContentBundles())
148 Возвращает !OutContentBundles.IsEmpty()
```

<a id="sym-1361543"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 151 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleManager::GetEditorContentBundle(const UContentBundleDescriptor * Descriptor,const UWorld * ContentBundleWorld) const
```

AST · строки 151–162

```
153 Перебор — for (const TUniquePtr<FContentBundleContainer>& ContentBundleContainer : ContentBundleContainers)
155   Если (ContentBundleContainer->GetInjectedWorld() == ContentBundleWorld)
157     Возвращает ContentBundleContainer->GetEditorContentBundle(Descriptor)
161 Возвращает nullptr
```

<a id="sym-1361544"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 164 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleManager::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 164–176

```
166 Перебор — for (const TUniquePtr<FContentBundleContainer>& ContentBundleContainer : ContentBundleContainers)
168   Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleContainer->GetEditorContentBundle(ContentBundleGuid);
169   Если (ContentBundleEditor)
171     Возвращает ContentBundleEditor
175 Возвращает nullptr
```

<a id="sym-1361545"></a>

## UContentBundleManager::CheckForErrors

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 178 · function

```
void UContentBundleManager::CheckForErrors() const
```

AST · строки 178–198

```
180 Объявляет — TMap<FGuid, const TSharedPtr<FContentBundleEditor>> ContentBundlesEditor;
182 Перебор — for (const TUniquePtr<FContentBundleContainer>& ContentBundleContainer : ContentBundleContainers)
184   Перебор — for (const TSharedPtr<FContentBundleEditor>& ContentBundleEditor : ContentBundleContainer->GetEditorContentBundles())
186     Объявляет — const TSharedPtr<FContentBundleEditor>& ExistingValue = ContentBundlesEditor.FindOrAdd(ContentBundleEditor->GetDescriptor()->GetGuid(), ContentBundleEditor);
187     Если (ExistingValue.Get() != ContentBundleEditor.Get())
189       Объявляет — const FText DuplicateGuidText = FText::FromString(ContentBundleEditor->GetDescriptor()->GetGuid().ToString());
191       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FTextToken::Create(FText::Format(NSLOCTEXT("ContentBundle", "ContentBundleErrorDuplicateGUIDs", "Found content bundles sharing the same GUID ({0}):"), DuplicateGuidText))) ->AddToken(FAssetNameToken::Create(ExistingValue->GetDescriptor()->GetPathName())) ->AddToken(FAssetNameToken::Create(ContentBundleEditor->GetDescriptor()->GetPathName()))
```

<a id="sym-1361546"></a>

## UContentBundleManager::GetContentBundleContainerIndex

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 202 · function

```
uint32 UContentBundleManager::GetContentBundleContainerIndex(const UWorld * InjectedWorld) const
```

AST · строки 202–208

```
204 Возвращает ContentBundleContainers.IndexOfByPredicate([InjectedWorld](const TUniquePtr<FContentBundleContainer>& ContentBundleContainer) { return ContentBundleContainer->GetInjectedWorld() == InjectedWorld; })
```

<a id="sym-1361547"></a>

## UContentBundleManager::GetContentBundleContainerIndex::__anonb8cf97190402

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 205 · function

```
UContentBundleManager::GetContentBundleContainerIndex::__anonb8cf97190402(const TUniquePtr<FContentBundleContainer>& ContentBundleContainer)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [InjectedWorld]
206 Возвращает ContentBundleContainer->GetInjectedWorld() == InjectedWorld
```

<a id="sym-1361548"></a>

## UContentBundleManager::GetContentBundleContainer

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 210 · function

```
const TUniquePtr<FContentBundleContainer> * UContentBundleManager::GetContentBundleContainer(const UWorld * InjectedWorld) const
```

AST · строки 210–219

```
212 Объявляет — uint32 ContainerIndex = GetContentBundleContainerIndex(InjectedWorld);
213 Если (ContainerIndex != INDEX_NONE)
215   Возвращает &ContentBundleContainers[ContainerIndex]
218 Возвращает nullptr
```

<a id="sym-1361549"></a>

## UContentBundleManager::GetContentBundleContainer

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 221 · function

```
TUniquePtr<FContentBundleContainer> * UContentBundleManager::GetContentBundleContainer(const UWorld * InjectedWorld)
```

AST · строки 221–224

```
223 Возвращает const_cast<TUniquePtr<FContentBundleContainer>*>(const_cast<const UContentBundleManager*>(this)->GetContentBundleContainer(InjectedWorld))
```

<a id="sym-1361550"></a>

## UContentBundleManager::OnWorldPartitionInitialized

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 226 · function

```
void UContentBundleManager::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 226–241

```
228 Если (InWorldPartition->GetWorld() != InWorldPartition->GetTypedOuter<UWorld>())
230   Завершает вызов без значения
233 Если (!InWorldPartition->IsContentBundleEnabled())
235   Завершает вызов без значения
238 Вызывает check(GetContentBundleContainer(InWorldPartition->GetTypedOuter<UWorld>()) == nullptr)
239 Объявляет — TUniquePtr<FContentBundleContainer>& ContentBundleContainer = ContentBundleContainers.Emplace_GetRef(MakeUnique<FContentBundleContainer>(InWorldPartition->GetTypedOuter<UWorld>()));
240 Вызывает ContentBundleContainer->Initialize()
```

<a id="sym-1361551"></a>

## UContentBundleManager::OnWorldPartitionUninitialized

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 243 · function

```
void UContentBundleManager::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 243–259

```
245 Если (InWorldPartition->GetWorld() != InWorldPartition->GetTypedOuter<UWorld>())
247   Завершает вызов без значения
250 Объявляет — uint32 ContainerIndex = GetContentBundleContainerIndex(InWorldPartition->GetTypedOuter<UWorld>());
251 Если (ContainerIndex == INDEX_NONE)
253   Завершает вызов без значения
256 Вызывает check(ContentBundleContainers.IsValidIndex(ContainerIndex))
257 Вызывает ContentBundleContainers[ContainerIndex]->Deinitialize()
258 Вызывает ContentBundleContainers.RemoveAtSwap(ContainerIndex)
```

<a id="sym-1361552"></a>

## UContentBundleDuplicateForPIEHelper::Initialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 263 · function

```
void UContentBundleDuplicateForPIEHelper::Initialize()
```

Передаёт управление FEditorDelegates::EndPIE.AddUObject с аргументами this, &UContentBundleDuplicateForPIEHelper::OnPIEEnded. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UContentBundleDuplicateForPIEHelper::OnPIEEnded)
```

<a id="sym-1361553"></a>

## UContentBundleDuplicateForPIEHelper::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 268 · function

```
void UContentBundleDuplicateForPIEHelper::Deinitialize()
```

AST · строки 268–273

```
270 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
272 Вызывает Clear()
```

<a id="sym-1361554"></a>

## UContentBundleDuplicateForPIEHelper::StoreContentBundleStreamingObect

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 275 · function

```
bool UContentBundleDuplicateForPIEHelper::StoreContentBundleStreamingObect(const FContentBundleEditor & ContentBundleEditor,URuntimeHashExternalStreamingObjectBase * StreamingObject)
```

AST · строки 275–284

```
277 Объявляет — FGuid ContentBundleUid = ContentBundleEditor.GetDescriptor()->GetGuid();
278 Если (!StreamingObjects.Contains(ContentBundleUid))
280   Вызывает StreamingObjects.Add(ContentBundleUid, StreamingObject)
283 Возвращает true
```

<a id="sym-1361555"></a>

## UContentBundleDuplicateForPIEHelper::RetrieveContentBundleStreamingObject

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 286 · function

```
URuntimeHashExternalStreamingObjectBase * UContentBundleDuplicateForPIEHelper::RetrieveContentBundleStreamingObject(const FContentBundle & ContentBundle) const
```

AST · строки 286–290

```
288 Объявляет — const TObjectPtr<URuntimeHashExternalStreamingObjectBase>* ContentBundleStreamingObject = StreamingObjects.Find(ContentBundle.GetDescriptor()->GetGuid());
289 Возвращает ContentBundleStreamingObject != nullptr ? *ContentBundleStreamingObject : nullptr
```

<a id="sym-1361556"></a>

## UContentBundleDuplicateForPIEHelper::OnPIEEnded

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.cpp, строка 292 · function

```
void UContentBundleDuplicateForPIEHelper::OnPIEEnded(const bool bIsSimulating)
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Clear()
```

<a id="sym-1361557"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 10 · function

```
FWorldDataLayersReference::FWorldDataLayersReference()
```

AST · строки 10–13

```
12 Вызывает WorldDataLayersVariant.Set<AWorldDataLayers*>(nullptr)
```

<a id="sym-1361558"></a>

## FWorldDataLayersReference::~FWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 15 · function

```
FWorldDataLayersReference::~FWorldDataLayersReference()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Reset()
```

<a id="sym-1361559"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 20 · function

```
FWorldDataLayersReference::FWorldDataLayersReference(UActorDescContainerInstance * ContainerInstance,FName WorldDataLayerName)
```

Передаёт управление TrySetReference с аргументами ContainerInstance, WorldDataLayerName. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает TrySetReference(ContainerInstance, WorldDataLayerName)
```

<a id="sym-1361560"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 25 · function

```
FWorldDataLayersReference::FWorldDataLayersReference(const FActorSpawnParameters & SpawnParameters)
```

AST · строки 25–30

```
27 Объявляет — AWorldDataLayers* WorldDataLayers = AWorldDataLayers::Create(SpawnParameters);
28 Вызывает WorldDataLayers->SetActorLabel(SpawnParameters.Name.ToString())
29 Вызывает WorldDataLayersVariant.Set<AWorldDataLayers*>(WorldDataLayers)
```

<a id="sym-1361561"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 32 · function

```
FWorldDataLayersReference::FWorldDataLayersReference(FWorldDataLayersReference && Other)
```

AST · строки 32–39

```
33 Инициализирует — :WorldDataLayersVariant(MoveTemp(Other.WorldDataLayersVariant))
35 Если (Other.WorldDataLayersVariant.IsType<AWorldDataLayers*>())
37   Вызывает Other.WorldDataLayersVariant.Set<AWorldDataLayers*>(nullptr)
```

<a id="sym-1361562"></a>

## FWorldDataLayersReference::operator =

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 41 · function

```
FWorldDataLayersReference & FWorldDataLayersReference::operator =(FWorldDataLayersReference && Other)
```

Границы Ctags · строки 41–54

```
43 Если (this != &Other)
45   Записывает в WorldDataLayersVariant значение MoveTemp(Other.WorldDataLayersVariant)
47   Если (Other.WorldDataLayersVariant.IsType<AWorldDataLayers*>())
49     Вызывает Other.WorldDataLayersVariant.Set<AWorldDataLayers*>(nullptr)
53 Возвращает *this
```

<a id="sym-1361563"></a>

## FWorldDataLayersReference::Get

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 56 · function

```
const AWorldDataLayers * FWorldDataLayersReference::Get() const
```

AST · строки 56–69

```
58 Если (WorldDataLayersVariant.IsType<FWorldPartitionReference>())
60   Объявляет — const FWorldPartitionReference& WorldDataLayerReference = WorldDataLayersVariant.Get<FWorldPartitionReference>();
61   Если (WorldDataLayerReference.IsValid())
63     Возвращает Cast<AWorldDataLayers>(WorldDataLayerReference.GetActor())
65   Возвращает nullptr
68 Возвращает WorldDataLayersVariant.Get<AWorldDataLayers*>()
```

<a id="sym-1361564"></a>

## FWorldDataLayersReference::TrySetReference

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 71 · function

```
bool FWorldDataLayersReference::TrySetReference(UActorDescContainerInstance * ContainerInstance,FName WorldDataLayerName)
```

AST · строки 71–86

```
73 Цикл — for (UActorDescContainerInstance::TIterator<> Iterator(ContainerInstance); Iterator; ++Iterator)
75   Если (Iterator->GetActorNativeClass()->IsChildOf<AWorldDataLayers>())
77     Если (Iterator->GetActorName() == WorldDataLayerName)
79       Вызывает WorldDataLayersVariant.Emplace<FWorldPartitionReference>(ContainerInstance, Iterator->GetGuid())
80       Возвращает true
85 Возвращает false
```

<a id="sym-1361565"></a>

## FWorldDataLayersReference::Reset

Source/Runtime/Engine/Private/WorldPartition/ContentBundle/WorldDataLayerReference.cpp, строка 88 · function

```
void FWorldDataLayersReference::Reset()
```

AST · строки 88–120

```
92 Если (WorldDataLayersVariant.IsType<AWorldDataLayers*>())
94   Объявляет — AWorldDataLayers* WorldDataLayers = WorldDataLayersVariant.Get<AWorldDataLayers*>();
95   Если (WorldDataLayers != nullptr)
97     Если (UWorld* World = WorldDataLayers->GetWorld())
99       Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
100       Объявляет — FWorldPartitionReference ResolvedReference(WorldPartition, WorldDataLayers->GetActorGuid());
101       Если (ResolvedReference.IsValid())
103         Вызывает check(WorldDataLayers == ResolvedReference.GetActor())
104         Вызывает WorldDataLayersVariant.Emplace<FWorldPartitionReference>(ResolvedReference)
106       Иначе
108         Вызывает World->DestroyActor(WorldDataLayers)
109         Вызывает WorldDataLayersVariant.Set<AWorldDataLayers*>(nullptr)
116 Если (WorldDataLayersVariant.IsType<FWorldPartitionReference>())
118   Вызывает WorldDataLayersVariant.Get<FWorldPartitionReference>().Reset()
```

<a id="sym-1361566"></a>

## UWorldPartition::BeginCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 15 · function

```
void UWorldPartition::BeginCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 15–20

```
17 Вызывает OnBeginCook.Broadcast(CookContext)
19 Вызывает CookContext.RegisterPackageCookPackageGenerator(this)
```

<a id="sym-1361567"></a>

## UWorldPartition::EndCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 22 · function

```
void UWorldPartition::EndCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 22–29

```
24 Вызывает OnEndCook.Broadcast(CookContext)
26 Вызывает CookContext.UnregisterPackageCookPackageGenerator(this)
28 Вызывает FlushStreaming()
```

<a id="sym-1361568"></a>

## UWorldPartition::GatherPackagesToCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 31 · function

```
bool UWorldPartition::GatherPackagesToCook(IWorldPartitionCookPackageContext & CookContext)
```

AST · строки 31–98

```
33 Объявляет — TArray<FString> LevelPackagesToCook;
34 Объявляет — TArray<URuntimeHashExternalStreamingObjectBase*> ExternalStreamingObjectsToCook;
35 Объявляет — FGenerateStreamingContext Context = FGenerateStreamingContext() .SetLevelPackagesToGenerate(&LevelPackagesToCook) .SetGeneratedExternalStreamingObjects(&ExternalStreamingObjectsToCook);
40 Объявляет — FGenerateStreamingParams Params = FGenerateStreamingParams() .SetContainerInstanceCollection(*this, FStreamingGenerationContainerInstanceCollection::ECollectionType::BaseAndEDLs) .SetFilteredClasses(CookContext.GetParams().FilteredClasses);
45 Если (!IsRunningCookCommandlet())
47   Вызывает Params.SetOutputLogType(TEXT(""))
50 Если (!GenerateContainerStreaming(Params, Context))
52   Возвращает false
55 Объявляет — bool bIsSuccess = true;
56 Объявляет — const FString WorldPackageName = GetPackage()->GetName();
57 Объявляет — auto AddPackageToCookContext = [this, &CookContext, &WorldPackageName, &bIsSuccess](IWorldPartitionCookPackageObject* InCookPackageObject, const FString& InPackageName) { if (InCookPackageObject) { check(InCookPackageObject->GetPackageNameToCreate() == InPackageName); const UExternalDataLayerAsset* ExternalDataLayerAsset = InCookPackageObject->GetExternalDataLayerAsset(); // The EDL filter list, when set, will exclude any package which is not part of the EDL list const TSet<FTopLevelAssetPath>& EDLCookFilters = UWorldPartitionSettings::GetEDLCookFilters(); if (!EDLCookFilters.IsEmpty()) { if (!ExternalDataLayerAsset || !EDLCookFilters.Contains(FTopLevelAssetPath(ExternalDataLayerAsset))) { return; } } const FString ExternalContentRoot = ExternalDataLayerAsset ? ExternalDataLayerManager->GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset) : FString(); const FString& Root = ExternalDataLayerAsset ? ExternalContentRoot : WorldPackageName; if (CookContext.AddPackageToGenerate(this, InCookPackageObject, Root, InPackageName)) { return; } } bIsSuccess = false; };
85 Перебор — for (const FString& PackageName : LevelPackagesToCook)
87   Объявляет — IWorldPartitionCookPackageObject* CookPackageObject = GetCookPackageObject(FWorldPartitionCookPackage(TEXT("<Root>"), PackageName, FWorldPartitionCookPackage::EType::Level, FWorldPartitionPackageHash()));
88   Вызывает AddPackageToCookContext(CookPackageObject, PackageName)
92 Перебор — for (IWorldPartitionCookPackageObject* CookPackageObject : ExternalStreamingObjectsToCook)
94   Вызывает AddPackageToCookContext(CookPackageObject, CookPackageObject->GetPackageNameToCreate())
97 Возвращает bIsSuccess
```

<a id="sym-1361569"></a>

## UWorldPartition::GatherPackagesToCook::__anon55841f520102

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 58 · function

```
UWorldPartition::GatherPackagesToCook::__anon55841f520102(IWorldPartitionCookPackageObject* InCookPackageObject, const FString& InPackageName)
```

Лямбда AST · строки 58–82

```
57 Захват лямбды — [this, &CookContext, &WorldPackageName, &bIsSuccess]
59 Если (InCookPackageObject)
61   Вызывает check(InCookPackageObject->GetPackageNameToCreate() == InPackageName)
62   Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = InCookPackageObject->GetExternalDataLayerAsset();
65   Объявляет — const TSet<FTopLevelAssetPath>& EDLCookFilters = UWorldPartitionSettings::GetEDLCookFilters();
66   Если (!EDLCookFilters.IsEmpty())
68     Если (!ExternalDataLayerAsset || !EDLCookFilters.Contains(FTopLevelAssetPath(ExternalDataLayerAsset)))
70       Завершает вызов без значения
74   Объявляет — const FString ExternalContentRoot = ExternalDataLayerAsset ? ExternalDataLayerManager->GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset) : FString();
75   Объявляет — const FString& Root = ExternalDataLayerAsset ? ExternalContentRoot : WorldPackageName;
76   Если (CookContext.AddPackageToGenerate(this, InCookPackageObject, Root, InPackageName))
78     Завершает вызов без значения
81 Записывает в bIsSuccess значение false
```

<a id="sym-1361570"></a>

## UWorldPartition::PrepareGeneratorPackageForCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 100 · function

```
bool UWorldPartition::PrepareGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 100–120

```
102 Объявляет — bool bIsSuccess = true;
103 Вызывает check(RuntimeHash)
104 Перебор — for (IWorldPartitionCookPackageObject* CookPackageObject : RuntimeHash->GetAlwaysLoadedCells())
106   Если (!CookPackageObject->OnPrepareGeneratorPackageForCook(OutModifiedPackages))
108     Записывает в bIsSuccess значение false
111 Вызывает ExternalDataLayerManager->ForEachExternalStreamingObjects([&OutModifiedPackages, &bIsSuccess](URuntimeHashExternalStreamingObjectBase* StreamingObject) { if (!StreamingObject->OnPrepareGeneratorPackageForCook(OutModifiedPackages)) { bIsSuccess = false; } return true; })
119 Возвращает bIsSuccess
```

<a id="sym-1361571"></a>

## UWorldPartition::PrepareGeneratorPackageForCook::__anon55841f520202

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 112 · function

```
UWorldPartition::PrepareGeneratorPackageForCook::__anon55841f520202(URuntimeHashExternalStreamingObjectBase* StreamingObject)
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [&OutModifiedPackages, &bIsSuccess]
113 Если (!StreamingObject->OnPrepareGeneratorPackageForCook(OutModifiedPackages))
115   Записывает в bIsSuccess значение false
117 Возвращает true
```

<a id="sym-1361572"></a>

## UWorldPartition::PopulateGeneratorPackageForCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 122 · function

```
bool UWorldPartition::PopulateGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,const TArray<FWorldPartitionCookPackage * > & InPackagesToCook,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 122–157

```
124 Объявляет — auto OnPopulateGeneratorPackageForCook = [this, &CookContext](const FWorldPartitionCookPackage* InPackageToCook) { IWorldPartitionCookPackageObject* CookPackageObject = GetCookPackageObject(*InPackageToCook); return CookPackageObject && CookPackageObject->OnPopulateGeneratorPackageForCook(CookContext, InPackageToCook->GetPackage()); };
130 Объявляет — TArray<const FWorldPartitionCookPackage*> GenericPackagesToCook;
131 Перебор — for (const FWorldPartitionCookPackage* PackageToCook : InPackagesToCook)
133   Если (PackageToCook->Type == FWorldPartitionCookPackage::EType::Level)
135     Если (!OnPopulateGeneratorPackageForCook(PackageToCook))
137       Возвращает false
140   Иначе
142     Вызывает check(PackageToCook->Type == FWorldPartitionCookPackage::EType::Generic)
143     Вызывает GenericPackagesToCook.Add(PackageToCook)
148 Перебор — for (const FWorldPartitionCookPackage* GenericPackageToCook : GenericPackagesToCook)
150   Если (!OnPopulateGeneratorPackageForCook(GenericPackageToCook))
152     Возвращает false
156 Возвращает true
```

<a id="sym-1361573"></a>

## UWorldPartition::PopulateGeneratorPackageForCook::__anon55841f520302

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 125 · function

```
UWorldPartition::PopulateGeneratorPackageForCook::__anon55841f520302(const FWorldPartitionCookPackage* InPackageToCook)
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — [this, &CookContext]
126 Объявляет — IWorldPartitionCookPackageObject* CookPackageObject = GetCookPackageObject(*InPackageToCook);
127 Возвращает CookPackageObject && CookPackageObject->OnPopulateGeneratorPackageForCook(CookContext, InPackageToCook->GetPackage())
```

<a id="sym-1361574"></a>

## UWorldPartition::PopulateGeneratedPackageForCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 159 · function

```
bool UWorldPartition::PopulateGeneratedPackageForCook(IWorldPartitionCookPackageContext & CookContext,const FWorldPartitionCookPackage & InPackageToCook,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 159–192

```
161 Объявляет — auto GetCookPackageObjectPath = [this](IWorldPartitionCookPackageObject* InCookPackageObject) { const UExternalDataLayerAsset* ExternalDataLayerAsset = InCookPackageObject->GetExternalDataLayerAsset(); const URuntimeHashExternalStreamingObjectBase* StreamingObject = ExternalDataLayerManager->ExternalStreamingObjects.FindChecked(ExternalDataLayerAsset); TStringBuilder<256> CookPackageObjectPath; CookPackageObjectPath += ExternalDataLayerManager->GetExternalStreamingObjectPackagePath(ExternalDataLayerAsset); CookPackageObjectPath += TEXT("."); CookPackageObjectPath += URuntimeHashExternalStreamingObjectBase::GetCookedExternalStreamingObjectName(); CookPackageObjectPath += TEXT("."); CookPackageObjectPath += Cast<UObject>(InCookPackageObject)->GetName(); return FSoftObjectPath(*CookPackageObjectPath); };
174 Вызывает OutModifiedPackages.Reset()
175 Если (IWorldPartitionCookPackageObject* CookPackageObject = GetCookPackageObject(InPackageToCook))
177   Если (CookPackageObject->OnPopulateGeneratedPackageForCook(CookContext, InPackageToCook.GetPackage(), OutModifiedPackages))
181     Если ((InPackageToCook.Type == FWorldPartitionCookPackage::EType::Level) && CookPackageObject->GetExternalDataLayerAsset())
183       Если (UWorld* PackageWorld = UWorld::FindWorldInPackage(InPackageToCook.GetPackage()); ensure(PackageWorld))
185         Объявляет — FSetWorldPartitionRuntimeCell SetWorldPartitionRuntimeCell(PackageWorld->PersistentLevel, GetCookPackageObjectPath(CookPackageObject));
188     Возвращает true
191 Возвращает false
```

<a id="sym-1361575"></a>

## UWorldPartition::PopulateGeneratedPackageForCook::__anon55841f520402

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 162 · function

```
UWorldPartition::PopulateGeneratedPackageForCook::__anon55841f520402(IWorldPartitionCookPackageObject* InCookPackageObject)
```

Лямбда AST · строки 162–172

```
161 Захват лямбды — [this]
163 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = InCookPackageObject->GetExternalDataLayerAsset();
164 Объявляет — const URuntimeHashExternalStreamingObjectBase* StreamingObject = ExternalDataLayerManager->ExternalStreamingObjects.FindChecked(ExternalDataLayerAsset);
165 Объявляет — TStringBuilder<256> CookPackageObjectPath;
166 Обновляет CookPackageObjectPath операцией += с ExternalDataLayerManager->GetExternalStreamingObjectPackagePath(ExternalDataLayerAsset)
167 Обновляет CookPackageObjectPath операцией += с TEXT(".")
168 Обновляет CookPackageObjectPath операцией += с URuntimeHashExternalStreamingObjectBase::GetCookedExternalStreamingObjectName()
169 Обновляет CookPackageObjectPath операцией += с TEXT(".")
170 Обновляет CookPackageObjectPath операцией += с Cast<UObject>(InCookPackageObject)->GetName()
171 Возвращает FSoftObjectPath(*CookPackageObjectPath)
```

<a id="sym-1361576"></a>

## UWorldPartition::GetCookPackageObject

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 194 · function

```
IWorldPartitionCookPackageObject * UWorldPartition::GetCookPackageObject(const FWorldPartitionCookPackage & InPackageToCook) const
```

AST · строки 194–205

```
196 Если (InPackageToCook.Type == FWorldPartitionCookPackage::EType::Level)
198   Возвращает GetCellForPackage(InPackageToCook)
200 Иначе
200   Если (InPackageToCook.Type == FWorldPartitionCookPackage::EType::Generic)
202     Возвращает ExternalDataLayerManager->GetExternalStreamingObjectForCookPackage(InPackageToCook.RelativePath)
204 Возвращает nullptr
```

<a id="sym-1361577"></a>

## UWorldPartition::GetCellForPackage

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCook.cpp, строка 207 · function

```
UWorldPartitionRuntimeCell * UWorldPartition::GetCellForPackage(const FWorldPartitionCookPackage & InPackageToCook) const
```

AST · строки 207–218

```
209 Если (InPackageToCook.Type == FWorldPartitionCookPackage::EType::Level)
211   Если (UWorldPartitionRuntimeCell* Cell = RuntimeHash->GetCellForCookPackage(InPackageToCook.RelativePath))
213     Возвращает Cell
215   Возвращает ExternalDataLayerManager->GetCellForCookPackage(InPackageToCook.RelativePath)
217 Возвращает nullptr
```

<a id="sym-1361578"></a>

## FWorldPartitionCookPackageContext::FWorldPartitionCookPackageContext

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 11 · function

```
FWorldPartitionCookPackageContext::FWorldPartitionCookPackageContext()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1361579"></a>

## FWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 15 · function

```
void FWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * CookPackageGenerator)
```

AST · строки 15–20

```
17 Вызывает check(!CookPackageGenerators.Contains(CookPackageGenerator))
18 Вызывает CookPackageGenerators.Add(CookPackageGenerator)
19 Вызывает check(!PackagesToCookByGenerator.Contains(CookPackageGenerator))
```

<a id="sym-1361580"></a>

## FWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 22 · function

```
void FWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * CookPackageGenerator)
```

AST · строки 22–25

```
24 Вызывает verify(CookPackageGenerators.Remove(CookPackageGenerator))
```

<a id="sym-1361581"></a>

## FWorldPartitionCookPackageContext::AddPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 27 · function

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddPackageToGenerate(IWorldPartitionCookPackageGenerator * Generator,IWorldPartitionCookPackageObject * InCookPackageObject,const FString & Root,const FString & RelativePath)
```

AST · строки 27–46

```
29 Объявляет — const FWorldPartitionCookPackage* WorldPartitionCookPackage = nullptr;
31 Если (InCookPackageObject->IsLevelPackage())
33   Записывает в WorldPartitionCookPackage значение AddPackageToGenerateInternal(Generator, Root, RelativePath, FWorldPartitionCookPackage::EType::Level, InCookPackageObject->GetGenerationHash())
35 Иначе
37   Записывает в WorldPartitionCookPackage значение AddPackageToGenerateInternal(Generator, Root, RelativePath, FWorldPartitionCookPackage::EType::Generic, InCookPackageObject->GetGenerationHash())
40 Если (WorldPartitionCookPackage)
42   Вызывает PackageObjectToPackageId.Add(Cast<UObject>(InCookPackageObject), WorldPartitionCookPackage->PackageId)
45 Возвращает WorldPartitionCookPackage
```

<a id="sym-1361582"></a>

## FWorldPartitionCookPackageContext::GetGeneratedPackagePath

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 48 · function

```
FString FWorldPartitionCookPackageContext::GetGeneratedPackagePath(IWorldPartitionCookPackageObject * InCookPackageObject) const
```

AST · строки 48–58

```
50 Если (const FWorldPartitionCookPackage::IDType* PackageId = PackageObjectToPackageId.Find(Cast<UObject>(InCookPackageObject)))
52   Если (const TUniquePtr<FWorldPartitionCookPackage>* ExistingPackage = PackagesToCookById.Find(*PackageId))
54     Возвращает (*ExistingPackage)->GetFullGeneratedPath()
57 Возвращает FString()
```

<a id="sym-1361583"></a>

## FWorldPartitionCookPackageContext::AddLevelStreamingPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 60 · function

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddLevelStreamingPackageToGenerate(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath)
```

AST · строки 60–64

```
62 Объявляет — FWorldPartitionPackageHash GenerationHash;
63 Возвращает AddPackageToGenerateInternal(CookPackageGenerator, Root, RelativePath, FWorldPartitionCookPackage::EType::Level, GenerationHash)
```

<a id="sym-1361584"></a>

## FWorldPartitionCookPackageContext::AddGenericPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 66 · function

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddGenericPackageToGenerate(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath)
```

AST · строки 66–70

```
68 Объявляет — FWorldPartitionPackageHash GenerationHash;
69 Возвращает AddPackageToGenerateInternal(CookPackageGenerator, Root, RelativePath, FWorldPartitionCookPackage::EType::Generic, GenerationHash)
```

<a id="sym-1361585"></a>

## FWorldPartitionCookPackageContext::GetCookPackageGeneratorAndPackage

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 72 · function

```
bool FWorldPartitionCookPackageContext::GetCookPackageGeneratorAndPackage(const FString & PackageRoot,const FString & PackageRelativePath,IWorldPartitionCookPackageGenerator * & CookPackageGenerator,FWorldPartitionCookPackage * & CookPackage)
```

AST · строки 72–88

```
74 Объявляет — FWorldPartitionCookPackage::IDType PackageId = FWorldPartitionCookPackage::MakeCookPackageID(PackageRoot, PackageRelativePath);
75 Если (IWorldPartitionCookPackageGenerator** GeneratorPtr = CookGeneratorByPackageId.Find(PackageId))
77   Если (TUniquePtr<FWorldPartitionCookPackage>* PackagePtr = PackagesToCookById.Find(PackageId))
79     Вызывает check((*PackagePtr)->Root.Equals(PackageRoot, ESearchCase::IgnoreCase) && (*PackagePtr)->RelativePath.Equals(PackageRelativePath, ESearchCase::IgnoreCase))
81     Записывает в CookPackageGenerator значение *GeneratorPtr
82     Записывает в CookPackage значение (*PackagePtr).Get()
83     Возвращает true
87 Возвращает false
```

<a id="sym-1361586"></a>

## FWorldPartitionCookPackageContext::AddPackageToGenerateInternal

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 90 · function

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddPackageToGenerateInternal(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath,FWorldPartitionCookPackage::EType Type,const FWorldPartitionPackageHash & GenerationHash)
```

AST · строки 90–122

```
92 Если (CookPackageGenerators.Contains(CookPackageGenerator))
94   Объявляет — FWorldPartitionCookPackage::IDType PackageId = FWorldPartitionCookPackage::MakeCookPackageID(FWorldPartitionCookPackage::SanitizePathComponent(Root), FWorldPartitionCookPackage::SanitizePathComponent(RelativePath));
95   Объявляет — TUniquePtr<FWorldPartitionCookPackage>* ExistingPackage = PackagesToCookById.Find(PackageId);
96   Если (ExistingPackage == nullptr)
98     Объявляет — TUniquePtr<FWorldPartitionCookPackage>& CookPackage = PackagesToCookById.Emplace(PackageId, MakeUnique<FWorldPartitionCookPackage>(FWorldPartitionCookPackage::SanitizePathComponent(Root), FWorldPartitionCookPackage::SanitizePathComponent(RelativePath), Type, GenerationHash));
99     Вызывает check(PackageId == CookPackage->PackageId)
101     Вызывает CookGeneratorByPackageId.Add(PackageId, CookPackageGenerator)
103     Объявляет — TArray<FWorldPartitionCookPackage*>& PackagesToCookForHandler = PackagesToCookByGenerator.FindOrAdd(CookPackageGenerator);
104     Вызывает PackagesToCookForHandler.Add(CookPackage.Get())
106     Вызывает UE_LOGF(LogWorldPartition, Verbose, "[Cook] Added Package %ls with ID %llu in context", *CookPackage->GetFullGeneratedPath(), PackageId)
108     Возвращает CookPackage.Get()
110   Иначе
112     Вызывает UE_LOGF(LogWorldPartition, Error, "[Cook] Trying to add package %ls in context but there is already a package to generate with the same ID (%llu). Other package: %ls Id %llu", *FWorldPartitionCookPackage::MakeGeneratedFullPath(Root, RelativePath), PackageId, *(*ExistingPackage)->GetFullGeneratedPath(), (*ExistingPackage)->PackageId)
116 Иначе
118   Вызывает UE_LOGF(LogWorldPartition, Error, "[Cook] Trying to add package %ls in context, but its generator is not registered.", *FWorldPartitionCookPackage::MakeGeneratedFullPath(Root, RelativePath))
121 Возвращает nullptr
```

<a id="sym-1361587"></a>

## FWorldPartitionCookPackageContext::GatherPackagesToCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 124 · function

```
bool FWorldPartitionCookPackageContext::GatherPackagesToCook(const FWorldPartitionCookPackageContextParams & InParams)
```

AST · строки 124–151

```
126 Объявляет — bool bIsSuccess = true;
127 Записывает в Params значение InParams
129 Перебор — for (IWorldPartitionCookPackageGenerator* CookPackageGenerator : CookPackageGenerators)
131   Если (CookPackageGenerator->GatherPackagesToCook(*this))
133     Если (const TArray<FWorldPartitionCookPackage*>* CookPackages = GetCookPackages(CookPackageGenerator))
135       Перебор — for (FWorldPartitionCookPackage* CookPackage : *CookPackages)
137         Если (UWorldPartitionRuntimeCell* Cell = CookPackage ? CookPackageGenerator->GetCellForPackage(*CookPackage) : nullptr)
139           Вызывает Cell->SetLevelPackageName(*CookPackage->GetFullGeneratedPath())
144   Иначе
146     Записывает в bIsSuccess значение false
150 Возвращает bIsSuccess
```

<a id="sym-1361588"></a>

## FWorldPartitionCookPackageContext::GetParams

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 153 · function

```
const FWorldPartitionCookPackageContextParams & FWorldPartitionCookPackageContext::GetParams() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Params
```

<a id="sym-1361589"></a>

## FWorldPartitionCookPackageContext::ReportSaveDependency

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.cpp, строка 158 · function

```
void FWorldPartitionCookPackageContext::ReportSaveDependency(UE::Cook::FCookDependency CookDependency) const
```

AST · строки 158–164

```
160 Если (PopulateContext)
162   Вызывает PopulateContext->ReportSaveDependency(CookDependency)
```

<a id="sym-1361590"></a>

## FWorldPartitionCookPackageContext::FWorldPartitionCookPackageContext

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 18 · prototype

```
FWorldPartitionCookPackageContext::FWorldPartitionCookPackageContext()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361578)

<a id="sym-1361591"></a>

## FWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 21 · prototype

```
void FWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * CookPackageGenerator)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361579)

Комментарий исходника

```
~ Begin IWorldPartitionCookPackageContext Interface
```

<a id="sym-1361592"></a>

## FWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 22 · prototype

```
void FWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * CookPackageGenerator)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361580)

<a id="sym-1361593"></a>

## FWorldPartitionCookPackageContext::AddPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 23 · prototype

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddPackageToGenerate(IWorldPartitionCookPackageGenerator * Generator,IWorldPartitionCookPackageObject * InCookPackageObject,const FString & Root,const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361581)

<a id="sym-1361594"></a>

## FWorldPartitionCookPackageContext::GetGeneratedPackagePath

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 24 · prototype

```
FString FWorldPartitionCookPackageContext::GetGeneratedPackagePath(IWorldPartitionCookPackageObject * InCookPackageObject) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361582)

<a id="sym-1361595"></a>

## FWorldPartitionCookPackageContext::GatherPackagesToCook

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 25 · prototype

```
bool FWorldPartitionCookPackageContext::GatherPackagesToCook(const FWorldPartitionCookPackageContextParams & Params=FWorldPartitionCookPackageContextParams ())
```

[Разбор связанной реализации](symbols-1362.md#sym-1361587)

<a id="sym-1361596"></a>

## FWorldPartitionCookPackageContext::GetParams

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 26 · prototype

```
const FWorldPartitionCookPackageContextParams & FWorldPartitionCookPackageContext::GetParams() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361588)

<a id="sym-1361597"></a>

## FWorldPartitionCookPackageContext::GetCookPackages

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 29 · function

```
const TArray<FWorldPartitionCookPackage * > * FWorldPartitionCookPackageContext::GetCookPackages(const IWorldPartitionCookPackageGenerator * CookPackageGenerator) const
```

Возвращает результат PackagesToCookByGenerator.Find с аргументами CookPackageGenerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает PackagesToCookByGenerator.Find(CookPackageGenerator)
```

<a id="sym-1361598"></a>

## FWorldPartitionCookPackageContext::GetCookPackageGeneratorAndPackage

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 31 · prototype

```
bool FWorldPartitionCookPackageContext::GetCookPackageGeneratorAndPackage(const FString & PackageRoot,const FString & PackageRelativePath,IWorldPartitionCookPackageGenerator * & CookPackageGenerator,FWorldPartitionCookPackage * & CookPackage)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361585)

<a id="sym-1361599"></a>

## FWorldPartitionCookPackageContext::NumPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 33 · function

```
uint32 FWorldPartitionCookPackageContext::NumPackageToGenerate() const
```

Возвращает результат PackagesToCookById.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает PackagesToCookById.Num()
```

<a id="sym-1361600"></a>

## FWorldPartitionCookPackageContext::NumGenerators

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 34 · function

```
uint32 FWorldPartitionCookPackageContext::NumGenerators() const
```

Возвращает результат CookPackageGenerators.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает CookPackageGenerators.Num()
```

<a id="sym-1361601"></a>

## FWorldPartitionCookPackageContext::GetCookPackageGenerators

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 36 · function

```
TArray<IWorldPartitionCookPackageGenerator * > & FWorldPartitionCookPackageContext::GetCookPackageGenerators()
```

Границы Ctags · строки 36–36

```
36 Возвращает CookPackageGenerators
```

<a id="sym-1361602"></a>

## FWorldPartitionCookPackageContext::GetCookPackageGenerators

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 37 · function

```
const TArray<IWorldPartitionCookPackageGenerator * > & FWorldPartitionCookPackageContext::GetCookPackageGenerators() const
```

Границы Ctags · строки 37–37

```
37 Возвращает CookPackageGenerators
```

<a id="sym-1361603"></a>

## FWorldPartitionCookPackageContext::ReportSaveDependency

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 39 · prototype

```
void FWorldPartitionCookPackageContext::ReportSaveDependency(UE::Cook::FCookDependency CookDependency) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361589)

<a id="sym-1361604"></a>

## FWorldPartitionCookPackageContext::RegisterGeneratedPackage

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 42 · function

```
void FWorldPartitionCookPackageContext::RegisterGeneratedPackage(const FString & GeneratedPackageName) const
```

Передаёт управление CookGeneratedPackages.Add с аргументами GeneratedPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает CookGeneratedPackages.Add(GeneratedPackageName)
```

<a id="sym-1361605"></a>

## FWorldPartitionCookPackageContext::IsGeneratingPackage

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 47 · function

```
bool FWorldPartitionCookPackageContext::IsGeneratingPackage(const UPackage * Package) const
```

AST · строки 47–50

```
49 Возвращает CookGeneratedPackages.Contains(Package->GetName())
```

<a id="sym-1361606"></a>

## FWorldPartitionCookPackageContext::AddLevelStreamingPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 53 · prototype

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddLevelStreamingPackageToGenerate(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361583)

<a id="sym-1361607"></a>

## FWorldPartitionCookPackageContext::AddGenericPackageToGenerate

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 54 · prototype

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddGenericPackageToGenerate(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361584)

<a id="sym-1361608"></a>

## FWorldPartitionCookPackageContext::AddPackageToGenerateInternal

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageContext.h, строка 55 · prototype

```
const FWorldPartitionCookPackage * FWorldPartitionCookPackageContext::AddPackageToGenerateInternal(IWorldPartitionCookPackageGenerator * CookPackageGenerator,const FString & Root,const FString & RelativePath,FWorldPartitionCookPackage::EType Type,const FWorldPartitionPackageHash & GenerationHash)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361586)

<a id="sym-1361609"></a>

## UWorldPartitionCookPackageObject::UWorldPartitionCookPackageObject

Source/Runtime/Engine/Private/WorldPartition/Cook/WorldPartitionCookPackageInterface.cpp, строка 7 · function

```
UWorldPartitionCookPackageObject::UWorldPartitionCookPackageObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1361610"></a>

## UDataLayerAsset::UDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 12 · function

```
UDataLayerAsset::UDataLayerAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer) , DataLayerType(EDataLayerType::Editor) , bSupportsActorFilters(false) , DebugColor(FColor::Black)
17 Пустое тело функции.
```

<a id="sym-1361611"></a>

## UDataLayerAsset::IsPrivate

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 19 · function

```
bool UDataLayerAsset::IsPrivate() const
```

AST · строки 19–22

```
21 Возвращает !!GetTypedOuter<UDataLayerInstance>()
```

<a id="sym-1361612"></a>

## UDataLayerAsset::CanBeReferencedByActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 25 · function

```
bool UDataLayerAsset::CanBeReferencedByActor(const TSoftObjectPtr<UDataLayerAsset> & InDataLayerAsset,AActor * InActor)
```

AST · строки 25–34

```
27 Если (UDataLayerAsset* DataLayerAsset = InDataLayerAsset.Get())
29   Возвращает DataLayerAsset->CanBeReferencedByActor(InActor)
33 Возвращает InDataLayerAsset.ToSoftObjectPath().IsAsset()
```

<a id="sym-1361613"></a>

## UDataLayerAsset::CanBeReferencedByActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 36 · function

```
bool UDataLayerAsset::CanBeReferencedByActor(AActor * InActor) const
```

AST · строки 36–39

```
38 Возвращает !IsPrivate() || GetTypedOuter<ULevel>() == InActor->GetLevel()
```

<a id="sym-1361614"></a>

## UDataLayerAsset::PostLoad

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 41 · function

```
void UDataLayerAsset::PostLoad()
```

AST · строки 41–49

```
43 Если (DebugColor == FColor::Black)
45   Записывает в DebugColor значение FColor::MakeRandomSeededColor(GetTypeHash(GetName()))
48 Вызывает Super::PostLoad()
```

<a id="sym-1361615"></a>

## UDataLayerAsset::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 51 · function

```
bool UDataLayerAsset::CanEditChange(const FProperty * InProperty) const
```

AST · строки 51–72

```
53 Если (!Super::CanEditChange(InProperty))
55   Возвращает false
58 Если (InProperty)
60   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerAsset, DataLayerType))
62     Возвращает CanEditDataLayerType()
64   Иначе
64     Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerAsset, LoadFilter))
67       Возвращает IsRuntime()
71 Возвращает true
```

<a id="sym-1361616"></a>

## UDataLayerAsset::GetDisplayNameText

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 74 · function

```
FText UDataLayerAsset::GetDisplayNameText() const
```

AST · строки 74–84

```
76 Если (IsPrivate())
78   Если (const UDataLayerInstance* DataLayerInstance = GetTypedOuter<UDataLayerInstance>())
80     Возвращает FText::FromString(DataLayerInstance->GetDataLayerShortName())
83 Возвращает Super::GetDisplayNameText()
```

<a id="sym-1361617"></a>

## UDataLayerAsset::OnCreated

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 86 · function

```
void UDataLayerAsset::OnCreated()
```

AST · строки 86–93

```
88 Вызывает SetDebugColor(FColor::MakeRandomSeededColor(GetTypeHash(GetFullName())))
89 Если (!IsPrivate())
91   Вызывает SetType(EDataLayerType::Runtime)
```

<a id="sym-1361618"></a>

## UDataLayerAsset::CanEditDataLayerType

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 95 · function

```
bool UDataLayerAsset::CanEditDataLayerType() const
```

AST · строки 95–99

```
98 Возвращает !IsPrivate()
```

<a id="sym-1361619"></a>

## UDataLayerAsset::SetType

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 101 · function

```
void UDataLayerAsset::SetType(EDataLayerType InDataLayerType)
```

AST · строки 101–108

```
103 Вызывает check(DataLayerType == EDataLayerType::Editor || !IsPrivate())
104 Если (CanEditDataLayerType())
106   Записывает в DataLayerType значение InDataLayerType
```

<a id="sym-1361620"></a>

## UDataLayerAsset::SetLoadFilter

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerAsset.cpp, строка 109 · function

```
void UDataLayerAsset::SetLoadFilter(EDataLayerLoadFilter InLoadFilter)
```

AST · строки 109–116

```
111 Вызывает check(DataLayerType == EDataLayerType::Runtime || !IsPrivate())
112 Если (CanEditDataLayerType())
114   Записывает в LoadFilter значение InLoadFilter
```

<a id="sym-1361621"></a>

## FDataLayerEditorContext::FDataLayerEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerEditorContext.cpp, строка 13 · function

```
FDataLayerEditorContext::FDataLayerEditorContext(UWorld * InWorld,const TArray<FName> & InDataLayerInstances)
```

AST · строки 13–39

```
14 Инициализирует — : Hash(FDataLayerEditorContext::EmptyHash)
16 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld);
17 Если (!DataLayerManager)
19   Завершает вызов без значения
22 Перебор — for (const FName& DataLayerInstanceName : InDataLayerInstances)
24   Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerInstanceName))
26     Вызывает DataLayerInstances.AddUnique(DataLayerInstance->GetFName())
30 Если (DataLayerInstances.Num())
32   Вызывает DataLayerInstances.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
33   Перебор — for (FName InstanceName : DataLayerInstances)
35     Записывает в Hash значение FCrc::StrCrc32(*InstanceName.ToString(), Hash)
37   Вызывает check(Hash != FDataLayerEditorContext::EmptyHash)
```

<a id="sym-1361622"></a>

## FDataLayerEditorContext::FDataLayerEditorContext::__anon33d7d1f20102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerEditorContext.cpp, строка 32 · function

```
FDataLayerEditorContext::FDataLayerEditorContext::__anon33d7d1f20102(const FName& A, const FName& B)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1361623"></a>

## UDataLayerInstance::UDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 23 · function

```
UDataLayerInstance::UDataLayerInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–35

```
24 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bIsVisible(true) , bIsInitiallyVisible(true) , bIsInitiallyLoadedInEditor(true) , bIsLoadedInEditor(true) , bIsLocked(false) , OverrideBlockOnSlowStreaming(EOverrideBlockOnSlowStreaming::NoOverride) , StreamingPriority(0) #endif , InitialRuntimeState(EDataLayerRuntimeState::Unloaded)
35 Пустое тело функции.
```

<a id="sym-1361624"></a>

## UDataLayerInstance::PostLoad

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 37 · function

```
void UDataLayerInstance::PostLoad()
```

AST · строки 37–50

```
39 Вызывает Super::PostLoad()
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Записывает в bIsVisible значение bIsInitiallyVisible
46 Если (Parent)
48   Вызывает Parent->AddChild(this)
```

<a id="sym-1361625"></a>

## UDataLayerInstance::GetOuterWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 52 · function

```
UWorld * UDataLayerInstance::GetOuterWorld() const
```

AST · строки 52–55

```
54 Возвращает UObject::GetTypedOuter<UWorld>()
```

<a id="sym-1361626"></a>

## UDataLayerInstance::GetOuterWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 57 · function

```
AWorldDataLayers * UDataLayerInstance::GetOuterWorldDataLayers() const
```

AST · строки 57–61

```
59 Вызывает check(GetOuterWorld())
60 Возвращает GetOuterWorld()->GetWorldDataLayers()
```

<a id="sym-1361627"></a>

## UDataLayerInstance::GetDirectOuterWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 63 · function

```
AWorldDataLayers * UDataLayerInstance::GetDirectOuterWorldDataLayers() const
```

AST · строки 63–68

```
66 Объявляет — AWorldDataLayers* DirectOuterWorldDataLayers = this->UObject::GetTypedOuter<AWorldDataLayers>();
67 Возвращает DirectOuterWorldDataLayers
```

<a id="sym-1361628"></a>

## UDataLayerInstance::IsAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 71 · function

```
bool UDataLayerInstance::IsAsset() const
```

AST · строки 71–76

```
75 Возвращает IsPackageExternal() && !GetPackage()->HasAnyFlags(RF_Transient) && !HasAnyFlags(RF_Transient | RF_ClassDefaultObject) && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)
```

<a id="sym-1361629"></a>

## UDataLayerInstance::GetAssetRegistryTags

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 90 · function

```
void UDataLayerInstance::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 90–115

```
92 Вызывает Super::GetAssetRegistryTags(Context)
94 Если (IsPackageExternal())
97   Вызывает Context.AddTag(FAssetRegistryTag(FPrimaryAssetId::PrimaryAssetDisplayNameTag, *GetDataLayerShortName(), FAssetRegistryTag::TT_Hidden))
100   Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceName, *GetFName().ToString(), FAssetRegistryTag::TT_Hidden))
101   Если (GetParent())
103     Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceParentName, *GetParent()->GetFName().ToString(), FAssetRegistryTag::TT_Hidden))
105   Если (const UDataLayerAsset* DataLayerAsset = GetAsset())
107     Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceAssetPath, *DataLayerAsset->GetPathName(), FAssetRegistryTag::TT_Hidden))
108     Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceIsPrivate, DataLayerAsset->IsPrivate() ? TEXT("1") : TEXT("0"), FAssetRegistryTag::TT_Hidden))
110   Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceIsIncludedInActorFilterDefault, IsIncludedInActorFilterDefault() ? TEXT("1") : TEXT("0"), FAssetRegistryTag::TT_Hidden))
111   Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstancePrivateDataLayerSupportsActorFilter, SupportsActorFilters() ? TEXT("1") : TEXT("0"), FAssetRegistryTag::TT_Hidden))
112   Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstancePrivateShortName, *GetDataLayerShortName(), FAssetRegistryTag::TT_Hidden))
113   Вызывает Context.AddTag(FAssetRegistryTag(DataLayerInstance::NAME_DataLayerInstanceInitialRuntimeState, *StaticEnum<EDataLayerRuntimeState>()->GetNameStringByValue(static_cast<int64>(InitialRuntimeState)), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1361630"></a>

## UDataLayerInstance::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 117 · function

```
bool UDataLayerInstance::GetAssetRegistryInfoFromPackage(FName InDataLayerInstancePackageName,FDataLayerInstanceDesc & OutDataLayerInstanceDesc)
```

AST · строки 117–129

```
119 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
120 Записывает в OutDataLayerInstanceDesc.bIsUsingAsset значение true
121 Объявляет — TArray<FAssetData> Assets;
122 Вызывает AssetRegistry.GetAssetsByPackageName(InDataLayerInstancePackageName, Assets, true)
123 Вызывает check(Assets.Num() <= 1)
124 Если (Assets.Num() == 1)
126   Возвращает GetAssetRegistryInfoFromPackage(Assets[0], OutDataLayerInstanceDesc)
128 Возвращает false
```

<a id="sym-1361631"></a>

## UDataLayerInstance::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 131 · function

```
bool UDataLayerInstance::GetAssetRegistryInfoFromPackage(const FAssetData & InAsset,FDataLayerInstanceDesc & OutDataLayerInstanceDesc)
```

AST · строки 131–169

```
133 Объявляет — FString Value;
134 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceName, Value))
136   Записывает в OutDataLayerInstanceDesc.Name значение *Value
138 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceParentName, Value))
140   Записывает в OutDataLayerInstanceDesc.ParentName значение *Value
142 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceAssetPath, Value))
144   Объявляет — FName AssetPath = *Value;
145   Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(AssetPath)
146   Записывает в OutDataLayerInstanceDesc.AssetPath значение AssetPath
148 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceIsPrivate, Value))
150   Записывает в OutDataLayerInstanceDesc.bIsPrivate значение (Value == TEXT("1"))
152 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceIsIncludedInActorFilterDefault, Value))
154   Записывает в OutDataLayerInstanceDesc.bIsIncludedInActorFilterDefault значение (Value == TEXT("1"))
156 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstancePrivateDataLayerSupportsActorFilter, Value))
158   Записывает в OutDataLayerInstanceDesc.bPrivateDataLayerSupportsActorFilter значение (Value == TEXT("1"))
160 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstancePrivateShortName, Value))
162   Записывает в OutDataLayerInstanceDesc.PrivateShortName значение Value
164 Если (InAsset.GetTagValue(DataLayerInstance::NAME_DataLayerInstanceInitialRuntimeState, Value))
166   Записывает в OutDataLayerInstanceDesc.InitialRuntimeState значение static_cast<EDataLayerRuntimeState>(StaticEnum<EDataLayerRuntimeState>()->GetValueByNameString(Value))
168 Возвращает !OutDataLayerInstanceDesc.Name.IsNone()
```

<a id="sym-1361632"></a>

## UDataLayerInstance::PreEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 171 · function

```
void UDataLayerInstance::PreEditUndo()
```

AST · строки 171–175

```
173 Вызывает Super::PreEditUndo()
174 Записывает в bUndoIsLoadedInEditor значение bIsLoadedInEditor
```

<a id="sym-1361633"></a>

## UDataLayerInstance::PostEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 177 · function

```
void UDataLayerInstance::PostEditUndo()
```

AST · строки 177–184

```
179 Вызывает Super::PostEditUndo()
180 Если (bIsLoadedInEditor != bUndoIsLoadedInEditor)
182   Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(true)
```

<a id="sym-1361634"></a>

## UDataLayerInstance::SetVisible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 186 · function

```
void UDataLayerInstance::SetVisible(bool bInIsVisible)
```

AST · строки 186–193

```
188 Если (bIsVisible != bInIsVisible)
190   Вызывает Modify(/*bAlwaysMarkDirty*/false)
191   Записывает в bIsVisible значение bInIsVisible
```

<a id="sym-1361635"></a>

## UDataLayerInstance::SetIsInitiallyVisible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 195 · function

```
void UDataLayerInstance::SetIsInitiallyVisible(bool bInIsInitiallyVisible)
```

AST · строки 195–202

```
197 Если (bIsInitiallyVisible != bInIsInitiallyVisible)
199   Вызывает Modify()
200   Записывает в bIsInitiallyVisible значение bInIsInitiallyVisible
```

<a id="sym-1361636"></a>

## UDataLayerInstance::SetIsLoadedInEditor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 204 · function

```
void UDataLayerInstance::SetIsLoadedInEditor(bool bInIsLoadedInEditor,bool bInFromUserChange)
```

AST · строки 204–212

```
206 Если (bIsLoadedInEditor != bInIsLoadedInEditor)
208   Вызывает Modify(false)
209   Записывает в bIsLoadedInEditor значение bInIsLoadedInEditor
210   Обновляет bIsLoadedInEditorChangedByUserOperation операцией |= с bInFromUserChange
```

<a id="sym-1361637"></a>

## UDataLayerInstance::IsEffectiveLoadedInEditor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 214 · function

```
bool UDataLayerInstance::IsEffectiveLoadedInEditor() const
```

AST · строки 214–225

```
216 Объявляет — bool bResult = IsLoadedInEditor();
218 Объявляет — const UDataLayerInstance* ParentDataLayer = GetParent();
219 Цикл с условием — while (ParentDataLayer && bResult)
221   Записывает в bResult значение bResult && ParentDataLayer->IsLoadedInEditor()
222   Записывает в ParentDataLayer значение ParentDataLayer->GetParent()
224 Возвращает bResult
```

<a id="sym-1361638"></a>

## UDataLayerInstance::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 227 · function

```
bool UDataLayerInstance::CanEditChange(const FProperty * InProperty) const
```

AST · строки 227–248

```
229 Если (!Super::CanEditChange(InProperty))
231   Возвращает false
234 Если (IsReadOnly())
236   Возвращает false
239 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerInstance, InitialRuntimeState))
241   Если (!IsRuntime())
243     Возвращает false
247 Возвращает true
```

<a id="sym-1361639"></a>

## UDataLayerInstance::IsLocked

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 250 · function

```
bool UDataLayerInstance::IsLocked(FText * OutReason) const
```

AST · строки 250–271

```
252 Если (bIsLocked)
254   Если (OutReason)
256     Записывает в *OutReason значение LOCTEXT("DataLayerInstanceLocked", "Data layer instance is locked.")
258   Возвращает true
261 Если (IsRuntime() && !GetOuterWorldDataLayers()->GetAllowRuntimeDataLayerEditing())
263   Если (OutReason)
265     Записывает в *OutReason значение LOCTEXT("DataLayerRuntimeDataLayerEditingNotAllowed", "Runtime data layer editing is not allowed.")
267   Возвращает true
270 Возвращает false
```

<a id="sym-1361640"></a>

## UDataLayerInstance::IsReadOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 273 · function

```
bool UDataLayerInstance::IsReadOnly(FText * OutReason) const
```

AST · строки 273–296

```
275 Объявляет — const UWorld* World = GetWorld();
276 Если (!World || World->IsGameWorld())
278   Если (OutReason)
280     Записывает в *OutReason значение LOCTEXT("DataLayerInstanceReadOnlyInGameWorld", "Data layer instance is read-only in game world.")
282   Возвращает true
286 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = GetRootExternalDataLayerInstance();
287 Если (ExternalDataLayerInstance && (ExternalDataLayerInstance != this))
289   Если (ExternalDataLayerInstance->IsReadOnly(OutReason))
291     Возвращает true
295 Возвращает IsLocked(OutReason)
```

<a id="sym-1361641"></a>

## UDataLayerInstance::GetDataLayerIconName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 298 · function

```
const TCHAR * UDataLayerInstance::GetDataLayerIconName() const
```

AST · строки 298–301

```
300 Возвращает FDataLayerUtils::GetDataLayerIconName(GetType())
```

<a id="sym-1361642"></a>

## UDataLayerInstance::CanUserAddActors

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 303 · function

```
bool UDataLayerInstance::CanUserAddActors(FText * OutReason) const
```

AST · строки 303–306

```
305 Возвращает !IsReadOnly(OutReason)
```

<a id="sym-1361643"></a>

## UDataLayerInstance::CanUserRemoveActors

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 308 · function

```
bool UDataLayerInstance::CanUserRemoveActors(FText * OutReason) const
```

AST · строки 308–311

```
310 Возвращает !IsReadOnly(OutReason)
```

<a id="sym-1361644"></a>

## UDataLayerInstance::CanAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 313 · function

```
bool UDataLayerInstance::CanAddActor(AActor * InActor,FText * OutReason) const
```

AST · строки 313–347

```
315 Если (!InActor)
317   Если (OutReason)
319     Записывает в *OutReason значение LOCTEXT("CantAddActorInvalidActor", "Invalid actor.")
321   Возвращает false
324 Если (IsReadOnly(OutReason))
326   Возвращает false
329 Если (!InActor->CanAddDataLayer(this, OutReason))
331   Возвращает false
334 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = GetRootExternalDataLayerInstance();
335 Если (ExternalDataLayerInstance && (ExternalDataLayerInstance != this))
337   Если (InActor->GetExternalDataLayerAsset() != ExternalDataLayerInstance->GetAsset())
339     Если (OutReason)
341       Записывает в *OutReason значение LOCTEXT("CantAddActorMismatchRootExternalDataLayer", "Can't assign actors to a Data Layer child of an External Data Layer that is not already assigned to the actors")
343     Возвращает false
346 Возвращает true
```

<a id="sym-1361645"></a>

## UDataLayerInstance::AddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 349 · function

```
bool UDataLayerInstance::AddActor(AActor * InActor) const
```

AST · строки 349–357

```
351 Если (CanAddActor(InActor))
353   Возвращает PerformAddActor(InActor)
356 Возвращает false
```

<a id="sym-1361646"></a>

## UDataLayerInstance::CanRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 359 · function

```
bool UDataLayerInstance::CanRemoveActor(AActor * InActor,FText * OutReason) const
```

AST · строки 359–380

```
361 Если (!InActor)
363   Если (OutReason)
365     Записывает в *OutReason значение LOCTEXT("CantRemoveActorInvalidActor", "Invalid actor.")
367   Возвращает false
370 Если (!InActor->GetDataLayerInstances().Contains(this) && !InActor->GetDataLayerInstancesForLevel().Contains(this))
372   Если (OutReason)
374     Записывает в *OutReason значение LOCTEXT("CantRemoveActorNotAssignedToDataLayer", "Actor is not assigned to data layer.")
376   Возвращает false
379 Возвращает true
```

<a id="sym-1361647"></a>

## UDataLayerInstance::RemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 382 · function

```
bool UDataLayerInstance::RemoveActor(AActor * InActor) const
```

AST · строки 382–390

```
384 Если (CanRemoveActor(InActor))
386   Возвращает PerformRemoveActor(InActor)
389 Возвращает false
```

<a id="sym-1361648"></a>

## UDataLayerInstance::CanBeChildOf

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 392 · function

```
bool UDataLayerInstance::CanBeChildOf(const UDataLayerInstance * InParent,FText * OutReason) const
```

AST · строки 392–464

```
394 Если (this == InParent)
396   Если (OutReason)
398     Записывает в *OutReason значение LOCTEXT("ParentIsThis", "Can't parent to itself")
400   Возвращает false
403 Если (Parent == InParent)
405   Если (OutReason)
407     Записывает в *OutReason значение LOCTEXT("SameParent", "Data Layer already has this parent")
409   Возвращает false
413 Если (const UExternalDataLayerInstance* ExternalDataLayerInstance = GetRootExternalDataLayerInstance())
415   Если (!InParent || (InParent->GetRootExternalDataLayerInstance() != ExternalDataLayerInstance))
417     Если (OutReason)
419       Записывает в *OutReason значение LOCTEXT("ParentHasDifferentRootExternalDataLayer", "Can't reparent Data Layer in a different root External Data Layer")
421     Возвращает false
425 Если (InParent == nullptr)
428   Возвращает true
431 Если (!CanHaveParentDataLayerInstance())
433   Если (OutReason)
435     Записывает в *OutReason значение FText::Format(LOCTEXT("ParentDataLayerUnsupported", "Data Layer \"{0}\" does not support parent data layers"), FText::FromString(GetDataLayerShortName()))
437   Возвращает false
440 Если (!InParent->CanHaveChildDataLayerInstance(this))
442   Если (OutReason)
444     Записывает в *OutReason значение FText::Format(LOCTEXT("ChildDataLayerUnsuported", "Data Layer \"{0}\" does not support child data layers"), FText::FromString(InParent->GetDataLayerShortName()))
446   Возвращает false
449 Если (!IsParentDataLayerTypeCompatible(InParent, OutReason))
451   Возвращает false
454 Если (InParent->GetDirectOuterWorldDataLayers() != GetDirectOuterWorldDataLayers())
456   Если (OutReason)
458     Записывает в *OutReason значение LOCTEXT("DifferentOuterWorldDataLayer", "Parent WorldDataLayers is a different from child WorldDataLayers")
460   Возвращает false
463 Возвращает true
```

<a id="sym-1361649"></a>

## UDataLayerInstance::IsParentDataLayerTypeCompatible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 466 · function

```
bool UDataLayerInstance::IsParentDataLayerTypeCompatible(const UDataLayerInstance * InParent,FText * OutReasonText,IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason * OutReason) const
```

AST · строки 466–495

```
468 Если (InParent == nullptr)
470   Возвращает false
473 Если (IsClientOnly() || IsServerOnly())
475   Если (OutReason)
477     Записывает в *OutReason значение IsClientOnly() ? IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild : IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason::ServerOnlyDataLayerCantBeChild
479   Если (OutReasonText)
481     Записывает в *OutReasonText значение FText::Format(LOCTEXT("ClientOrServerOnlyCantHaveParent", "{0} Data Layer cannot be a child Data Layer"), IsClientOnly() ? FText::FromString(TEXT("Client-Only")) : FText::FromString(TEXT("Server-Only")))
483   Возвращает false
486 Если (!FDataLayerUtils::AreDataLayerTypesCompatible(InParent->GetType(), GetType(), InParent->IsA<UExternalDataLayerInstance>(), OutReasonText))
488   Если (OutReason)
490     Записывает в *OutReason значение IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason::IncompatibleDataLayerType
492   Возвращает false
494 Возвращает true
```

<a id="sym-1361650"></a>

## UDataLayerInstance::SetInitialRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 497 · function

```
void UDataLayerInstance::SetInitialRuntimeState(EDataLayerRuntimeState InInitialRuntimeState)
```

AST · строки 497–503

```
499 Если (IsRuntime())
501   Записывает в InitialRuntimeState значение InInitialRuntimeState
```

<a id="sym-1361651"></a>

## UDataLayerInstance::SetParent

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 505 · function

```
bool UDataLayerInstance::SetParent(UDataLayerInstance * InParent)
```

AST · строки 505–540

```
507 Если (!CanBeChildOf(InParent))
509   Возвращает false
512 Вызывает check(CanHaveParentDataLayerInstance())
514 Вызывает Modify()
517 Объявляет — UDataLayerInstance* CurrentInstance = InParent;
518 Цикл с условием — while (CurrentInstance)
520   Если (CurrentInstance == this)
523     Вызывает InParent->SetParent(nullptr)
524     Выходит из ближайшего цикла или switch — break;
526   Записывает в CurrentInstance значение CurrentInstance->GetParent()
527 Операция — ;
529 Если (Parent)
531   Вызывает Parent->RemoveChild(this)
533 Записывает в Parent значение InParent
534 Если (Parent)
536   Вызывает Parent->AddChild(this)
539 Возвращает true
```

<a id="sym-1361652"></a>

## UDataLayerInstance::OnRemovedFromWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 542 · function

```
void UDataLayerInstance::OnRemovedFromWorldDataLayers()
```

AST · строки 542–555

```
544 Цикл с условием — while (Children.Num())
547   Объявляет — UDataLayerInstance* ChildNewParent = Children[0]->CanBeChildOf(Parent) ? Parent.Get() : nullptr;
548   Вызывает verify(Children[0]->SetParent(ChildNewParent))
549 Операция — ;
551 Если (Parent)
553   Вызывает Parent->RemoveChild(this)
```

<a id="sym-1361653"></a>

## UDataLayerInstance::RemoveChild

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 557 · function

```
void UDataLayerInstance::RemoveChild(UDataLayerInstance * InDataLayer)
```

AST · строки 557–562

```
559 Вызывает Modify(false)
560 Вызывает check(Children.Contains(InDataLayer))
561 Вызывает Children.RemoveSingle(InDataLayer)
```

<a id="sym-1361654"></a>

## UDataLayerInstance::GetDataLayerText

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 564 · function

```
FText UDataLayerInstance::GetDataLayerText(const UDataLayerInstance * InDataLayer)
```

AST · строки 564–567

```
566 Возвращает InDataLayer ? FText::FromString(InDataLayer->GetDataLayerShortName()) : LOCTEXT("InvalidDataLayerShortName", "<None>")
```

<a id="sym-1361655"></a>

## UDataLayerInstance::Validate

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 569 · function

```
bool UDataLayerInstance::Validate(IStreamingGenerationErrorHandler * ErrorHandler) const
```

AST · строки 569–590

```
572 Объявляет — UWorld* World = GetOuterWorld();
573 Если (World->IsGameWorld())
575   Возвращает true
578 Если (GetParent() != nullptr)
580   Объявляет — FText ReasonText;
581   Объявляет — IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason Reason;
582   Если (!IsParentDataLayerTypeCompatible(GetParent(), &ReasonText, &Reason))
584     Вызывает ErrorHandler->OnDataLayerHierarchyTypeMismatch(this, GetParent(), Reason)
585     Возвращает false
589 Возвращает true
```

<a id="sym-1361656"></a>

## UDataLayerInstance::CanBeInActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 592 · function

```
bool UDataLayerInstance::CanBeInActorEditorContext() const
```

AST · строки 592–595

```
594 Возвращает !IsReadOnly() && GetOuterWorldDataLayers()->ContainsDataLayer(this)
```

<a id="sym-1361657"></a>

## UDataLayerInstance::IsActorEditorContextCurrentColorized

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 597 · function

```
bool UDataLayerInstance::IsActorEditorContextCurrentColorized() const
```

AST · строки 597–600

```
599 Возвращает GetOuterWorldDataLayers()->IsActorEditorContextCurrentColorized(this)
```

<a id="sym-1361658"></a>

## UDataLayerInstance::IsInActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 602 · function

```
bool UDataLayerInstance::IsInActorEditorContext() const
```

AST · строки 602–605

```
604 Возвращает GetOuterWorldDataLayers()->IsInActorEditorContext(this)
```

<a id="sym-1361659"></a>

## UDataLayerInstance::AddToActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 607 · function

```
bool UDataLayerInstance::AddToActorEditorContext()
```

AST · строки 607–610

```
609 Возвращает GetOuterWorldDataLayers()->AddToActorEditorContext(this)
```

<a id="sym-1361660"></a>

## UDataLayerInstance::RemoveFromActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 612 · function

```
bool UDataLayerInstance::RemoveFromActorEditorContext()
```

AST · строки 612–615

```
614 Возвращает GetOuterWorldDataLayers()->RemoveFromActorEditorContext(this)
```

<a id="sym-1361661"></a>

## UDataLayerInstance::IsInitiallyVisible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 619 · function

```
bool UDataLayerInstance::IsInitiallyVisible() const
```

AST · строки 619–626

```
621 Ветка препроцессора — #if WITH_EDITOR
622   Возвращает bIsInitiallyVisible
623   Ветка препроцессора — #else
624     Возвращает false
```

<a id="sym-1361662"></a>

## UDataLayerInstance::IsVisible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 628 · function

```
bool UDataLayerInstance::IsVisible() const
```

AST · строки 628–635

```
630 Ветка препроцессора — #if WITH_EDITOR
631   Возвращает bIsVisible
632   Ветка препроцессора — #else
633     Возвращает false
```

<a id="sym-1361663"></a>

## UDataLayerInstance::IsEffectiveVisible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 637 · function

```
bool UDataLayerInstance::IsEffectiveVisible() const
```

AST · строки 637–651

```
639 Ветка препроцессора — #if WITH_EDITOR
640   Объявляет — bool bResult = IsVisible();
641   Объявляет — const UDataLayerInstance* ParentDataLayer = GetParent();
642   Цикл с условием — while (ParentDataLayer && bResult)
644     Записывает в bResult значение bResult && ParentDataLayer->IsVisible()
645     Записывает в ParentDataLayer значение ParentDataLayer->GetParent()
647   Возвращает bResult && IsEffectiveLoadedInEditor()
648   Ветка препроцессора — #else
649     Возвращает false
```

<a id="sym-1361664"></a>

## UDataLayerInstance::ForEachChild

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 653 · function

```
void UDataLayerInstance::ForEachChild(TFunctionRef<bool (const UDataLayerInstance *)> Operation) const
```

AST · строки 653–662

```
655 Перебор — for (const UDataLayerInstance* Child : Children)
657   Если (!Operation(Child))
659     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1361665"></a>

## UDataLayerInstance::AddChild

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 664 · function

```
void UDataLayerInstance::AddChild(UDataLayerInstance * InDataLayer)
```

AST с фрагментами · строки 664–671

```
666 Вызывает check(InDataLayer->GetDirectOuterWorldDataLayers() == GetDirectOuterWorldDataLayers())
667 Вызывает check(CanHaveChildDataLayerInstance(InDataLayer))
668 Вызывает Modify(false)
669 Вызывает checkSlow(!Children.Contains(InDataLayer))
670 Вызывает Children.Add(InDataLayer)
```

<a id="sym-1361666"></a>

## UDataLayerInstance::GetRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 673 · function

```
EDataLayerRuntimeState UDataLayerInstance::GetRuntimeState() const
```

AST · строки 673–676

```
675 Возвращает GetOuterWorldDataLayers()->GetDataLayerRuntimeStateByName(GetFName())
```

<a id="sym-1361667"></a>

## UDataLayerInstance::GetEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstance.cpp, строка 678 · function

```
EDataLayerRuntimeState UDataLayerInstance::GetEffectiveRuntimeState() const
```

AST · строки 678–681

```
680 Возвращает GetOuterWorldDataLayers()->GetDataLayerEffectiveRuntimeStateByName(GetFName())
```

<a id="sym-1361668"></a>

## UDataLayerInstancePrivate::UDataLayerInstancePrivate

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 14 · function

```
UDataLayerInstancePrivate::UDataLayerInstancePrivate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–24

```
15 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bIsIncludedInActorFilterDefault(true)
20 Записывает в DataLayerAsset значение CreateDefaultSubobject<UDataLayerAsset>(TEXT("DataLayerAsset"))
21 Ветка препроцессора — #if WITH_EDITOR
22   Вызывает DataLayerAsset->SetType(EDataLayerType::Editor)
```

<a id="sym-1361669"></a>

## UDataLayerInstancePrivate::MakeName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 27 · function

```
FName UDataLayerInstancePrivate::MakeName()
```

AST · строки 27–30

```
29 Возвращает FName(FString::Format(TEXT("DataLayer_{0}"), { FGuid::NewGuid().ToString() }))
```

<a id="sym-1361670"></a>

## UDataLayerInstancePrivate::OnCreated

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 32 · function

```
void UDataLayerInstancePrivate::OnCreated()
```

AST · строки 32–38

```
34 Вызывает Modify(/*bAlwaysMarkDirty*/false)
35 Вызывает FDataLayerUtils::SetDataLayerShortName(this, TEXT("DataLayer"))
37 Вызывает SetVisible(true)
```

<a id="sym-1361671"></a>

## UDataLayerInstancePrivate::IsReadOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 40 · function

```
bool UDataLayerInstancePrivate::IsReadOnly(FText * OutReason) const
```

AST · строки 40–47

```
42 Если (Super::IsReadOnly(OutReason))
44   Возвращает true
46 Возвращает GetDirectOuterWorldDataLayers()->IsReadOnly(OutReason)
```

<a id="sym-1361672"></a>

## UDataLayerInstancePrivate::PerformAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 49 · function

```
bool UDataLayerInstancePrivate::PerformAddActor(AActor * InActor) const
```

AST · строки 49–54

```
51 Вызывает check(GetDirectOuterWorldDataLayers() == InActor->GetLevel()->GetWorldDataLayers())
52 Вызывает check(UDataLayerManager::GetDataLayerManager(InActor)->GetDataLayerInstance(DataLayerAsset) != nullptr)
53 Возвращает FAssignActorDataLayer::AddDataLayerAsset(InActor, DataLayerAsset)
```

<a id="sym-1361673"></a>

## UDataLayerInstancePrivate::CanAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 56 · function

```
bool UDataLayerInstancePrivate::CanAddActor(AActor * InActor,FText * OutReason) const
```

AST · строки 56–83

```
58 Если (!Super::CanAddActor(InActor, OutReason))
60   Возвращает false
64 Если (GetDirectOuterWorldDataLayers() != InActor->GetLevel()->GetWorldDataLayers())
66   Если (OutReason)
68     Записывает в *OutReason значение LOCTEXT("CantAddDataLayerPrivateDataLayerNotPartActorLevelWorldDataLayers", "Actor is not in the same level as the private data layer.")
70   Возвращает false
73 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor);
74 Если (!DataLayerManager || !DataLayerManager->GetDataLayerInstance(DataLayerAsset))
76   Если (OutReason)
78     Записывает в *OutReason значение LOCTEXT("CantAddDataLayerPrivateDataLayerInstanceNotFoundInActorLevel", "Private data layer instance doesn't exist in the actor level.")
80   Возвращает false
82 Возвращает true
```

<a id="sym-1361674"></a>

## UDataLayerInstancePrivate::PerformRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 85 · function

```
bool UDataLayerInstancePrivate::PerformRemoveActor(AActor * InActor) const
```

Возвращает результат FAssignActorDataLayer::RemoveDataLayerAsset с аргументами InActor, DataLayerAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerAsset)
```

<a id="sym-1361675"></a>

## UDataLayerInstancePrivate::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstancePrivate.cpp, строка 90 · function

```
bool UDataLayerInstancePrivate::CanEditChange(const FProperty * InProperty) const
```

AST · строки 90–103

```
92 Если (!Super::CanEditChange(InProperty))
94   Возвращает false
97 Если (InProperty && (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerInstancePrivate, bIsIncludedInActorFilterDefault)))
99   Возвращает SupportsActorFilters()
102 Возвращает true
```

<a id="sym-1361676"></a>

## UDataLayerInstanceProvider::UDataLayerInstanceProvider

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.cpp, строка 9 · function

```
UDataLayerInstanceProvider::UDataLayerInstanceProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1361677"></a>

## IDataLayerInstanceProvider::GetRootExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.cpp, строка 13 · function

```
const UExternalDataLayerAsset * IDataLayerInstanceProvider::GetRootExternalDataLayerAsset() const
```

AST · строки 13–17

```
15 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = GetRootExternalDataLayerInstance();
16 Возвращает ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr
```

<a id="sym-1361678"></a>

## UDataLayerInstanceWithAsset::UDataLayerInstanceWithAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 18 · function

```
UDataLayerInstanceWithAsset::UDataLayerInstanceWithAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–27

```
19 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bIsIncludedInActorFilterDefault(true)
24 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в bSkipCheckReadOnlyForSubLevels значение false
```

<a id="sym-1361679"></a>

## UDataLayerInstanceWithAsset::GetOuterWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 29 · function

```
UWorld * UDataLayerInstanceWithAsset::GetOuterWorld() const
```

AST · строки 29–37

```
31 Если (URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = GetTypedOuter<URuntimeHashExternalStreamingObjectBase>())
33   Возвращает ExternalStreamingObject->GetOuterWorld()
35 Вызывает check(GetDirectOuterWorldDataLayers()->GetTypedOuter<UWorld>() == Super::GetOuterWorld())
36 Возвращает Super::GetOuterWorld()
```

<a id="sym-1361680"></a>

## UDataLayerInstanceWithAsset::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 41 · function

```
const UExternalDataLayerInstance * UDataLayerInstanceWithAsset::GetRootExternalDataLayerInstance() const
```

AST · строки 41–49

```
43 Объявляет — IDataLayerInstanceProvider* DataLayerInstanceProvider = GetImplementingOuter<IDataLayerInstanceProvider>();
44 Если (ensure(DataLayerInstanceProvider))
46   Возвращает DataLayerInstanceProvider->GetRootExternalDataLayerInstance()
48 Возвращает nullptr
```

<a id="sym-1361681"></a>

## UDataLayerInstanceWithAsset::MakeName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 51 · function

```
FName UDataLayerInstanceWithAsset::MakeName(const UDataLayerAsset * InDataLayerAsset)
```

AST · строки 51–54

```
53 Возвращает FName(FString::Format(TEXT("DataLayer_{0}"), { FGuid::NewGuid().ToString() }))
```

<a id="sym-1361682"></a>

## UDataLayerInstanceWithAsset::GetDataLayerInstanceClass

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 56 · function

```
TSubclassOf<UDataLayerInstanceWithAsset> UDataLayerInstanceWithAsset::GetDataLayerInstanceClass()
```

Возвращает результат UDataLayerManager::GetDataLayerInstanceWithAssetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UDataLayerManager::GetDataLayerInstanceWithAssetClass()
```

<a id="sym-1361683"></a>

## UDataLayerInstanceWithAsset::OnCreated

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 61 · function

```
void UDataLayerInstanceWithAsset::OnCreated(const UDataLayerAsset * Asset)
```

AST · строки 61–71

```
63 Вызывает checkf(Asset->IsA<UExternalDataLayerAsset>() == this->IsA<UExternalDataLayerInstance>(), TEXT("Only ExternalDataLayerInstance can reference ExternalDataLayerAsset"))
65 Вызывает Modify(/*bAlwaysMarkDirty*/false)
67 Вызывает check(DataLayerAsset == nullptr)
68 Записывает в DataLayerAsset значение Asset
70 Вызывает SetVisible(true)
```

<a id="sym-1361684"></a>

## UDataLayerInstanceWithAsset::IsReadOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 73 · function

```
bool UDataLayerInstanceWithAsset::IsReadOnly(FText * OutReason) const
```

AST · строки 73–80

```
75 Если (Super::IsReadOnly(OutReason))
77   Возвращает true
79 Возвращает !bSkipCheckReadOnlyForSubLevels && GetDirectOuterWorldDataLayers()->IsReadOnly(OutReason)
```

<a id="sym-1361685"></a>

## UDataLayerInstanceWithAsset::CanBeInActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 82 · function

```
bool UDataLayerInstanceWithAsset::CanBeInActorEditorContext() const
```

AST · строки 82–90

```
84 Если (!Super::CanBeInActorEditorContext())
86   Возвращает false
89 Возвращает DataLayerAsset != nullptr
```

<a id="sym-1361686"></a>

## UDataLayerInstanceWithAsset::CanAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 92 · function

```
bool UDataLayerInstanceWithAsset::CanAddActor(AActor * InActor,FText * OutReason) const
```

AST · строки 92–118

```
94 Если (!Super::CanAddActor(InActor, OutReason))
96   Возвращает false
99 Если (!DataLayerAsset)
101   Если (OutReason)
103     Записывает в *OutReason значение LOCTEXT("CantAddActorInvalidDataLayerAsset", "Invalid data layer asset.")
105   Возвращает false
108 Если (!DataLayerAsset->CanBeReferencedByActor(InActor))
110   Если (OutReason)
112     Записывает в *OutReason значение LOCTEXT("CantAddActorDataLayerAssetCantBeReferencedByActor", "Data layer asset can't be referenced by actor.")
114   Возвращает false
117 Возвращает true
```

<a id="sym-1361687"></a>

## UDataLayerInstanceWithAsset::PerformAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 120 · function

```
bool UDataLayerInstanceWithAsset::PerformAddActor(AActor * InActor) const
```

AST · строки 120–125

```
122 Вызывает check(GetOuterWorldDataLayers() == InActor->GetLevel()->GetWorldDataLayers())
123 Вызывает check(UDataLayerManager::GetDataLayerManager(InActor)->GetDataLayerInstance(DataLayerAsset) != nullptr)
124 Возвращает FAssignActorDataLayer::AddDataLayerAsset(InActor, DataLayerAsset)
```

<a id="sym-1361688"></a>

## UDataLayerInstanceWithAsset::CanRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 127 · function

```
bool UDataLayerInstanceWithAsset::CanRemoveActor(AActor * InActor,FText * OutReason) const
```

AST · строки 127–144

```
129 Если (!Super::CanRemoveActor(InActor, OutReason))
131   Возвращает false
134 Если (!DataLayerAsset)
136   Если (OutReason)
138     Записывает в *OutReason значение LOCTEXT("CantRemoveActorInvalidDataLayerAsset", "Invalid data layer asset.")
140   Возвращает false
143 Возвращает true
```

<a id="sym-1361689"></a>

## UDataLayerInstanceWithAsset::PerformRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 146 · function

```
bool UDataLayerInstanceWithAsset::PerformRemoveActor(AActor * InActor) const
```

Возвращает результат FAssignActorDataLayer::RemoveDataLayerAsset с аргументами InActor, DataLayerAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerAsset)
```

<a id="sym-1361690"></a>

## UDataLayerInstanceWithAsset::Validate

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 151 · function

```
bool UDataLayerInstanceWithAsset::Validate(IStreamingGenerationErrorHandler * ErrorHandler) const
```

AST · строки 151–201

```
153 Объявляет — bool bIsValid = true;
155 Если (GetAsset() == nullptr)
157   Вызывает ErrorHandler->OnInvalidReferenceDataLayerAsset(this)
158   Возвращает false
161 Если (GetAsset()->IsA<UExternalDataLayerAsset>() != this->IsA<UExternalDataLayerInstance>())
163   Вызывает ErrorHandler->OnInvalidDataLayerAssetType(this, GetAsset())
164   Возвращает false
167 Объявляет — FText ReasonText;
168 Объявляет — const AWorldDataLayers* WorldDataLayers = GetDirectOuterWorldDataLayers();
169 Если (WorldDataLayers && !WorldDataLayers->CanReferenceDataLayerAsset(GetAsset(), &ReasonText))
171   Вызывает ErrorHandler->OnInvalidWorldDataLayersReference(WorldDataLayers, this, ReasonText)
172   Возвращает false
176 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(this);
177 Если (ensure(DataLayerManager))
179   Вызывает DataLayerManager->ForEachDataLayerInstance([&bIsValid, this, ErrorHandler](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance != this) { if (UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance)) { if (DataLayerInstanceWithAsset->GetAsset() == GetAsset()) { ErrorHandler->OnDataLayerAssetConflict(this, DataLayerInstanceWithAsset); bIsValid = false; return false; } } } return true; })
198 Обновляет bIsValid операцией &= с Super::Validate(ErrorHandler)
200 Возвращает bIsValid
```

<a id="sym-1361691"></a>

## UDataLayerInstanceWithAsset::Validate::__anona77ca0970102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 180 · function

```
UDataLayerInstanceWithAsset::Validate::__anona77ca0970102(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 180–195

```
179 Захват лямбды — [&bIsValid, this, ErrorHandler]
181 Если (DataLayerInstance != this)
183   Если (UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
185     Если (DataLayerInstanceWithAsset->GetAsset() == GetAsset())
187       Вызывает ErrorHandler->OnDataLayerAssetConflict(this, DataLayerInstanceWithAsset)
188       Записывает в bIsValid значение false
189       Возвращает false
194 Возвращает true
```

<a id="sym-1361692"></a>

## UDataLayerInstanceWithAsset::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 203 · function

```
void UDataLayerInstanceWithAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 203–216

```
205 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
207 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
209 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataLayerInstanceWithAsset, DataLayerAsset))
211   Если (AWorldDataLayers* WorldDataLayers = GetOuterWorldDataLayers())
213     Вызывает WorldDataLayers->ResolveActorDescContainers()
```

<a id="sym-1361693"></a>

## UDataLayerInstanceWithAsset::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 218 · function

```
bool UDataLayerInstanceWithAsset::CanEditChange(const FProperty * InProperty) const
```

AST · строки 218–236

```
220 Если (!Super::CanEditChange(InProperty))
222   Возвращает false
225 Если (InProperty && (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerInstanceWithAsset, bIsIncludedInActorFilterDefault)))
227   Возвращает SupportsActorFilters()
230 Если (InProperty && (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDataLayerInstanceWithAsset, DataLayerAsset)))
232   Возвращает CanEditDataLayerAsset()
235 Возвращает true
```

<a id="sym-1361694"></a>

## UDataLayerInstanceWithAsset::SupportsActorFilters

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 238 · function

```
bool UDataLayerInstanceWithAsset::SupportsActorFilters() const
```

AST · строки 238–241

```
240 Возвращает DataLayerAsset && DataLayerAsset->SupportsActorFilters()
```

<a id="sym-1361695"></a>

## UDataLayerInstanceWithAsset::IsIncludedInActorFilterDefault

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 243 · function

```
bool UDataLayerInstanceWithAsset::IsIncludedInActorFilterDefault() const
```

AST · строки 243–246

```
245 Возвращает bIsIncludedInActorFilterDefault
```

<a id="sym-1361696"></a>

## UDataLayerInstanceWithAsset::PreEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 248 · function

```
void UDataLayerInstanceWithAsset::PreEditUndo()
```

AST · строки 248–252

```
250 Вызывает Super::PreEditUndo()
251 Записывает в CachedDataLayerAsset значение DataLayerAsset
```

<a id="sym-1361697"></a>

## UDataLayerInstanceWithAsset::PostEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerInstanceWithAsset.cpp, строка 254 · function

```
void UDataLayerInstanceWithAsset::PostEditUndo()
```

AST · строки 254–262

```
256 Вызывает Super::PostEditUndo()
257 Если (CachedDataLayerAsset != DataLayerAsset)
259   Вызывает GetOuterWorldDataLayers()->ResolveActorDescContainers()
261 Записывает в CachedDataLayerAsset значение nullptr
```

<a id="sym-1361698"></a>

## UDataLayerLoadingPolicy::GetDataLayersLogicOperator

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerLoadingPolicy.cpp, строка 11 · function

```
EWorldPartitionDataLayersLogicOperator UDataLayerLoadingPolicy::GetDataLayersLogicOperator() const
```

AST · строки 11–14

```
13 Возвращает GetOuterUDataLayerManager()->GetWorld()->GetWorldPartition()->GetDataLayersLogicOperator()
```

<a id="sym-1361699"></a>

## UDataLayerLoadingPolicy::ResolveIsLoadedInEditor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerLoadingPolicy.cpp, строка 16 · function

```
bool UDataLayerLoadingPolicy::ResolveIsLoadedInEditor(TArray<const UDataLayerInstance * > & InDataLayerInstances) const
```

AST · строки 16–27

```
18 Вызывает check(!InDataLayerInstances.IsEmpty())
19 Выбор ветви — switch (GetDataLayersLogicOperator())
21   Ветка EWorldPartitionDataLayersLogicOperator::Or
22     Возвращает Algo::AnyOf(InDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsEffectiveLoadedInEditor(); })
23   Ветка EWorldPartitionDataLayersLogicOperator::And
24     Возвращает Algo::AllOf(InDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsEffectiveLoadedInEditor(); })
26 Возвращает false
```

<a id="sym-1361700"></a>

## UDataLayerLoadingPolicy::ResolveIsLoadedInEditor::__anona945b6740102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerLoadingPolicy.cpp, строка 22 · function

```
UDataLayerLoadingPolicy::ResolveIsLoadedInEditor::__anona945b6740102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — []
22 Возвращает DataLayerInstance->IsEffectiveLoadedInEditor()
```

<a id="sym-1361701"></a>

## UDataLayerLoadingPolicy::ResolveIsLoadedInEditor::__anona945b6740202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerLoadingPolicy.cpp, строка 24 · function

```
UDataLayerLoadingPolicy::ResolveIsLoadedInEditor::__anona945b6740202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает DataLayerInstance->IsEffectiveLoadedInEditor()
```

<a id="sym-1361702"></a>

## __anonf187c7610102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 52 · function

```
__anonf187c7610102(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 52–71

```
51 Захват лямбды — []
53 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
55   Объявляет — UWorld* World = Context.World();
56   Если (World && World->IsGameWorld())
58     Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
60       Вызывает WorldPartitionSubsystem->ForEachWorldPartition([&OutputDevice](UWorldPartition* WorldPartition) { if (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager()) { DataLayerManager->DumpDataLayers(OutputDevice); } return true; })
```

<a id="sym-1361703"></a>

## __anonf187c7610102::__anonf187c7610202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 61 · function

```
__anonf187c7610102::__anonf187c7610202(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [&OutputDevice]
62 Если (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager())
64   Вызывает DataLayerManager->DumpDataLayers(OutputDevice)
66 Возвращает true
```

<a id="sym-1361704"></a>

## __anonf187c7610302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 79 · function

```
__anonf187c7610302(const TArray<FString>& InArgs)
```

Лямбда AST · строки 79–103

```
78 Захват лямбды — []
80 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
82   Объявляет — UWorld* World = Context.World();
83   Если (World && World->IsGameWorld())
85     Вызывает FWorldPartitionHelpers::ServerExecConsoleCommand(World, GToggleDataLayerActivationCommandName, InArgs)
86     Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
88       Вызывает WorldPartitionSubsystem->ForEachWorldPartition([&InArgs](UWorldPartition* WorldPartition) { if (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager()) { TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->ConvertArgsToDataLayers(InArgs); for (UDataLayerInstance* DataLayerInstance : DataLayerInstances) { DataLayerManager->SetDataLayerInstanceRuntimeState(DataLayerInstance, DataLayerManager->GetDataLayerInstanceRuntimeState(DataLayerInstance) == EDataLayerRuntimeState::Activated ? EDataLayerRuntimeState::Unloaded : EDataLayerRuntimeState::Activated); } } return true; })
```

<a id="sym-1361705"></a>

## __anonf187c7610302::__anonf187c7610402

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 89 · function

```
__anonf187c7610302::__anonf187c7610402(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 89–99

```
88 Захват лямбды — [&InArgs]
90 Если (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager())
92   Объявляет — TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->ConvertArgsToDataLayers(InArgs);
93   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstances)
95     Вызывает DataLayerManager->SetDataLayerInstanceRuntimeState(DataLayerInstance, DataLayerManager->GetDataLayerInstanceRuntimeState(DataLayerInstance) == EDataLayerRuntimeState::Activated ? EDataLayerRuntimeState::Unloaded : EDataLayerRuntimeState::Activated)
98 Возвращает true
```

<a id="sym-1361706"></a>

## GetDataLayerRuntimeStateFromName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 106 · function

```
bool GetDataLayerRuntimeStateFromName(const FString & InStateName,EDataLayerRuntimeState & OutState)
```

AST · строки 106–124

```
108 Если (InStateName.Equals(GetDataLayerRuntimeStateName(EDataLayerRuntimeState::Unloaded), ESearchCase::IgnoreCase))
110   Записывает в OutState значение EDataLayerRuntimeState::Unloaded
111   Возвращает true
113 Иначе
113   Если (InStateName.Equals(GetDataLayerRuntimeStateName(EDataLayerRuntimeState::Loaded), ESearchCase::IgnoreCase))
115     Записывает в OutState значение EDataLayerRuntimeState::Loaded
116     Возвращает true
118   Иначе
118     Если (InStateName.Equals(GetDataLayerRuntimeStateName(EDataLayerRuntimeState::Activated), ESearchCase::IgnoreCase))
120       Записывает в OutState значение EDataLayerRuntimeState::Activated
121       Возвращает true
123 Возвращает false
```

<a id="sym-1361707"></a>

## __anonf187c7610502

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 131 · function

```
__anonf187c7610502(const TArray<FString>& InArgs)
```

Лямбда AST · строки 131–172

```
130 Захват лямбды — []
132 Если (InArgs.Num() < 2)
134   Вызывает UE_LOGF(LogWorldPartition, Warning, "%ls : Requires at least 2 arguments. First argument should be the target state and the next ones should be the list of DataLayers.", *GSetDataLayerRuntimeStateCommandCommandName)
135   Завершает вызов без значения
138 Объявляет — TArray<FString> Args(InArgs);
139 Объявляет — FString StatetStr;
140 Вызывает Args.HeapPop(StatetStr)
141 Объявляет — EDataLayerRuntimeState State;
142 Если (!GetDataLayerRuntimeStateFromName(StatetStr, State))
144   Вызывает UE_LOGF(LogWorldPartition, Warning, "%ls : Invalid first argument, expected one of these values : Unloaded, Loaded, Activated.", *GSetDataLayerRuntimeStateCommandCommandName)
145   Завершает вызов без значения
148 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
150   Объявляет — UWorld* World = Context.World();
151   Если (World && World->IsGameWorld())
153     Вызывает FWorldPartitionHelpers::ServerExecConsoleCommand(World, GSetDataLayerRuntimeStateCommandCommandName, InArgs)
155     Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
157       Вызывает WorldPartitionSubsystem->ForEachWorldPartition([&Args, State](UWorldPartition* WorldPartition) { if (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager()) { TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->ConvertArgsToDataLayers(Args); for (UDataLayerInstance* DataLayerInstance : DataLayerInstances) { DataLayerManager->SetDataLayerInstanceRuntimeState(DataLayerInstance, State); } } return true; })
```

<a id="sym-1361708"></a>

## __anonf187c7610502::__anonf187c7610602

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 158 · function

```
__anonf187c7610502::__anonf187c7610602(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 158–168

```
157 Захват лямбды — [&Args, State]
159 Если (UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager())
161   Объявляет — TArray<UDataLayerInstance*> DataLayerInstances = DataLayerManager->ConvertArgsToDataLayers(Args);
162   Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstances)
164     Вызывает DataLayerManager->SetDataLayerInstanceRuntimeState(DataLayerInstance, State)
167 Возвращает true
```

<a id="sym-1361709"></a>

## UDataLayerManager::UDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 175 · function

```
UDataLayerManager::UDataLayerManager()
```

AST · строки 175–181

```
177 Ветка препроцессора — #if WITH_EDITOR
178   Записывает в DataLayerActorEditorContextID значение 0
179   Записывает в bCanResolveDataLayers значение false
```

<a id="sym-1361710"></a>

## UDataLayerManager::Initialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 183 · function

```
void UDataLayerManager::Initialize()
```

AST · строки 183–258

```
185 Ветка препроцессора — #if WITH_EDITOR
186   Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
187   Объявляет — UWorldPartition* OuterWorldPartition = GetOuterUWorldPartition();
188   Объявляет — UActorDescContainerInstance* ActorDescContainerInstance = OuterWorldPartition->GetActorDescContainerInstance();
191   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = !GetWorld()->IsGameWorld() ? UWorld::GetSubsystem<ULevelInstanceSubsystem>(GetWorld()) : nullptr;
192   Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel) : nullptr;
193   Записывает в bCanResolveDataLayers значение (LevelInstance == nullptr)
196   Вызывает check(!ActorDescContainerInstance || ActorDescContainerInstance->IsInitialized())
198   Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
199   Если (!WorldDataLayers)
201     Если (ActorDescContainerInstance)
204       Записывает в WorldDataLayersActor значение UDataLayerManager::LoadWorldDataLayersActor(ActorDescContainerInstance)
207     Записывает в WorldDataLayers значение GetWorldDataLayers()
208     Если (!WorldDataLayers)
211       Объявляет — AWorldDataLayers* NewWorldDataLayers = AWorldDataLayers::Create(OuterWorld);
212       Вызывает OuterWorld->SetWorldDataLayers(NewWorldDataLayers)
213       Записывает в WorldDataLayers значение GetWorldDataLayers()
214       Вызывает check(WorldDataLayers)
219   Вызывает WorldDataLayers->OnDataLayerManagerInitialized()
224   Объявляет — ULevel* WorldDataLayerLevel = WorldDataLayers->GetLevel();
225   Вызывает WorldDataLayerLevel->TryAddActorToList(WorldDataLayers, /*bAddUnique*/true)
227   Записывает в DataLayerLoadingPolicy значение NewObject<UDataLayerLoadingPolicy>(this, GetDataLayerLoadingPolicyClass())
229   Если (GEditor)
231     Вызывает FModuleManager::LoadModuleChecked<IDataLayerEditorModule>("DataLayerEditor")
234   Если (CanResolveDataLayers())
236     Вызывает UActorDescContainerInstance::OnActorDescContainerInstanceInitialized.AddUObject(this, &UDataLayerManager::OnActorDescContainerInstanceInitialized)
239     Вызывает OuterWorldPartition->ForEachActorDescContainerInstance([this](UActorDescContainerInstance* ActorDescContainerInstance) { OnActorDescContainerInstanceInitialized(ActorDescContainerInstance); }, true)
247   Цикл — for (TActorIterator<AActor> It(OuterWorld); It; ++It)
249     Вызывает check(IsValid(*It))
250     Вызывает It->FixupDataLayers()
252   Ветка препроцессора — #else
253     Если (AWorldDataLayers* WorldDataLayers = GetWorldDataLayers())
255       Вызывает WorldDataLayers->OnDataLayerManagerInitialized()
```

<a id="sym-1361711"></a>

## UDataLayerManager::Initialize::__anonf187c7610702

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 240 · function

```
UDataLayerManager::Initialize::__anonf187c7610702(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Вызывает OnActorDescContainerInstanceInitialized(ActorDescContainerInstance)
```

<a id="sym-1361712"></a>

## UDataLayerManager::DeInitialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 260 · function

```
void UDataLayerManager::DeInitialize()
```

AST · строки 260–272

```
262 Если (AWorldDataLayers* WorldDataLayers = GetWorldDataLayers())
264   Вызывает WorldDataLayers->OnDataLayerManagerDeinitialized()
267 Ветка препроцессора — #if WITH_EDITOR
268   Вызывает UActorDescContainerInstance::OnActorDescContainerInstanceInitialized.RemoveAll(this)
270   Записывает в WorldDataLayersActor значение FWorldPartitionReference()
```

<a id="sym-1361713"></a>

## UDataLayerManager::GetWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 274 · function

```
AWorldDataLayers * UDataLayerManager::GetWorldDataLayers() const
```

AST · строки 274–277

```
276 Возвращает GetTypedOuter<UWorld>()->GetWorldDataLayers()
```

<a id="sym-1361714"></a>

## UDataLayerManager::GetDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 279 · function

```
TArray<UDataLayerInstance * > UDataLayerManager::GetDataLayerInstances() const
```

AST · строки 279–288

```
281 Объявляет — TArray<UDataLayerInstance*> Result;
282 Вызывает ForEachDataLayerInstance([&Result](UDataLayerInstance* DataLayerInstance) { Result.Add(DataLayerInstance); return true; })
287 Возвращает Result
```

<a id="sym-1361715"></a>

## UDataLayerManager::GetDataLayerInstances::__anonf187c7610802

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 283 · function

```
UDataLayerManager::GetDataLayerInstances::__anonf187c7610802(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 283–286

```
282 Захват лямбды — [&Result]
284 Вызывает Result.Add(DataLayerInstance)
285 Возвращает true
```

<a id="sym-1361716"></a>

## UDataLayerManager::GetDataLayerInstanceFromAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 290 · function

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromAsset(const UDataLayerAsset * InDataLayerAsset) const
```

Возвращает результат GetDataLayerInstance с аргументами InDataLayerAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает GetDataLayerInstance(InDataLayerAsset)
```

<a id="sym-1361717"></a>

## UDataLayerManager::GetDataLayerInstanceFromName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 295 · function

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromName(const FName & InDataLayerInstanceName) const
```

Возвращает результат GetDataLayerInstance с аргументами InDataLayerInstanceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает GetDataLayerInstance(InDataLayerInstanceName)
```

<a id="sym-1361718"></a>

## UDataLayerManager::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 300 · function

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

AST · строки 300–304

```
302 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
303 Возвращает WorldDataLayers ? WorldDataLayers->GetDataLayerInstanceFromAssetName(InDataLayerAssetPathName) : nullptr
```

<a id="sym-1361719"></a>

## UDataLayerManager::SetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 306 · function

```
bool UDataLayerManager::SetDataLayerInstanceRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 306–314

```
308 Если (InDataLayerInstance)
310   Возвращает InDataLayerInstance->GetOuterWorldDataLayers()->SetDataLayerRuntimeState(InDataLayerInstance, InState, bInIsRecursive)
312 Вызывает UE_LOGF(LogWorldPartition, Error, "Invalid Data Layer Instance.")
313 Возвращает false
```

<a id="sym-1361720"></a>

## UDataLayerManager::SetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 316 · function

```
bool UDataLayerManager::SetDataLayerRuntimeState(const UDataLayerAsset * InDataLayerAsset,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 316–323

```
318 Если (const UDataLayerInstance* DataLayerInstance = InDataLayerAsset ? GetDataLayerInstanceFromAsset(InDataLayerAsset) : nullptr)
320   Возвращает SetDataLayerInstanceRuntimeState(DataLayerInstance, InState, bInIsRecursive)
322 Возвращает false
```

<a id="sym-1361721"></a>

## UDataLayerManager::BroadcastOnDataLayerInstanceRuntimeStateChanged

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 325 · function

```
void UDataLayerManager::BroadcastOnDataLayerInstanceRuntimeStateChanged(const UDataLayerInstance * InDataLayer,EDataLayerRuntimeState InState)
```

AST с фрагментами · строки 325–336

```
328 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
333 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnDataLayerInstanceRuntimeStateChanged.Broadcast(InDataLayer, InState);
```

<a id="sym-1361722"></a>

## UDataLayerManager::GetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 338 · function

```
EDataLayerRuntimeState UDataLayerManager::GetDataLayerInstanceRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 338–346

```
340 Если (InDataLayerInstance)
342   Возвращает InDataLayerInstance->GetRuntimeState()
344 Вызывает UE_LOGF(LogWorldPartition, Error, "Invalid Data Layer Instance.")
345 Возвращает EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361723"></a>

## UDataLayerManager::GetDataLayerInstanceEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 348 · function

```
EDataLayerRuntimeState UDataLayerManager::GetDataLayerInstanceEffectiveRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 348–356

```
350 Если (InDataLayerInstance)
352   Возвращает InDataLayerInstance->GetEffectiveRuntimeState()
354 Вызывает UE_LOGF(LogWorldPartition, Error, "Invalid Data Layer Instance.")
355 Возвращает EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361724"></a>

## UDataLayerManager::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 358 · function

```
const TSet<FName> & UDataLayerManager::GetEffectiveActiveDataLayerNames() const
```

Границы Ctags · строки 358–363

```
360 Объявляет — static TSet<FName> EmptySet;
361 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
362 Возвращает WorldDataLayers ? WorldDataLayers->GetEffectiveActiveDataLayerNames() : EmptySet
```

<a id="sym-1361725"></a>

## UDataLayerManager::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 365 · function

```
const TSet<FName> & UDataLayerManager::GetEffectiveLoadedDataLayerNames() const
```

Границы Ctags · строки 365–370

```
367 Объявляет — static TSet<FName> EmptySet;
368 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
369 Возвращает WorldDataLayers ? WorldDataLayers->GetEffectiveLoadedDataLayerNames() : EmptySet
```

<a id="sym-1361726"></a>

## UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 372 · function

```
bool UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState) const
```

AST · строки 372–377

```
374 Объявляет — static FWorldDataLayersEffectiveStates EmptyStates;
375 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
376 Возвращает UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState(InDataLayerNames, InState, WorldDataLayers ? FWorldDataLayersEffectiveStatesAccessor::Get(WorldDataLayers) : EmptyStates)
```

<a id="sym-1361727"></a>

## UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 379 · function

```
bool UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState,const FWorldDataLayersEffectiveStates & InEffectiveStates)
```

AST · строки 379–402

```
381 Если (InState == EDataLayerRuntimeState::Activated)
383   Перебор — for (const FName& DataLayerName : InDataLayerNames)
385     Если (InEffectiveStates.GetAllEffectiveActiveDataLayerNames().Contains(DataLayerName))
387       Возвращает true
391 Иначе
391   Если (InState == EDataLayerRuntimeState::Loaded)
393     Перебор — for (const FName& DataLayerName : InDataLayerNames)
395       Если (InEffectiveStates.GetAllEffectiveLoadedDataLayerNames().Contains(DataLayerName))
397         Возвращает true
401 Возвращает false
```

<a id="sym-1361728"></a>

## UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 404 · function

```
bool UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState) const
```

AST · строки 404–409

```
406 Объявляет — static FWorldDataLayersEffectiveStates EmptyStates;
407 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
408 Возвращает UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState(InDataLayerNames, InState, WorldDataLayers ? FWorldDataLayersEffectiveStatesAccessor::Get(WorldDataLayers) : EmptyStates)
```

<a id="sym-1361729"></a>

## UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 411 · function

```
bool UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState,const FWorldDataLayersEffectiveStates & InEffectiveStates)
```

AST · строки 411–434

```
413 Если (InState == EDataLayerRuntimeState::Activated)
415   Перебор — for (const FName& DataLayerName : InDataLayerNames)
417     Если (!InEffectiveStates.GetAllEffectiveActiveDataLayerNames().Contains(DataLayerName))
419       Возвращает false
423 Иначе
423   Если (InState == EDataLayerRuntimeState::Loaded)
425     Перебор — for (const FName& DataLayerName : InDataLayerNames)
427       Если (!InEffectiveStates.GetAllEffectiveLoadedDataLayerNames().Contains(DataLayerName) && !InEffectiveStates.GetAllEffectiveActiveDataLayerNames().Contains(DataLayerName))
429         Возвращает false
433 Возвращает true
```

<a id="sym-1361730"></a>

## UDataLayerManager::DumpDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 436 · function

```
void UDataLayerManager::DumpDataLayers(FOutputDevice & OutputDevice) const
```

AST · строки 436–442

```
438 Если (AWorldDataLayers* WorldDataLayers = GetWorldDataLayers())
440   Вызывает WorldDataLayers->DumpDataLayers(OutputDevice)
```

<a id="sym-1361731"></a>

## UDataLayerManager::DrawDataLayersStatus

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 444 · function

```
void UDataLayerManager::DrawDataLayersStatus(UCanvas * Canvas,FVector2D & Offset) const
```

AST · строки 444–588

```
446 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDataLayerManager::DrawDataLayersStatus)
448 Если (!Canvas || !Canvas->SceneView)
450   Завершает вызов без значения
453 Объявляет — FVector2D Pos = Offset;
454 Объявляет — float MaxTextWidth = 0.f;
456 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld());
458 Объявляет — auto DrawLayerNames = [this, Canvas, &Pos, &MaxTextWidth](const FString& Title, FColor HeaderColor, FColor TextColor, const TSet<FName>& LayerNames) { if (LayerNames.Num() > 0) { FWorldPartitionDebugHelper::DrawText(Canvas, Title, GEngine->GetSmallFont(), HeaderColor, Pos, &MaxTextWidth); TArray<const UDataLayerInstance*> DataLayers; DataLayers.Reserve(LayerNames.Num()); for (const FName& DataLayerName : LayerNames) { if (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerName)) { DataLayers.Add(DataLayerInstance); } } DataLayers.Sort([](const UDataLayerInstance& A, const UDataLayerInstance& B) { return A.GetDataLayerFullName() < B.GetDataLayerFullName(); }); UFont* DataLayerFont = GEngine->GetSmallFont(); for (const UDataLayerInstance* DataLayerInstance : DataLayers) { FString DataLayerString = DataLayerInstance->GetDataLayerShortName(); if (GDrawDataLayersLoadTime) { if (double* DataLayerLoadTime = ActiveDataLayersLoadTime.Find(DataLayerInstance)) { if (*DataLayerLoadTime < 0) { DataLayerString += FString::Printf(TEXT(" (streaming %s)"), *FPlatformTime::PrettyTime(FPlatformTime::Seconds() + *DataLayerLoadTime)); } else { DataLayerString += FString::Printf(TEXT(" (took %s)"), *FPlatformTime::PrettyTime(*DataLayerLoadTime)); } } } FWorldPartitionDebugHelper::DrawLegendItem(Canvas, *DataLayerString, DataLayerFont, DataLayerInstance->GetDebugColor(), TextColor, Pos, &MaxTextWidth); } } };
501 Объявляет — const TSet<FName> LoadedDataLayers = GetEffectiveLoadedDataLayerNames();
502 Объявляет — const TSet<FName> ActiveDataLayers = GetEffectiveActiveDataLayerNames();
504 Объявляет — const FString OuterWorld = UWorld::RemovePIEPrefix(FPaths::GetBaseFilename(GetOuterUWorldPartition()->GetPackage()->GetName()));
505 Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, *OuterWorld, GEngine->GetSmallFont(), FColor::Yellow, Pos, &MaxTextWidth)
506 Вызывает DrawLayerNames(TEXT("Loaded Data Layers"), FColor::Cyan, FColor::White, LoadedDataLayers)
507 Вызывает DrawLayerNames(TEXT("Active Data Layers"), FColor::Green, FColor::White, ActiveDataLayers)
509 Объявляет — TSet<FName> UnloadedDataLayers;
510 Вызывает ForEachDataLayerInstance([&LoadedDataLayers, &ActiveDataLayers, &UnloadedDataLayers](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->IsRuntime()) { const FName DataLayerName = DataLayerInstance->GetFName(); if (!LoadedDataLayers.Contains(DataLayerName) && !ActiveDataLayers.Contains(DataLayerName)) { UnloadedDataLayers.Add(DataLayerName); } } return true; })
522 Вызывает DrawLayerNames(TEXT("Unloaded Data Layers"), FColor::Silver, FColor(192, 192, 192), UnloadedDataLayers)
524 Обновляет Offset.X операцией += с MaxTextWidth + 10
527 Если (GDrawDataLayersLoadTime)
529   Перебор — for (FName DataLayerName : UnloadedDataLayers)
531     Если (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerName))
533       Вызывает ActiveDataLayersLoadTime.Remove(DataLayerInstance)
537   Объявляет — TArray<const UDataLayerInstance*> LoadingDataLayers;
538   Вызывает LoadingDataLayers.Reserve(LoadedDataLayers.Num() + ActiveDataLayers.Num())
539   Объявляет — auto TransformAndAppendDataLayers = [this](const TSet<FName>& InDataLayerNames, TArray<const UDataLayerInstance*>& OutDataLayerInstances) { for (FName DataLayerName : InDataLayerNames) { if (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerName)) { OutDataLayerInstances.Add(DataLayerInstance); } } };
549   Вызывает TransformAndAppendDataLayers(LoadedDataLayers, LoadingDataLayers)
550   Вызывает TransformAndAppendDataLayers(ActiveDataLayers, LoadingDataLayers)
552   Перебор — for (const UDataLayerInstance* DataLayerInstance : LoadingDataLayers)
554     Объявляет — double* DataLayerLoadTime = ActiveDataLayersLoadTime.Find(DataLayerInstance);
556     Объявляет — auto IsDataLayerReady = [WorldPartitionSubsystem](const UDataLayerInstance* InDataLayerInstance, EWorldPartitionRuntimeCellState InTargetState) { FWorldPartitionStreamingQuerySource QuerySource; QuerySource.bDataLayersOnly = true; QuerySource.bSpatialQuery = false; QuerySource.DataLayers.Add(InDataLayerInstance->GetFName()); return WorldPartitionSubsystem->IsStreamingCompleted(InTargetState, { QuerySource }, true); };
565     Объявляет — const EWorldPartitionRuntimeCellState TargetState = ActiveDataLayers.Contains(DataLayerInstance->GetFName()) ? EWorldPartitionRuntimeCellState::Activated : EWorldPartitionRuntimeCellState::Loaded;
567     Если (!DataLayerLoadTime)
569       Если (!IsDataLayerReady(DataLayerInstance, TargetState))
571         Записывает в DataLayerLoadTime значение &ActiveDataLayersLoadTime.Add(DataLayerInstance, -FPlatformTime::Seconds())
575     Если (DataLayerLoadTime && (*DataLayerLoadTime < 0))
577       Если (IsDataLayerReady(DataLayerInstance, TargetState))
579         Записывает в *DataLayerLoadTime значение FPlatformTime::Seconds() + *DataLayerLoadTime
584 Иначе
586   Вызывает ActiveDataLayersLoadTime.Empty()
```

<a id="sym-1361732"></a>

## UDataLayerManager::DrawDataLayersStatus::__anonf187c7610902

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 459 · function

```
UDataLayerManager::DrawDataLayersStatus::__anonf187c7610902(const FString& Title, FColor HeaderColor, FColor TextColor, const TSet<FName>& LayerNames)
```

Лямбда AST · строки 459–499

```
458 Захват лямбды — [this, Canvas, &Pos, &MaxTextWidth]
460 Если (LayerNames.Num() > 0)
462   Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, Title, GEngine->GetSmallFont(), HeaderColor, Pos, &MaxTextWidth)
464   Объявляет — TArray<const UDataLayerInstance*> DataLayers;
465   Вызывает DataLayers.Reserve(LayerNames.Num())
466   Перебор — for (const FName& DataLayerName : LayerNames)
468     Если (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerName))
470       Вызывает DataLayers.Add(DataLayerInstance)
474   Вызывает DataLayers.Sort([](const UDataLayerInstance& A, const UDataLayerInstance& B) { return A.GetDataLayerFullName() < B.GetDataLayerFullName(); })
476   Объявляет — UFont* DataLayerFont = GEngine->GetSmallFont();
477   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayers)
479     Объявляет — FString DataLayerString = DataLayerInstance->GetDataLayerShortName();
481     Если (GDrawDataLayersLoadTime)
483       Если (double* DataLayerLoadTime = ActiveDataLayersLoadTime.Find(DataLayerInstance))
485         Если (*DataLayerLoadTime < 0)
487           Обновляет DataLayerString операцией += с FString::Printf(TEXT(" (streaming %s)"), *FPlatformTime::PrettyTime(FPlatformTime::Seconds() + *DataLayerLoadTime))
489         Иначе
491           Обновляет DataLayerString операцией += с FString::Printf(TEXT(" (took %s)"), *FPlatformTime::PrettyTime(*DataLayerLoadTime))
496     Вызывает FWorldPartitionDebugHelper::DrawLegendItem(Canvas, *DataLayerString, DataLayerFont, DataLayerInstance->GetDebugColor(), TextColor, Pos, &MaxTextWidth)
```

<a id="sym-1361733"></a>

## UDataLayerManager::DrawDataLayersStatus::__anonf187c7610902::__anonf187c7610a02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 474 · function

```
UDataLayerManager::DrawDataLayersStatus::__anonf187c7610902::__anonf187c7610a02(const UDataLayerInstance& A, const UDataLayerInstance& B)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — []
474 Возвращает A.GetDataLayerFullName() < B.GetDataLayerFullName()
```

<a id="sym-1361734"></a>

## UDataLayerManager::DrawDataLayersStatus::__anonf187c7610b02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 511 · function

```
UDataLayerManager::DrawDataLayersStatus::__anonf187c7610b02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 511–521

```
510 Захват лямбды — [&LoadedDataLayers, &ActiveDataLayers, &UnloadedDataLayers]
512 Если (DataLayerInstance->IsRuntime())
514   Объявляет — const FName DataLayerName = DataLayerInstance->GetFName();
515   Если (!LoadedDataLayers.Contains(DataLayerName) && !ActiveDataLayers.Contains(DataLayerName))
517     Вызывает UnloadedDataLayers.Add(DataLayerName)
520 Возвращает true
```

<a id="sym-1361735"></a>

## UDataLayerManager::DrawDataLayersStatus::__anonf187c7610c02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 540 · function

```
UDataLayerManager::DrawDataLayersStatus::__anonf187c7610c02(const TSet<FName>& InDataLayerNames, TArray<const UDataLayerInstance*>& OutDataLayerInstances)
```

Лямбда AST · строки 540–548

```
539 Захват лямбды — [this]
541 Перебор — for (FName DataLayerName : InDataLayerNames)
543   Если (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerName))
545     Вызывает OutDataLayerInstances.Add(DataLayerInstance)
```

<a id="sym-1361736"></a>

## UDataLayerManager::DrawDataLayersStatus::__anonf187c7610d02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 557 · function

```
UDataLayerManager::DrawDataLayersStatus::__anonf187c7610d02(const UDataLayerInstance* InDataLayerInstance, EWorldPartitionRuntimeCellState InTargetState)
```

Лямбда AST · строки 557–563

```
556 Захват лямбды — [WorldPartitionSubsystem]
558 Объявляет — FWorldPartitionStreamingQuerySource QuerySource;
559 Записывает в QuerySource.bDataLayersOnly значение true
560 Записывает в QuerySource.bSpatialQuery значение false
561 Вызывает QuerySource.DataLayers.Add(InDataLayerInstance->GetFName())
562 Возвращает WorldPartitionSubsystem->IsStreamingCompleted(InTargetState, { QuerySource }, true)
```

<a id="sym-1361737"></a>

## UDataLayerManager::ConvertArgsToDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 590 · function

```
TArray<UDataLayerInstance * > UDataLayerManager::ConvertArgsToDataLayers(const TArray<FString> & InArgs)
```

AST · строки 590–663

```
592 Объявляет — TSet<UDataLayerInstance*> OutDataLayers;
594 Объявляет — const TCHAR* QuoteChar = TEXT("\"");
595 Объявляет — bool bQuoteStarted = false;
596 Объявляет — TStringBuilder<512> Builder;
597 Объявляет — TArray<FString> Args;
598 Перебор — for (const FString& Arg : InArgs)
600   Если (!bQuoteStarted && Arg.StartsWith(QuoteChar))
602     Вызывает Builder.Append(Arg.Replace(QuoteChar, TEXT("")))
603     Если (Arg.EndsWith(QuoteChar) && Arg.Len() > 1)
605       Вызывает Args.Add(Builder.ToString())
606       Вызывает Builder.Reset()
608     Иначе
610       Записывает в bQuoteStarted значение true
613   Иначе
613     Если (bQuoteStarted)
615       Вызывает Builder.Append(TEXT(" "))
616       Вызывает Builder.Append(Arg.Replace(QuoteChar, TEXT("")))
617       Если (Arg.EndsWith(QuoteChar))
619         Записывает в bQuoteStarted значение false
620         Вызывает Args.Add(Builder.ToString())
621         Вызывает Builder.Reset()
624     Иначе
626       Вызывает Args.Add(Arg)
629 Если (bQuoteStarted)
631   Вызывает Args.Add(Builder.ToString())
634 Перебор — for (const FString& Arg : Args)
636   Объявляет — FName DataLayerName = FName(Arg);
637   Объявляет — bool bShortNameFound = false;
638   Объявляет — FString SanitizedDataLayerName = DataLayerName.ToString().Replace(TEXT(" "), TEXT(""));
639   Вызывает ForEachDataLayerInstance([&OutDataLayers, &SanitizedDataLayerName, &bShortNameFound](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->GetDataLayerShortName().Compare(SanitizedDataLayerName, ESearchCase::IgnoreCase) == 0) { if (bShortNameFound) { UE_LOGF(LogWorldPartition, Error, "Found 2 data layers with the ShortName %ls when converting arguments. Consider using the data layers FullName or renaming one of the two.", *SanitizedDataLayerName); return false; } OutDataLayers.Add(DataLayerInstance); bShortNameFound = true; } else if (DataLayerInstance->GetDataLayerFullName().Find(SanitizedDataLayerName, ESearchCase::IgnoreCase) == 0) { OutDataLayers.Add(DataLayerInstance); return false; } return true; })
662 Возвращает OutDataLayers.Array()
```

<a id="sym-1361738"></a>

## UDataLayerManager::ConvertArgsToDataLayers::__anonf187c7610e02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 640 · function

```
UDataLayerManager::ConvertArgsToDataLayers::__anonf187c7610e02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 640–659

```
639 Захват лямбды — [&OutDataLayers, &SanitizedDataLayerName, &bShortNameFound]
641 Если (DataLayerInstance->GetDataLayerShortName().Compare(SanitizedDataLayerName, ESearchCase::IgnoreCase) == 0)
643   Если (bShortNameFound)
645     Вызывает UE_LOGF(LogWorldPartition, Error, "Found 2 data layers with the ShortName %ls when converting arguments. Consider using the data layers FullName or renaming one of the two.", *SanitizedDataLayerName)
646     Возвращает false
649   Вызывает OutDataLayers.Add(DataLayerInstance)
650   Записывает в bShortNameFound значение true
652 Иначе
652   Если (DataLayerInstance->GetDataLayerFullName().Find(SanitizedDataLayerName, ESearchCase::IgnoreCase) == 0)
654     Вызывает OutDataLayers.Add(DataLayerInstance)
655     Возвращает false
658 Возвращает true
```

<a id="sym-1361739"></a>

## UDataLayerManager::ForEachDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 665 · function

```
void UDataLayerManager::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func)
```

AST · строки 665–678

```
667 Если (AWorldDataLayers* WorldDataLayers = GetWorldDataLayers())
669   Объявляет — bool bShouldContinue = false;
670   Объявляет — auto CallAndSetContinueFunc = [Func, &bShouldContinue](UDataLayerInstance* DataLayerInstance) { bShouldContinue = Func(DataLayerInstance); return bShouldContinue; };
676   Вызывает WorldDataLayers->ForEachDataLayerInstance(CallAndSetContinueFunc)
```

<a id="sym-1361740"></a>

## UDataLayerManager::ForEachDataLayerInstance::__anonf187c7610f02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 671 · function

```
UDataLayerManager::ForEachDataLayerInstance::__anonf187c7610f02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 671–674

```
670 Захват лямбды — [Func, &bShouldContinue]
672 Записывает в bShouldContinue значение Func(DataLayerInstance)
673 Возвращает bShouldContinue
```

<a id="sym-1361741"></a>

## UDataLayerManager::ForEachDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 680 · function

```
void UDataLayerManager::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func) const
```

AST · строки 680–683

```
682 Вызывает const_cast<UDataLayerManager*>(this)->ForEachDataLayerInstance(Func)
```

<a id="sym-1361742"></a>

## UDataLayerManager::GetDataLayerLoadingPolicyClass

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 690 · function

```
TSubclassOf<UDataLayerLoadingPolicy> UDataLayerManager::GetDataLayerLoadingPolicyClass() const
```

AST с фрагментами · строки 690–708

```
693 Объявляет — UClass* DataLayerLoadingPolicyClassValue = DataLayerLoadingPolicyClass.Get();
694 Если (!DataLayerLoadingPolicyClassValue)
696   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fallback on UDataLayerSubsystem::DataLayerLoadingPolicyClass UDataLayerSubsystem* DataLayerSubsystem = UWorld::GetSubsystem<UDataLayerSubsystem>(GetWorld());
699   Записывает в DataLayerLoadingPolicyClassValue значение DataLayerSubsystem ? DataLayerSubsystem->DataLayerLoadingPolicyClass.Get() : nullptr
700   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
702 Если (!DataLayerLoadingPolicyClassValue)
705   Записывает в DataLayerLoadingPolicyClassValue значение UDataLayerLoadingPolicy::StaticClass()
707 Возвращает DataLayerLoadingPolicyClassValue
```

<a id="sym-1361743"></a>

## UDataLayerManager::GetDataLayerInstanceWithAssetClass

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 710 · function

```
TSubclassOf<UDataLayerInstanceWithAsset> UDataLayerManager::GetDataLayerInstanceWithAssetClass()
```

AST · строки 710–719

```
712 Объявляет — UClass* DataLayerLoadingPolicyClassValue = GetDefault<UDataLayerManager>()->DataLayerInstanceWithAssetClass.Get();
713 Если (!DataLayerLoadingPolicyClassValue)
716   Записывает в DataLayerLoadingPolicyClassValue значение UDataLayerInstanceWithAsset::StaticClass()
718 Возвращает DataLayerLoadingPolicyClassValue
```

<a id="sym-1361744"></a>

## UDataLayerManager::UpdateDataLayerEditorPerProjectUserSettings

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 721 · function

```
void UDataLayerManager::UpdateDataLayerEditorPerProjectUserSettings() const
```

AST · строки 721–729

```
723 Объявляет — TArray<const UDataLayerInstance*> DataLayersNotLoadedInEditor;
724 Объявляет — TArray<const UDataLayerInstance*> DataLayersLoadedInEditor;
726 Вызывает GetUserLoadedInEditorStates(DataLayersLoadedInEditor, DataLayersNotLoadedInEditor)
728 Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetWorldDataLayersNonDefaultEditorLoadStates(GetWorld(), DataLayersLoadedInEditor, DataLayersNotLoadedInEditor)
```

<a id="sym-1361745"></a>

## UDataLayerManager::GetUserLoadedInEditorStates

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 731 · function

```
void UDataLayerManager::GetUserLoadedInEditorStates(TArray<const UDataLayerInstance * > & OutDataLayersLoadedInEditor,TArray<const UDataLayerInstance * > & OutDataLayersNotLoadedInEditor) const
```

AST · строки 731–769

```
733 Вызывает OutDataLayersLoadedInEditor.Empty()
734 Вызывает OutDataLayersNotLoadedInEditor.Empty()
736 Объявляет — const TArray<const UDataLayerAsset*>& SettingsDataLayerAssetsNotLoadedInEditor = GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetWorldDataLayerAssetsNotLoadedInEditor(GetWorld());
737 Объявляет — const TArray<const UDataLayerAsset*>& SettingsDataLayerAssetsLoadedInEditor = GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetWorldDataLayerAssetsLoadedInEditor(GetWorld());
739 Вызывает ForEachDataLayerInstance([&OutDataLayersLoadedInEditor, &OutDataLayersNotLoadedInEditor, &SettingsDataLayerAssetsNotLoadedInEditor, &SettingsDataLayerAssetsLoadedInEditor](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->IsLoadedInEditorChangedByUserOperation()) { if (!DataLayerInstance->IsLoadedInEditor() && DataLayerInstance->IsInitiallyLoadedInEditor()) { OutDataLayersNotLoadedInEditor.Add(DataLayerInstance); } else if (DataLayerInstance->IsLoadedInEditor() && !DataLayerInstance->IsInitiallyLoadedInEditor()) { OutDataLayersLoadedInEditor.Add(DataLayerInstance); } DataLayerInstance->ClearLoadedInEditorChangedByUserOperation(); } else { const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset(); if (SettingsDataLayerAssetsNotLoadedInEditor.Contains(DataLayerAsset)) { OutDataLayersNotLoadedInEditor.Add(DataLayerInstance); } else if (SettingsDataLayerAssetsLoadedInEditor.Contains(DataLayerAsset)) { OutDataLayersLoadedInEditor.Add(DataLayerInstance); } } return true; })
```

<a id="sym-1361746"></a>

## UDataLayerManager::GetUserLoadedInEditorStates::__anonf187c7611002

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 740 · function

```
UDataLayerManager::GetUserLoadedInEditorStates::__anonf187c7611002(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 740–768

```
739 Захват лямбды — [&OutDataLayersLoadedInEditor, &OutDataLayersNotLoadedInEditor, &SettingsDataLayerAssetsNotLoadedInEditor, &SettingsDataLayerAssetsLoadedInEditor]
741 Если (DataLayerInstance->IsLoadedInEditorChangedByUserOperation())
743   Если (!DataLayerInstance->IsLoadedInEditor() && DataLayerInstance->IsInitiallyLoadedInEditor())
745     Вызывает OutDataLayersNotLoadedInEditor.Add(DataLayerInstance)
747   Иначе
747     Если (DataLayerInstance->IsLoadedInEditor() && !DataLayerInstance->IsInitiallyLoadedInEditor())
749       Вызывает OutDataLayersLoadedInEditor.Add(DataLayerInstance)
752   Вызывает DataLayerInstance->ClearLoadedInEditorChangedByUserOperation()
754 Иначе
756   Объявляет — const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset();
757   Если (SettingsDataLayerAssetsNotLoadedInEditor.Contains(DataLayerAsset))
759     Вызывает OutDataLayersNotLoadedInEditor.Add(DataLayerInstance)
761   Иначе
761     Если (SettingsDataLayerAssetsLoadedInEditor.Contains(DataLayerAsset))
763       Вызывает OutDataLayersLoadedInEditor.Add(DataLayerInstance)
767 Возвращает true
```

<a id="sym-1361747"></a>

## UDataLayerManager::GetActorEditorContextWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 771 · function

```
TArray<AWorldDataLayers * > UDataLayerManager::GetActorEditorContextWorldDataLayers() const
```

AST · строки 771–787

```
773 Объявляет — TArray<AWorldDataLayers*> WorldDataLayersArray;
774 Если (AWorldDataLayers* WorldDataLayers = GetWorldDataLayers())
776   Вызывает WorldDataLayersArray.Add(WorldDataLayers)
778 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
779 Если (const ULevel* CurrentLevel = (OuterWorld->GetCurrentLevel() && (OuterWorld->GetCurrentLevel() != OuterWorld->PersistentLevel)) ? OuterWorld->GetCurrentLevel() : nullptr)
781   Если (AWorldDataLayers* CurrentLevelWorldDataLayers = CurrentLevel->GetWorldDataLayers())
783     Вызывает WorldDataLayersArray.Add(CurrentLevelWorldDataLayers)
786 Возвращает WorldDataLayersArray
```

<a id="sym-1361748"></a>

## UDataLayerManager::PushActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 789 · function

```
void UDataLayerManager::PushActorEditorContext(bool bDuplicateContext) const
```

AST · строки 789–796

```
791 Операция — ++DataLayerActorEditorContextID
792 Перебор — for (AWorldDataLayers* WorldDataLayers : GetActorEditorContextWorldDataLayers())
794   Вызывает WorldDataLayers->PushActorEditorContext(DataLayerActorEditorContextID, bDuplicateContext)
```

<a id="sym-1361749"></a>

## UDataLayerManager::PopActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 798 · function

```
void UDataLayerManager::PopActorEditorContext() const
```

AST · строки 798–806

```
800 Вызывает check(DataLayerActorEditorContextID > 0)
801 Перебор — for (AWorldDataLayers* WorldDataLayers : GetActorEditorContextWorldDataLayers())
803   Вызывает WorldDataLayers->PopActorEditorContext(DataLayerActorEditorContextID)
805 Операция — --DataLayerActorEditorContextID
```

<a id="sym-1361750"></a>

## UDataLayerManager::GetActorEditorContextDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 808 · function

```
TArray<UDataLayerInstance * > UDataLayerManager::GetActorEditorContextDataLayers() const
```

AST · строки 808–816

```
810 Объявляет — TArray<UDataLayerInstance*> ActorEditorContextDataLayers;
811 Перебор — for (AWorldDataLayers* WorldDataLayers : GetActorEditorContextWorldDataLayers())
813   Вызывает ActorEditorContextDataLayers.Append(WorldDataLayers->GetActorEditorContextDataLayers())
815 Возвращает ActorEditorContextDataLayers
```

<a id="sym-1361751"></a>

## UDataLayerManager::GetDataLayerEditorContextHash

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 818 · function

```
uint32 UDataLayerManager::GetDataLayerEditorContextHash() const
```

AST · строки 818–826

```
820 Объявляет — TArray<FName> DataLayerInstanceNames;
821 Перебор — for (UDataLayerInstance* DataLayerInstance : GetActorEditorContextDataLayers())
823   Вызывает DataLayerInstanceNames.Add(DataLayerInstance->GetFName())
825 Возвращает FDataLayerEditorContext(GetWorld(), DataLayerInstanceNames).GetHash()
```

<a id="sym-1361752"></a>

## UDataLayerManager::CanResolveDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 828 · function

```
bool UDataLayerManager::CanResolveDataLayers() const
```

AST · строки 828–831

```
830 Возвращает (GetWorldDataLayers() != nullptr) && bCanResolveDataLayers
```

<a id="sym-1361753"></a>

## UDataLayerManager::OnActorDescContainerInstanceInitialized

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 833 · function

```
void UDataLayerManager::OnActorDescContainerInstanceInitialized(UActorDescContainerInstance * InActorDescContainerInstance)
```

Передаёт управление ResolveActorDescContainerInstanceDataLayers с аргументами InActorDescContainerInstance. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает ResolveActorDescContainerInstanceDataLayers(InActorDescContainerInstance)
```

<a id="sym-1361754"></a>

## UDataLayerManager::ResolveActorDescContainersDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 838 · function

```
void UDataLayerManager::ResolveActorDescContainersDataLayers() const
```

AST · строки 838–848

```
840 Вызывает check(CanResolveDataLayers())
841 Цикл — for (TObjectIterator<UActorDescContainerInstance> ContainerIt; ContainerIt; ++ContainerIt)
843   Если (UActorDescContainerInstance* ContainerInstance = *ContainerIt; ContainerInstance)
845     Вызывает ResolveActorDescContainerInstanceDataLayers(ContainerInstance)
```

<a id="sym-1361755"></a>

## UDataLayerManager::LoadWorldDataLayersActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 850 · function

```
FWorldPartitionReference UDataLayerManager::LoadWorldDataLayersActor(UActorDescContainerInstance * InActorDescContainerInstance)
```

AST · строки 850–862

```
852 Объявляет — FWorldPartitionReference WDLReference;
853 Цикл — for (UActorDescContainerInstance::TIterator<> Iterator(InActorDescContainerInstance); Iterator; ++Iterator)
855   Если (Iterator->GetActorNativeClass()->IsChildOf<AWorldDataLayers>())
857     Записывает в WDLReference значение FWorldPartitionReference(InActorDescContainerInstance, Iterator->GetGuid())
858     Выходит из ближайшего цикла или switch — break;
861 Возвращает WDLReference
```

<a id="sym-1361756"></a>

## UDataLayerManager::ResolveActorDescContainerInstanceDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 864 · function

```
void UDataLayerManager::ResolveActorDescContainerInstanceDataLayers(UActorDescContainerInstance * InActorDescContainerInstance) const
```

Передаёт управление ResolveActorDescContainerInstanceDataLayersInternal с аргументами InActorDescContainerInstance, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает ResolveActorDescContainerInstanceDataLayersInternal(InActorDescContainerInstance, nullptr)
```

<a id="sym-1361757"></a>

## UDataLayerManager::ResolveActorDescInstanceDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 869 · function

```
void UDataLayerManager::ResolveActorDescInstanceDataLayers(FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 869–872

```
871 Вызывает ResolveActorDescContainerInstanceDataLayersInternal(InActorDescInstance->GetContainerInstance(), InActorDescInstance)
```

<a id="sym-1361758"></a>

## UDataLayerManager::ResolveActorDescContainerInstanceDataLayersInternal

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 874 · function

```
void UDataLayerManager::ResolveActorDescContainerInstanceDataLayersInternal(UActorDescContainerInstance * InActorDescContainerInstance,FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 874–910

```
876 Вызывает check(InActorDescContainerInstance)
877 Вызывает check(!InActorDescInstance || (InActorDescInstance->GetContainerInstance() == InActorDescContainerInstance))
879 Объявляет — const UWorldPartition* ContainerOuterWorldPartition = InActorDescContainerInstance->GetTopWorldPartition();
881 Если (!ContainerOuterWorldPartition)
883   Завершает вызов без значения
886 Объявляет — const ULevelStreaming* ContainerLevelStreaming = FLevelUtils::FindStreamingLevel(ContainerOuterWorldPartition->GetTypedOuter<UWorld>()->PersistentLevel);
887 Объявляет — const UWorld* ContainerLevelStreamingWorld = ContainerLevelStreaming ? ContainerLevelStreaming->GetWorld() : nullptr;
888 Объявляет — const UWorldPartition* ContainerOwningWorldPartition = ContainerLevelStreamingWorld && !ContainerLevelStreamingWorld->IsGameWorld() ? ContainerLevelStreamingWorld->GetWorldPartition() : ContainerOuterWorldPartition;
889 Объявляет — const UWorldPartition* DataLayerManagerOwningWorldPartition = GetOuterUWorldPartition();
892 Если (DataLayerManagerOwningWorldPartition != ContainerOwningWorldPartition)
894   Завершает вызов без значения
898 Вызывает check(CanResolveDataLayers())
899 Если (InActorDescInstance)
901   Вызывает InActorDescInstance->SetDataLayerInstanceNames(FDataLayerUtils::ResolveDataLayerInstanceNames(this, InActorDescInstance->GetActorDesc()))
903 Иначе
905   Цикл — for (UActorDescContainerInstance::TIterator<> Iterator(InActorDescContainerInstance); Iterator; ++Iterator)
907     Вызывает Iterator->SetDataLayerInstanceNames(FDataLayerUtils::ResolveDataLayerInstanceNames(this, Iterator->GetActorDesc()))
```

<a id="sym-1361759"></a>

## UDataLayerManager::ResolveIsLoadedInEditor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 912 · function

```
bool UDataLayerManager::ResolveIsLoadedInEditor(const TArray<FName> & InDataLayerInstanceNames) const
```

AST · строки 912–937

```
914 Объявляет — TArray<const UDataLayerInstance*> AllDataLayerInstances = GetDataLayerInstances(InDataLayerInstanceNames);
915 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances;
916 Объявляет — TArray<const UExternalDataLayerInstance*> ExternalDataLayerInstances;
917 Перебор — for (const UDataLayerInstance* DataLayerInstance : AllDataLayerInstances)
919   Если (const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance))
921     Вызывает ExternalDataLayerInstances.Add(ExternalDataLayerInstance)
923   Иначе
925     Вызывает DataLayerInstances.Add(DataLayerInstance)
930 Объявляет — const bool bAnyExternalDataLayerInstanceLoaded = ExternalDataLayerInstances.Num() ? Algo::AnyOf(ExternalDataLayerInstances, [](const UExternalDataLayerInstance* ExternalDataLayerInstance) { return ExternalDataLayerInstance->IsEffectiveLoadedInEditor(); }) : true;
931 Если (bAnyExternalDataLayerInstanceLoaded)
933   Объявляет — const bool bAnyDataLayerInstanceLoaded = DataLayerInstances.Num() ? DataLayerLoadingPolicy->ResolveIsLoadedInEditor(DataLayerInstances) : true;
934   Возвращает bAnyDataLayerInstanceLoaded
936 Возвращает false
```

<a id="sym-1361760"></a>

## UDataLayerManager::ResolveIsLoadedInEditor::__anonf187c7611102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 930 · function

```
UDataLayerManager::ResolveIsLoadedInEditor::__anonf187c7611102(const UExternalDataLayerInstance* ExternalDataLayerInstance)
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — []
930 Возвращает ExternalDataLayerInstance->IsEffectiveLoadedInEditor()
```

<a id="sym-1361761"></a>

## UDataLayerManager::GetRuntimeDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 939 · function

```
TArray<const UDataLayerInstance * > UDataLayerManager::GetRuntimeDataLayerInstances(const TArray<FName> & InDataLayerInstanceNames) const
```

AST · строки 939–955

```
941 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances;
943 Перебор — for (const FName& DataLayerInstanceName : InDataLayerInstanceNames)
945   Если (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstanceFromName(DataLayerInstanceName))
947     Если (ensure(DataLayerInstance->IsRuntime()))
949       Вызывает DataLayerInstances.Add(DataLayerInstance)
954 Возвращает DataLayerInstances
```

<a id="sym-1361762"></a>

## FDataLayersEditorBroadcast::Get

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 957 · function

```
FDataLayersEditorBroadcast & FDataLayersEditorBroadcast::Get()
```

Границы Ctags · строки 957–961

```
959 Объявляет — static FDataLayersEditorBroadcast DataLayersEditorBroadcast;
960 Возвращает DataLayersEditorBroadcast
```

<a id="sym-1361763"></a>

## FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerManager.cpp, строка 963 · function

```
void FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged(bool bIsFromUserChange)
```

AST · строки 963–967

```
965 Вызывает Get().DataLayerEditorLoadingStateChanged.Broadcast(bIsFromUserChange)
966 Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(bIsFromUserChange)
```

<a id="sym-1361764"></a>

## UDataLayerSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 30 · function

```
bool UDataLayerSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 30–33

```
32 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::Inactive || WorldType == EWorldType::EditorPreview
```

<a id="sym-1361765"></a>

## UDataLayerSubsystem::GetRuntimeDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 37 · function

```
TArray<const UDataLayerInstance * > UDataLayerSubsystem::GetRuntimeDataLayerInstances(UWorld * InWorld,const TArray<FName> & InDataLayerInstanceNames)
```

AST · строки 37–42

```
39 Объявляет — static TArray<const UDataLayerInstance*> Empty;
40 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InWorld);
41 Возвращает DataLayerManager ? DataLayerManager->GetRuntimeDataLayerInstances(InDataLayerInstanceNames) : Empty
```

<a id="sym-1361766"></a>

## UDataLayerSubsystem::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 46 · function

```
const TSet<FName> & UDataLayerSubsystem::GetEffectiveActiveDataLayerNames() const
```

Границы Ctags · строки 46–51

```
48 Объявляет — static TSet<FName> Empty;
49 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
50 Возвращает DataLayerManager ? DataLayerManager->GetEffectiveActiveDataLayerNames() : Empty
```

<a id="sym-1361767"></a>

## UDataLayerSubsystem::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 53 · function

```
const TSet<FName> & UDataLayerSubsystem::GetEffectiveLoadedDataLayerNames() const
```

Границы Ctags · строки 53–58

```
55 Объявляет — static TSet<FName> Empty;
56 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
57 Возвращает DataLayerManager ? DataLayerManager->GetEffectiveLoadedDataLayerNames() : Empty
```

<a id="sym-1361768"></a>

## UDataLayerSubsystem::SetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 60 · function

```
void UDataLayerSubsystem::SetDataLayerInstanceRuntimeState(const UDataLayerAsset * InDataLayerAsset,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 60–66

```
62 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
64   Вызывает DataLayerManager->SetDataLayerInstanceRuntimeState(DataLayerManager->GetDataLayerInstance(InDataLayerAsset), InState, bInIsRecursive)
```

<a id="sym-1361769"></a>

## UDataLayerSubsystem::GetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 68 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerInstanceRuntimeState(const UDataLayerAsset * InDataLayerAsset) const
```

AST · строки 68–72

```
70 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
71 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceRuntimeState(DataLayerManager->GetDataLayerInstance(InDataLayerAsset)) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361770"></a>

## UDataLayerSubsystem::GetDataLayerInstanceEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 74 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerInstanceEffectiveRuntimeState(const UDataLayerAsset * InDataLayerAsset) const
```

AST · строки 74–78

```
76 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
77 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceEffectiveRuntimeState(DataLayerManager->GetDataLayerInstance(InDataLayerAsset)) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361771"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 80 · function

```
void UDataLayerSubsystem::SetDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 80–86

```
82 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
84   Вызывает DataLayerManager->SetDataLayerInstanceRuntimeState(InDataLayerInstance, InState, bInIsRecursive)
```

<a id="sym-1361772"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 88 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 88–92

```
90 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
91 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceRuntimeState(InDataLayerInstance) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361773"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeStateByName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 94 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeStateByName(const FName & InDataLayerName) const
```

AST · строки 94–98

```
96 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
97 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceRuntimeState(DataLayerManager->GetDataLayerInstanceFromName(InDataLayerName)) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361774"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 100 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 100–104

```
102 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
103 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceEffectiveRuntimeState(InDataLayerInstance) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361775"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 106 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByName(const FName & InDataLayerName) const
```

AST · строки 106–110

```
108 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
109 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceEffectiveRuntimeState(DataLayerManager->GetDataLayerInstanceFromName(InDataLayerName)) : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361776"></a>

## UDataLayerSubsystem::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 112 · function

```
bool UDataLayerSubsystem::IsAnyDataLayerInEffectiveRuntimeState(const TArray<FName> & InDataLayerNames,EDataLayerRuntimeState InState) const
```

AST · строки 112–116

```
114 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
115 Возвращает DataLayerManager ? DataLayerManager->IsAnyDataLayerInEffectiveRuntimeState(InDataLayerNames, InState) : false
```

<a id="sym-1361777"></a>

## UDataLayerSubsystem::DrawDataLayersStatus

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 118 · function

```
void UDataLayerSubsystem::DrawDataLayersStatus(UCanvas * Canvas,FVector2D & Offset) const
```

AST · строки 118–124

```
120 Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
122   Вызывает DataLayerManager->DrawDataLayersStatus(Canvas, Offset)
```

<a id="sym-1361778"></a>

## UDataLayerSubsystem::DumpDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 126 · function

```
void UDataLayerSubsystem::DumpDataLayers(FOutputDevice & OutputDevice) const
```

AST · строки 126–132

```
128 Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
130   Вызывает DataLayerManager->DumpDataLayers(OutputDevice)
```

<a id="sym-1361779"></a>

## UDataLayerSubsystem::GetDataLayerInstanceFromAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 134 · function

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstanceFromAsset(const UDataLayerAsset * InDataLayerAsset) const
```

AST · строки 134–138

```
136 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
137 Возвращает DataLayerManager ? const_cast<UDataLayerInstance*>(DataLayerManager->GetDataLayerInstance(InDataLayerAsset)) : nullptr
```

<a id="sym-1361780"></a>

## UDataLayerSubsystem::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 140 · function

```
const UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

AST · строки 140–144

```
142 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
143 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceFromAssetName(InDataLayerAssetPathName) : nullptr
```

<a id="sym-1361781"></a>

## UDataLayerSubsystem::GetDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 148 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLayerInstance * UDataLayerSubsystem::GetDataLayer(const FActorDataLayer & InDataLayer) const
```

Возвращает результат GetDataLayerFromName с аргументами InDataLayer.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает GetDataLayerFromName(InDataLayer.Name)
```

<a id="sym-1361782"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeStateByLabel

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 153 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeStateByLabel(const FName & InDataLayerLabel) const
```

AST · строки 153–156

```
155 Возвращает GetDataLayerRuntimeState(GetDataLayerFromLabel(InDataLayerLabel))
```

<a id="sym-1361783"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByLabel

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 158 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByLabel(const FName & InDataLayerLabel) const
```

AST · строки 158–161

```
160 Возвращает GetDataLayerEffectiveRuntimeState(GetDataLayerFromLabel(InDataLayerLabel))
```

<a id="sym-1361784"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 163 · function

```
void UDataLayerSubsystem::SetDataLayerRuntimeState(const FActorDataLayer & InDataLayer,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 163–176

```
165 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
167   Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstanceFromName(InDataLayer.Name))
169     Вызывает SetDataLayerRuntimeState(DataLayerInstance, InState, bInIsRecursive)
171   Иначе
173     Вызывает UE_LOGF(LogWorldPartition, Warning, "UDataLayerSubsystem::SetDataLayerRuntimeState unknown Data Layer: '%ls'", *InDataLayer.Name.ToString())
```

<a id="sym-1361785"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeStateByLabel

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 178 · function

```
void UDataLayerSubsystem::SetDataLayerRuntimeStateByLabel(const FName & InDataLayerLabel,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 178–188

```
180 Если (UDataLayerInstance* DataLayerInstance = GetDataLayerFromLabel(InDataLayerLabel))
182   Вызывает SetDataLayerRuntimeState(DataLayerInstance, InState, bInIsRecursive)
184 Иначе
186   Вызывает UE_LOGF(LogWorldPartition, Warning, "UDataLayerSubsystem::SetDataLayerRuntimeStateByLabel unknown Data Layer: '%ls'", *InDataLayerLabel.ToString())
```

<a id="sym-1361786"></a>

## UDataLayerSubsystem::GetDataLayerFromName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 190 · function

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerFromName(FName InDataLayerName) const
```

Возвращает результат GetDataLayerInstance с аргументами InDataLayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GetDataLayerInstance(InDataLayerName)
```

<a id="sym-1361787"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 195 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeState(const FActorDataLayer & InDataLayer) const
```

Возвращает результат GetDataLayerRuntimeStateByName с аргументами InDataLayer.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает GetDataLayerRuntimeStateByName(InDataLayer.Name)
```

<a id="sym-1361788"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerSubsystem.cpp, строка 200 · function

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState(const FActorDataLayer & InDataLayer) const
```

Возвращает результат GetDataLayerEffectiveRuntimeStateByName с аргументами InDataLayer.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает GetDataLayerEffectiveRuntimeStateByName(InDataLayer.Name)
```

<a id="sym-1361789"></a>

## FDataLayerUtils::ForEachDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 17 · function

```
bool FDataLayerUtils::ForEachDataLayerInstance(const UDataLayerManager * InDataLayerManager,const FWorldPartitionActorDesc * InActorDesc,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,TFunctionRef<void (const UDataLayerInstance *,const FDataLayerInstanceDesc *,bool)> Callback)
```

AST · строки 17–62

```
22 Объявляет — const FName ActorDescExternalDataLayer = InActorDesc->GetExternalDataLayer();
23 Объявляет — const TArray<FName>& ActorDescNonExternalDataLayers = InActorDesc->GetNonExternalDataLayers();
24 Если (ActorDescNonExternalDataLayers.IsEmpty() && ActorDescExternalDataLayer.IsNone())
26   Возвращает true
29 Если (InDataLayerManager && InDataLayerManager->CanResolveDataLayers())
31   Если (const UDataLayerInstance* ExternalDataLayerInstance = InDataLayerManager->GetDataLayerInstanceFromAssetName(ActorDescExternalDataLayer))
33     Вызывает Callback(ExternalDataLayerInstance, nullptr, true)
35   Перебор — for (const FName& DataLayerAssetPath : ActorDescNonExternalDataLayers)
37     Если (const UDataLayerInstance* DataLayerInstance = InDataLayerManager->GetDataLayerInstanceFromAssetName(DataLayerAssetPath))
39       Вызывает Callback(DataLayerInstance, nullptr, false)
42   Возвращает true
45 Иначе
45   Если (!InWorldDataLayersActorDescs.IsEmpty() && AreWorldDataLayersActorDescsSane(InWorldDataLayersActorDescs))
47     Если (const FDataLayerInstanceDesc* ExternalDataLayerInstanceDesc = GetDataLayerInstanceDescFromAssetPath(InWorldDataLayersActorDescs, ActorDescExternalDataLayer))
49       Вызывает Callback(nullptr, ExternalDataLayerInstanceDesc, true)
51     Перебор — for (const FName& DataLayerAssetPath : ActorDescNonExternalDataLayers)
53       Если (const FDataLayerInstanceDesc* DataLayerInstanceDesc = GetDataLayerInstanceDescFromAssetPath(InWorldDataLayersActorDescs, DataLayerAssetPath))
55         Вызывает Callback(nullptr, DataLayerInstanceDesc, false)
58     Возвращает true
61 Возвращает false
```

<a id="sym-1361790"></a>

## FDataLayerUtils::ResolveDataLayerInstanceNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 64 · function

```
FDataLayerInstanceNames FDataLayerUtils::ResolveDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const FWorldPartitionActorDesc * InActorDesc,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs)
```

AST · строки 64–106

```
66 Объявляет — const FName ActorDescExternalDataLayer = InActorDesc->GetExternalDataLayer();
67 Объявляет — const TArray<FName>& ActorDescNonExternalDataLayers = InActorDesc->GetNonExternalDataLayers();
68 Если (ActorDescNonExternalDataLayers.IsEmpty() && ActorDescExternalDataLayer.IsNone())
70   Возвращает FDataLayerInstanceNames()
73 Объявляет — TArray<FName> ResolvedDLINames;
75 Объявляет — bool bIsFirstDataLayerExternal = false;
76 Объявляет — const bool bSuccess = ForEachDataLayerInstance(InDataLayerManager, InActorDesc, InWorldDataLayersActorDescs, [&ResolvedDLINames, &bIsFirstDataLayerExternal, &ActorDescNonExternalDataLayers]( const UDataLayerInstance* Instance, const FDataLayerInstanceDesc* InstanceDesc, const bool bExternal) { if (ResolvedDLINames.Num() == 0) { bIsFirstDataLayerExternal = bExternal; ResolvedDLINames.Reserve(ActorDescNonExternalDataLayers.Num() + 1); } else { check(!bExternal); } if (Instance) { ResolvedDLINames.Add(Instance->GetFName()); } else { check(InstanceDesc); ResolvedDLINames.Add(InstanceDesc->GetName()); } });
101 Если (bSuccess)
103   Возвращает FDataLayerInstanceNames(ResolvedDLINames, bIsFirstDataLayerExternal)
105 Возвращает FDataLayerInstanceNames(ActorDescNonExternalDataLayers, ActorDescExternalDataLayer)
```

<a id="sym-1361791"></a>

## FDataLayerUtils::ResolveDataLayerInstanceNames::__anon9dd44e170102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 79 · function

```
FDataLayerUtils::ResolveDataLayerInstanceNames::__anon9dd44e170102( const UDataLayerInstance* Instance, const FDataLayerInstanceDesc* InstanceDesc, const bool bExternal)
```

Лямбда AST · строки 79–99

```
77 Захват лямбды — [&ResolvedDLINames, &bIsFirstDataLayerExternal, &ActorDescNonExternalDataLayers]
80 Если (ResolvedDLINames.Num() == 0)
82   Записывает в bIsFirstDataLayerExternal значение bExternal
83   Вызывает ResolvedDLINames.Reserve(ActorDescNonExternalDataLayers.Num() + 1)
85 Иначе
87   Вызывает check(!bExternal)
90 Если (Instance)
92   Вызывает ResolvedDLINames.Add(Instance->GetFName())
94 Иначе
96   Вызывает check(InstanceDesc)
97   Вызывает ResolvedDLINames.Add(InstanceDesc->GetName())
```

<a id="sym-1361792"></a>

## FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 109 · function

```
bool FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const IWorldPartitionActorDescInstanceView & InActorDescView,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,FDataLayerInstanceNames & OutRuntimeDataLayerInstanceNames)
```

AST · строки 109–165

```
111 Объявляет — const FDataLayerInstanceNames& ActorDescViewDataLayerInstanceNames = InActorDescView.GetDataLayerInstanceNames();
112 Объявляет — const FName EDLInstanceName = ActorDescViewDataLayerInstanceNames.GetExternalDataLayer();
113 Объявляет — const TArrayView<const FName> NonEDLInstanceNames = ActorDescViewDataLayerInstanceNames.GetNonExternalDataLayers();
115 Если (InDataLayerManager && InDataLayerManager->CanResolveDataLayers())
117   Объявляет — TArray<FName> ResolvedRuntimeDLINames;
118   Вызывает ResolvedRuntimeDLINames.Reserve(NonEDLInstanceNames.Num() + 1)
119   Объявляет — const UDataLayerInstance* ExternalDataLayerInstance = InDataLayerManager->GetDataLayerInstanceFromName(EDLInstanceName);
120   Объявляет — const bool bIsFirstDataLayerExternal = (ExternalDataLayerInstance && ExternalDataLayerInstance->IsRuntime());
121   Если (bIsFirstDataLayerExternal)
123     Вызывает ResolvedRuntimeDLINames.Add(EDLInstanceName)
125   Перебор — for (FName DataLayerInstanceName : NonEDLInstanceNames)
127     Объявляет — const UDataLayerInstance* DataLayerInstance = InDataLayerManager->GetDataLayerInstanceFromName(DataLayerInstanceName);
128     Если (DataLayerInstance && DataLayerInstance->IsRuntime())
130       Вызывает ResolvedRuntimeDLINames.Add(DataLayerInstanceName)
133   Записывает в OutRuntimeDataLayerInstanceNames значение FDataLayerInstanceNames(ResolvedRuntimeDLINames, bIsFirstDataLayerExternal)
134   Возвращает true
138 Объявляет — const TArray<const FWorldDataLayersActorDesc*>& WorldDataLayersActorDescs = InWorldDataLayersActorDescs;
139 Если (WorldDataLayersActorDescs.Num())
141   Вызывает check(AreWorldDataLayersActorDescsSane(WorldDataLayersActorDescs))
143   Объявляет — TArray<FName> ResolvedRuntimeDLINames;
144   Вызывает ResolvedRuntimeDLINames.Reserve(NonEDLInstanceNames.Num() + 1)
145   Объявляет — const FDataLayerInstanceDesc* ExternalDataLayerInstanceDesc = GetDataLayerInstanceDescFromInstanceName(WorldDataLayersActorDescs, EDLInstanceName);
146   Объявляет — const bool bIsFirstDataLayerExternal = (ExternalDataLayerInstanceDesc && (ExternalDataLayerInstanceDesc->GetDataLayerType() == EDataLayerType::Runtime));
147   Если (bIsFirstDataLayerExternal)
149     Вызывает ResolvedRuntimeDLINames.Add(EDLInstanceName)
152   Перебор — for (FName DataLayerInstanceName : NonEDLInstanceNames)
154     Объявляет — const FDataLayerInstanceDesc* DataLayerInstanceDesc = GetDataLayerInstanceDescFromInstanceName(WorldDataLayersActorDescs, DataLayerInstanceName);
155     Если (DataLayerInstanceDesc && (DataLayerInstanceDesc->GetDataLayerType() == EDataLayerType::Runtime))
157       Вызывает ResolvedRuntimeDLINames.Add(DataLayerInstanceName)
160   Записывает в OutRuntimeDataLayerInstanceNames значение FDataLayerInstanceNames(ResolvedRuntimeDLINames, bIsFirstDataLayerExternal)
161   Возвращает true
164 Возвращает false
```

<a id="sym-1361793"></a>

## FDataLayerUtils::GetDataLayerInstanceDescFromInstanceName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 167 · function

```
const FDataLayerInstanceDesc * FDataLayerUtils::GetDataLayerInstanceDescFromInstanceName(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,const FName & InDataLayerInstanceName)
```

AST · строки 167–178

```
169 Перебор — for (const FWorldDataLayersActorDesc* WorldDataLayerActorDesc : InWorldDataLayersActorDescs)
171   Если (const FDataLayerInstanceDesc* DataLayerInstanceDesc = WorldDataLayerActorDesc->GetDataLayerInstanceFromInstanceName(InDataLayerInstanceName))
173     Возвращает DataLayerInstanceDesc
177 Возвращает nullptr
```

<a id="sym-1361794"></a>

## FDataLayerUtils::GetDataLayerInstanceDescFromAssetPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 180 · function

```
const FDataLayerInstanceDesc * FDataLayerUtils::GetDataLayerInstanceDescFromAssetPath(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,const FName & InDataLayerAssetPath)
```

AST · строки 180–191

```
182 Перебор — for (const FWorldDataLayersActorDesc* WorldDataLayerActorDesc : InWorldDataLayersActorDescs)
184   Если (const FDataLayerInstanceDesc* DataLayerInstanceDesc = WorldDataLayerActorDesc->GetDataLayerInstanceFromAssetPath(InDataLayerAssetPath))
186     Возвращает DataLayerInstanceDesc
190 Возвращает nullptr
```

<a id="sym-1361795"></a>

## FDataLayerUtils::AreWorldDataLayersActorDescsSane

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 193 · function

```
bool FDataLayerUtils::AreWorldDataLayersActorDescsSane(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs)
```

AST · строки 193–197

```
196 Возвращает Algo::AllOf(InWorldDataLayersActorDescs, [](const FWorldDataLayersActorDesc* WorldDataLayerActorDescs) { return WorldDataLayerActorDescs->IsValid(); })
```

<a id="sym-1361796"></a>

## FDataLayerUtils::AreWorldDataLayersActorDescsSane::__anon9dd44e170202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 196 · function

```
FDataLayerUtils::AreWorldDataLayersActorDescsSane::__anon9dd44e170202(const FWorldDataLayersActorDesc* WorldDataLayerActorDescs)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает WorldDataLayerActorDescs->IsValid()
```

<a id="sym-1361797"></a>

## FDataLayerUtils::SetDataLayerShortName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 199 · function

```
bool FDataLayerUtils::SetDataLayerShortName(UDataLayerInstance * InDataLayerInstance,const FString & InNewShortName)
```

AST · строки 199–211

```
201 Вызывает check(InDataLayerInstance->CanEditDataLayerShortName())
202 Объявляет — FString UniqueShortName = FDataLayerUtils::GenerateUniqueDataLayerShortName(UDataLayerManager::GetDataLayerManager(InDataLayerInstance), InNewShortName);
203 Если (InDataLayerInstance->GetDataLayerShortName() != UniqueShortName)
205   Вызывает InDataLayerInstance->Modify()
206   Вызывает InDataLayerInstance->PerformSetDataLayerShortName(UniqueShortName)
207   Возвращает true
210 Возвращает false
```

<a id="sym-1361798"></a>

## FDataLayerUtils::FindDataLayerByShortName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 213 · function

```
bool FDataLayerUtils::FindDataLayerByShortName(const UDataLayerManager * InDataLayerManager,const FString & InShortName,TSet<UDataLayerInstance * > & OutDataLayersWithShortName)
```

AST · строки 213–225

```
215 Вызывает OutDataLayersWithShortName.Empty()
216 Вызывает InDataLayerManager->ForEachDataLayerInstance([&](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->GetDataLayerShortName() == InShortName) { OutDataLayersWithShortName.Add(DataLayerInstance); } return true; })
224 Возвращает OutDataLayersWithShortName.Num() > 0
```

<a id="sym-1361799"></a>

## FDataLayerUtils::FindDataLayerByShortName::__anon9dd44e170302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 217 · function

```
FDataLayerUtils::FindDataLayerByShortName::__anon9dd44e170302(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [&]
218 Если (DataLayerInstance->GetDataLayerShortName() == InShortName)
220   Вызывает OutDataLayersWithShortName.Add(DataLayerInstance)
222 Возвращает true
```

<a id="sym-1361800"></a>

## FDataLayerUtils::GenerateUniqueDataLayerShortName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 227 · function

```
FString FDataLayerUtils::GenerateUniqueDataLayerShortName(const UDataLayerManager * InDataLayerManager,const FString & InNewShortName)
```

AST · строки 227–240

```
229 Объявляет — int32 DataLayerIndex = 0;
230 Объявляет — const FString DataLayerShortNameSanitized = FDataLayerUtils::GetSanitizedDataLayerShortName(InNewShortName);
231 Объявляет — FString UniqueNewDataLayerShortName = DataLayerShortNameSanitized;
233 Объявляет — TSet<UDataLayerInstance*> OutDataLayersWithShortName;
234 Цикл с условием — while (FindDataLayerByShortName(InDataLayerManager, UniqueNewDataLayerShortName, OutDataLayersWithShortName))
236   Записывает в UniqueNewDataLayerShortName значение FString::Printf(TEXT("%s%d"), *DataLayerShortNameSanitized, ++DataLayerIndex)
239 Возвращает UniqueNewDataLayerShortName
```

<a id="sym-1361801"></a>

## FDataLayerUtils::AreDataLayerTypesCompatible

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 242 · function

```
bool FDataLayerUtils::AreDataLayerTypesCompatible(EDataLayerType ParentDataLayerType,EDataLayerType ChildDataLayerType,bool bIsParentExternalDataLayer,FText * OutReason)
```

AST · строки 242–255

```
244 Если ((ChildDataLayerType == EDataLayerType::Unknown) || (ParentDataLayerType == EDataLayerType::Unknown) || (!bIsParentExternalDataLayer && ParentDataLayerType != EDataLayerType::Editor && ChildDataLayerType != EDataLayerType::Runtime))
248   Если (OutReason)
250     Записывает в *OutReason значение FText::Format(LOCTEXT("IncompatibleChildType", "{0} Data Layer cannot have {1} child Data Layers"), UEnum::GetDisplayValueAsText(ParentDataLayerType), UEnum::GetDisplayValueAsText(ChildDataLayerType))
252   Возвращает false
254 Возвращает true
```

<a id="sym-1361802"></a>

## FDataLayerUtils::IsClientOnlyFromDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 257 · function

```
bool FDataLayerUtils::IsClientOnlyFromDataLayers(const TArray<const UDataLayerInstance * > & InCellDataLayerInstances)
```

AST · строки 257–274

```
259 Если (!InCellDataLayerInstances.Num())
261   Возвращает false
264 Возвращает Algo::AllOf(InCellDataLayerInstances, [bHasMultipleDataLayers = InCellDataLayerInstances.Num() > 1](const UDataLayerInstance* DataLayerInstance) { // When an EDL is mixed with other data layers, skip its IsClientOnly() check // as long as it is not server-only (i.e. its load filter is None or ClientOnly). if (bHasMultipleDataLayers && DataLayerInstance->IsA<UExternalDataLayerInstance>()) { return !DataLayerInstance->IsServerOnly(); } return DataLayerInstance->IsClientOnly(); })
```

<a id="sym-1361803"></a>

## FDataLayerUtils::IsClientOnlyFromDataLayers::__anon9dd44e170402

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayerUtils.cpp, строка 265 · function

```
FDataLayerUtils::IsClientOnlyFromDataLayers::__anon9dd44e170402(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 265–273

```
264 Захват лямбды — [bHasMultipleDataLayers = InCellDataLayerInstances.Num() > 1]
268 Если (bHasMultipleDataLayers && DataLayerInstance->IsA<UExternalDataLayerInstance>())
270   Возвращает !DataLayerInstance->IsServerOnly()
272 Возвращает DataLayerInstance->IsClientOnly()
```

<a id="sym-1361804"></a>

## FDataLayersID::FDataLayersID

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayersID.cpp, строка 10 · function

```
FDataLayersID::FDataLayersID()
```

AST · строки 10–12

```
11 Инициализирует — : Hash(0)
12 Пустое тело функции.
```

<a id="sym-1361805"></a>

## FDataLayersID::FDataLayersID

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayersID.cpp, строка 14 · function

```
FDataLayersID::FDataLayersID(const TArray<const UDataLayerInstance * > & InDataLayerInstances)
```

AST · строки 14–32

```
15 Инициализирует — : Hash(0)
17 Объявляет — TArray<FName> DataLayers;
18 Вызывает Algo::TransformIf(InDataLayerInstances, DataLayers, [](const UDataLayerInstance* Item) { return Item->IsRuntime(); }, [](const UDataLayerInstance* Item) { return Item->GetFName(); })
20 Если (DataLayers.Num())
22   Объявляет — TArray<FName> SortedDataLayers = DataLayers;
23   Вызывает SortedDataLayers.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
25   Перебор — for (FName LayerName : SortedDataLayers)
27     Записывает в Hash значение FCrc::StrCrc32(*LayerName.ToString(), Hash)
30   Вызывает check(Hash)
```

<a id="sym-1361806"></a>

## FDataLayersID::FDataLayersID::__anona8c28b660102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayersID.cpp, строка 18 · function

```
FDataLayersID::FDataLayersID::__anona8c28b660102(const UDataLayerInstance* Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1361806)

<a id="sym-1361807"></a>

## FDataLayersID::FDataLayersID::__anona8c28b660202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayersID.cpp, строка 18 · function

```
FDataLayersID::FDataLayersID::__anona8c28b660202(const UDataLayerInstance* Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1361807)

<a id="sym-1361808"></a>

## FDataLayersID::FDataLayersID::__anona8c28b660302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/DataLayersID.cpp, строка 23 · function

```
FDataLayersID::FDataLayersID::__anona8c28b660302(const FName& A, const FName& B)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — []
23 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1361809"></a>

## UExternalDataLayerAsset::UExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerAsset.cpp, строка 9 · function

```
UExternalDataLayerAsset::UExternalDataLayerAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в DataLayerType значение EDataLayerType::Runtime
13 Записывает в bSupportsActorFilters значение false
```

<a id="sym-1361810"></a>

## UExternalDataLayerAsset::OnCreated

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerAsset.cpp, строка 18 · function

```
void UExternalDataLayerAsset::OnCreated()
```

AST · строки 18–22

```
20 Вызывает Super::OnCreated()
21 Записывает в UID.Value значение FExternalDataLayerUID::NewUID()
```

<a id="sym-1361811"></a>

## UExternalDataLayerAsset::PostDuplicate

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerAsset.cpp, строка 24 · function

```
void UExternalDataLayerAsset::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 24–28

```
26 Вызывает Super::PostDuplicate(bDuplicateForPIE)
27 Записывает в UID.Value значение FExternalDataLayerUID::NewUID()
```

<a id="sym-1361812"></a>

## UExternalDataLayerAsset::GetAssetRegistryTags

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerAsset.cpp, строка 35 · function

```
void UExternalDataLayerAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 35–39

```
37 Вызывает Super::GetAssetRegistryTags(Context)
38 Вызывает Context.AddTag(FAssetRegistryTag(ExternalDataLayerAsset::NAME_ExternalDataLayerUID, *UID.ToString(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1361813"></a>

## UExternalDataLayerAsset::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerAsset.cpp, строка 41 · function

```
bool UExternalDataLayerAsset::GetAssetRegistryInfoFromPackage(const FAssetData & InAsset,FExternalDataLayerUID & OutExternalDataLayerUID)
```

AST · строки 41–49

```
43 Объявляет — FString Value;
44 Если (InAsset.GetTagValue(ExternalDataLayerAsset::NAME_ExternalDataLayerUID, Value))
46   Возвращает FExternalDataLayerUID::Parse(Value, OutExternalDataLayerUID)
48 Возвращает false
```

<a id="sym-1361814"></a>

## UExternalDataLayerEngineSubsystem::Get

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 19 · function

```
UExternalDataLayerEngineSubsystem & UExternalDataLayerEngineSubsystem::Get()
```

Границы Ctags · строки 19–32

```
21 Вызывает check(GEngine)
22 Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = *GEngine->GetEngineSubsystem<UExternalDataLayerEngineSubsystem>();
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Если (!ExternalDataLayerEngineSubsystem.InjectionPolicy)
27     Объявляет — const UClass* InjectionPolicyClass = !ExternalDataLayerEngineSubsystem.InjectionPolicyClass ? UExternalDataLayerInjectionPolicy::StaticClass() : *ExternalDataLayerEngineSubsystem.InjectionPolicyClass;
28     Записывает в ExternalDataLayerEngineSubsystem.InjectionPolicy значение NewObject<UExternalDataLayerInjectionPolicy>(&ExternalDataLayerEngineSubsystem, InjectionPolicyClass)
31 Возвращает ExternalDataLayerEngineSubsystem
```

<a id="sym-1361815"></a>

## UExternalDataLayerEngineSubsystem::Tick

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 34 · function

```
void UExternalDataLayerEngineSubsystem::Tick(float DeltaTime)
```

AST · строки 34–53

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Перебор — for (auto& [ExternalDataLayerAsset, RegisteredEDL] : PreDeletedExternalDataLayerAssets)
39     Если (ExternalDataLayerAsset.IsValid())
41       Перебор — for (const FObjectKey& RegisteredClient : RegisteredEDL.RegisteredClients)
43         Вызывает RegisterExternalDataLayerAsset(ExternalDataLayerAsset.Get(), RegisteredClient.ResolveObjectPtr())
45       Перебор — for (const FObjectKey& ActiveClient : RegisteredEDL.ActiveClients)
47         Вызывает ActivateExternalDataLayerAsset(ExternalDataLayerAsset.Get(), ActiveClient.ResolveObjectPtr())
51   Вызывает PreDeletedExternalDataLayerAssets.Reset()
```

<a id="sym-1361816"></a>

## UExternalDataLayerEngineSubsystem::IsTickable

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 55 · function

```
bool UExternalDataLayerEngineSubsystem::IsTickable() const
```

AST · строки 55–62

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Возвращает PreDeletedExternalDataLayerAssets.Num() > 0
59   Ветка препроцессора — #else
60     Возвращает false
```

<a id="sym-1361817"></a>

## UExternalDataLayerEngineSubsystem::GetStatId

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 64 · function

```
TStatId UExternalDataLayerEngineSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UExternalDataLayerEngineSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UExternalDataLayerEngineSubsystem, STATGROUP_Tickables)
```

<a id="sym-1361818"></a>

## UExternalDataLayerEngineSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 70 · function

```
void UExternalDataLayerEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 70–76

```
72 Вызывает Super::Initialize(Collection)
73 Записывает в LevelExternalActorsPathsProviderDelegateHandle значение ULevel::RegisterLevelExternalActorsPathsProvider(ULevel::FLevelExternalActorsPathsProviderDelegate::CreateUObject(this, &UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths))
74 Записывает в LevelMountPointResolverDelegateHandle значение ULevel::RegisterLevelMountPointResolver(ULevel::FLevelMountPointResolverDelegate::CreateUObject(this, &UExternalDataLayerEngineSubsystem::OnResolveLevelMountPoint))
75 Вызывает FEditorDelegates::OnAssetsPreDelete.AddUObject(this, &UExternalDataLayerEngineSubsystem::OnAssetsPreDelete)
```

<a id="sym-1361819"></a>

## UExternalDataLayerEngineSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 78 · function

```
void UExternalDataLayerEngineSubsystem::Deinitialize()
```

AST · строки 78–84

```
80 Вызывает Super::Deinitialize()
81 Вызывает ULevel::UnregisterLevelExternalActorsPathsProvider(LevelExternalActorsPathsProviderDelegateHandle)
82 Вызывает ULevel::UnregisterLevelMountPointResolver(LevelMountPointResolverDelegateHandle)
83 Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
```

<a id="sym-1361820"></a>

## UExternalDataLayerEngineSubsystem::OnAssetsPreDelete

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 86 · function

```
void UExternalDataLayerEngineSubsystem::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

AST · строки 86–107

```
89 Перебор — for (UObject* Object : Objects)
91   Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(Object))
93     Если (ExternalDataLayerAssets.Contains(ExternalDataLayerAsset))
95       Объявляет — FRegisteredExternalDataLayers RegisteredEDL = ExternalDataLayerAssets.FindChecked(ExternalDataLayerAsset);
96       Вызывает check(RegisteredEDL.State >= EExternalDataLayerRegistrationState::Registered)
97       Вызывает PreDeletedExternalDataLayerAssets.Add(ExternalDataLayerAsset, RegisteredEDL)
98       Вызывает verify(ExternalDataLayerAssets.Remove(ExternalDataLayerAsset))
99       Если (RegisteredEDL.State == EExternalDataLayerRegistrationState::Active)
101         Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(ExternalDataLayerAsset, EExternalDataLayerRegistrationState::Active, EExternalDataLayerRegistrationState::Registered)
103       Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(ExternalDataLayerAsset, EExternalDataLayerRegistrationState::Registered, EExternalDataLayerRegistrationState::Unregistered)
```

<a id="sym-1361821"></a>

## UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 109 · function

```
void UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName,TArray<FString> & OutExternalActorsPaths)
```

AST · строки 109–116

```
111 Вызывает FExternalDataLayerHelper::ForEachExternalDataLayerLevelPackagePath(InLevelPackageName, [&OutExternalActorsPaths, &InPackageShortName](const FString& InEDLLevelPackagePath) { const FString EDLExternalActorsPath = ULevel::GetExternalActorsPath(InEDLLevelPackagePath, InPackageShortName); OutExternalActorsPaths.Add(EDLExternalActorsPath); })
```

<a id="sym-1361822"></a>

## UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths::__anonebf1d9ae0102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 112 · function

```
UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths::__anonebf1d9ae0102(const FString& InEDLLevelPackagePath)
```

Лямбда AST · строки 112–115

```
111 Захват лямбды — [&OutExternalActorsPaths, &InPackageShortName]
113 Объявляет — const FString EDLExternalActorsPath = ULevel::GetExternalActorsPath(InEDLLevelPackagePath, InPackageShortName);
114 Вызывает OutExternalActorsPaths.Add(EDLExternalActorsPath)
```

<a id="sym-1361823"></a>

## UExternalDataLayerEngineSubsystem::OnResolveLevelMountPoint

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 118 · function

```
bool UExternalDataLayerEngineSubsystem::OnResolveLevelMountPoint(const FString & InLevelPackageName,const UObject * InLevelMountPointContext,FString & OutResolvedLevelMountPoint)
```

AST · строки 118–126

```
120 Если (const UExternalDataLayerAsset* ExternalDataLayerAssetContext = FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject(InLevelMountPointContext))
122   Записывает в OutResolvedLevelMountPoint значение FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(ExternalDataLayerAssetContext, InLevelPackageName)
123   Возвращает true
125 Возвращает false
```

<a id="sym-1361824"></a>

## UExternalDataLayerEngineSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 128 · function

```
UWorld * UExternalDataLayerEngineSubsystem::GetTickableGameObjectWorld() const
```

AST · строки 128–131

```
130 Возвращает GEditor->GetEditorWorldContext().World()
```

<a id="sym-1361825"></a>

## UExternalDataLayerEngineSubsystem::CanWorldInjectExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 134 · function

```
bool UExternalDataLayerEngineSubsystem::CanWorldInjectExternalDataLayerAsset(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,FText * OutFailureReason) const
```

AST · строки 134–168

```
136 Ветка препроцессора — #if WITH_EDITOR
137   Если (!IsExternalDataLayerAssetRegistered(InExternalDataLayerAsset))
139     Если (OutFailureReason)
141       Записывает в *OutFailureReason значение FText::Format(LOCTEXT("CantInjectNotRegisteredExternalDataLayerAsset", "External Data Layer Asset {0} is not registered"), FText::FromString(InExternalDataLayerAsset->GetName()))
143     Возвращает false
146   Объявляет — const FRegisteredExternalDataLayers& RegisteredEDL = ExternalDataLayerAssets.FindChecked(InExternalDataLayerAsset);
149   Если (ForcedAllowInjection.Contains(FForcedExternalDataLayerInjectionKey(InWorld, InExternalDataLayerAsset)))
151     Возвращает true
155   Объявляет — const UObject* Client = RegisteredEDL.RegisteredClients.Num() ? RegisteredEDL.RegisteredClients.Array()[0].ResolveObjectPtr() : nullptr;
156   Возвращает Client ? InjectionPolicy->CanInject(InWorld, InExternalDataLayerAsset, Client, OutFailureReason) : false
157   Ветка препроцессора — #else
158     Если (!IsExternalDataLayerAssetActive(InExternalDataLayerAsset))
160       Если (OutFailureReason)
162         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("CantInjectNotActiveExternalDataLayerAsset", "External Data Layer Asset {0} is not active"), FText::FromString(InExternalDataLayerAsset->GetName()))
164       Возвращает false
166     Возвращает true
```

<a id="sym-1361826"></a>

## UExternalDataLayerEngineSubsystem::CanInjectOverride

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 170 · function

```
bool UExternalDataLayerEngineSubsystem::CanInjectOverride(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutOverrideValue) const
```

AST · строки 170–179

```
172 Если (OnExternalDataLayerOverrideInjection.IsBound())
174   Вызывает OnExternalDataLayerOverrideInjection.Broadcast(InWorld, InExternalDataLayerAsset, bOutOverrideValue)
175   Возвращает true
178 Возвращает false
```

<a id="sym-1361827"></a>

## UExternalDataLayerEngineSubsystem::RegisterExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 181 · function

```
void UExternalDataLayerEngineSubsystem::RegisterExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

AST · строки 181–204

```
183 Вызывает check(IsValid(InExternalDataLayerAsset))
184 Вызывает check(InExternalDataLayerAsset->GetUID().IsValid())
185 Перебор — for (const auto& [ExternalDataLayerAsset, Clients] : ExternalDataLayerAssets)
187   Если ((InExternalDataLayerAsset != ExternalDataLayerAsset) && (InExternalDataLayerAsset->GetUID() == ExternalDataLayerAsset->GetUID()))
189     Вызывает UE_LOGF(LogWorldPartition, Error, "External Data Layer Asset %ls is already registered with UID %ls. Can't register External Data Layer Asset %ls under the same UID.", *ExternalDataLayerAsset->GetPathName(), *ExternalDataLayerAsset->GetUID().ToString(), *InExternalDataLayerAsset->GetPathName())
191     Завершает вызов без значения
195 Объявляет — FRegisteredExternalDataLayers& RegisteredEDL = ExternalDataLayerAssets.FindOrAdd(InExternalDataLayerAsset);
196 Объявляет — bool bIsAlreadyInSet = false;
197 Вызывает RegisteredEDL.RegisteredClients.Add(InClient, &bIsAlreadyInSet)
198 Если (!bIsAlreadyInSet && (RegisteredEDL.RegisteredClients.Num() == 1))
200   Вызывает check(RegisteredEDL.ActiveClients.Num() == 0)
201   Вызывает check(RegisteredEDL.State == EExternalDataLayerRegistrationState::Registered)
202   Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(InExternalDataLayerAsset, EExternalDataLayerRegistrationState::Unregistered, RegisteredEDL.State)
```

<a id="sym-1361828"></a>

## UExternalDataLayerEngineSubsystem::ActivateExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 206 · function

```
void UExternalDataLayerEngineSubsystem::ActivateExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

AST · строки 206–224

```
208 Вызывает check(IsValid(InExternalDataLayerAsset))
209 Если (!IsExternalDataLayerAssetRegistered(InExternalDataLayerAsset, InClient))
211   Вызывает UE_LOGF(LogWorldPartition, Error, "External Data Layer Asset %ls is not registered.", *InExternalDataLayerAsset->GetPathName())
212   Завершает вызов без значения
215 Объявляет — FRegisteredExternalDataLayers& RegisteredEDL = ExternalDataLayerAssets.FindChecked(InExternalDataLayerAsset);
216 Объявляет — bool bIsAlreadyInSet = false;
217 Вызывает RegisteredEDL.ActiveClients.Add(InClient, &bIsAlreadyInSet)
218 Если (!bIsAlreadyInSet && (RegisteredEDL.ActiveClients.Num() == 1))
220   Вызывает check(RegisteredEDL.State == EExternalDataLayerRegistrationState::Registered)
221   Записывает в RegisteredEDL.State значение EExternalDataLayerRegistrationState::Active
222   Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(InExternalDataLayerAsset, EExternalDataLayerRegistrationState::Registered, RegisteredEDL.State)
```

<a id="sym-1361829"></a>

## UExternalDataLayerEngineSubsystem::DeactivateExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 226 · function

```
void UExternalDataLayerEngineSubsystem::DeactivateExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

AST · строки 226–245

```
228 Если (!IsExternalDataLayerAssetActive(InExternalDataLayerAsset, InClient))
230   Завершает вызов без значения
233 Объявляет — FRegisteredExternalDataLayers& RegisteredEDL = ExternalDataLayerAssets.FindChecked(InExternalDataLayerAsset);
234 Если (RegisteredEDL.ActiveClients.Contains(InClient))
236   Вызывает verify(RegisteredEDL.ActiveClients.Remove(InClient))
237   Если (RegisteredEDL.ActiveClients.Num() == 0)
239     Вызывает check(RegisteredEDL.RegisteredClients.Num() > 0)
240     Вызывает check(RegisteredEDL.State == EExternalDataLayerRegistrationState::Active)
241     Записывает в RegisteredEDL.State значение EExternalDataLayerRegistrationState::Registered
242     Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(InExternalDataLayerAsset, EExternalDataLayerRegistrationState::Active, RegisteredEDL.State)
```

<a id="sym-1361830"></a>

## UExternalDataLayerEngineSubsystem::UnregisterExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 247 · function

```
void UExternalDataLayerEngineSubsystem::UnregisterExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

AST с фрагментами · строки 247–268

```
249 Если (FRegisteredExternalDataLayers* RegisteredEDL = InExternalDataLayerAsset ? ExternalDataLayerAssets.Find(InExternalDataLayerAsset) : nullptr)
252   Вызывает DeactivateExternalDataLayerAsset(InExternalDataLayerAsset, InClient)
254   Если (RegisteredEDL->RegisteredClients.Contains(InClient))
256     Вызывает verify(RegisteredEDL->RegisteredClients.Remove(InClient))
257     Если (RegisteredEDL->RegisteredClients.Num() == 0)
259       Вызывает check(RegisteredEDL->ActiveClients.Num() == 0)
260       Вызывает check(RegisteredEDL->State == EExternalDataLayerRegistrationState::Registered)
261       Записывает в RegisteredEDL->State значение EExternalDataLayerRegistrationState::Unregistered
262       Вызывает OnExternalDataLayerAssetRegistrationStateChanged.Broadcast(InExternalDataLayerAsset, EExternalDataLayerRegistrationState::Registered, RegisteredEDL->State)
264       Вызывает verify(ExternalDataLayerAssets.Remove(InExternalDataLayerAsset))
```

<a id="sym-1361831"></a>

## UExternalDataLayerEngineSubsystem::GetClientsForExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 270 · function

```
TArray<UObject * > UExternalDataLayerEngineSubsystem::GetClientsForExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 270–284

```
272 Объявляет — const FRegisteredExternalDataLayers* RegisteredEDL = ExternalDataLayerAssets.Find(InExternalDataLayerAsset);
273 Объявляет — TSet<UObject*> Clients;
274 Перебор — for (const FObjectKey Client : RegisteredEDL->RegisteredClients)
276   Вызывает Clients.Add(Client.ResolveObjectPtr())
278 Перебор — for (const FObjectKey Client : RegisteredEDL->ActiveClients)
280   Вызывает Clients.Add(Client.ResolveObjectPtr())
282 Вызывает Clients.Remove(nullptr)
283 Возвращает Clients.Array()
```

<a id="sym-1361832"></a>

## UExternalDataLayerEngineSubsystem::GetExternalDataLayerAssetRegistrationState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 286 · function

```
EExternalDataLayerRegistrationState UExternalDataLayerEngineSubsystem::GetExternalDataLayerAssetRegistrationState(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 286–290

```
288 Объявляет — const FRegisteredExternalDataLayers* RegisteredEDL = ExternalDataLayerAssets.Find(InExternalDataLayerAsset);
289 Возвращает RegisteredEDL ? RegisteredEDL->State : EExternalDataLayerRegistrationState::Unregistered
```

<a id="sym-1361833"></a>

## UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetRegistered

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 292 · function

```
bool UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetRegistered(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient) const
```

AST · строки 292–300

```
294 Объявляет — const FRegisteredExternalDataLayers* RegisteredEDL = InExternalDataLayerAsset ? ExternalDataLayerAssets.Find(InExternalDataLayerAsset) : nullptr;
295 Если (RegisteredEDL && (!InClient || RegisteredEDL->RegisteredClients.Contains(InClient)))
297   Возвращает RegisteredEDL->State >= EExternalDataLayerRegistrationState::Registered
299 Возвращает false
```

<a id="sym-1361834"></a>

## UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetActive

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.cpp, строка 302 · function

```
bool UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetActive(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient) const
```

AST · строки 302–310

```
304 Объявляет — const FRegisteredExternalDataLayers* RegisteredEDL = InExternalDataLayerAsset ? ExternalDataLayerAssets.Find(InExternalDataLayerAsset) : nullptr;
305 Если (RegisteredEDL && (!InClient || RegisteredEDL->ActiveClients.Contains(InClient)))
307   Возвращает RegisteredEDL->State == EExternalDataLayerRegistrationState::Active
309 Возвращает false
```

<a id="sym-1361835"></a>

## FExternalDataLayerHelper::GetExternalStreamingObjectPackageName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 23 · function

```
FString FExternalDataLayerHelper::GetExternalStreamingObjectPackageName(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 23–27

```
25 Вызывает check(InExternalDataLayerAsset)
26 Возвращает FString::Printf(TEXT("StreamingObject_%X"), (uint32)InExternalDataLayerAsset->GetUID())
```

<a id="sym-1361836"></a>

## FExternalDataLayerHelper::BuildExternalDataLayerRootPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 29 · function

```
bool FExternalDataLayerHelper::BuildExternalDataLayerRootPath(const FString & InEDLMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,FString & OutExternalDataLayerRootPath)
```

AST · строки 29–43

```
31 Если (InEDLMountPoint.IsEmpty() || !InExternalDataLayerUID.IsValid())
33   Возвращает false
36 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> Builder;
37 Обновляет Builder операцией += с TEXT("/")
38 Обновляет Builder операцией += с InEDLMountPoint
39 Обновляет Builder операцией += с GetExternalDataLayerFolder()
40 Обновляет Builder операцией += с InExternalDataLayerUID.ToString()
41 Записывает в OutExternalDataLayerRootPath значение *Builder
42 Возвращает true
```

<a id="sym-1361837"></a>

## FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 45 · function

```
bool FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath(const FString & InEDLMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,FString & OutExternalDataLayerRootPath)
```

AST · строки 45–61

```
47 Если (InEDLMountPoint.IsEmpty() || !InExternalDataLayerUID.IsValid())
49   Возвращает false
52 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> Builder;
53 Обновляет Builder операцией += с TEXT("/")
54 Обновляет Builder операцией += с InEDLMountPoint
55 Обновляет Builder операцией += с TEXT("/")
56 Обновляет Builder операцией += с FPackagePath::GetExternalActorsFolderName()
57 Обновляет Builder операцией += с GetExternalDataLayerFolder()
58 Обновляет Builder операцией += с InExternalDataLayerUID.ToString()
59 Записывает в OutExternalDataLayerRootPath значение *Builder
60 Возвращает true
```

<a id="sym-1361838"></a>

## FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 63 · function

```
FString FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(const UExternalDataLayerAsset * InExternalDataLayerAsset,const FString & InLevelPackagePath)
```

AST · строки 63–68

```
65 Вызывает check(InExternalDataLayerAsset)
66 Вызывает check(InExternalDataLayerAsset->GetUID().IsValid())
67 Возвращает FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(FPackageName::GetPackageMountPoint(InExternalDataLayerAsset->GetPackage()->GetName()).ToString(), InExternalDataLayerAsset->GetUID(), InLevelPackagePath)
```

<a id="sym-1361839"></a>

## FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 70 · function

```
FString FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(const FString & InExternalDataLayerMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,const FString & InLevelPackagePath)
```

AST · строки 70–81

```
72 Объявляет — FString ExternalDataLayerRootPath;
73 Вызывает verify(BuildExternalDataLayerRootPath(InExternalDataLayerMountPoint, InExternalDataLayerUID, ExternalDataLayerRootPath))
74 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> Builder;
75 Обновляет Builder операцией += с ExternalDataLayerRootPath
76 Обновляет Builder операцией += с TEXT("/")
77 Обновляет Builder операцией += с InLevelPackagePath
78 Объявляет — FString Result = *Builder;
79 Вызывает FPaths::RemoveDuplicateSlashes(Result)
80 Возвращает Result
```

<a id="sym-1361840"></a>

## GetExternalDataLayerUIDsAssetRegistryTag

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 85 · function

```
FName GetExternalDataLayerUIDsAssetRegistryTag()
```

AST · строки 85–89

```
87 Объявляет — static const FName ExternalDataLayerUIDsTag("ExternalDataLayerUIDs");
88 Возвращает ExternalDataLayerUIDsTag
```

<a id="sym-1361841"></a>

## FExternalDataLayerHelper::AddAssetRegistryTags

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 91 · function

```
void FExternalDataLayerHelper::AddAssetRegistryTags(FAssetRegistryTagsContext OutContext,const TArray<FExternalDataLayerUID> & InExternalDataLayerUIDs)
```

AST · строки 91–98

```
93 Если (InExternalDataLayerUIDs.Num() > 0)
95   Объявляет — FString ExternalDataLayerUIDsStr = FString::JoinBy(InExternalDataLayerUIDs, TEXT(","), [&](const FExternalDataLayerUID& ExternalDataLayerUID) { return ExternalDataLayerUID.ToString(); });
96   Вызывает OutContext.AddTag(UObject::FAssetRegistryTag(GetExternalDataLayerUIDsAssetRegistryTag(), ExternalDataLayerUIDsStr, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1361842"></a>

## FExternalDataLayerHelper::AddAssetRegistryTags::__anoncde9a3890102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 95 · function

```
FExternalDataLayerHelper::AddAssetRegistryTags::__anoncde9a3890102(const FExternalDataLayerUID& ExternalDataLayerUID)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [&]
95 Возвращает ExternalDataLayerUID.ToString()
```

<a id="sym-1361843"></a>

## FExternalDataLayerHelper::GetExternalDataLayerUIDs

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 100 · function

```
void FExternalDataLayerHelper::GetExternalDataLayerUIDs(const FAssetData & Asset,TArray<FExternalDataLayerUID> & OutExternalDataLayerUIDs)
```

AST · строки 100–116

```
102 Объявляет — FString ExternalDataLayerUIDsStr;
103 Если (Asset.GetTagValue(GetExternalDataLayerUIDsAssetRegistryTag(), ExternalDataLayerUIDsStr))
105   Объявляет — TArray<FString> ExternalDataLayerUIDStrArray;
106   Вызывает ExternalDataLayerUIDsStr.ParseIntoArray(ExternalDataLayerUIDStrArray, TEXT(","))
107   Перебор — for (const FString& ExternalDataLayerUIDStr : ExternalDataLayerUIDStrArray)
109     Объявляет — FExternalDataLayerUID ExternalDataLayerUID;
110     Если (FExternalDataLayerUID::Parse(ExternalDataLayerUIDStr, ExternalDataLayerUID))
112       Вызывает OutExternalDataLayerUIDs.Add(ExternalDataLayerUID)
```

<a id="sym-1361844"></a>

## UE::Private::ExternalDataLayerHelper::ValidateAssetUsingAssetReferenceRestrictions

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 120 · function

```
bool UE::Private::ExternalDataLayerHelper::ValidateAssetUsingAssetReferenceRestrictions(const UObject * InAsset,const TSet<UObject * > & InReferencedAssets,TMap<FString,TArray<FString>> & OutInvalidReferenceReasons)
```

AST · строки 120–149

```
122 Если (!InAsset)
124   Возвращает false
127 Объявляет — uint32 ErrorCount = 0;
128 Если (InReferencedAssets.Num() > 0)
130   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
131   Вызывает AssetReferenceFilterContext.AddReferencingAsset(FAssetData(InAsset))
132   Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
133   Если (ensure(AssetReferenceFilter.IsValid()))
135     Перебор — for (UObject* ReferencedAsset : InReferencedAssets)
137       Объявляет — FText FailureReason;
138       Объявляет — FAssetData ReferencedAssetData(ReferencedAsset);
139       Если (!AssetReferenceFilter->PassesFilter(ReferencedAssetData, &FailureReason))
141         Объявляет — const FString MountPoint = FPackageName::GetPackageMountPoint(ReferencedAssetData.PackagePath.ToString()).ToString();
142         Вызывает OutInvalidReferenceReasons.FindOrAdd(FailureReason.ToString()).Add(FString::Printf(TEXT("%s (Mount Point: %s)"), *ReferencedAssetData.GetObjectPathString(), *MountPoint))
143         Операция — ++ErrorCount
148 Возвращает !ErrorCount
```

<a id="sym-1361845"></a>

## FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 152 · function

```
bool FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const FMoveToExternalDataLayerParams & InParams,FText * OutFailureReason)
```

AST · строки 152–301

```
154 Объявляет — auto CanMoveActorToExternalDataLayer = [](AActor* InActor, const FMoveToExternalDataLayerParams& InParams, FText& OutFailureReason) { const TArray<UClass*> IgnoreClasses; const TArray<UPackage*> IgnorePackages; check(!InActor->IsTemplate()); check(InActor->GetLevel()); if (!InActor->IsPackageExternal()) { OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_NotPackageExternal", "Actor {0} is not using external package."), FText::FromString(InActor->GetName())); return false; } if (!InParams.bAllowNonUserManaged && !InActor->IsUserManaged() && !InActor->GetExternalPackage()->HasAnyPackageFlags(PKG_NewlyCreated)) { OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_NotUserManaged", "Actor {0} cannot be manually modified."), FText::FromString(InActor->GetName())); return false; } if (!InActor->IsMainPackageActor()) { OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_ChildActorNotSupported", "Child Actor {0} cannot be moved to External Data Layer."), FText::FromString(InActor->GetName())); return false; } FExternalDataLayerUID OldExternalDataLayerUIDFromPackage; const UPackage* OldPackage = InActor->GetExternalPackage(); FExternalDataLayerHelper::IsExternalDataLayerPath(OldPackage->GetPathName(), &OldExternalDataLayerUIDFromPackage); const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset(); const FExternalDataLayerUID OldExternalDataLayerUIDFromAsset = OldExternalDataLayerAsset ? OldExternalDataLayerAsset->GetUID() : FExternalDataLayerUID(); const UExternalDataLayerAsset* NewExternalDataLayerAsset = InParams.ExternalDataLayerInstance ? InParams.ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr; // Detect if old actor package and EDL asset mismatch (this can happen during the replace actor process). // In this case, skip the optimization that tries to detect no change that are relying on OldExternalDataLayerAsset (as it's unreliable).
		const bool bDoesOldExternalDataLayerUIDMismatch = OldExternalDataLayerUIDFromAsset != OldExternalDataLayerUIDFromPackage;
		if (!bDoesOldExternalDataLayerUIDMismatch)
		{
			if (!OldExternalDataLayerAsset && !NewExternalDataLayerAsset)
			{
				OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_NoExternalDataLayer", "Actor {0} has already no External Data Layer."), FText::FromString(InActor->GetName()));
				return false;
			}

			if (OldExternalDataLayerAsset == NewExternalDataLayerAsset)
			{
				OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_SameExternalDataLayer", "Actor {0} is already assigned to this External Data Layer."), FText::FromString(InActor->GetName()));
				return false;
			}
		}

		if (NewExternalDataLayerAsset && !InActor->SupportsDataLayerType(UExternalDataLayerInstance::StaticClass()))
		{
			OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_EDLNotSupported", "Actor {0} doesn't support External Data Layers."), FText::FromString(InActor->GetName()));
			return false;
		}

		if (InParams.ExternalDataLayerInstance && InParams.ExternalDataLayerInstance->IsReadOnly())
		{
			OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDL_ReadOnlyExternalDataLayer", "External Data Layer is read-only."), FText::FromString(InParams.ExternalDataLayerInstance->GetDataLayerShortName()));
			return false;
		}

		UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
		if (!EditorActorSubsystem)
		{
			OutFailureReason = LOCTEXT("CantMoveActorToEDL_MissingEditorActorSubsystem", "Missing EditorActorSubsystem.");
			return false;
		}

		// Gather actor asset references
		const bool bOnlyDirectReferences = true;
		TSet<UObject*> ActorReferencedAssets;
		{
			const bool bIncludeDefaultRefs = false;
			FFindReferencedAssets::BuildAssetList(InActor, IgnoreClasses, IgnorePackages, ActorReferencedAssets, bIncludeDefaultRefs, bOnlyDirectReferences);
		}
		TArray<UObject*> ReferencedContent;
		InActor->GetReferencedContentObjects(ReferencedContent);
		// Remove itself and its data layer assets from the list
		ActorReferencedAssets.Append(ReferencedContent);
		ActorReferencedAssets.Remove(InActor);
		// Gather and remove CDO assets
		{
			const bool bIncludeDefaultRefs = true;
			TSet<UObject*> CDOReferencedAssets;
			FFindReferencedAssets::BuildAssetList(InActor->GetClass()->GetDefaultObject(), IgnoreClasses, IgnorePackages, CDOReferencedAssets, bIncludeDefaultRefs, bOnlyDirectReferences);
			for (UObject* CDOAsset : CDOReferencedAssets)
			{
				ActorReferencedAssets.Remove(CDOAsset);
			}
		}
		
		for (auto It = ActorReferencedAssets.CreateIterator(); It; ++It)
		{
			if (!(*It)->IsAsset() || (*It)->IsA<UDataLayerAsset>())
			{
				It.RemoveCurrent();
			}
		}

		// Validate if there are restrictions between the world or the new data layer asset and the actor asset references
		TMap<FString, TArray<FString>> InvalidReferences;
		const UObject* Referencer = NewExternalDataLayerAsset ? (UObject*)NewExternalDataLayerAsset : (UObject*)InActor->GetLevel();
		if (!UE::Private::ExternalDataLayerHelper::ValidateAssetUsingAssetReferenceRestrictions(Referencer, ActorReferencedAssets, InvalidReferences))
		{
			TStringBuilder<0> StringBuilder;
			for (auto& [Reason, InvalidReferenceAssets] : InvalidReferences)
			{
				const FString JoinedInvalidReferences = FString::Join(InvalidReferenceAssets, TEXT(", "));
				StringBuilder.Appendf(TEXT(" - Reason: %s\n - Invalid References: \n"), *Reason);
				for (const FString& InvalidReference : InvalidReferenceAssets)
				{
					StringBuilder.Appendf(TEXT(" - %s\n"), *InvalidReference);
				}
			}
			const FString JoinedReasons = StringBuilder.ToString();
			
			if (NewExternalDataLayerAsset)
			{
				OutFailureReason = FText::Format(LOCTEXT("CantMoveActorToEDLReferenceRestrictions", "Can't move Actor {0} to External Data Layer {1}.\n{2}"), FText::FromString(InActor->GetName()), FText::FromString(NewExternalDataLayerAsset->GetName()), FText::FromString(JoinedReasons));
			}
			else
			{
				OutFailureReason = FText::Format(LOCTEXT("CantRemoveEDLFromActorReferenceRestrictions", "Can't remove External Data Layer {0} from Actor {1}.\n{2}"), FText::FromString(OldExternalDataLayerAsset ? OldExternalDataLayerAsset->GetName() : OldExternalDataLayerUIDFromPackage.ToString()), FText::FromString(InActor->GetName()), FText::FromString(JoinedReasons)); } return false; } return true; };
287 Перебор — for (AActor* Actor : InActors)
289   Объявляет — FText FailureReason;
290   Если (!CanMoveActorToExternalDataLayer(Actor, InParams, FailureReason))
292     Если (OutFailureReason)
294       Записывает в *OutFailureReason значение FailureReason
296     Возвращает false
300 Возвращает true
```

<a id="sym-1361846"></a>

## FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer::__anoncde9a3890202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 155 · function

```
FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer::__anoncde9a3890202(AActor* InActor, const FMoveToExternalDataLayerParams& InParams, FText& OutFailureReason)
```

Лямбда AST · строки 155–284

```
154 Захват лямбды — []
156 Объявляет — const TArray<UClass*> IgnoreClasses;
157 Объявляет — const TArray<UPackage*> IgnorePackages;
159 Вызывает check(!InActor->IsTemplate())
160 Вызывает check(InActor->GetLevel())
162 Если (!InActor->IsPackageExternal())
164   Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_NotPackageExternal", "Actor {0} is not using external package."), FText::FromString(InActor->GetName()))
165   Возвращает false
168 Если (!InParams.bAllowNonUserManaged && !InActor->IsUserManaged() && !InActor->GetExternalPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
170   Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_NotUserManaged", "Actor {0} cannot be manually modified."), FText::FromString(InActor->GetName()))
171   Возвращает false
174 Если (!InActor->IsMainPackageActor())
176   Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_ChildActorNotSupported", "Child Actor {0} cannot be moved to External Data Layer."), FText::FromString(InActor->GetName()))
177   Возвращает false
180 Объявляет — FExternalDataLayerUID OldExternalDataLayerUIDFromPackage;
181 Объявляет — const UPackage* OldPackage = InActor->GetExternalPackage();
182 Вызывает FExternalDataLayerHelper::IsExternalDataLayerPath(OldPackage->GetPathName(), &OldExternalDataLayerUIDFromPackage)
183 Объявляет — const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
184 Объявляет — const FExternalDataLayerUID OldExternalDataLayerUIDFromAsset = OldExternalDataLayerAsset ? OldExternalDataLayerAsset->GetUID() : FExternalDataLayerUID();
185 Объявляет — const UExternalDataLayerAsset* NewExternalDataLayerAsset = InParams.ExternalDataLayerInstance ? InParams.ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr;
189 Объявляет — const bool bDoesOldExternalDataLayerUIDMismatch = OldExternalDataLayerUIDFromAsset != OldExternalDataLayerUIDFromPackage;
190 Если (!bDoesOldExternalDataLayerUIDMismatch)
192   Если (!OldExternalDataLayerAsset && !NewExternalDataLayerAsset)
194     Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_NoExternalDataLayer", "Actor {0} has already no External Data Layer."), FText::FromString(InActor->GetName()))
195     Возвращает false
198   Если (OldExternalDataLayerAsset == NewExternalDataLayerAsset)
200     Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_SameExternalDataLayer", "Actor {0} is already assigned to this External Data Layer."), FText::FromString(InActor->GetName()))
201     Возвращает false
205 Если (NewExternalDataLayerAsset && !InActor->SupportsDataLayerType(UExternalDataLayerInstance::StaticClass()))
207   Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_EDLNotSupported", "Actor {0} doesn't support External Data Layers."), FText::FromString(InActor->GetName()))
208   Возвращает false
211 Если (InParams.ExternalDataLayerInstance && InParams.ExternalDataLayerInstance->IsReadOnly())
213   Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDL_ReadOnlyExternalDataLayer", "External Data Layer is read-only."), FText::FromString(InParams.ExternalDataLayerInstance->GetDataLayerShortName()))
214   Возвращает false
217 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
218 Если (!EditorActorSubsystem)
220   Записывает в OutFailureReason значение LOCTEXT("CantMoveActorToEDL_MissingEditorActorSubsystem", "Missing EditorActorSubsystem.")
221   Возвращает false
225 Объявляет — const bool bOnlyDirectReferences = true;
226 Объявляет — TSet<UObject*> ActorReferencedAssets;
228 Объявляет — const bool bIncludeDefaultRefs = false;
229 Вызывает FFindReferencedAssets::BuildAssetList(InActor, IgnoreClasses, IgnorePackages, ActorReferencedAssets, bIncludeDefaultRefs, bOnlyDirectReferences)
231 Объявляет — TArray<UObject*> ReferencedContent;
232 Вызывает InActor->GetReferencedContentObjects(ReferencedContent)
234 Вызывает ActorReferencedAssets.Append(ReferencedContent)
235 Вызывает ActorReferencedAssets.Remove(InActor)
238 Объявляет — const bool bIncludeDefaultRefs = true;
239 Объявляет — TSet<UObject*> CDOReferencedAssets;
240 Вызывает FFindReferencedAssets::BuildAssetList(InActor->GetClass()->GetDefaultObject(), IgnoreClasses, IgnorePackages, CDOReferencedAssets, bIncludeDefaultRefs, bOnlyDirectReferences)
241 Перебор — for (UObject* CDOAsset : CDOReferencedAssets)
243   Вызывает ActorReferencedAssets.Remove(CDOAsset)
247 Цикл — for (auto It = ActorReferencedAssets.CreateIterator(); It; ++It)
249   Если (!(*It)->IsAsset() || (*It)->IsA<UDataLayerAsset>())
251     Вызывает It.RemoveCurrent()
256 Объявляет — TMap<FString, TArray<FString>> InvalidReferences;
257 Объявляет — const UObject* Referencer = NewExternalDataLayerAsset ? (UObject*)NewExternalDataLayerAsset : (UObject*)InActor->GetLevel();
258 Если (!UE::Private::ExternalDataLayerHelper::ValidateAssetUsingAssetReferenceRestrictions(Referencer, ActorReferencedAssets, InvalidReferences))
260   Объявляет — TStringBuilder<0> StringBuilder;
261   Перебор — for (auto& [Reason, InvalidReferenceAssets] : InvalidReferences)
263     Объявляет — const FString JoinedInvalidReferences = FString::Join(InvalidReferenceAssets, TEXT(", "));
264     Вызывает StringBuilder.Appendf(TEXT(" - Reason: %s\n - Invalid References: \n"), *Reason)
265     Перебор — for (const FString& InvalidReference : InvalidReferenceAssets)
267       Вызывает StringBuilder.Appendf(TEXT("   - %s\n"), *InvalidReference)
270   Объявляет — const FString JoinedReasons = StringBuilder.ToString();
272   Если (NewExternalDataLayerAsset)
274     Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantMoveActorToEDLReferenceRestrictions", "Can't move Actor {0} to External Data Layer {1}.\n{2}"), FText::FromString(InActor->GetName()), FText::FromString(NewExternalDataLayerAsset->GetName()), FText::FromString(JoinedReasons))
276   Иначе
278     Записывает в OutFailureReason значение FText::Format(LOCTEXT("CantRemoveEDLFromActorReferenceRestrictions", "Can't remove External Data Layer {0} from Actor {1}.\n{2}"), FText::FromString(OldExternalDataLayerAsset ? OldExternalDataLayerAsset->GetName() : OldExternalDataLayerUIDFromPackage.ToString()), FText::FromString(InActor->GetName()), FText::FromString(JoinedReasons))
280   Возвращает false
283 Возвращает true
```

<a id="sym-1361847"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 303 · function

```
bool FExternalDataLayerHelper::MoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const UExternalDataLayerInstance * InExternalDataLayerInstance,FText * OutFailureReason)
```

AST · строки 303–306

```
305 Возвращает MoveActorsToExternalDataLayer(InActors, FMoveToExternalDataLayerParams(InExternalDataLayerInstance), OutFailureReason)
```

<a id="sym-1361848"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 308 · function

```
bool FExternalDataLayerHelper::MoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const FMoveToExternalDataLayerParams & InParams,FText * OutFailureReason)
```

AST · строки 308–392

```
310 Объявляет — auto MoveActorToExternalDataLayer = [](AActor* InActor, const FMoveToExternalDataLayerParams& InParams) { check(InActor->IsMainPackageActor()); const UPackage* OldActorPackage = InActor->GetExternalPackage(); const UExternalDataLayerAsset* NewExternalDataLayerAsset = InParams.ExternalDataLayerInstance ? InParams.ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr; const bool bShouldDirty = true; const bool bLevelPackageWasDirty = InActor->GetLevel()->GetPackage()->IsDirty(); InActor->SetPackageExternal(false, bShouldDirty); // Get all other dependant objects in the old actor package TArray<UObject*> DependantObjects; ForEachObjectWithPackage(OldActorPackage, [&DependantObjects](UObject* Object) { if (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object)) { DependantObjects.Add(Object); } return true; }, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage); // Skip garbage objects (like child actors destroyed when de-externalizing the actor) // Clear Content Bundle Guid FSetActorContentBundleGuid(InActor, FGuid()); // If set, remove EDL from actor const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset(); if (OldExternalDataLayerAsset) { FAssignActorDataLayer::RemoveDataLayerAsset(InActor, OldExternalDataLayerAsset); for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances()) { if (DataLayerInstance->GetRootExternalDataLayerInstance()) { FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerInstance->GetAsset()); } } } // If set, add actor to new EDL if (NewExternalDataLayerAsset) { FAssignActorDataLayer::AddDataLayerAsset(InActor, NewExternalDataLayerAsset); } InActor->SetPackageExternal(true, bShouldDirty); // Move dependant objects into the new actor package UPackage* NewActorPackage = InActor->GetExternalPackage(); for (UObject* DependantObject : DependantObjects) //-V1078 { DependantObject->Rename(nullptr, NewActorPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } if (!bLevelPackageWasDirty) { InActor->GetLevel()->GetPackage()->SetDirtyFlag(false); } return (InActor->GetExternalDataLayerAsset() == NewExternalDataLayerAsset); };
371 Если (!CanMoveActorsToExternalDataLayer(InActors, InParams, OutFailureReason))
373   Возвращает false
377 Перебор — for (AActor* Actor : InActors)
379   Если (ensure(MoveActorToExternalDataLayer(Actor, InParams)))
382     Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(Actor);
383     Вызывает check(ExternalDataLayerManager->ValidateOnActorExternalDataLayerAssetChanged(Actor))
386     Объявляет — FProperty* ExternalDataLayerAssetChangeProperty = FindFProperty<FProperty>(Actor->GetClass(), "ExternalDataLayerAsset");
387     Объявляет — FPropertyChangedEvent PropertyChangedEvent(ExternalDataLayerAssetChangeProperty);
388     Вызывает Actor->PostEditChangeProperty(PropertyChangedEvent)
391 Возвращает true
```

<a id="sym-1361849"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer::__anoncde9a3890302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 311 · function

```
FExternalDataLayerHelper::MoveActorsToExternalDataLayer::__anoncde9a3890302(AActor* InActor, const FMoveToExternalDataLayerParams& InParams)
```

Лямбда AST · строки 311–368

```
310 Захват лямбды — []
312 Вызывает check(InActor->IsMainPackageActor())
313 Объявляет — const UPackage* OldActorPackage = InActor->GetExternalPackage();
314 Объявляет — const UExternalDataLayerAsset* NewExternalDataLayerAsset = InParams.ExternalDataLayerInstance ? InParams.ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr;
315 Объявляет — const bool bShouldDirty = true;
316 Объявляет — const bool bLevelPackageWasDirty = InActor->GetLevel()->GetPackage()->IsDirty();
317 Вызывает InActor->SetPackageExternal(false, bShouldDirty)
320 Объявляет — TArray<UObject*> DependantObjects;
321 Вызывает ForEachObjectWithPackage(OldActorPackage, [&DependantObjects](UObject* Object) { if (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object)) { DependantObjects.Add(Object); } return true; }, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
331 Вызывает FSetActorContentBundleGuid(InActor, FGuid())
334 Объявляет — const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
335 Если (OldExternalDataLayerAsset)
337   Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, OldExternalDataLayerAsset)
338   Перебор — for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances())
340     Если (DataLayerInstance->GetRootExternalDataLayerInstance())
342       Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerInstance->GetAsset())
348 Если (NewExternalDataLayerAsset)
350   Вызывает FAssignActorDataLayer::AddDataLayerAsset(InActor, NewExternalDataLayerAsset)
353 Вызывает InActor->SetPackageExternal(true, bShouldDirty)
356 Объявляет — UPackage* NewActorPackage = InActor->GetExternalPackage();
357 Перебор — for (UObject* DependantObject : DependantObjects) //-V1078
359   Вызывает DependantObject->Rename(nullptr, NewActorPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
362 Если (!bLevelPackageWasDirty)
364   Вызывает InActor->GetLevel()->GetPackage()->SetDirtyFlag(false)
367 Возвращает (InActor->GetExternalDataLayerAsset() == NewExternalDataLayerAsset)
```

<a id="sym-1361850"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer::__anoncde9a3890302::__anoncde9a3890402

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 322 · function

```
FExternalDataLayerHelper::MoveActorsToExternalDataLayer::__anoncde9a3890302::__anoncde9a3890402(UObject* Object)
```

Лямбда AST · строки 322–328

```
321 Захват лямбды — [&DependantObjects]
323 Если (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object))
325   Вызывает DependantObjects.Add(Object)
327 Возвращает true
```

<a id="sym-1361851"></a>

## FExternalDataLayerHelper::ForEachExternalDataLayerLevelPackagePath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 394 · function

```
void FExternalDataLayerHelper::ForEachExternalDataLayerLevelPackagePath(const FString & InLevelPackageName,TFunctionRef<void (const FString &)> Func)
```

AST · строки 394–422

```
396 Объявляет — UClass* GameFeatureDataClass = FindObject<UClass>(nullptr, TEXT("/Script/GameFeatures.GameFeatureData"));
397 Если (GameFeatureDataClass)
399   Объявляет — FARFilter Filter;
400   Записывает в Filter.ClassPaths значение { GameFeatureDataClass->GetClassPathName() }
401   Записывает в Filter.bRecursiveClasses значение true
402   Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
403   Объявляет — TArray<FAssetData> AssetsData;
404   Вызывает FExternalPackageHelper::GetSortedAssets(Filter, AssetsData)
406   Перебор — for (const FAssetData& AssetData : AssetsData)
408     Объявляет — const FString MountPoint = FPackageName::GetPackageMountPoint(AssetData.PackagePath.ToString()).ToString();
410     Объявляет — TArray<FExternalDataLayerUID> ExternalDataLayerUIDs;
411     Вызывает FExternalDataLayerHelper::GetExternalDataLayerUIDs(AssetData, ExternalDataLayerUIDs)
412     Перебор — for (const FExternalDataLayerUID& ExternalDataLayerUID : ExternalDataLayerUIDs)
414       Если (ExternalDataLayerUID.IsValid())
416         Объявляет — FString LevelPackageEDLPath = FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(MountPoint, ExternalDataLayerUID, InLevelPackageName);
417         Вызывает Func(LevelPackageEDLPath)
```

<a id="sym-1361852"></a>

## FExternalDataLayerHelper::GetRelativeExternalActorPackagePath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 424 · function

```
FStringView FExternalDataLayerHelper::GetRelativeExternalActorPackagePath(FStringView InExternalDataLayerExternalActorPackagePath)
```

AST · строки 424–444

```
426 Объявляет — uint32 ExternalActorIdx = UE::String::FindFirst(InExternalDataLayerExternalActorPackagePath, FPackagePath::GetExternalActorsFolderName(), ESearchCase::IgnoreCase);
427 Если (ExternalActorIdx != INDEX_NONE)
429   Объявляет — FStringView RelativePath = InExternalDataLayerExternalActorPackagePath.RightChop(ExternalActorIdx + FCString::Strlen(FPackagePath::GetExternalActorsFolderName()));
430   Если (RelativePath.Left(ExternalDataLayerFolder.Len()).Equals(GetExternalDataLayerFolder()))
432     Если (!RelativePath.IsEmpty())
434       Вызывает check(RelativePath.Left(GetExternalDataLayerFolder().Len()).Equals(GetExternalDataLayerFolder()))
435       Записывает в RelativePath значение RelativePath.RightChop(GetExternalDataLayerFolder().Len())
436       Если (!RelativePath.IsEmpty())
438         Возвращает RelativePath.RightChop(RelativePath.Find(TEXT("/")))
443 Возвращает FStringView()
```

<a id="sym-1361853"></a>

## FExternalDataLayerHelper::IsExternalDataLayerPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 446 · function

```
bool FExternalDataLayerHelper::IsExternalDataLayerPath(FStringView InExternalDataLayerPath,FExternalDataLayerUID * OutExternalDataLayerUID)
```

AST · строки 446–464

```
448 Объявляет — int32 ExternalDataLayerFolderIdx = UE::String::FindFirst(InExternalDataLayerPath, GetExternalDataLayerFolder(), ESearchCase::IgnoreCase);
449 Если (ExternalDataLayerFolderIdx != INDEX_NONE)
451   Объявляет — FStringView RelativeExternalDataLayerPath = InExternalDataLayerPath.RightChop(ExternalDataLayerFolderIdx + GetExternalDataLayerFolder().Len());
452   Объявляет — int32 ExternalDataLayerUIDEndIdx = UE::String::FindFirst(RelativeExternalDataLayerPath, TEXT("/"), ESearchCase::IgnoreCase);
453   Если (ExternalDataLayerUIDEndIdx != INDEX_NONE)
455     Если (RelativeExternalDataLayerPath.RightChop(ExternalDataLayerUIDEndIdx + 1).Len() > 0)
457       Объявляет — FExternalDataLayerUID UID;
458       Объявляет — const FString ExternalDataLayerUIDStr = FString(RelativeExternalDataLayerPath.Mid(0, ExternalDataLayerUIDEndIdx));
459       Возвращает FExternalDataLayerUID::Parse(ExternalDataLayerUIDStr, OutExternalDataLayerUID ? *OutExternalDataLayerUID : UID)
463 Возвращает false
```

<a id="sym-1361854"></a>

## FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerHelper.cpp, строка 466 · function

```
const UExternalDataLayerAsset * FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject(const UObject * InContextObject)
```

AST · строки 466–482

```
468 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAssetContext = nullptr;
469 Если (InContextObject)
471   Записывает в ExternalDataLayerAssetContext значение Cast<UExternalDataLayerAsset>(InContextObject)
472   Если (!ExternalDataLayerAssetContext && InContextObject->Implements<UDataLayerInstanceProvider>())
474     Записывает в ExternalDataLayerAssetContext значение CastChecked<IDataLayerInstanceProvider>(InContextObject)->GetRootExternalDataLayerAsset()
476   Если (!ExternalDataLayerAssetContext && InContextObject->IsA<AActor>())
478     Записывает в ExternalDataLayerAssetContext значение CastChecked<AActor>(InContextObject)->GetExternalDataLayerAsset()
481 Возвращает ExternalDataLayerAssetContext
```

<a id="sym-1361855"></a>

## UExternalDataLayerInjectionPolicy::CanInject

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInjectionPolicy.cpp, строка 12 · function

```
bool UExternalDataLayerInjectionPolicy::CanInject(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient,FText * OutFailureReason) const
```

AST · строки 12–49

```
14 Объявляет — bool bOverrideCanInject = false;
15 Объявляет — const bool bOverrideInjectionPolicy = UExternalDataLayerEngineSubsystem::Get().CanInjectOverride(InWorld, InExternalDataLayerAsset, bOverrideCanInject);
18 Если (IsRunningCookCommandlet() || (bOverrideInjectionPolicy && bOverrideCanInject))
20   Если (!UExternalDataLayerEngineSubsystem::Get().IsExternalDataLayerAssetRegistered(InExternalDataLayerAsset, InClient))
22     Если (OutFailureReason)
24       Записывает в *OutFailureReason значение FText::Format(LOCTEXT("CantInjectNotRegisteredExternalDataLayerAsset", "External Data Layer Asset {0} not registered"), FText::FromString(InExternalDataLayerAsset->GetName()))
26     Возвращает false
30 Иначе
30   Если ((bOverrideInjectionPolicy && !bOverrideCanInject))
32     Если (OutFailureReason)
34       Записывает в *OutFailureReason значение FText::Format(LOCTEXT("CantInjectOverride", "External Data Layer Asset {0} rejected by custom injection logic"), FText::FromString(InExternalDataLayerAsset->GetName()))
36     Возвращает false
39   Иначе
39     Если (!UExternalDataLayerEngineSubsystem::Get().IsExternalDataLayerAssetActive(InExternalDataLayerAsset, InClient))
41       Если (OutFailureReason)
43         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("CantInjectNotActiveExternalDataLayerAsset", "External Data Layer Asset {0} not active"), FText::FromString(InExternalDataLayerAsset->GetName()))
45       Возвращает false
48 Возвращает true
```

<a id="sym-1361856"></a>

## UExternalDataLayerInstance::GetOuterWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 18 · function

```
UWorld * UExternalDataLayerInstance::GetOuterWorld() const
```

AST · строки 18–25

```
20 Ветка препроцессора — #if !WITH_EDITOR
22   Вызывает check(GetTypedOuter<URuntimeHashExternalStreamingObjectBase>())
24 Возвращает Super::GetOuterWorld()
```

<a id="sym-1361857"></a>

## UExternalDataLayerInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 27 · function

```
const UExternalDataLayerAsset * UExternalDataLayerInstance::GetExternalDataLayerAsset() const
```

AST · строки 27–30

```
29 Возвращает CastChecked<UExternalDataLayerAsset>(GetAsset())
```

<a id="sym-1361858"></a>

## UExternalDataLayerInstance::MakeName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 34 · function

```
FName UExternalDataLayerInstance::MakeName(const UDataLayerAsset * Asset)
```

AST · строки 34–38

```
36 Вызывает check(Asset->IsA<UExternalDataLayerAsset>())
37 Возвращает FName(FString::Format(TEXT("ExternalDataLayer_{0}"), { FGuid::NewGuid().ToString() }))
```

<a id="sym-1361859"></a>

## UExternalDataLayerInstance::GetDataLayerInstanceClass

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 40 · function

```
TSubclassOf<UDataLayerInstanceWithAsset> UExternalDataLayerInstance::GetDataLayerInstanceClass()
```

Возвращает результат UExternalDataLayerInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UExternalDataLayerInstance::StaticClass()
```

<a id="sym-1361860"></a>

## UExternalDataLayerInstance::GetDataLayerIconName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 45 · function

```
const TCHAR * UExternalDataLayerInstance::GetDataLayerIconName() const
```

AST · строки 45–49

```
47 Объявляет — static constexpr const TCHAR* DataLayerIconName = TEXT("DataLayer.External");
48 Возвращает DataLayerIconName
```

<a id="sym-1361861"></a>

## UExternalDataLayerInstance::OnCreated

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 51 · function

```
void UExternalDataLayerInstance::OnCreated(const UDataLayerAsset * Asset)
```

AST · строки 51–57

```
53 Вызывает check(Asset->IsA<UExternalDataLayerAsset>())
54 Вызывает Super::OnCreated(Asset)
56 Записывает в InitialRuntimeState значение EDataLayerRuntimeState::Activated
```

<a id="sym-1361862"></a>

## UExternalDataLayerInstance::CanUserAddActors

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 59 · function

```
bool UExternalDataLayerInstance::CanUserAddActors(FText * OutReason) const
```

AST · строки 59–71

```
61 Если (!Super::CanUserAddActors(OutReason))
63   Возвращает false
66 Если (OutReason)
68   Записывает в *OutReason значение LOCTEXT("UserCantAddActorsToExternalDataLayer", "Can't manually assign actors to External Data Layer.")
70 Возвращает false
```

<a id="sym-1361863"></a>

## UExternalDataLayerInstance::CanUserRemoveActors

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 73 · function

```
bool UExternalDataLayerInstance::CanUserRemoveActors(FText * OutReason) const
```

AST · строки 73–85

```
75 Если (!Super::CanUserRemoveActors(OutReason))
77   Возвращает false
80 Если (OutReason)
82   Записывает в *OutReason значение LOCTEXT("UserCantRemoveActorsFromExternalDataLayer", "Can't manually remove actors from External Data Layer.")
84 Возвращает false
```

<a id="sym-1361864"></a>

## UExternalDataLayerInstance::CanAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 87 · function

```
bool UExternalDataLayerInstance::CanAddActor(AActor * InActor,FText * OutReason) const
```

AST · строки 87–113

```
89 Если (!Super::CanAddActor(InActor, OutReason))
91   Возвращает false
94 Если (InActor->GetWorld() != GetWorld())
96   Если (OutReason)
98     Записывает в *OutReason значение LOCTEXT("CantAddActorExternalDataLayerInstanceLevelMismatch", "Actor level must match external data layer instance's level.")
100   Возвращает false
103 Если (!InActor->IsMainPackageActor())
105   Если (OutReason)
107     Записывает в *OutReason значение LOCTEXT("CantAddActorChildActorNotSupported", "Can't assign child actor to external data layer.")
109   Возвращает false
112 Возвращает true
```

<a id="sym-1361865"></a>

## UExternalDataLayerInstance::CanRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 115 · function

```
bool UExternalDataLayerInstance::CanRemoveActor(AActor * InActor,FText * OutReason) const
```

AST · строки 115–128

```
117 Если (!Super::CanRemoveActor(InActor, OutReason))
119   Возвращает false
123 Если (OutReason)
125   Записывает в *OutReason значение LOCTEXT("CantRemoveActorNotSupportedOnExternalDataLayer", "Can't remove external data layer asset.")
127 Возвращает false
```

<a id="sym-1361866"></a>

## UExternalDataLayerInstance::CanHaveChildDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 130 · function

```
bool UExternalDataLayerInstance::CanHaveChildDataLayerInstance(const UDataLayerInstance * InChildDataLayerInstance) const
```

AST · строки 130–143

```
132 Если (!Super::CanHaveChildDataLayerInstance(InChildDataLayerInstance))
134   Возвращает false
137 Если (GetDirectOuterWorldDataLayers() != InChildDataLayerInstance->GetDirectOuterWorldDataLayers())
139   Возвращает false
142 Возвращает true
```

<a id="sym-1361867"></a>

## UExternalDataLayerInstance::IsReadOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 145 · function

```
bool UExternalDataLayerInstance::IsReadOnly(FText * OutReason) const
```

AST · строки 145–178

```
147 Если (Super::IsReadOnly(OutReason))
149   Возвращает true
152 Объявляет — AWorldDataLayers* PersistentWorldDataLayers = GetDirectOuterWorldDataLayers();
153 Объявляет — UPackage* Package = PersistentWorldDataLayers ? PersistentWorldDataLayers->GetExternalPackage() : nullptr;
154 Если (!Package || Package->HasAnyPackageFlags(PKG_NewlyCreated))
156   Если (OutReason)
158     Записывает в *OutReason значение LOCTEXT("ExternalDataLayerInstanceReadOnlyNeedSave", "Unsaved external data layer instances are read-only.")
160   Возвращает true
164 Если (!bSkipCheckReadOnlyForSubLevels)
166   Объявляет — const UWorld* OwningWorld = PersistentWorldDataLayers ? PersistentWorldDataLayers->GetWorld() : nullptr;
167   Если (OwningWorld && !OwningWorld->PersistentLevel->IsCurrentLevel())
169     Если (OutReason)
171       Записывает в *OutReason значение LOCTEXT("ExternalDataLayerInstanceReadOnlySubLevel", "External data layer instances are not yet supported for sub-levels.")
173     Возвращает true
177 Возвращает false
```

<a id="sym-1361868"></a>

## UExternalDataLayerInstance::PerformAddActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 180 · function

```
bool UExternalDataLayerInstance::PerformAddActor(AActor * InActor) const
```

AST · строки 180–200

```
182 Если (const UExternalDataLayerAsset* ActorExternalDataLayer = InActor->GetExternalDataLayerAsset())
184   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Can't move actor %ls Package %ls from EDL %ls.", *GetDataLayerShortName(), *InActor->GetActorNameOrLabel(), *InActor->GetPackage()->GetName(), *ActorExternalDataLayer->GetName())
185   Возвращает false
188 Объявляет — const UExternalDataLayerAsset* ExternalDataLayer = GetExternalDataLayerAsset();
189 Вызывает check(ExternalDataLayer)
190 Если (FAssignActorDataLayer::AddDataLayerAsset(InActor, ExternalDataLayer))
192   Если (UExternalDataLayerManager::GetExternalDataLayerManager(GetOuterWorld())->ValidateOnActorExternalDataLayerAssetChanged(InActor))
194     Возвращает true
196   Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, ExternalDataLayer)
198 Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to add actor %ls to EDL %ls.", *GetDataLayerShortName(), *InActor->GetActorNameOrLabel(), *ExternalDataLayer->GetName())
199 Возвращает false
```

<a id="sym-1361869"></a>

## UExternalDataLayerInstance::PerformRemoveActor

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerInstance.cpp, строка 202 · function

```
bool UExternalDataLayerInstance::PerformRemoveActor(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–205

```
204 Возвращает false
```

<a id="sym-1361870"></a>

## UExternalDataLayerManager::UExternalDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 35 · function

```
UExternalDataLayerManager::UExternalDataLayerManager()
```

AST · строки 35–38

```
36 Инициализирует — : bIsInitialized(false) , bIsRunningGameOrInstancedWorldPartition(false)
38 Пустое тело функции.
```

<a id="sym-1361871"></a>

## UExternalDataLayerManager::Serialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 40 · function

```
void UExternalDataLayerManager::Serialize(FArchive & Ar)
```

AST · строки 40–50

```
42 Вызывает Super::Serialize(Ar)
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
47     Операция — Ar << ExternalStreamingObjects
```

<a id="sym-1361872"></a>

## UExternalDataLayerManager::Initialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 52 · function

```
void UExternalDataLayerManager::Initialize()
```

AST · строки 52–78

```
54 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
55 Объявляет — UWorld* OwningWorld = GetOuterUWorldPartition()->GetWorld();
57 Вызывает check(OuterWorld)
58 Вызывает check(OwningWorld)
62 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = OwningWorld->GetSubsystem<ULevelInstanceSubsystem>();
63 Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel) : nullptr)
65   Завершает вызов без значения
68 Объявляет — const bool bIsInstanced = (OuterWorld != OwningWorld);
69 Записывает в bIsRunningGameOrInstancedWorldPartition значение IsRunningGame() || bIsInstanced
70 Записывает в bIsInitialized значение true
72 Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
73 Вызывает ExternalDataLayerEngineSubsystem.OnExternalDataLayerAssetRegistrationStateChanged.AddUObject(this, &UExternalDataLayerManager::OnExternalDataLayerAssetRegistrationStateChanged)
74 Перебор — for (const auto& [ExternalDataLayerAsset, Owners] : ExternalDataLayerEngineSubsystem.GetRegisteredExternalDataLayerAssets())
76   Вызывает UpdateExternalDataLayerInjectionState(ExternalDataLayerAsset)
```

<a id="sym-1361873"></a>

## UExternalDataLayerManager::DeInitialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 80 · function

```
void UExternalDataLayerManager::DeInitialize()
```

AST · строки 80–104

```
82 Если (!IsInitialized())
84   Завершает вызов без значения
87 Объявляет — UExternalDataLayerEngineSubsystem& ExternalDataLayerEngineSubsystem = UExternalDataLayerEngineSubsystem::Get();
88 Вызывает ExternalDataLayerEngineSubsystem.OnExternalDataLayerAssetRegistrationStateChanged.RemoveAll(this)
89 Перебор — for (const auto& [ExternalDataLayerAsset, Owners] : ExternalDataLayerEngineSubsystem.GetRegisteredExternalDataLayerAssets())
91   Если (IsExternalDataLayerInjected(ExternalDataLayerAsset))
93     Вызывает RemoveExternalDataLayer(ExternalDataLayerAsset)
97 Ветка препроцессора — #if WITH_EDITOR
98   Вызывает check(InjectedExternalDataLayerAssets.IsEmpty())
99   Вызывает check(EDLContainerMap.IsEmpty())
100   Вызывает check(EDLWorldDataLayersMap.IsEmpty())
103 Записывает в bIsInitialized значение false
```

<a id="sym-1361874"></a>

## UExternalDataLayerManager::CanInjectExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 106 · function

```
bool UExternalDataLayerManager::CanInjectExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,FText * OutReason) const
```

AST · строки 106–157

```
108 Если (!InExternalDataLayerAsset)
110   Если (OutReason)
112     Записывает в *OutReason значение LOCTEXT("CantInjectExternalDataLayerAssetInvalidAsset", "Invalid External Data Layer.")
114   Возвращает false
117 Если (GetTypedOuter<UWorld>()->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
119   Если (OutReason)
121     Записывает в *OutReason значение LOCTEXT("CantInjectExternalDataLayerAssetWorldMustBeSaved", "World must be saved first.")
123   Возвращает false
126 Если (!IsInitialized())
128   Если (OutReason)
130     Если (GetTypedOuter<UWorldPartition>()->GetWorld() != GetTypedOuter<UWorld>())
132       Записывает в *OutReason значение LOCTEXT("CantInjectExternalDataLayerAssetSubLevelsNotSupported", "External Data Layers are not yet supported for sub-levels.")
134     Иначе
136       Записывает в *OutReason значение LOCTEXT("CantInjectExternalDataLayerAssetNotSupported", "External Data Layers are not supported.")
139   Возвращает false
142 Если (GetExternalDataLayerInstance(InExternalDataLayerAsset))
144   Если (OutReason)
146     Записывает в *OutReason значение LOCTEXT("CantInjectExternalDataLayerAssetAlreadyAdded", "External Data Layer is already added.")
148   Возвращает false
151 Если (!UExternalDataLayerEngineSubsystem::Get().CanWorldInjectExternalDataLayerAsset(GetWorld(), InExternalDataLayerAsset, OutReason))
153   Возвращает false
156 Возвращает true
```

<a id="sym-1361875"></a>

## UExternalDataLayerManager::RegisterExternalStreamingObjectForGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 159 · function

```
bool UExternalDataLayerManager::RegisterExternalStreamingObjectForGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 159–218

```
161 Вызывает check(GetTypedOuter<UWorld>()->IsGameWorld())
162 Ветка препроцессора — #if !WITH_EDITOR
163   Вызывает check(InExternalDataLayerAsset)
164   Если (ExternalStreamingObjects.Contains(InExternalDataLayerAsset))
166     Вызывает UE_LOGF(LogWorldPartition, Warning, "[EDL: %ls] External streaming object already registered.", *InExternalDataLayerAsset->GetName())
167     Возвращает false
172   Объявляет — const FString ExternalStreamingObjectPackagePath = GetExternalStreamingObjectPackagePath(InExternalDataLayerAsset);
173   Если (!FPackageName::DoesPackageExist(ExternalStreamingObjectPackagePath))
175     Возвращает false
179   Объявляет — UPackage* DestPackage = nullptr;
180   Объявляет — FLinkerInstancingContext InstancingContext;
181   Объявляет — FString SourceWorldPath, RemappedWorldPath;
182   Если (GetTypedOuter<UWorld>()->GetSoftObjectPathMapping(SourceWorldPath, RemappedWorldPath))
184     Объявляет — FString Source = FTopLevelAssetPath(SourceWorldPath).GetPackageName().ToString();
185     Объявляет — FString Remapped = FTopLevelAssetPath(RemappedWorldPath).GetPackageName().ToString();
186     Вызывает InstancingContext.AddPackageMapping(FName(Source), FName(Remapped))
187     Объявляет — int32 Index = UE::String::FindFirst(Remapped, Source, ESearchCase::IgnoreCase);
188     Если (Index != INDEX_NONE)
190       Объявляет — const FString Suffix = Remapped.RightChop(Index + Source.Len());
191       Объявляет — const FString RemappedExternalStreamingObjectPackagePath = ExternalStreamingObjectPackagePath + Suffix;
192       Записывает в DestPackage значение CreatePackage(*RemappedExternalStreamingObjectPackagePath)
196   Объявляет — UPackage* ExternalStreamingObjectPackage = LoadPackage(DestPackage, *ExternalStreamingObjectPackagePath, LOAD_Quiet | LOAD_NoWarn, nullptr, &InstancingContext);
197   Если (!ExternalStreamingObjectPackage)
199     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] No external streaming object found.", *InExternalDataLayerAsset->GetName())
200     Возвращает false
203   Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = Cast<URuntimeHashExternalStreamingObjectBase>((UObject*)FindObjectWithOuter(ExternalStreamingObjectPackage, URuntimeHashExternalStreamingObjectBase::StaticClass()));
205   Если (!ExternalStreamingObject)
207     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] No external streaming object found in package %ls.", *InExternalDataLayerAsset->GetName(), *ExternalStreamingObjectPackagePath)
208     Возвращает false
212   Вызывает check(ExternalStreamingObject->GetOuterWorld() == GetTypedOuter<UWorld>())
213   Вызывает check(ExternalStreamingObject->GetOwningWorld() == GetOuterUWorldPartition()->GetWorld())
215   Вызывает ExternalStreamingObjects.Emplace(InExternalDataLayerAsset, ExternalStreamingObject)
217 Возвращает true
```

<a id="sym-1361876"></a>

## UExternalDataLayerManager::UnregisterExternalStreamingObjectForGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 220 · function

```
bool UExternalDataLayerManager::UnregisterExternalStreamingObjectForGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 220–239

```
222 Вызывает check(GetTypedOuter<UWorld>()->IsGameWorld())
223 Ветка препроцессора — #if !WITH_EDITOR
224   Вызывает check(InExternalDataLayerAsset)
225   Если (!ExternalStreamingObjects.Contains(InExternalDataLayerAsset))
227     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] External streaming object not registered.", *InExternalDataLayerAsset->GetName())
228     Возвращает false
230   Вызывает ExternalStreamingObjects.Remove(InExternalDataLayerAsset)
231   Ветка препроцессора — #else
232     Объявляет — UWorldPartition* OuterWorldPartition = GetOuterUWorldPartition();
233     Если ((OuterWorldPartition->InitState == EWorldPartitionInitState::Uninitializing) && IsRunningGameOrInstancedWorldPartition())
235       Вызывает ExternalStreamingObjects.Remove(InExternalDataLayerAsset)
238 Возвращает true
```

<a id="sym-1361877"></a>

## IsUndoRedoInProgress

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 241 · function

```
bool IsUndoRedoInProgress()
```

AST · строки 241–248

```
243 Ветка препроцессора — #if WITH_EDITORONLY_DATA
244   Возвращает GIsTransacting
245   Ветка препроцессора — #else
246     Возвращает false
```

<a id="sym-1361878"></a>

## UExternalDataLayerManager::IsExternalDataLayerInjected

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 250 · function

```
bool UExternalDataLayerManager::IsExternalDataLayerInjected(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 250–279

```
252 Ветка препроцессора — #if WITH_EDITOR
253   Если (!GetTypedOuter<UWorld>()->IsGameWorld() || IsRunningGameOrInstancedWorldPartition())
255     Возвращает InjectedExternalDataLayerAssets.Contains(InExternalDataLayerAsset)
259 Если (GetTypedOuter<UWorld>()->IsGameWorld())
261   Объявляет — const TObjectPtr<URuntimeHashExternalStreamingObjectBase>* ExternalStreamingObjectPtr = ExternalStreamingObjects.Find(InExternalDataLayerAsset);
262   Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = ExternalStreamingObjectPtr ? ExternalStreamingObjectPtr->Get() : nullptr;
263   Если (ExternalStreamingObject)
265     Объявляет — UWorld* InjectedWorld = GetTypedOuter<UWorld>();
266     Вызывает check(InjectedWorld->IsGameWorld())
267     Вызывает check(InjectedWorld == ExternalStreamingObject->GetOuterWorld())
269     Объявляет — UWorldPartition* WorldPartition = InjectedWorld->GetWorldPartition();
270     Если (WorldPartition->IsExternalStreamingObjectInjected(ExternalStreamingObject))
272       Объявляет — const AWorldDataLayers* WorldDataLayers = InjectedWorld->GetWorldDataLayers();
273       Возвращает WorldDataLayers && WorldDataLayers->GetExternalDataLayerInstance(InExternalDataLayerAsset)
278 Возвращает false
```

<a id="sym-1361879"></a>

## UExternalDataLayerManager::InjectExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 281 · function

```
bool UExternalDataLayerManager::InjectExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 281–320

```
283 Вызывает check(IsInitialized())
284 Вызывает check(InExternalDataLayerAsset)
287 Объявляет — UExternalDataLayerInstance* ExistingExternalDataLayerInstance = GetExternalDataLayerInstance(InExternalDataLayerAsset);
288 Если (ExistingExternalDataLayerInstance && !IsUndoRedoInProgress())
290   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL %ls] External Data Layer already added.", *InExternalDataLayerAsset->GetName())
291   Возвращает false
294 Ветка препроцессора — #if WITH_EDITOR
295   Если (!GetTypedOuter<UWorld>()->IsGameWorld() || IsRunningGameOrInstancedWorldPartition())
297     Если (!RegisterExternalDataLayerActorDescContainer(InExternalDataLayerAsset))
299       Возвращает false
302     Если (IsRunningGameOrInstancedWorldPartition() && ExternalStreamingObjects.Num() && !InjectIntoGameWorld(InExternalDataLayerAsset))
304       Возвращает false
306     Возвращает true
310 Если (GetTypedOuter<UWorld>()->IsGameWorld())
312   Если (!RegisterExternalStreamingObjectForGameWorld(InExternalDataLayerAsset))
314     Возвращает false
316   Возвращает InjectIntoGameWorld(InExternalDataLayerAsset)
319 Возвращает true
```

<a id="sym-1361880"></a>

## UExternalDataLayerManager::InjectIntoGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 322 · function

```
bool UExternalDataLayerManager::InjectIntoGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 322–380

```
324 Вызывает check(GetTypedOuter<UWorld>()->IsGameWorld())
326 Объявляет — TObjectPtr<URuntimeHashExternalStreamingObjectBase>* ExternalStreamingObjectPtr = ExternalStreamingObjects.Find(InExternalDataLayerAsset);
327 Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = ExternalStreamingObjectPtr ? ExternalStreamingObjectPtr->Get() : nullptr;
328 Если (!ExternalStreamingObject)
330   Вызывает UE_LOGF(LogWorldPartition, Log, "[EDL: %ls] No external streaming object found. No content will be injected.", *InExternalDataLayerAsset->GetName())
331   Возвращает false
334 Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = ExternalStreamingObject->GetRootExternalDataLayerInstance();
335 Вызывает check(ExternalDataLayerInstance)
336 Вызывает check(ExternalDataLayerInstance->GetOuter() == ExternalStreamingObject)
337 Вызывает check(ExternalDataLayerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset)
339 Объявляет — UWorld* InjectedWorld = GetTypedOuter<UWorld>();
340 Вызывает check(InjectedWorld->IsGameWorld())
341 Вызывает check(InjectedWorld == ExternalStreamingObject->GetOuterWorld())
343 Вызывает ExternalStreamingObject->OnStreamingObjectLoaded(InjectedWorld)
345 Объявляет — UWorldPartition* WorldPartition = InjectedWorld->GetWorldPartition();
346 Объявляет — AWorldDataLayers* WorldDataLayers = InjectedWorld->GetWorldDataLayers();
347 Если (!WorldDataLayers)
349   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Injection failed : No WorldDataLayers found for World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
350   Возвращает false
353 Ветка препроцессора — #if WITH_EDITOR
356   Если (UExternalDataLayerInstance* ExistingExternalDataLayerInstance = WorldDataLayers->GetExternalDataLayerInstance(InExternalDataLayerAsset))
358     Объявляет — AWorldDataLayers* OuterWorldDataLayers = ExistingExternalDataLayerInstance->GetDirectOuterWorldDataLayers();
359     Вызывает check(OuterWorldDataLayers)
360     Вызывает verify(WorldDataLayers->RemoveExternalDataLayerInstance(ExistingExternalDataLayerInstance))
364 Если (!WorldDataLayers->AddExternalDataLayerInstance(ExternalDataLayerInstance))
366   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Injection failed : Adding External Data Layer failed for World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
367   Возвращает false
370 Если (!WorldPartition->InjectExternalStreamingObject(ExternalStreamingObject))
373   Вызывает verify(WorldDataLayers->RemoveExternalDataLayerInstance(ExternalDataLayerInstance))
374   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Injection failed : Injecting external streaming object failed for World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
375   Возвращает false
378 Вызывает UE_LOGF(LogWorldPartition, Log, "[EDL: %ls] Injection succeeded for World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
379 Возвращает true
```

<a id="sym-1361881"></a>

## UExternalDataLayerManager::RemoveFromGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 382 · function

```
bool UExternalDataLayerManager::RemoveFromGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 382–431

```
384 Вызывает check(GetTypedOuter<UWorld>()->IsGameWorld())
385 Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = GetExternalDataLayerInstance(InExternalDataLayerAsset);
386 Если (!ExternalDataLayerInstance)
388   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to find External Data Layer Instance.", *InExternalDataLayerAsset->GetName())
389   Возвращает false
392 Объявляет — bool bSuccess = true;
393 Объявляет — TObjectPtr<URuntimeHashExternalStreamingObjectBase>* ExternalStreamingObjectPtr = ExternalStreamingObjects.Find(InExternalDataLayerAsset);
394 Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = ExternalStreamingObjectPtr ? ExternalStreamingObjectPtr->Get() : nullptr;
395 Если (!ExternalStreamingObject)
397   Ветка препроцессора — #if WITH_EDITOR
399     Если (IsRunningGameOrInstancedWorldPartition())
401       Возвращает true
404   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to find external streaming object.", *InExternalDataLayerAsset->GetName())
405   Записывает в bSuccess значение false
407 Иначе
409   Объявляет — UWorld* InjectedWorld = GetTypedOuter<UWorld>();
410   Вызывает check(InjectedWorld->IsGameWorld())
411   Вызывает check(InjectedWorld == ExternalStreamingObject->GetOuterWorld())
413   Объявляет — UWorldPartition* WorldPartition = InjectedWorld->GetWorldPartition();
414   Если (!WorldPartition->RemoveExternalStreamingObject(ExternalStreamingObject))
416     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to remove external streaming object from World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
417     Записывает в bSuccess значение false
420   Объявляет — UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
421   Объявляет — AWorldDataLayers* WorldDataLayers = DataLayerManager->GetWorldDataLayers();
422   Если (!WorldDataLayers || !WorldDataLayers->RemoveExternalDataLayerInstance(ExternalDataLayerInstance))
424     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to remove External Data Layer from World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
425     Записывает в bSuccess значение false
428   Вызывает UE_CLOGF(bSuccess, LogWorldPartition, Log, "[EDL: %ls] Successfully removed from World %ls.", *InExternalDataLayerAsset->GetName(), *InjectedWorld->GetName())
430 Возвращает bSuccess
```

<a id="sym-1361882"></a>

## UExternalDataLayerManager::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 433 · function

```
FString UExternalDataLayerManager::GetExternalDataLayerLevelRootPath(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 433–440

```
435 Вызывает check(InExternalDataLayerAsset)
436 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
437 Объявляет — const UPackage* OuterWorldPackage = OuterWorld->GetPackage();
438 Объявляет — const FString OuterWorldPackageName = OuterWorldPackage->GetLoadedPath().GetPackageFName().IsNone() ? OuterWorldPackage->GetName() : OuterWorldPackage->GetLoadedPath().GetPackageName();
439 Возвращает FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(InExternalDataLayerAsset, OuterWorldPackageName)
```

<a id="sym-1361883"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectPackagePath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 442 · function

```
FString UExternalDataLayerManager::GetExternalStreamingObjectPackagePath(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 442–445

```
444 Возвращает GetExternalDataLayerLevelRootPath(InExternalDataLayerAsset) + TEXT("/") + FWorldPartitionCookPackage::GetGeneratedFolderName() + TEXT("/") + FExternalDataLayerHelper::GetExternalStreamingObjectPackageName(InExternalDataLayerAsset)
```

<a id="sym-1361884"></a>

## UExternalDataLayerManager::RemoveExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 447 · function

```
bool UExternalDataLayerManager::RemoveExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 447–471

```
449 Объявляет — bool bSuccess = true;
450 Вызывает check(IsInitialized())
451 Вызывает check(InExternalDataLayerAsset)
452 Если (GetTypedOuter<UWorld>()->IsGameWorld())
454   Записывает в bSuccess значение RemoveFromGameWorld(InExternalDataLayerAsset)
455   Если (!UnregisterExternalStreamingObjectForGameWorld(InExternalDataLayerAsset))
457     Записывает в bSuccess значение false
459   Вызывает UE_CLOGF(!bSuccess, LogWorldPartition, Error, "[EDL: %ls] Failed to find External Data Layer in the world.", *InExternalDataLayerAsset->GetName())
461 Ветка препроцессора — #if WITH_EDITOR
462   Если (!GetTypedOuter<UWorld>()->IsGameWorld() || IsRunningGameOrInstancedWorldPartition())
464     Если (!UnregisterExternalDataLayerActorDescContainer(InExternalDataLayerAsset))
466       Записывает в bSuccess значение false
470 Возвращает bSuccess
```

<a id="sym-1361885"></a>

## UExternalDataLayerManager::GetDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 473 · function

```
UDataLayerManager & UExternalDataLayerManager::GetDataLayerManager() const
```

Границы Ctags · строки 473–479

```
475 Объявляет — UWorldPartition* OuterWorldPartition = GetOuterUWorldPartition();
476 Объявляет — UDataLayerManager* DataLayerManager = OuterWorldPartition->GetDataLayerManager();
477 Вызывает check(DataLayerManager)
478 Возвращает *DataLayerManager
```

<a id="sym-1361886"></a>

## UExternalDataLayerManager::GetExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 481 · function

```
UExternalDataLayerInstance * UExternalDataLayerManager::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 481–486

```
483 Объявляет — AWorldDataLayers* WorldDataLayers = GetDataLayerManager().GetWorldDataLayers();
484 Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = WorldDataLayers ? WorldDataLayers->GetExternalDataLayerInstance(InExternalDataLayerAsset) : nullptr;
485 Возвращает ExternalDataLayerInstance
```

<a id="sym-1361887"></a>

## UExternalDataLayerManager::GetExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 488 · function

```
const UExternalDataLayerInstance * UExternalDataLayerManager::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 488–491

```
490 Возвращает const_cast<UExternalDataLayerManager*>(this)->GetExternalDataLayerInstance(InExternalDataLayerAsset)
```

<a id="sym-1361888"></a>

## UExternalDataLayerManager::OnExternalDataLayerAssetRegistrationStateChanged

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 493 · function

```
void UExternalDataLayerManager::OnExternalDataLayerAssetRegistrationStateChanged(const UExternalDataLayerAsset * InExternalDataLayerAsset,EExternalDataLayerRegistrationState InOldState,EExternalDataLayerRegistrationState InNewState)
```

AST · строки 493–500

```
496 Если (!IsUndoRedoInProgress())
498   Вызывает UpdateExternalDataLayerInjectionState(InExternalDataLayerAsset)
```

<a id="sym-1361889"></a>

## UExternalDataLayerManager::UpdateExternalDataLayerInjectionState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 502 · function

```
void UExternalDataLayerManager::UpdateExternalDataLayerInjectionState(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 502–520

```
504 Вызывает check(InExternalDataLayerAsset)
505 Вызывает check(IsInitialized())
507 Объявляет — const bool bShouldInject = UExternalDataLayerEngineSubsystem::Get().CanWorldInjectExternalDataLayerAsset(GetWorld(), InExternalDataLayerAsset);
508 Объявляет — const bool bIsInjected = IsExternalDataLayerInjected(InExternalDataLayerAsset);
509 Если (bShouldInject != bIsInjected)
511   Если (bShouldInject)
513     Вызывает InjectExternalDataLayer(InExternalDataLayerAsset)
515   Иначе
517     Вызывает RemoveExternalDataLayer(InExternalDataLayerAsset)
```

<a id="sym-1361890"></a>

## UExternalDataLayerManager::GetActorEditorContextCurrentExternalDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 524 · function

```
const UExternalDataLayerAsset * UExternalDataLayerManager::GetActorEditorContextCurrentExternalDataLayer() const
```

AST · строки 524–534

```
526 Перебор — for (UDataLayerInstance* DataLayerInstance : GetDataLayerManager().GetActorEditorContextDataLayers())
528   Если (UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance))
530     Возвращает ExternalDataLayerInstance->GetExternalDataLayerAsset()
533 Возвращает nullptr
```

<a id="sym-1361891"></a>

## UExternalDataLayerManager::GetMatchingExternalDataLayerAssetForObjectPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 536 · function

```
const UExternalDataLayerAsset * UExternalDataLayerManager::GetMatchingExternalDataLayerAssetForObjectPath(const FSoftObjectPath & InObjectPath) const
```

AST · строки 536–576

```
538 Объявляет — const FName MountPoint = FPackageName::GetPackageMountPoint(InObjectPath.ToString());
540 Объявляет — FExternalDataLayerUID ExternalDataLayerUIDFromPackage;
541 Вызывает FExternalDataLayerHelper::IsExternalDataLayerPath(InObjectPath.ToString(), &ExternalDataLayerUIDFromPackage)
544 Объявляет — TArray<const UExternalDataLayerAsset*> Candidates;
545 Перебор — for (const UExternalDataLayerAsset* ExternalDataLayerAsset : InjectedExternalDataLayerAssets)
548   Если (ExternalDataLayerUIDFromPackage.IsValid() && (ExternalDataLayerUIDFromPackage == ExternalDataLayerAsset->GetUID()))
550     Вызывает check(FPackageName::GetPackageMountPoint(ExternalDataLayerAsset->GetPackage()->GetName()) == MountPoint)
551     Возвращает ExternalDataLayerAsset
554   Если (FPackageName::GetPackageMountPoint(ExternalDataLayerAsset->GetPackage()->GetName()) == MountPoint)
556     Вызывает Candidates.Add(ExternalDataLayerAsset)
560 Если (Candidates.Num())
562   Если (Candidates.Num() > 1)
565     Объявляет — const UExternalDataLayerAsset* Current = GetActorEditorContextCurrentExternalDataLayer();
566     Если (Candidates.Contains(Current))
568       Возвращает Current
572   Возвращает Candidates[0]
575 Возвращает nullptr
```

<a id="sym-1361892"></a>

## UExternalDataLayerManager::PreEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 578 · function

```
void UExternalDataLayerManager::PreEditUndo()
```

AST · строки 578–588

```
580 Вызывает Super::PreEditUndo()
582 Если (!IsInitialized())
584   Завершает вызов без значения
587 Записывает в PreEditUndoExternalDataLayerAssets значение InjectedExternalDataLayerAssets
```

<a id="sym-1361893"></a>

## UExternalDataLayerManager::PostEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 590 · function

```
void UExternalDataLayerManager::PostEditUndo()
```

AST · строки 590–624

```
592 Вызывает Super::PostEditUndo()
594 Если (!IsInitialized())
596   Завершает вызов без значения
600 Объявляет — TSet<TObjectPtr<const UExternalDataLayerAsset>> PostEditUndoExternalDataLayerAssets = InjectedExternalDataLayerAssets;
601 Объявляет — TSet<TObjectPtr<const UExternalDataLayerAsset>> AddedExternalDataLayerAssets = PostEditUndoExternalDataLayerAssets.Difference(PreEditUndoExternalDataLayerAssets);
602 Объявляет — TSet<TObjectPtr<const UExternalDataLayerAsset>> RemovedExternalDataLayerAssets = PreEditUndoExternalDataLayerAssets.Difference(PostEditUndoExternalDataLayerAssets);
603 Объявляет — const UExternalDataLayerEngineSubsystem::FRegisteredExternalDataLayerAssetMap& RegisteredExternalDataLayerAssets = UExternalDataLayerEngineSubsystem::Get().GetRegisteredExternalDataLayerAssets();
606 Перебор — for (const TObjectPtr<const UExternalDataLayerAsset>& AddedExternalDataLayerAsset : AddedExternalDataLayerAssets)
608   Если (RegisteredExternalDataLayerAssets.Contains(AddedExternalDataLayerAsset))
610     Вызывает InjectExternalDataLayer(AddedExternalDataLayerAsset)
615 Перебор — for (const TObjectPtr<const UExternalDataLayerAsset>& RemovedExternalDataLayerAsset : RemovedExternalDataLayerAssets)
617   Если (RegisteredExternalDataLayerAssets.Contains(RemovedExternalDataLayerAsset))
619     Вызывает RemoveExternalDataLayer(RemovedExternalDataLayerAsset)
623 Вызывает PreEditUndoExternalDataLayerAssets.Empty()
```

<a id="sym-1361894"></a>

## UExternalDataLayerManager::PrepareEditorGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 626 · function

```
void UExternalDataLayerManager::PrepareEditorGameWorld()
```

AST · строки 626–635

```
628 Если (IsRunningGameOrInstancedWorldPartition())
630   Перебор — for (const TObjectPtr<const UExternalDataLayerAsset>& ExternalDataLayerAsset : InjectedExternalDataLayerAssets)
632     Вызывает InjectIntoGameWorld(ExternalDataLayerAsset)
```

<a id="sym-1361895"></a>

## UExternalDataLayerManager::ShutdownEditorGameWorld

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 637 · function

```
void UExternalDataLayerManager::ShutdownEditorGameWorld()
```

AST · строки 637–645

```
641 Если (!GetTypedOuter<UWorld>()->IsGameWorld())
643   Вызывает ExternalStreamingObjects.Empty()
```

<a id="sym-1361896"></a>

## UExternalDataLayerManager::GetCellForCookPackage

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 647 · function

```
UWorldPartitionRuntimeCell * UExternalDataLayerManager::GetCellForCookPackage(const FString & InCookPackageName) const
```

AST · строки 647–656

```
649 Объявляет — UWorldPartitionRuntimeCell* FoundCell = nullptr;
650 Вызывает ForEachExternalStreamingObjects([&FoundCell, &InCookPackageName](URuntimeHashExternalStreamingObjectBase* StreamingObject) { FoundCell = StreamingObject->GetCellForCookPackage(InCookPackageName); return !FoundCell; })
655 Возвращает FoundCell
```

<a id="sym-1361897"></a>

## UExternalDataLayerManager::GetCellForCookPackage::__anona73367e40102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 651 · function

```
UExternalDataLayerManager::GetCellForCookPackage::__anona73367e40102(URuntimeHashExternalStreamingObjectBase* StreamingObject)
```

Лямбда AST · строки 651–654

```
650 Захват лямбды — [&FoundCell, &InCookPackageName]
652 Записывает в FoundCell значение StreamingObject->GetCellForCookPackage(InCookPackageName)
653 Возвращает !FoundCell
```

<a id="sym-1361898"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 658 · function

```
URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage(const FString & InCookPackageName) const
```

AST · строки 658–670

```
660 Объявляет — URuntimeHashExternalStreamingObjectBase* FoundStreamingObject = nullptr;
661 Вызывает ForEachExternalStreamingObjects([&FoundStreamingObject, &InCookPackageName](URuntimeHashExternalStreamingObjectBase* StreamingObject) { if (StreamingObject->GetPackageNameToCreate() == InCookPackageName) { FoundStreamingObject = StreamingObject; } return !FoundStreamingObject; })
669 Возвращает FoundStreamingObject
```

<a id="sym-1361899"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage::__anona73367e40202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 662 · function

```
UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage::__anona73367e40202(URuntimeHashExternalStreamingObjectBase* StreamingObject)
```

Лямбда AST · строки 662–668

```
661 Захват лямбды — [&FoundStreamingObject, &InCookPackageName]
663 Если (StreamingObject->GetPackageNameToCreate() == InCookPackageName)
665   Записывает в FoundStreamingObject значение StreamingObject
667 Возвращает !FoundStreamingObject
```

<a id="sym-1361900"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 672 · function

```
UActorDescContainerInstance * UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 672–735

```
674 Вызывает check(InExternalDataLayerAsset)
675 Объявляет — UWorldPartition* OuterWorldPartition = GetOuterUWorldPartition();
676 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
677 Объявляет — const UPackage* OuterWorldPackage = OuterWorld->GetPackage();
678 Объявляет — const FString OuterWorldPackageName = OuterWorldPackage->GetLoadedPath().GetPackageFName().IsNone() ? OuterWorldPackage->GetName() : OuterWorldPackage->GetLoadedPath().GetPackageName();
679 Объявляет — const FString ContainerRootPath = GetExternalDataLayerLevelRootPath(InExternalDataLayerAsset);
681 Объявляет — const FSoftObjectPath ExternalDataLayerAssetSoftObjectPath(InExternalDataLayerAsset);
682 Объявляет — UActorDescContainerInstance::FInitializeParams InitParams(*ContainerRootPath);
683 Записывает в InitParams.ExternalDataLayerAsset значение InExternalDataLayerAsset
684 Записывает в InitParams.FilterActorDescFunc значение [this, InExternalDataLayerAsset, &ExternalDataLayerAssetSoftObjectPath](const FWorldPartitionActorDesc* ActorDesc) { // Aside from the WorldDataLayer all actor in this containers should be on the ExternalDataLayerAsset if ((ActorDesc->GetExternalDataLayerAsset() != ExternalDataLayerAssetSoftObjectPath) && !ActorDesc->GetActorNativeClass()->IsChildOf<AWorldDataLayers>()) { UE_LOGF(LogWorldPartition, Warning, "[EDL %ls] Actor Desc %ls External Data Layer '%ls' doesn't match its container External Data Layer '%ls'.", *InExternalDataLayerAsset->GetName(), *ActorDesc->GetActorPackage().ToString(), *ActorDesc->GetExternalDataLayerAsset().GetAssetPath().ToString(), *ExternalDataLayerAssetSoftObjectPath.GetAssetPath().ToString()); return false; } return true; }
699 Объявляет — FWorldPartitionReference WDLReference;
700 Записывает в InitParams.OnInitializedFunc значение [InExternalDataLayerAsset, OuterWorld, &WDLReference, OuterWorldPartition, this](UActorDescContainerInstance* ActorDescContainerInstance) { check(ActorDescContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset); // Find ExternalDataLayerInstance for this container (for container newly created, use FindObject - see GetWorldDataLayers) WDLReference = UDataLayerManager::LoadWorldDataLayersActor(ActorDescContainerInstance); AWorldDataLayers* WorldDataLayers = WDLReference.IsLoaded() ? CastChecked<AWorldDataLayers>(WDLReference.GetActor()) : GetWorldDataLayers(InExternalDataLayerAsset); if (WorldDataLayers) { WorldDataLayers->OnDataLayerManagerInitialized(); } if (UExternalDataLayerInstance* ExternalDataLayerInstance = WorldDataLayers ? WorldDataLayers->GetExternalDataLayerInstance(InExternalDataLayerAsset) : nullptr) { // Register the ExternalDataLayerInstance (adds it to the DLManager's transient EDLInstances) if (RegisterExternalDataLayerInstance(ExternalDataLayerInstance)) { Modify(false); InjectedExternalDataLayerAssets.Add(InExternalDataLayerAsset); EDLContainerMap.Add(InExternalDataLayerAsset, ActorDescContainerInstance); EDLWorldDataLayersMap.Add(InExternalDataLayerAsset, WDLReference); } } }
724 Если (UActorDescContainerInstance* ActorDescContainerInstance = OuterWorldPartition->RegisterActorDescContainerInstance(InitParams))
727   Если (GetExternalDataLayerInstance(InExternalDataLayerAsset))
729     Возвращает ActorDescContainerInstance
731   Вызывает WDLReference.Reset()
732   Вызывает OuterWorldPartition->UnregisterActorDescContainerInstance(ActorDescContainerInstance)
734 Возвращает nullptr
```

<a id="sym-1361901"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer::__anona73367e40302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 685 · function

```
UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer::__anona73367e40302(const FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 685–697

```
684 Захват лямбды — [this, InExternalDataLayerAsset, &ExternalDataLayerAssetSoftObjectPath]
687 Если ((ActorDesc->GetExternalDataLayerAsset() != ExternalDataLayerAssetSoftObjectPath) && !ActorDesc->GetActorNativeClass()->IsChildOf<AWorldDataLayers>())
689   Вызывает UE_LOGF(LogWorldPartition, Warning, "[EDL %ls] Actor Desc %ls External Data Layer '%ls' doesn't match its container External Data Layer '%ls'.", *InExternalDataLayerAsset->GetName(), *ActorDesc->GetActorPackage().ToString(), *ActorDesc->GetExternalDataLayerAsset().GetAssetPath().ToString(), *ExternalDataLayerAssetSoftObjectPath.GetAssetPath().ToString())
694   Возвращает false
696 Возвращает true
```

<a id="sym-1361902"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer::__anona73367e40402

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 701 · function

```
UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer::__anona73367e40402(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 701–722

```
700 Захват лямбды — [InExternalDataLayerAsset, OuterWorld, &WDLReference, OuterWorldPartition, this]
702 Вызывает check(ActorDescContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset)
705 Записывает в WDLReference значение UDataLayerManager::LoadWorldDataLayersActor(ActorDescContainerInstance)
706 Объявляет — AWorldDataLayers* WorldDataLayers = WDLReference.IsLoaded() ? CastChecked<AWorldDataLayers>(WDLReference.GetActor()) : GetWorldDataLayers(InExternalDataLayerAsset);
707 Если (WorldDataLayers)
709   Вызывает WorldDataLayers->OnDataLayerManagerInitialized()
711 Если (UExternalDataLayerInstance* ExternalDataLayerInstance = WorldDataLayers ? WorldDataLayers->GetExternalDataLayerInstance(InExternalDataLayerAsset) : nullptr)
714   Если (RegisterExternalDataLayerInstance(ExternalDataLayerInstance))
716     Вызывает Modify(false)
717     Вызывает InjectedExternalDataLayerAssets.Add(InExternalDataLayerAsset)
718     Вызывает EDLContainerMap.Add(InExternalDataLayerAsset, ActorDescContainerInstance)
719     Вызывает EDLWorldDataLayersMap.Add(InExternalDataLayerAsset, WDLReference)
```

<a id="sym-1361903"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 737 · function

```
bool UExternalDataLayerManager::RegisterExternalDataLayerInstance(UExternalDataLayerInstance * InExternalDataLayerInstance)
```

AST · строки 737–757

```
739 Вызывает check(InExternalDataLayerInstance)
740 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = InExternalDataLayerInstance->GetExternalDataLayerAsset();
741 Вызывает check(ExternalDataLayerAsset)
743 Объявляет — UExternalDataLayerInstance* ExistingExternalDataLayerInstance = GetExternalDataLayerInstance(ExternalDataLayerAsset);
745 Вызывает ensure(!ExistingExternalDataLayerInstance || IsUndoRedoInProgress())
746 Если (!ExistingExternalDataLayerInstance)
748   Объявляет — AWorldDataLayers* WorldDataLayers = GetDataLayerManager().GetWorldDataLayers();
749   Если (!WorldDataLayers || !WorldDataLayers->AddExternalDataLayerInstance(InExternalDataLayerInstance))
751     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL %ls] Failed to register External Data Layer Instance.", *ExternalDataLayerAsset->GetName())
752     Возвращает false
756 Возвращает true
```

<a id="sym-1361904"></a>

## UExternalDataLayerManager::UnregisterExternalDataLayerActorDescContainer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 759 · function

```
bool UExternalDataLayerManager::UnregisterExternalDataLayerActorDescContainer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 759–811

```
761 Вызывает Modify(false)
762 Вызывает check(!GetTypedOuter<UWorld>()->IsGameWorld() || IsRunningGameOrInstancedWorldPartition())
763 Вызывает check(InExternalDataLayerAsset)
766 Объявляет — FExternalDataLayerContainerMap::ValueType* ActorDescContainerInstancePtr = EDLContainerMap.Find(InExternalDataLayerAsset);
767 Объявляет — UActorDescContainerInstance* ActorDescContainerInstance = ActorDescContainerInstancePtr ? ActorDescContainerInstancePtr->Get() : nullptr;
768 Вызывает ensure(ActorDescContainerInstance || !InjectedExternalDataLayerAssets.Contains(InExternalDataLayerAsset))
771 Вызывает EDLContainerMap.Remove(InExternalDataLayerAsset)
772 Вызывает EDLWorldDataLayersMap.Remove(InExternalDataLayerAsset)
773 Вызывает InjectedExternalDataLayerAssets.Remove(InExternalDataLayerAsset)
775 Объявляет — bool bSuccess = true;
776 Если (ActorDescContainerInstance)
779   Объявляет — UWorldPartition* WorldPartition = ActorDescContainerInstance->GetOuterWorldPartition();
780   Если (!WorldPartition || !WorldPartition->UnregisterActorDescContainerInstance(ActorDescContainerInstance))
782     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to unregister the ActorDescContainer of this External Data Layer.", *InExternalDataLayerAsset->GetName())
783     Записывает в bSuccess значение false
787 Если (!UExternalDataLayerEngineSubsystem::Get().IsExternalDataLayerAssetRegistered(InExternalDataLayerAsset))
790   Цикл — for (TActorIterator<AActor> It(GetTypedOuter<UWorld>()); It; ++It)
792     Если (AActor* Actor = *It; Actor->GetExternalDataLayerAsset() == InExternalDataLayerAsset)
795       Вызывает GEditor->SelectActor(Actor, false, false)
796       Вызывает GetWorld()->DestroyActor(Actor)
801 Если (UExternalDataLayerInstance* ExternalDataLayerInstance = GetExternalDataLayerInstance(InExternalDataLayerAsset))
803   Если (!UnregisterExternalDataLayerInstance(ExternalDataLayerInstance))
805     Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to remove External Data Layer.", *InExternalDataLayerAsset->GetName())
806     Записывает в bSuccess значение false
810 Возвращает bSuccess
```

<a id="sym-1361905"></a>

## UExternalDataLayerManager::UnregisterExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 813 · function

```
bool UExternalDataLayerManager::UnregisterExternalDataLayerInstance(UExternalDataLayerInstance * InExternalDataLayerInstance)
```

AST · строки 813–827

```
815 Вызывает check(InExternalDataLayerInstance)
816 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = InExternalDataLayerInstance->GetExternalDataLayerAsset();
817 Вызывает check(ExternalDataLayerAsset)
820 Объявляет — AWorldDataLayers* WorldDataLayers = GetDataLayerManager().GetWorldDataLayers();
821 Если (!WorldDataLayers || !WorldDataLayers->RemoveExternalDataLayerInstance(InExternalDataLayerInstance))
823   Вызывает UE_LOGF(LogWorldPartition, Error, "[EDL: %ls] Failed to unregister External Data Layer Instance.", *ExternalDataLayerAsset->GetName())
824   Возвращает false
826 Возвращает true
```

<a id="sym-1361906"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectForDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 829 · function

```
URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::GetExternalStreamingObjectForDataLayerAsset(const UExternalDataLayerAsset * InAsset) const
```

Возвращает результат ExternalStreamingObjects.FindRef с аргументами InAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает ExternalStreamingObjects.FindRef(InAsset)
```

<a id="sym-1361907"></a>

## UExternalDataLayerManager::ForEachExternalStreamingObjects

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 834 · function

```
void UExternalDataLayerManager::ForEachExternalStreamingObjects(TFunctionRef<bool (URuntimeHashExternalStreamingObjectBase *)> Func) const
```

AST · строки 834–843

```
836 Перебор — for (auto& [ExternalDataLayerAsset, ExternalStreamingObject] : ExternalStreamingObjects)
838   Если (!Func(ExternalStreamingObject))
840     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1361908"></a>

## UExternalDataLayerManager::GetActorPackageName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 845 · function

```
FString UExternalDataLayerManager::GetActorPackageName(const UExternalDataLayerAsset * InExternalDataLayerAsset,const ULevel * InDestinationLevel,const FString & InActorPath) const
```

AST · строки 845–849

```
847 Объявляет — const FString ActorPackageName = ULevel::GetActorPackageName(InDestinationLevel->GetPackage(), InDestinationLevel->GetActorPackagingScheme(), InActorPath, InExternalDataLayerAsset);
848 Возвращает ActorPackageName
```

<a id="sym-1361909"></a>

## UExternalDataLayerManager::ValidateOnActorExternalDataLayerAssetChanged

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 851 · function

```
bool UExternalDataLayerManager::ValidateOnActorExternalDataLayerAssetChanged(AActor * InActor)
```

AST · строки 851–870

```
853 Вызывает check(InActor)
854 Вызывает check(InActor->IsPackageExternal())
855 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
856 Если (ExternalDataLayerAsset)
858   Ветка препроцессора — #if DO_CHECK
860     Объявляет — FExternalDataLayerContainerMap::ValueType ActorDescContainer = EDLContainerMap.FindChecked(ExternalDataLayerAsset);
861     Вызывает check(ActorDescContainer->GetExternalActorPath() == ULevel::GetExternalActorsPath(GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset)))
864   Объявляет — const FString ActorPackageName = InActor->GetExternalPackage()->GetName();
865   Объявляет — const FString NewActorPackageName = GetActorPackageName(ExternalDataLayerAsset, InActor->GetLevel(), InActor->GetPathName());
866   Вызывает check(NewActorPackageName == ActorPackageName)
867   Возвращает (NewActorPackageName == ActorPackageName)
869 Возвращает true
```

<a id="sym-1361910"></a>

## UExternalDataLayerManager::GetWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 872 · function

```
AWorldDataLayers * UExternalDataLayerManager::GetWorldDataLayers(const UExternalDataLayerAsset * InExternalDataLayerAsset,bool bAllowCreate) const
```

AST · строки 872–899

```
875 Объявляет — ULevel* DestinationLevel = GetTypedOuter<UWorld>()->PersistentLevel;
876 Объявляет — const FString WorldDataLayersName = FString::Printf(TEXT("%s%s"), *AWorldDataLayers::StaticClass()->GetName(), *ObjectTools::SanitizeObjectName(InExternalDataLayerAsset->GetPathName()));
877 Объявляет — const FString WorldDataLayersPathName = DestinationLevel->GetPathName() + TEXT(".") + WorldDataLayersName;
878 Объявляет — const FString PackageName = GetActorPackageName(InExternalDataLayerAsset, DestinationLevel, WorldDataLayersPathName);
879 Объявляет — UPackage* ActorPackage = FindObject<UPackage>(nullptr, *PackageName);
880 Объявляет — AWorldDataLayers* EDLWorldDataLayers = FindObject<AWorldDataLayers>(ActorPackage, *WorldDataLayersName);
881 Если (IsValid(EDLWorldDataLayers))
883   Возвращает EDLWorldDataLayers
886 Если (bAllowCreate)
888   Записывает в ActorPackage значение ULevel::CreateActorPackage(DestinationLevel->GetPackage(), DestinationLevel->GetActorPackagingScheme(), WorldDataLayersPathName, InExternalDataLayerAsset)
889   Объявляет — FActorSpawnParameters SpawnParameters;
890   Записывает в SpawnParameters.Name значение *WorldDataLayersName
891   Записывает в SpawnParameters.OverrideLevel значение DestinationLevel
892   Записывает в SpawnParameters.bCreateActorPackage значение false
893   Записывает в SpawnParameters.OverridePackage значение ActorPackage
894   Записывает в EDLWorldDataLayers значение AWorldDataLayers::Create(SpawnParameters)
895   Вызывает EDLWorldDataLayers->SetActorLabel(InExternalDataLayerAsset->GetName())
896   Возвращает EDLWorldDataLayers
898 Возвращает nullptr
```

<a id="sym-1361911"></a>

## UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 901 · function

```
URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 901–938

```
903 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = GetExternalDataLayerInstance(InExternalDataLayerAsset);
904 Если (!ensure(ExternalDataLayerInstance))
906   Возвращает nullptr
909 Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = GetOuterUWorldPartition()->FlushStreamingToExternalStreamingObject();
910 Если (!ExternalStreamingObject)
912   Возвращает nullptr
915 Вызывает ExternalStreamingObjects.Emplace(InExternalDataLayerAsset, ExternalStreamingObject)
916 Записывает в ExternalStreamingObject->ExternalDataLayerAsset значение InExternalDataLayerAsset
917 Вызывает ExternalStreamingObject->SetPackagePathToCreate(GetExternalStreamingObjectPackagePath(InExternalDataLayerAsset))
920 Объявляет — AWorldDataLayers* EDLWorldDataLayers = ExternalDataLayerInstance->GetDirectOuterWorldDataLayers();
922 Объявляет — AWorldDataLayers* DuplicatedEDLWorldDataLayers = DuplicateObject<AWorldDataLayers>(EDLWorldDataLayers, GetTransientPackage());
923 Вызывает DuplicatedEDLWorldDataLayers->RemoveEditorDataLayers()
925 Вызывает DuplicatedEDLWorldDataLayers->ForEachDataLayerInstance([ExternalStreamingObject](UDataLayerInstance* DataLayerInstance) { DataLayerInstance->Rename(nullptr, ExternalStreamingObject, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch); ExternalStreamingObject->DataLayerInstances.Add(DataLayerInstance); if (UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance)) { check(!ExternalStreamingObject->RootExternalDataLayerInstance); ExternalStreamingObject->RootExternalDataLayerInstance = ExternalDataLayerInstance; } return true; })
937 Возвращает ExternalStreamingObject
```

<a id="sym-1361912"></a>

## UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration::__anona73367e40502

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerManager.cpp, строка 926 · function

```
UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration::__anona73367e40502(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 926–935

```
925 Захват лямбды — [ExternalStreamingObject]
927 Вызывает DataLayerInstance->Rename(nullptr, ExternalStreamingObject, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
928 Вызывает ExternalStreamingObject->DataLayerInstances.Add(DataLayerInstance)
929 Если (UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(DataLayerInstance))
931   Вызывает check(!ExternalStreamingObject->RootExternalDataLayerInstance)
932   Записывает в ExternalStreamingObject->RootExternalDataLayerInstance значение ExternalDataLayerInstance
934 Возвращает true
```

<a id="sym-1361913"></a>

## FExternalDataLayerUID::IsValid

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerUID.cpp, строка 7 · function

```
bool FExternalDataLayerUID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 7–10

```
9 Возвращает Value != 0
```

<a id="sym-1361914"></a>

## FExternalDataLayerUID::ToString

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerUID.cpp, строка 12 · function

```
FString FExternalDataLayerUID::ToString() const
```

AST · строки 12–15

```
14 Возвращает FString::Printf(TEXT("%X"), Value)
```

<a id="sym-1361915"></a>

## FExternalDataLayerUID::NewUID

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerUID.cpp, строка 18 · function

```
FExternalDataLayerUID FExternalDataLayerUID::NewUID()
```

AST · строки 18–23

```
20 Объявляет — FExternalDataLayerUID UID;
21 Записывает в UID.Value значение GetTypeHash(FGuid::NewGuid())
22 Возвращает UID
```

<a id="sym-1361916"></a>

## FExternalDataLayerUID::Parse

Source/Runtime/Engine/Private/WorldPartition/DataLayer/ExternalDataLayerUID.cpp, строка 25 · function

```
bool FExternalDataLayerUID::Parse(const FString & InUIDString,FExternalDataLayerUID & OutUID)
```

AST · строки 25–29

```
27 Записывает в OutUID.Value значение (uint32)FCString::Strtoi(*InUIDString, nullptr, 16)
28 Возвращает OutUID.IsValid()
```

<a id="sym-1361917"></a>

## JoinDataLayerShortNamesFromInstanceNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 39 · function

```
FString JoinDataLayerShortNamesFromInstanceNames(AWorldDataLayers * InWorldDataLayers,const TArray<FName> & InDataLayerInstanceNames)
```

AST · строки 39–52

```
41 Вызывает check(InWorldDataLayers)
42 Объявляет — TArray<FString> DataLayerShortNames;
43 Вызывает DataLayerShortNames.Reserve(InDataLayerInstanceNames.Num())
44 Перебор — for (const FName& DataLayerInstanceName : InDataLayerInstanceNames)
46   Если (const UDataLayerInstance* DataLayerInstance = InWorldDataLayers->GetDataLayerInstance(DataLayerInstanceName))
48     Вызывает DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName())
51 Возвращает FString::Join(DataLayerShortNames, TEXT(","))
```

<a id="sym-1361918"></a>

## AWorldDataLayers::AWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 54 · function

```
AWorldDataLayers::AWorldDataLayers(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–66

```
55 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(TEXT("Sprite"))) #if WITH_EDITORONLY_DATA , bUseExternalPackageDataLayerInstances(false) , bAllowRuntimeDataLayerEditing(true) #endif , DataLayersStateEpoch(0)
62 Записывает в bAlwaysRelevant значение true
63 Записывает в bReplicates значение true
64 Вызывает SetNetDormancy(DORM_Initial)
65 Записывает в bReplayRewindable значение true
```

<a id="sym-1361919"></a>

## AWorldDataLayers::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 68 · function

```
void AWorldDataLayers::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 68–78

```
70 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
72 Объявляет — FDoRepLifetimeParams Params;
73 Записывает в Params.bIsPushBased значение true
74 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AWorldDataLayers, RepLoadedDataLayerNames, Params)
75 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AWorldDataLayers, RepActiveDataLayerNames, Params)
76 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AWorldDataLayers, RepEffectiveLoadedDataLayerNames, Params)
77 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AWorldDataLayers, RepEffectiveActiveDataLayerNames, Params)
```

<a id="sym-1361920"></a>

## AWorldDataLayers::CanChangeDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 84 · function

```
bool AWorldDataLayers::CanChangeDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,AWorldDataLayers::ESetDataLayerRuntimeStateError * OutReason) const
```

AST · строки 84–129

```
86 Если (!InDataLayerInstance->IsRuntime())
88   Если (OutReason)
90     Записывает в *OutReason значение ESetDataLayerRuntimeStateError::NotRuntime
92   Возвращает false
95 Объявляет — const ENetMode NetMode = GetNetMode();
97 Если (InDataLayerInstance->IsClientOnly())
99   Если (NetMode != NM_Standalone && NetMode != NM_Client)
101     Если (OutReason)
103       Записывает в *OutReason значение ESetDataLayerRuntimeStateError::ClientOnlyFromServer
105     Возвращает false
108 Иначе
108   Если (InDataLayerInstance->IsServerOnly())
110     Если (NetMode == NM_Client)
112       Если (OutReason)
114         Записывает в *OutReason значение ESetDataLayerRuntimeStateError::ServerOnlyFromClient
116       Возвращает false
119   Иначе
119     Если (NetMode == NM_Client)
121       Если (OutReason)
123         Записывает в *OutReason значение ESetDataLayerRuntimeStateError::AuthoritativeFromClient
125       Возвращает false
128 Возвращает true
```

<a id="sym-1361921"></a>

## AWorldDataLayers::InitializeDataLayerRuntimeStates

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 131 · function

```
void AWorldDataLayers::InitializeDataLayerRuntimeStates()
```

AST · строки 131–186

```
133 Если (IsExternalDataLayerWorldDataLayers())
135   Завершает вызов без значения
138 Вызывает check(ActiveDataLayerNames.IsEmpty() && LoadedDataLayerNames.IsEmpty())
140 Если (GetWorld()->IsGameWorld())
142   Объявляет — TArray<UDataLayerInstance*> RuntimeDataLayerInstances;
143   Вызывает RuntimeDataLayerInstances.Reserve(GetDataLayerInstances().Num())
145   Вызывает ForEachDataLayerInstance([this, &RuntimeDataLayerInstances](UDataLayerInstance* DataLayerInstance) { if (CanChangeDataLayerRuntimeState(DataLayerInstance)) { const bool bDataLayerClientOnly = DataLayerInstance->IsClientOnly(); const bool bDataLayerServerOnly = DataLayerInstance->IsServerOnly(); const bool bIsLocalDataLayer = bDataLayerClientOnly || bDataLayerServerOnly; TSet<FName>& TargetLoadedDataLayerNames = bIsLocalDataLayer ? LocalLoadedDataLayerNames : LoadedDataLayerNames; TSet<FName>& TargetActiveDataLayerNames = bIsLocalDataLayer ? LocalActiveDataLayerNames : ActiveDataLayerNames; if (DataLayerInstance->IsRuntime()) { if (DataLayerInstance->GetInitialRuntimeState() == EDataLayerRuntimeState::Loaded) { TargetLoadedDataLayerNames.Add(DataLayerInstance->GetFName()); } else if (DataLayerInstance->GetInitialRuntimeState() == EDataLayerRuntimeState::Activated) { TargetActiveDataLayerNames.Add(DataLayerInstance->GetFName()); } RuntimeDataLayerInstances.Add(DataLayerInstance); } } return true; })
171   Вызывает FlushNetDormancy()
172   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepActiveDataLayerNames, ActiveDataLayerNames.Array())
173   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepLoadedDataLayerNames, LoadedDataLayerNames.Array())
175   Объявляет — const bool bNotifyChange = false;
176   Перебор — for (UDataLayerInstance* DataLayerInstance : RuntimeDataLayerInstances)
178     Вызывает ResolveEffectiveRuntimeState(DataLayerInstance, bNotifyChange)
181   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveActiveDataLayerNames, EffectiveStates.GetReplicatedEffectiveActiveDataLayerNames().Array())
182   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveLoadedDataLayerNames, EffectiveStates.GetReplicatedEffectiveLoadedDataLayerNames().Array())
184   Вызывает UE_CLOGF(RepEffectiveActiveDataLayerNames.Num() || RepEffectiveLoadedDataLayerNames.Num(), LogWorldPartition, Log, "Initial Data Layer Effective States Activated(%ls) Loaded(%ls)", *JoinDataLayerShortNamesFromInstanceNames(this, RepEffectiveActiveDataLayerNames), *JoinDataLayerShortNamesFromInstanceNames(this, RepEffectiveLoadedDataLayerNames))
```

<a id="sym-1361922"></a>

## AWorldDataLayers::InitializeDataLayerRuntimeStates::__anoneb1403210102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 146 · function

```
AWorldDataLayers::InitializeDataLayerRuntimeStates::__anoneb1403210102(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 146–169

```
145 Захват лямбды — [this, &RuntimeDataLayerInstances]
147 Если (CanChangeDataLayerRuntimeState(DataLayerInstance))
149   Объявляет — const bool bDataLayerClientOnly = DataLayerInstance->IsClientOnly();
150   Объявляет — const bool bDataLayerServerOnly = DataLayerInstance->IsServerOnly();
151   Объявляет — const bool bIsLocalDataLayer = bDataLayerClientOnly || bDataLayerServerOnly;
152   Объявляет — TSet<FName>& TargetLoadedDataLayerNames = bIsLocalDataLayer ? LocalLoadedDataLayerNames : LoadedDataLayerNames;
153   Объявляет — TSet<FName>& TargetActiveDataLayerNames = bIsLocalDataLayer ? LocalActiveDataLayerNames : ActiveDataLayerNames;
155   Если (DataLayerInstance->IsRuntime())
157     Если (DataLayerInstance->GetInitialRuntimeState() == EDataLayerRuntimeState::Loaded)
159       Вызывает TargetLoadedDataLayerNames.Add(DataLayerInstance->GetFName())
161     Иначе
161       Если (DataLayerInstance->GetInitialRuntimeState() == EDataLayerRuntimeState::Activated)
163         Вызывает TargetActiveDataLayerNames.Add(DataLayerInstance->GetFName())
165     Вызывает RuntimeDataLayerInstances.Add(DataLayerInstance)
168 Возвращает true
```

<a id="sym-1361923"></a>

## AWorldDataLayers::ResetDataLayerRuntimeStates

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 188 · function

```
void AWorldDataLayers::ResetDataLayerRuntimeStates(bool bFlushNet)
```

AST · строки 188–206

```
190 Вызывает ActiveDataLayerNames.Reset()
191 Вызывает LoadedDataLayerNames.Reset()
192 Вызывает LocalActiveDataLayerNames.Reset()
193 Вызывает LocalLoadedDataLayerNames.Reset()
195 Вызывает EffectiveStates.Reset()
197 Если (bFlushNet)
199   Вызывает FlushNetDormancy()
200   Объявляет — static const TArray<FName> Empty;
201   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepActiveDataLayerNames, Empty)
202   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepLoadedDataLayerNames, Empty)
203   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveActiveDataLayerNames, Empty)
204   Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveLoadedDataLayerNames, Empty)
```

<a id="sym-1361924"></a>

## AWorldDataLayers::SetDataLayerRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 208 · function

```
bool AWorldDataLayers::SetDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bInIsRecursive)
```

AST · строки 208–301

```
210 Если (!InDataLayerInstance)
212   Возвращает false
215 Объявляет — const EDataLayerRuntimeState CurrentState = GetDataLayerRuntimeStateByName(InDataLayerInstance->GetFName());
217 Объявляет — ESetDataLayerRuntimeStateError Reason;
218 Если (!CanChangeDataLayerRuntimeState(InDataLayerInstance, &Reason))
220   Выбор ветви — switch (Reason)
222     Ветка ESetDataLayerRuntimeStateError::NotRuntime
223       Вызывает UE_LOGF(LogWorldPartition, Verbose, "Non-Runtime Data Layer '%ls' state change was ignored", *InDataLayerInstance->GetDataLayerShortName())
225       Выходит из ближайшего цикла или switch — break;
226     Ветка ESetDataLayerRuntimeStateError::ClientOnlyFromServer
227       Вызывает UE_LOGF(LogWorldPartition, Verbose, "Client Only Data Layer '%ls' state change was ignored: %ls -> %ls", *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)CurrentState).ToString(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)InState).ToString())
231       Выходит из ближайшего цикла или switch — break;
232     Ветка ESetDataLayerRuntimeStateError::ServerOnlyFromClient
233       Вызывает UE_LOGF(LogWorldPartition, Verbose, "Server Only Data Layer '%ls' state change was ignored: %ls -> %ls", *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)CurrentState).ToString(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)InState).ToString())
237       Выходит из ближайшего цикла или switch — break;
238     Ветка ESetDataLayerRuntimeStateError::AuthoritativeFromClient
239       Вызывает UE_LOGF(LogWorldPartition, Verbose, "Data Layer '%ls' state change was ignored on client: %ls -> %ls", *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)CurrentState).ToString(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)InState).ToString())
243       Выходит из ближайшего цикла или switch — break;
245   Возвращает false
248 Если (CurrentState != InState)
250   Объявляет — const ENetMode NetMode = GetNetMode();
251   Объявляет — const bool bDataLayerClientOnly = InDataLayerInstance->IsClientOnly();
252   Объявляет — const bool bDataLayerServerOnly = InDataLayerInstance->IsServerOnly();
253   Объявляет — const bool bIsLocalDataLayer = bDataLayerClientOnly || bDataLayerServerOnly;
254   Объявляет — TSet<FName>& TargetLoadedDataLayerNames = bIsLocalDataLayer ? LocalLoadedDataLayerNames : LoadedDataLayerNames;
255   Объявляет — TSet<FName>& TargetActiveDataLayerNames = bIsLocalDataLayer ? LocalActiveDataLayerNames : ActiveDataLayerNames;
257   Вызывает TargetLoadedDataLayerNames.Remove(InDataLayerInstance->GetFName())
258   Вызывает TargetActiveDataLayerNames.Remove(InDataLayerInstance->GetFName())
260   Если (InState == EDataLayerRuntimeState::Loaded)
262     Вызывает TargetLoadedDataLayerNames.Add(InDataLayerInstance->GetFName())
264   Иначе
264     Если (InState == EDataLayerRuntimeState::Activated)
266       Вызывает TargetActiveDataLayerNames.Add(InDataLayerInstance->GetFName())
270   Если (!bIsLocalDataLayer && (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer || NetMode == NM_Standalone))
272     Вызывает FlushNetDormancy()
273     Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepActiveDataLayerNames, ActiveDataLayerNames.Array())
274     Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepLoadedDataLayerNames, LoadedDataLayerNames.Array())
277   Операция — ++DataLayersStateEpoch
279   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
280     Вызывает UE_LOGF(LogWorldPartition, Log, "Data Layer Instance '%ls' state changed: %ls -> %ls", *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)CurrentState).ToString(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)InState).ToString())
286   Вызывает CSV_EVENT_GLOBAL(TEXT("DataLayer-%s-%s"), *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)InState).ToString())
288   Вызывает ResolveEffectiveRuntimeState(InDataLayerInstance)
291 Если (bInIsRecursive)
293   Вызывает InDataLayerInstance->ForEachChild([this, InState, bInIsRecursive](const UDataLayerInstance* Child) { SetDataLayerRuntimeState(Child, InState, bInIsRecursive); return true; })
300 Возвращает true
```

<a id="sym-1361925"></a>

## AWorldDataLayers::SetDataLayerRuntimeState::__anoneb1403210202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 294 · function

```
AWorldDataLayers::SetDataLayerRuntimeState::__anoneb1403210202(const UDataLayerInstance* Child)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [this, InState, bInIsRecursive]
295 Вызывает SetDataLayerRuntimeState(Child, InState, bInIsRecursive)
296 Возвращает true
```

<a id="sym-1361926"></a>

## AWorldDataLayers::OnDataLayerRuntimeStateChanged_Implementation

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 303 · function

```
void AWorldDataLayers::OnDataLayerRuntimeStateChanged_Implementation(const UDataLayerInstance * InDataLayer,EDataLayerRuntimeState InState)
```

AST · строки 303–309

```
305 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(this))
307   Вызывает DataLayerManager->BroadcastOnDataLayerInstanceRuntimeStateChanged(InDataLayer, InState)
```

<a id="sym-1361927"></a>

## AWorldDataLayers::OnRep_ActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 311 · function

```
void AWorldDataLayers::OnRep_ActiveDataLayerNames()
```

AST · строки 311–316

```
313 Операция — ++DataLayersStateEpoch
314 Вызывает ActiveDataLayerNames.Reset()
315 Вызывает ActiveDataLayerNames.Append(RepActiveDataLayerNames)
```

<a id="sym-1361928"></a>

## AWorldDataLayers::OnRep_LoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 318 · function

```
void AWorldDataLayers::OnRep_LoadedDataLayerNames()
```

AST · строки 318–323

```
320 Операция — ++DataLayersStateEpoch
321 Вызывает LoadedDataLayerNames.Reset()
322 Вызывает LoadedDataLayerNames.Append(RepLoadedDataLayerNames)
```

<a id="sym-1361929"></a>

## AWorldDataLayers::GetDataLayerRuntimeStateByName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 325 · function

```
EDataLayerRuntimeState AWorldDataLayers::GetDataLayerRuntimeStateByName(FName InDataLayerName) const
```

AST · строки 325–349

```
327 Если (ActiveDataLayerNames.Contains(InDataLayerName))
329   Вызывает check(!LoadedDataLayerNames.Contains(InDataLayerName))
330   Возвращает EDataLayerRuntimeState::Activated
332 Иначе
332   Если (LoadedDataLayerNames.Contains(InDataLayerName))
334     Вызывает check(!ActiveDataLayerNames.Contains(InDataLayerName))
335     Возвращает EDataLayerRuntimeState::Loaded
337   Иначе
337     Если (LocalActiveDataLayerNames.Contains(InDataLayerName))
339       Вызывает check(!LocalLoadedDataLayerNames.Contains(InDataLayerName))
340       Возвращает EDataLayerRuntimeState::Activated
342     Иначе
342       Если (LocalLoadedDataLayerNames.Contains(InDataLayerName))
344         Вызывает check(!LocalActiveDataLayerNames.Contains(InDataLayerName))
345         Возвращает EDataLayerRuntimeState::Loaded
348 Возвращает EDataLayerRuntimeState::Unloaded
```

<a id="sym-1361930"></a>

## AWorldDataLayers::OnRep_EffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 351 · function

```
void AWorldDataLayers::OnRep_EffectiveActiveDataLayerNames()
```

AST · строки 351–356

```
353 Операция — ++DataLayersStateEpoch
355 Вызывает EffectiveStates.SetReplicatedEffectiveActiveDataLayerNames(RepEffectiveActiveDataLayerNames)
```

<a id="sym-1361931"></a>

## AWorldDataLayers::OnRep_EffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 358 · function

```
void AWorldDataLayers::OnRep_EffectiveLoadedDataLayerNames()
```

AST · строки 358–363

```
360 Операция — ++DataLayersStateEpoch
362 Вызывает EffectiveStates.SetReplicatedEffectiveLoadedDataLayerNames(RepEffectiveLoadedDataLayerNames)
```

<a id="sym-1361932"></a>

## AWorldDataLayers::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 365 · function

```
EDataLayerRuntimeState AWorldDataLayers::GetDataLayerEffectiveRuntimeStateByName(FName InDataLayerName) const
```

Возвращает результат EffectiveStates.GetDataLayerEffectiveRuntimeStateByName с аргументами InDataLayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает EffectiveStates.GetDataLayerEffectiveRuntimeStateByName(InDataLayerName)
```

<a id="sym-1361933"></a>

## AWorldDataLayers::GetEffectiveStates

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 370 · function

```
const FWorldDataLayersEffectiveStates & AWorldDataLayers::GetEffectiveStates() const
```

Границы Ctags · строки 370–374

```
372 Вызывает check(IsInGameThread())
373 Возвращает EffectiveStates
```

<a id="sym-1361934"></a>

## AWorldDataLayers::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 376 · function

```
const TSet<FName> & AWorldDataLayers::GetEffectiveActiveDataLayerNames() const
```

Возвращает результат EffectiveStates.GetAllEffectiveActiveDataLayerNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 376–379

```
378 Возвращает EffectiveStates.GetAllEffectiveActiveDataLayerNames()
```

<a id="sym-1361935"></a>

## AWorldDataLayers::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 381 · function

```
const TSet<FName> & AWorldDataLayers::GetEffectiveLoadedDataLayerNames() const
```

Возвращает результат EffectiveStates.GetAllEffectiveLoadedDataLayerNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–384

```
383 Возвращает EffectiveStates.GetAllEffectiveLoadedDataLayerNames()
```

<a id="sym-1361936"></a>

## AWorldDataLayers::ResolveEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 386 · function

```
void AWorldDataLayers::ResolveEffectiveRuntimeState(const UDataLayerInstance * InDataLayerInstance,bool bInNotifyChange)
```

AST · строки 386–436

```
388 Вызывает check(InDataLayerInstance)
389 Объявляет — const ENetMode NetMode = GetNetMode();
390 Объявляет — const bool bDataLayerClientOnly = InDataLayerInstance->IsClientOnly();
391 Объявляет — const bool bDataLayerServerOnly = InDataLayerInstance->IsServerOnly();
392 Объявляет — const bool bIsLocalDataLayer = (bDataLayerClientOnly || bDataLayerServerOnly);
393 Объявляет — const FName DataLayerName = InDataLayerInstance->GetFName();
394 Объявляет — EDataLayerRuntimeState NewEffectiveRuntimeState = GetDataLayerRuntimeStateByName(DataLayerName);
395 Объявляет — const UDataLayerInstance* Parent = InDataLayerInstance->GetParent();
397 Цикл с условием — while (Parent && (NewEffectiveRuntimeState != EDataLayerRuntimeState::Unloaded))
399   Если (Parent->IsRuntime())
402     Записывает в NewEffectiveRuntimeState значение (EDataLayerRuntimeState)FMath::Min((int32)NewEffectiveRuntimeState, (int32)GetDataLayerRuntimeStateByName(Parent->GetFName()))
404   Записывает в Parent значение Parent->GetParent()
407 Объявляет — EDataLayerRuntimeState OldEffectiveRuntimeState;
408 Если (EffectiveStates.SetDataLayerEffectiveRuntimeState(DataLayerName, bIsLocalDataLayer, NewEffectiveRuntimeState, OldEffectiveRuntimeState))
411   Если (!bIsLocalDataLayer && (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer || NetMode == NM_Standalone))
413     Вызывает FlushNetDormancy()
414     Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveActiveDataLayerNames, EffectiveStates.GetReplicatedEffectiveActiveDataLayerNames().Array())
415     Вызывает AWORLDDATALAYERS_UPDATE_REPLICATED_DATALAYERS(RepEffectiveLoadedDataLayerNames, EffectiveStates.GetReplicatedEffectiveLoadedDataLayerNames().Array())
418   Операция — ++DataLayersStateEpoch
420   Если (bInNotifyChange)
422     Вызывает UE_LOGF(LogWorldPartition, Log, "Data Layer Instance '%ls' effective state changed: %ls -> %ls", *InDataLayerInstance->GetDataLayerShortName(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)OldEffectiveRuntimeState).ToString(), *StaticEnum<EDataLayerRuntimeState>()->GetDisplayNameTextByValue((int64)NewEffectiveRuntimeState).ToString())
427     Вызывает OnDataLayerRuntimeStateChanged(InDataLayerInstance, NewEffectiveRuntimeState)
430   Вызывает InDataLayerInstance->ForEachChild([this](const UDataLayerInstance* Child) { ResolveEffectiveRuntimeState(Child); return true; })
```

<a id="sym-1361937"></a>

## AWorldDataLayers::ResolveEffectiveRuntimeState::__anoneb1403210302

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 431 · function

```
AWorldDataLayers::ResolveEffectiveRuntimeState::__anoneb1403210302(const UDataLayerInstance* Child)
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [this]
432 Вызывает ResolveEffectiveRuntimeState(Child)
433 Возвращает true
```

<a id="sym-1361938"></a>

## GetDataLayerInstancesFromProvider

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 438 · function

```
TSet<TObjectPtr<UDataLayerInstance>> & GetDataLayerInstancesFromProvider(UDataLayerInstance * DataLayerInstance)
```

Границы Ctags · строки 438–452

```
440 Вызывает check(DataLayerInstance)
441 Ветка препроцессора — #if WITH_EDITOR
442   Вызывает check(DataLayerInstance->GetRootExternalDataLayerInstance() == DataLayerInstance)
444 Объявляет — IDataLayerInstanceProvider* DataLayerInstanceProvider = DataLayerInstance->GetImplementingOuter<IDataLayerInstanceProvider>();
445 Если (ensure(DataLayerInstanceProvider))
447   Возвращает DataLayerInstanceProvider->GetDataLayerInstances()
450 Объявляет — static TSet<TObjectPtr<UDataLayerInstance>> Empty;
451 Возвращает Empty
```

<a id="sym-1361939"></a>

## AWorldDataLayers::AddExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 454 · function

```
bool AWorldDataLayers::AddExternalDataLayerInstance(UExternalDataLayerInstance * ExternalDataLayerInstance)
```

AST · строки 454–474

```
456 Ветка препроцессора — #if WITH_EDITOR
457   Вызывает Modify(/*bDirty*/false)
459 Вызывает check(!IsExternalDataLayerWorldDataLayers())
460 Если (!TransientDataLayerInstances.Contains(ExternalDataLayerInstance))
462   Вызывает TransientDataLayerInstances.Add(ExternalDataLayerInstance)
463   Перебор — for (UDataLayerInstance* DataLayerInstance : GetDataLayerInstancesFromProvider(ExternalDataLayerInstance))
465     Вызывает SetDataLayerRuntimeState(DataLayerInstance, DataLayerInstance->GetInitialRuntimeState())
466     Ветка препроцессора — #if !WITH_EDITOR
467       Вызывает UpdateAccelerationTable(DataLayerInstance, true)
470   Возвращает true
473 Возвращает false
```

<a id="sym-1361940"></a>

## AWorldDataLayers::RemoveExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 476 · function

```
bool AWorldDataLayers::RemoveExternalDataLayerInstance(UExternalDataLayerInstance * ExternalDataLayerInstance)
```

AST · строки 476–497

```
478 Ветка препроцессора — #if WITH_EDITOR
479   Вызывает Modify(/*bDirty*/false)
481 Вызывает check(!IsExternalDataLayerWorldDataLayers())
482 Объявляет — uint32 Index = TransientDataLayerInstances.IndexOfByKey(ExternalDataLayerInstance);
483 Если (Index != INDEX_NONE)
485   Перебор — for (UDataLayerInstance* DataLayerInstance : GetDataLayerInstancesFromProvider(ExternalDataLayerInstance))
487     Вызывает SetDataLayerRuntimeState(DataLayerInstance, EDataLayerRuntimeState::Unloaded)
488     Ветка препроцессора — #if !WITH_EDITOR
489       Вызывает UpdateAccelerationTable(DataLayerInstance, false)
492   Вызывает TransientDataLayerInstances.RemoveAtSwap(Index)
493   Возвращает true
496 Возвращает false
```

<a id="sym-1361941"></a>

## AWorldDataLayers::DumpDataLayerRecursively

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 499 · function

```
void AWorldDataLayers::DumpDataLayerRecursively(const UDataLayerInstance * DataLayer,FString Prefix,FOutputDevice & OutputDevice) const
```

AST · строки 499–531

```
501 Объявляет — auto GetDataLayerRuntimeStateString = [this](const UDataLayerInstance* DataLayer) { if (DataLayer->IsRuntime()) { if (!DataLayer->GetWorld()->IsGameWorld()) { return FString::Printf(TEXT("(Initial State = %s)"), GetDataLayerRuntimeStateName(DataLayer->GetInitialRuntimeState())); } else { return FString::Printf(TEXT("(Effective State = %s | Target State = %s)"), GetDataLayerRuntimeStateName(GetDataLayerEffectiveRuntimeStateByName(DataLayer->GetFName())), GetDataLayerRuntimeStateName(GetDataLayerRuntimeStateByName(DataLayer->GetFName())) ); } } return FString(); };
520 Вызывает OutputDevice.Logf(TEXT(" %s%s%s %s"), *Prefix, (DataLayer->GetChildren().IsEmpty() && DataLayer->GetParent()) ? TEXT("") : TEXT("[+]"), *DataLayer->GetDataLayerShortName(), *GetDataLayerRuntimeStateString(DataLayer))
526 Вызывает DataLayer->ForEachChild([this, &Prefix, &OutputDevice](const UDataLayerInstance* Child) { DumpDataLayerRecursively(Child, Prefix + TEXT(" | "), OutputDevice); return true; })
```

<a id="sym-1361942"></a>

## AWorldDataLayers::DumpDataLayerRecursively::__anoneb1403210402

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 502 · function

```
AWorldDataLayers::DumpDataLayerRecursively::__anoneb1403210402(const UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 502–518

```
501 Захват лямбды — [this]
503 Если (DataLayer->IsRuntime())
505   Если (!DataLayer->GetWorld()->IsGameWorld())
507     Возвращает FString::Printf(TEXT("(Initial State = %s)"), GetDataLayerRuntimeStateName(DataLayer->GetInitialRuntimeState()))
509   Иначе
511     Возвращает FString::Printf(TEXT("(Effective State = %s | Target State = %s)"), GetDataLayerRuntimeStateName(GetDataLayerEffectiveRuntimeStateByName(DataLayer->GetFName())), GetDataLayerRuntimeStateName(GetDataLayerRuntimeStateByName(DataLayer->GetFName())) )
517 Возвращает FString()
```

<a id="sym-1361943"></a>

## AWorldDataLayers::DumpDataLayerRecursively::__anoneb1403210502

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 527 · function

```
AWorldDataLayers::DumpDataLayerRecursively::__anoneb1403210502(const UDataLayerInstance* Child)
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [this, &Prefix, &OutputDevice]
528 Вызывает DumpDataLayerRecursively(Child, Prefix + TEXT(" | "), OutputDevice)
529 Возвращает true
```

<a id="sym-1361944"></a>

## AWorldDataLayers::DumpDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 533 · function

```
void AWorldDataLayers::DumpDataLayers(FOutputDevice & OutputDevice) const
```

AST · строки 533–579

```
535 Вызывает OutputDevice.Logf(TEXT("===================================================="))
536 Вызывает OutputDevice.Logf(TEXT(" Data Layers for %s"), *GetName())
537 Вызывает OutputDevice.Logf(TEXT("===================================================="))
538 Вызывает OutputDevice.Logf(TEXT(""))
540 Если (GetWorld()->IsGameWorld())
542   Объявляет — auto DumpDataLayersRuntimeState = [this, &OutputDevice](const TCHAR* InStateName, const TSet<FName>& InDataLayerInstanceNames) { if (InDataLayerInstanceNames.Num()) { OutputDevice.Logf(TEXT(" - %s Data Layers:"), InStateName); for (const FName& DataLayerInstanceName : InDataLayerInstanceNames) { if (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName)) { OutputDevice.Logf(TEXT("    - %s"), *DataLayerInstance->GetDataLayerShortName()); } } } };
557   Если (EffectiveStates.GetAllEffectiveLoadedDataLayerNames().Num() || EffectiveStates.GetAllEffectiveActiveDataLayerNames().Num())
559     Вызывает OutputDevice.Logf(TEXT("----------------------------------------------------"))
560     Вызывает OutputDevice.Logf(TEXT(" Data Layers Runtime States"))
561     Вызывает DumpDataLayersRuntimeState(TEXT("Loaded"), EffectiveStates.GetAllEffectiveLoadedDataLayerNames())
562     Вызывает DumpDataLayersRuntimeState(TEXT("Active"), EffectiveStates.GetAllEffectiveActiveDataLayerNames())
563     Вызывает OutputDevice.Logf(TEXT("----------------------------------------------------"))
564     Вызывает OutputDevice.Logf(TEXT(""))
568 Вызывает OutputDevice.Logf(TEXT("----------------------------------------------------"))
569 Вызывает OutputDevice.Logf(TEXT(" Data Layers Hierarchy"))
570 Вызывает ForEachDataLayerInstance([this, &OutputDevice](UDataLayerInstance* DataLayerInstance) { if (!DataLayerInstance->GetParent()) { DumpDataLayerRecursively(DataLayerInstance, TEXT(""), OutputDevice); } return true; })
578 Вызывает OutputDevice.Logf(TEXT("----------------------------------------------------"))
```

<a id="sym-1361945"></a>

## AWorldDataLayers::DumpDataLayers::__anoneb1403210602

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 543 · function

```
AWorldDataLayers::DumpDataLayers::__anoneb1403210602(const TCHAR* InStateName, const TSet<FName>& InDataLayerInstanceNames)
```

Лямбда AST · строки 543–555

```
542 Захват лямбды — [this, &OutputDevice]
544 Если (InDataLayerInstanceNames.Num())
546   Вызывает OutputDevice.Logf(TEXT(" - %s Data Layers:"), InStateName)
547   Перебор — for (const FName& DataLayerInstanceName : InDataLayerInstanceNames)
549     Если (const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName))
551       Вызывает OutputDevice.Logf(TEXT("    - %s"), *DataLayerInstance->GetDataLayerShortName())
```

<a id="sym-1361946"></a>

## AWorldDataLayers::DumpDataLayers::__anoneb1403210702

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 571 · function

```
AWorldDataLayers::DumpDataLayers::__anoneb1403210702(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 571–577

```
570 Захват лямбды — [this, &OutputDevice]
572 Если (!DataLayerInstance->GetParent())
574   Вызывает DumpDataLayerRecursively(DataLayerInstance, TEXT(""), OutputDevice)
576 Возвращает true
```

<a id="sym-1361947"></a>

## AWorldDataLayers::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 582 · function

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldDataLayers::CreateClassActorDesc() const
```

AST · строки 582–585

```
584 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FWorldDataLayersActorDesc())
```

<a id="sym-1361948"></a>

## AWorldDataLayers::OnLoadedActorRemovedFromLevel

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 587 · function

```
void AWorldDataLayers::OnLoadedActorRemovedFromLevel()
```

AST · строки 587–597

```
589 Вызывает Super::OnLoadedActorRemovedFromLevel()
591 Если (IsUsingExternalPackageDataLayerInstances())
595   Вызывает InitializeExternalPackageDataLayerInstances()
```

<a id="sym-1361949"></a>

## AWorldDataLayers::Create

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 599 · function

```
AWorldDataLayers * AWorldDataLayers::Create(UWorld * World,FName InWorldDataLayerName)
```

AST · строки 599–605

```
601 Объявляет — FActorSpawnParameters SpawnParameters;
602 Записывает в SpawnParameters.Name значение InWorldDataLayerName.IsNone() ? AWorldDataLayers::StaticClass()->GetFName() : InWorldDataLayerName
603 Записывает в SpawnParameters.OverrideLevel значение World->PersistentLevel
604 Возвращает Create(SpawnParameters)
```

<a id="sym-1361950"></a>

## AWorldDataLayers::Create

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 607 · function

```
AWorldDataLayers * AWorldDataLayers::Create(const FActorSpawnParameters & SpawnParameters)
```

AST с фрагментами · строки 607–641

```
609 Вызывает check(SpawnParameters.Name != NAME_None)
610 Вызывает check(SpawnParameters.NameMode == FActorSpawnParameters::ESpawnActorNameMode::Required_Fatal)
612 Объявляет — AWorldDataLayers* WorldDataLayers = nullptr;
614 Если (UObject* ExistingObject = StaticFindObject(nullptr, SpawnParameters.OverrideLevel, *SpawnParameters.Name.ToString()))
616   Записывает в WorldDataLayers значение CastChecked<AWorldDataLayers>(ExistingObject)
617   Если (!IsValidChecked(WorldDataLayers))
620     Вызывает WorldDataLayers->Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
621     Записывает в WorldDataLayers значение nullptr
625 Если (!WorldDataLayers)
628   Объявляет — FScopedActorEditorContextSetExternalDataLayerAsset ScopeDisableCurrentEDL(nullptr);
629   Объявляет — FScopedOverrideSpawningLevelMountPointObject ScopeDisableOverrideEDL(nullptr);
630   Объявляет — UWorld* World = SpawnParameters.OverrideLevel->GetWorld();
631   Записывает в WorldDataLayers значение World->SpawnActor<AWorldDataLayers>(AWorldDataLayers::StaticClass(), SpawnParameters)
633 Иначе
635   Вызывает UE_LOGF(LogWorldPartition, Error, "Failed to create WorldDataLayers Actor. There is already a WorldDataLayer Actor named \"%ls\" ", *SpawnParameters.Name.ToString())
638 Вызывает check(WorldDataLayers)
640 Возвращает WorldDataLayers
```

<a id="sym-1361951"></a>

## AWorldDataLayers::GetDataLayerInstanceNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 643 · function

```
TArray<FName> AWorldDataLayers::GetDataLayerInstanceNames(const TArray<const UDataLayerAsset * > & InDataLayersAssets) const
```

AST · строки 643–654

```
645 Объявляет — TArray<FName> OutDataLayerNames;
646 Вызывает OutDataLayerNames.Reserve(InDataLayersAssets.Num())
648 Перебор — for (const UDataLayerInstance* DataLayerInstance : GetDataLayerInstances(InDataLayersAssets))
650   Вызывает OutDataLayerNames.Add(DataLayerInstance->GetFName())
653 Возвращает OutDataLayerNames
```

<a id="sym-1361952"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 656 · function

```
TArray<const UDataLayerInstance * > AWorldDataLayers::GetDataLayerInstances(const TArray<const UDataLayerAsset * > & InDataLayersAssets) const
```

AST · строки 656–670

```
658 Объявляет — TArray<const UDataLayerInstance*> OutDataLayers;
659 Вызывает OutDataLayers.Reserve(InDataLayersAssets.Num())
661 Перебор — for (const UDataLayerAsset* DataLayerAsset : InDataLayersAssets)
663   Если (const UDataLayerInstance* DataLayerObject = GetDataLayerInstance(DataLayerAsset))
665     Вызывает OutDataLayers.AddUnique(DataLayerObject)
669 Возвращает OutDataLayers
```

<a id="sym-1361953"></a>

## AWorldDataLayers::IsEmpty

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 672 · function

```
bool AWorldDataLayers::IsEmpty() const
```

AST · строки 672–675

```
674 Возвращает GetDataLayerInstances().IsEmpty() && TransientDataLayerInstances.IsEmpty()
```

<a id="sym-1361954"></a>

## AWorldDataLayers::AddDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 677 · function

```
void AWorldDataLayers::AddDataLayerInstance(UDataLayerInstance * InDataLayerInstance)
```

AST · строки 677–698

```
679 Вызывает check(InDataLayerInstance)
680 Объявляет — TSet<TObjectPtr<UDataLayerInstance>>& UsedDataLayerInstances = GetDataLayerInstances();
682 Объявляет — const bool bDirty = !bUseExternalPackageDataLayerInstances;
683 Вызывает Modify(bDirty)
684 Вызывает check(GetLevel())
685 Вызывает check(GetLevel()->IsUsingExternalObjects())
686 Вызывает check(!UsedDataLayerInstances.Contains(InDataLayerInstance))
687 Вызывает UsedDataLayerInstances.Add(InDataLayerInstance)
688 Если (InDataLayerInstance->IsPackageExternal())
690   Вызывает InDataLayerInstance->MarkPackageDirty()
692 Если (UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(InDataLayerInstance))
694   Вызывает check(TransientDataLayerInstances.IsEmpty())
695   Вызывает check(!RootExternalDataLayerInstance)
696   Записывает в RootExternalDataLayerInstance значение ExternalDataLayerInstance
```

<a id="sym-1361955"></a>

## AWorldDataLayers::RemoveDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 700 · function

```
int32 AWorldDataLayers::RemoveDataLayers(const TArray<UDataLayerInstance * > & InDataLayerInstances,bool bInResolveActorDescContainers)
```

AST · строки 700–732

```
702 Объявляет — int32 RemovedCount = 0;
704 Объявляет — TSet<TObjectPtr<UDataLayerInstance>>& UsedDataLayerInstances = GetDataLayerInstances();
705 Перебор — for (UDataLayerInstance* DataLayerInstance : InDataLayerInstances)
707   Если (UsedDataLayerInstances.Contains(DataLayerInstance))
710     Объявляет — const bool bDirty = !bUseExternalPackageDataLayerInstances;
711     Вызывает Modify(bDirty)
712     Вызывает DataLayerInstance->Modify()
713     Вызывает DataLayerInstance->OnRemovedFromWorldDataLayers()
714     Вызывает UsedDataLayerInstances.Remove(DataLayerInstance)
715     Если (DataLayerInstance->IsPackageExternal())
717       Вызывает DataLayerInstance->MarkAsGarbage()
719     Операция — RemovedCount++
723 Если (RemovedCount > 0)
725   Если (bInResolveActorDescContainers)
727     Вызывает ResolveActorDescContainers()
731 Возвращает RemovedCount
```

<a id="sym-1361956"></a>

## AWorldDataLayers::RemoveDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 734 · function

```
bool AWorldDataLayers::RemoveDataLayer(const UDataLayerInstance * InDataLayerInstance,bool bInResolveActorDescContainers)
```

AST · строки 734–737

```
736 Возвращает RemoveDataLayers({ const_cast<UDataLayerInstance*>(InDataLayerInstance) }, bInResolveActorDescContainers) > 0
```

<a id="sym-1361957"></a>

## AWorldDataLayers::SetAllowRuntimeDataLayerEditing

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 739 · function

```
void AWorldDataLayers::SetAllowRuntimeDataLayerEditing(bool bInAllowRuntimeDataLayerEditing)
```

AST · строки 739–746

```
741 Если (bAllowRuntimeDataLayerEditing != bInAllowRuntimeDataLayerEditing)
743   Вызывает Modify()
744   Записывает в bAllowRuntimeDataLayerEditing значение bInAllowRuntimeDataLayerEditing
```

<a id="sym-1361958"></a>

## AWorldDataLayers::IsActorEditorContextCurrentColorized

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 748 · function

```
bool AWorldDataLayers::IsActorEditorContextCurrentColorized(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 748–751

```
750 Возвращает InDataLayerInstance && !CurrentDataLayers.CurrentColorizedDataLayerInstanceName.IsNone() && (InDataLayerInstance->GetFName() == CurrentDataLayers.CurrentColorizedDataLayerInstanceName)
```

<a id="sym-1361959"></a>

## AWorldDataLayers::IsInActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 753 · function

```
bool AWorldDataLayers::IsInActorEditorContext(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 753–774

```
755 Перебор — for (const FName& DataLayerInstanceName : CurrentDataLayers.DataLayerInstanceNames)
757   Объявляет — const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName);
758   Если (DataLayerInstance && (DataLayerInstance == InDataLayerInstance) && !DataLayerInstance->IsReadOnly())
760     Возвращает true
764 Если (const UDataLayerInstance* ExternalDataLayerInstance = GetDataLayerInstance(CurrentDataLayers.ExternalDataLayerName))
766   Вызывает check(ExternalDataLayerInstance->IsA<UExternalDataLayerInstance>())
767   Если (ExternalDataLayerInstance && ExternalDataLayerInstance == InDataLayerInstance)
769     Возвращает true
773 Возвращает false
```

<a id="sym-1361960"></a>

## AWorldDataLayers::UpdateCurrentColorizedDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 776 · function

```
void AWorldDataLayers::UpdateCurrentColorizedDataLayerInstance()
```

AST · строки 776–797

```
778 Вызывает Modify(/*bDirty*/false)
779 Записывает в CurrentDataLayers.CurrentColorizedDataLayerInstanceName значение NAME_None
780 Объявляет — TArray<UDataLayerInstance*> ContextDataLayerInstances = GetActorEditorContextDataLayers();
781 Если (ContextDataLayerInstances.Num() == 1)
783   Записывает в CurrentDataLayers.CurrentColorizedDataLayerInstanceName значение ContextDataLayerInstances[0]->GetFName()
785 Иначе
785   Если (ContextDataLayerInstances.Num() == 2)
787     Перебор — for (UDataLayerInstance* DataLayerInstance : ContextDataLayerInstances)
789       Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = DataLayerInstance->GetRootExternalDataLayerInstance();
790       Если (ExternalDataLayerInstance && (ExternalDataLayerInstance != DataLayerInstance) && ContextDataLayerInstances.Contains(ExternalDataLayerInstance))
792         Записывает в CurrentDataLayers.CurrentColorizedDataLayerInstanceName значение DataLayerInstance->GetFName()
793         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1361961"></a>

## AWorldDataLayers::AddToActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 799 · function

```
bool AWorldDataLayers::AddToActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

AST с фрагментами · строки 799–850

```
801 Операция — ON_SCOPE_EXIT { UpdateCurrentColorizedDataLayerInstance(); }
803 Вызывает check(InDataLayerInstance->CanBeInActorEditorContext())
804 Вызывает check(ContainsDataLayer(InDataLayerInstance))
806 Объявляет — bool bSuccess = false;
807 Если (UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(InDataLayerInstance))
809   Вызывает Modify(/*bDirty*/false)
810   Записывает в CurrentDataLayers.ExternalDataLayerName значение ExternalDataLayerInstance->GetFName()
813   Объявляет — TArray<FName> ToRemove;
814   Перебор — for (const FName& DataLayerInstanceName : CurrentDataLayers.DataLayerInstanceNames)
816     Объявляет — const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName);
817     Объявляет — const UExternalDataLayerInstance* RootEDLInstance = DataLayerInstance ? DataLayerInstance->GetRootExternalDataLayerInstance() : nullptr;
818     Если (!DataLayerInstance || (RootEDLInstance && RootEDLInstance != ExternalDataLayerInstance))
820       Вызывает ToRemove.Add(DataLayerInstanceName)
823   Перебор — for (const FName& DataLayerInstanceName : ToRemove)
825     Вызывает CurrentDataLayers.DataLayerInstanceNames.Remove(DataLayerInstanceName)
829   Вызывает IContentBundleEditorSubsystemInterface::Get()->DeactivateCurrentContentBundleEditing()
831   Записывает в bSuccess значение true
833 Иначе
833   Если (!CurrentDataLayers.DataLayerInstanceNames.Contains(InDataLayerInstance->GetFName()))
835     Вызывает Modify(/*bDirty*/false)
836     Вызывает CurrentDataLayers.DataLayerInstanceNames.Add(InDataLayerInstance->GetFName())
837     Записывает в bSuccess значение true
840     Если (const UExternalDataLayerInstance* RootEDLInstance = InDataLayerInstance->GetRootExternalDataLayerInstance())
842       Если (!AddToActorEditorContext(const_cast<UExternalDataLayerInstance*>(RootEDLInstance)))
844         Записывает в bSuccess значение false
849 Возвращает bSuccess
```

<a id="sym-1361962"></a>

## AWorldDataLayers::RemoveFromActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 852 · function

```
bool AWorldDataLayers::RemoveFromActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

AST с фрагментами · строки 852–888

```
854 Операция — ON_SCOPE_EXIT { UpdateCurrentColorizedDataLayerInstance(); }
856 Вызывает check(ContainsDataLayer(InDataLayerInstance))
858 Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = Cast<UExternalDataLayerInstance>(InDataLayerInstance);
859 Объявляет — const FName ExternalDataLayerName = ExternalDataLayerInstance ? ExternalDataLayerInstance->GetFName() : NAME_None;
860 Если (!ExternalDataLayerName.IsNone() && (CurrentDataLayers.ExternalDataLayerName == ExternalDataLayerName))
862   Вызывает Modify(/*bDirty*/false)
863   Записывает в CurrentDataLayers.ExternalDataLayerName значение NAME_None
865   Объявляет — TArray<FName> ToRemove;
866   Перебор — for (const FName& DataLayerInstanceName : CurrentDataLayers.DataLayerInstanceNames)
868     Объявляет — const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName);
869     Объявляет — const UExternalDataLayerInstance* RootEDLInstance = DataLayerInstance ? DataLayerInstance->GetRootExternalDataLayerInstance() : nullptr;
870     Если (!DataLayerInstance || (RootEDLInstance && RootEDLInstance == ExternalDataLayerInstance))
872       Вызывает ToRemove.Add(DataLayerInstanceName)
875   Перебор — for (const FName& DataLayerInstanceName : ToRemove)
877     Вызывает CurrentDataLayers.DataLayerInstanceNames.Remove(DataLayerInstanceName)
879   Возвращает true
881 Иначе
881   Если (CurrentDataLayers.DataLayerInstanceNames.Contains(InDataLayerInstance->GetFName()))
883     Вызывает Modify(/*bDirty*/false)
884     Вызывает CurrentDataLayers.DataLayerInstanceNames.Remove(InDataLayerInstance->GetFName())
885     Возвращает true
887 Возвращает false
```

<a id="sym-1361963"></a>

## AWorldDataLayers::PushActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 890 · function

```
void AWorldDataLayers::PushActorEditorContext(int32 InContextID,bool bDuplicateContext)
```

AST · строки 890–899

```
892 Вызывает Modify(/*bDirty*/false)
893 Записывает в CurrentDataLayers.ContextID значение InContextID
894 Вызывает CurrentDataLayersStack.Push(CurrentDataLayers)
895 Если (!bDuplicateContext)
897   Вызывает CurrentDataLayers.Reset()
```

<a id="sym-1361964"></a>

## AWorldDataLayers::PopActorEditorContext

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 901 · function

```
void AWorldDataLayers::PopActorEditorContext(int32 InContextID)
```

AST · строки 901–915

```
903 Если (Algo::FindByPredicate(CurrentDataLayersStack, [InContextID](FActorPlacementDataLayers& Element) { return Element.ContextID == InContextID; }))
905   Вызывает Modify(/*bDirty*/false)
906   Цикл с условием — while (!CurrentDataLayersStack.IsEmpty())
908     Записывает в CurrentDataLayers значение CurrentDataLayersStack.Pop()
909     Если (CurrentDataLayers.ContextID == InContextID)
911       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1361965"></a>

## AWorldDataLayers::PopActorEditorContext::__anoneb1403210802

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 903 · function

```
AWorldDataLayers::PopActorEditorContext::__anoneb1403210802(FActorPlacementDataLayers& Element)
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [InContextID]
903 Возвращает Element.ContextID == InContextID
```

<a id="sym-1361966"></a>

## AWorldDataLayers::GetActorEditorContextDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 917 · function

```
TArray<UDataLayerInstance * > AWorldDataLayers::GetActorEditorContextDataLayers() const
```

AST · строки 917–936

```
919 Объявляет — TArray<UDataLayerInstance*> Result;
920 Перебор — for (const FName& DataLayerInstanceName : CurrentDataLayers.DataLayerInstanceNames)
922   Объявляет — const UDataLayerInstance* DataLayerInstance = GetDataLayerInstance(DataLayerInstanceName);
923   Если (DataLayerInstance && !DataLayerInstance->IsReadOnly())
925     Вызывает Result.Add(const_cast<UDataLayerInstance*>(DataLayerInstance))
929 Если (const UDataLayerInstance* ExternalDataLayerInstance = GetDataLayerInstance(CurrentDataLayers.ExternalDataLayerName))
931   Вызывает check(ExternalDataLayerInstance->IsA<UExternalDataLayerInstance>())
932   Вызывает Result.Add(const_cast<UDataLayerInstance*>(ExternalDataLayerInstance))
935 Возвращает Result
```

<a id="sym-1361967"></a>

## AWorldDataLayers::ContainsDataLayer

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 940 · function

```
bool AWorldDataLayers::ContainsDataLayer(const UDataLayerInstance * InDataLayerInstance) const
```

AST · строки 940–957

```
942 Если (GetDataLayerInstances().Contains(InDataLayerInstance) || TransientDataLayerInstances.Contains(InDataLayerInstance))
944   Возвращает true
946 Иначе
946   Если (!TransientDataLayerInstances.IsEmpty())
948     Перебор — for (UDataLayerInstance* DataLayerInstance : TransientDataLayerInstances)
950       Если (GetDataLayerInstancesFromProvider(DataLayerInstance).Contains(InDataLayerInstance))
952         Возвращает true
956 Возвращает false
```

<a id="sym-1361968"></a>

## AWorldDataLayers::GetDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 959 · function

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstance(const FName & InDataLayerInstanceName) const
```

AST · строки 959–991

```
961 Если (InDataLayerInstanceName.IsNone())
963   Возвращает nullptr
966 Ветка препроцессора — #if WITH_EDITOR
968   Объявляет — const UDataLayerInstance* FoundDataLayerInstance = nullptr;
969   Вызывает ForEachDataLayerInstance([InDataLayerInstanceName, &FoundDataLayerInstance](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->GetFName() == InDataLayerInstanceName) { FoundDataLayerInstance = DataLayerInstance; return false; } return true; })
978   Если (FoundDataLayerInstance)
980     Возвращает FoundDataLayerInstance
983   Ветка препроцессора — #else
984     Если (const UDataLayerInstance* const* FoundDataLayerInstance = InstanceNameToInstance.Find(InDataLayerInstanceName))
986       Возвращает *FoundDataLayerInstance
990 Возвращает nullptr
```

<a id="sym-1361969"></a>

## AWorldDataLayers::GetDataLayerInstance::__anoneb1403210902

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 970 · function

```
AWorldDataLayers::GetDataLayerInstance::__anoneb1403210902(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 970–977

```
969 Захват лямбды — [InDataLayerInstanceName, &FoundDataLayerInstance]
971 Если (DataLayerInstance->GetFName() == InDataLayerInstanceName)
973   Записывает в FoundDataLayerInstance значение DataLayerInstance
974   Возвращает false
976 Возвращает true
```

<a id="sym-1361970"></a>

## AWorldDataLayers::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 993 · function

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

AST · строки 993–1019

```
995 Если (InDataLayerAssetPathName.IsNone())
997   Возвращает nullptr
1000 Ветка препроцессора — #if WITH_EDITOR
1001   Объявляет — const UDataLayerInstance* FoundDataLayerInstance = nullptr;
1002   Вызывает ForEachDataLayerInstance([InDataLayerAssetPathName, &FoundDataLayerInstance](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->GetDataLayerFullName().Equals(InDataLayerAssetPathName.ToString(), ESearchCase::IgnoreCase)) { FoundDataLayerInstance = DataLayerInstance; return false; } return true; })
1011   Возвращает FoundDataLayerInstance
1012   Ветка препроцессора — #else
1013     Если (const UDataLayerInstance* const* FoundDataLayerInstance = AssetNameToInstance.Find(InDataLayerAssetPathName.ToString()))
1015       Возвращает *FoundDataLayerInstance
1017     Возвращает nullptr
```

<a id="sym-1361971"></a>

## AWorldDataLayers::GetDataLayerInstanceFromAssetName::__anoneb1403210a02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1003 · function

```
AWorldDataLayers::GetDataLayerInstanceFromAssetName::__anoneb1403210a02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1003–1010

```
1002 Захват лямбды — [InDataLayerAssetPathName, &FoundDataLayerInstance]
1004 Если (DataLayerInstance->GetDataLayerFullName().Equals(InDataLayerAssetPathName.ToString(), ESearchCase::IgnoreCase))
1006   Записывает в FoundDataLayerInstance значение DataLayerInstance
1007   Возвращает false
1009 Возвращает true
```

<a id="sym-1361972"></a>

## AWorldDataLayers::GetDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1021 · function

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstance(const UDataLayerAsset * InDataLayerAsset) const
```

AST · строки 1021–1047

```
1023 Если (InDataLayerAsset == nullptr)
1025   Возвращает nullptr
1028 Ветка препроцессора — #if WITH_EDITOR
1029   Объявляет — const UDataLayerInstance* FoundDataLayerInstance = nullptr;
1030   Вызывает ForEachDataLayerInstance([InDataLayerAsset, &FoundDataLayerInstance](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->GetAsset() == InDataLayerAsset) { FoundDataLayerInstance = DataLayerInstance; return false; } return true; })
1039   Возвращает FoundDataLayerInstance
1040   Ветка препроцессора — #else
1041     Если (const UDataLayerInstance* const* FoundDataLayerInstance = AssetNameToInstance.Find(InDataLayerAsset->GetPathName()))
1043       Возвращает *FoundDataLayerInstance
1045     Возвращает nullptr
```

<a id="sym-1361973"></a>

## AWorldDataLayers::GetDataLayerInstance::__anoneb1403210b02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1031 · function

```
AWorldDataLayers::GetDataLayerInstance::__anoneb1403210b02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1031–1038

```
1030 Захват лямбды — [InDataLayerAsset, &FoundDataLayerInstance]
1032 Если (DataLayerInstance->GetAsset() == InDataLayerAsset)
1034   Записывает в FoundDataLayerInstance значение DataLayerInstance
1035   Возвращает false
1037 Возвращает true
```

<a id="sym-1361974"></a>

## AWorldDataLayers::IsExternalDataLayerWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1049 · function

```
bool AWorldDataLayers::IsExternalDataLayerWorldDataLayers() const
```

AST · строки 1049–1052

```
1051 Возвращает !!GetRootExternalDataLayerInstance()
```

<a id="sym-1361975"></a>

## AWorldDataLayers::GetExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1054 · function

```
UExternalDataLayerInstance * AWorldDataLayers::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 1054–1062

```
1056 Если (UDataLayerInstance* DataLayerInstance = const_cast<UDataLayerInstance*>(GetDataLayerInstance(InExternalDataLayerAsset)))
1058   Возвращает CastChecked<UExternalDataLayerInstance>(DataLayerInstance)
1061 Возвращает nullptr
```

<a id="sym-1361976"></a>

## AWorldDataLayers::GetExternalDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1064 · function

```
const UExternalDataLayerInstance * AWorldDataLayers::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

AST · строки 1064–1067

```
1066 Возвращает const_cast<AWorldDataLayers*>(this)->GetExternalDataLayerInstance(InExternalDataLayerAsset)
```

<a id="sym-1361977"></a>

## AWorldDataLayers::ForEachDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1069 · function

```
void AWorldDataLayers::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func)
```

AST · строки 1069–1089

```
1071 Перебор — for (UDataLayerInstance* DataLayerInstance : GetDataLayerInstances())
1073   Если (DataLayerInstance && !Func(DataLayerInstance))
1075     Завершает вызов без значения
1079 Перебор — for (UDataLayerInstance* DataLayerInstance : TransientDataLayerInstances)
1081   Перебор — for (UDataLayerInstance* TransientDataLayerInstance : GetDataLayerInstancesFromProvider(DataLayerInstance))
1083     Если (TransientDataLayerInstance && !Func(TransientDataLayerInstance))
1085       Завершает вызов без значения
```

<a id="sym-1361978"></a>

## AWorldDataLayers::ForEachDataLayerInstance

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1091 · function

```
void AWorldDataLayers::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func) const
```

AST · строки 1091–1094

```
1093 Вызывает const_cast<AWorldDataLayers*>(this)->ForEachDataLayerInstance(Func)
```

<a id="sym-1361979"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1096 · function

```
TArray<const UDataLayerInstance * > AWorldDataLayers::GetDataLayerInstances(const TArray<FName> & InDataLayerInstanceNames) const
```

AST · строки 1096–1110

```
1098 Объявляет — TArray<const UDataLayerInstance*> OutDataLayers;
1099 Вызывает OutDataLayers.Reserve(InDataLayerInstanceNames.Num())
1101 Перебор — for (const FName& DataLayerInstanceName : InDataLayerInstanceNames)
1103   Если (const UDataLayerInstance* DataLayerObject = GetDataLayerInstance(DataLayerInstanceName))
1105     Вызывает OutDataLayers.AddUnique(DataLayerObject)
1109 Возвращает OutDataLayers
```

<a id="sym-1361980"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1112 · function

```
TSet<TObjectPtr<UDataLayerInstance>> & AWorldDataLayers::GetDataLayerInstances()
```

Границы Ctags · строки 1112–1127

```
1114 Ветка препроцессора — #if WITH_EDITOR
1115   Если (IsUsingExternalPackageDataLayerInstances())
1117     Вызывает check(DataLayerInstances.IsEmpty())
1118     Вызывает check(LoadedExternalPackageDataLayerInstances.IsEmpty())
1119     Возвращает ExternalPackageDataLayerInstances
1121   Иначе
1123     Вызывает check(ExternalPackageDataLayerInstances.IsEmpty())
1126 Возвращает DataLayerInstances
```

<a id="sym-1361981"></a>

## AWorldDataLayers::InitializeExternalPackageDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1130 · function

```
void AWorldDataLayers::InitializeExternalPackageDataLayerInstances()
```

AST · строки 1130–1135

```
1132 Вызывает check(IsUsingExternalPackageDataLayerInstances())
1133 Вызывает ExternalPackageDataLayerInstances.Append(LoadedExternalPackageDataLayerInstances)
1134 Вызывает LoadedExternalPackageDataLayerInstances.Reset()
```

<a id="sym-1361982"></a>

## AWorldDataLayers::OnDataLayerManagerInitialized

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1138 · function

```
void AWorldDataLayers::OnDataLayerManagerInitialized()
```

AST · строки 1138–1199

```
1140 Ветка препроцессора — #if WITH_EDITOR
1142   Если (IsUsingExternalPackageDataLayerInstances())
1144     Вызывает InitializeExternalPackageDataLayerInstances()
1147   Если (IsRunningCookCommandlet())
1150     Вызывает UE_CLOGF(IsUsingExternalPackageDataLayerInstances(), LogWorldPartition, Display, "Internalizing DataLayerInstances in %ls in package (%ls)", *GetPathName(), *GetPackage()->GetName())
1151     Вызывает SetUseExternalPackageDataLayerInstances(false)
1152     Вызывает UE_CLOGF(IsUsingExternalPackageDataLayerInstances(), LogWorldPartition, Error, "Error while internalizing DataLayerInstances.")
1155   Если (RootExternalDataLayerInstance)
1157     Объявляет — TArray<UDataLayerInstance*> ToDelete;
1158     Вызывает ForEachDataLayerInstance([&ToDelete, this](UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->IsA<UExternalDataLayerInstance>() && RootExternalDataLayerInstance != DataLayerInstance) { ToDelete.Add(DataLayerInstance); } return true; })
1166     Вызывает RemoveDataLayers(ToDelete)
1170   Если (IsRunningCookCommandlet() || GetWorld()->IsGameWorld())
1172     Вызывает RemoveEditorDataLayers()
1175   Объявляет — TSet<const UDataLayerAsset*> SettingsDataLayerAssetsLoadedInEditor;
1176   Объявляет — TSet<const UDataLayerAsset*> SettingsDataLayerAssetsNotLoadedInEditor;
1177   Вызывает SettingsDataLayerAssetsLoadedInEditor.Append(GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetWorldDataLayerAssetsLoadedInEditor(GetWorld()))
1178   Вызывает SettingsDataLayerAssetsNotLoadedInEditor.Append(GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetWorldDataLayerAssetsNotLoadedInEditor(GetWorld()))
1181   Вызывает ForEachDataLayerInstance([&SettingsDataLayerAssetsLoadedInEditor, &SettingsDataLayerAssetsNotLoadedInEditor](UDataLayerInstance* DataLayerInstance) { bool bIsLoadedInEditor = DataLayerInstance->IsInitiallyLoadedInEditor(); const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset(); if (SettingsDataLayerAssetsLoadedInEditor.Contains(DataLayerAsset)) { bIsLoadedInEditor = true; } else if (SettingsDataLayerAssetsNotLoadedInEditor.Contains(DataLayerAsset)) { bIsLoadedInEditor = false; } DataLayerInstance->SetIsLoadedInEditor(bIsLoadedInEditor, /*bFromUserChange*/false); return true; })
1198 Вызывает InitializeDataLayerRuntimeStates()
```

<a id="sym-1361983"></a>

## AWorldDataLayers::OnDataLayerManagerInitialized::__anoneb1403210c02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1159 · function

```
AWorldDataLayers::OnDataLayerManagerInitialized::__anoneb1403210c02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1159–1165

```
1158 Захват лямбды — [&ToDelete, this]
1160 Если (DataLayerInstance->IsA<UExternalDataLayerInstance>() && RootExternalDataLayerInstance != DataLayerInstance)
1162   Вызывает ToDelete.Add(DataLayerInstance)
1164 Возвращает true
```

<a id="sym-1361984"></a>

## AWorldDataLayers::OnDataLayerManagerInitialized::__anoneb1403210d02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1182 · function

```
AWorldDataLayers::OnDataLayerManagerInitialized::__anoneb1403210d02(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1182–1195

```
1181 Захват лямбды — [&SettingsDataLayerAssetsLoadedInEditor, &SettingsDataLayerAssetsNotLoadedInEditor]
1183 Объявляет — bool bIsLoadedInEditor = DataLayerInstance->IsInitiallyLoadedInEditor();
1184 Объявляет — const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset();
1185 Если (SettingsDataLayerAssetsLoadedInEditor.Contains(DataLayerAsset))
1187   Записывает в bIsLoadedInEditor значение true
1189 Иначе
1189   Если (SettingsDataLayerAssetsNotLoadedInEditor.Contains(DataLayerAsset))
1191     Записывает в bIsLoadedInEditor значение false
1193 Вызывает DataLayerInstance->SetIsLoadedInEditor(bIsLoadedInEditor, /*bFromUserChange*/false)
1194 Возвращает true
```

<a id="sym-1361985"></a>

## AWorldDataLayers::OnDataLayerManagerDeinitialized

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1201 · function

```
void AWorldDataLayers::OnDataLayerManagerDeinitialized()
```

Передаёт управление ResetDataLayerRuntimeStates с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1201–1204

```
1203 Вызывает ResetDataLayerRuntimeStates(false)
```

<a id="sym-1361986"></a>

## AWorldDataLayers::Serialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1206 · function

```
void AWorldDataLayers::Serialize(FArchive & Ar)
```

AST · строки 1206–1217

```
1208 Вызывает Super::Serialize(Ar)
1210 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1212   Если ((Ar.GetPortFlags() & PPF_Duplicate) && Ar.IsPersistent())
1214     Операция — Ar << ExternalPackageDataLayerInstances
```

<a id="sym-1361987"></a>

## AWorldDataLayers::PostLoad

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1219 · function

```
void AWorldDataLayers::PostLoad()
```

AST с фрагментами · строки 1219–1264

```
1221 Вызывает Super::PostLoad()
1223 Объявляет — ULevel* Level = GetLevel();
1224 Ветка препроцессора — #if WITH_EDITOR
1228   Вызывает check(Level || IsExternalDataLayerWorldDataLayers())
1229   Если (Level)
1229     Операция — 
1232 Вызывает Level->ConditionalPostLoad()
1236 Если ((GetTypedOuter<UWorld>()->GetWorldDataLayers() == nullptr) && (GetFName() == GetWorldPartitionWorldDataLayersName()))
1238   Вызывает GetTypedOuter<UWorld>()->SetWorldDataLayers(this)
1241 Ветка препроцессора — #if WITH_EDITOR
1242   Если (!Level->bWasDuplicated && IsUsingExternalPackageDataLayerInstances())
1245     Вызывает FExternalPackageHelper::LoadObjectsFromExternalPackages<UDataLayerInstance>(this, [this](UDataLayerInstance* LoadedDataLayerInstance) { check(IsValid(LoadedDataLayerInstance)); LoadedExternalPackageDataLayerInstances.Add(LoadedDataLayerInstance); })
1254 Ветка препроцессора — #if WITH_EDITOR
1255   Записывает в bListedInSceneOutliner значение true
1256   Ветка препроцессора — #else
1258     Вызывает ForEachDataLayerInstance([this](const UDataLayerInstance* DataLayerInstance) { UpdateAccelerationTable(DataLayerInstance, true); return true; })
```

<a id="sym-1361988"></a>

## AWorldDataLayers::PostLoad::__anoneb1403210e02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1246 · function

```
AWorldDataLayers::PostLoad::__anoneb1403210e02(UDataLayerInstance* LoadedDataLayerInstance)
```

Лямбда AST · строки 1246–1249

```
1245 Захват лямбды — [this]
1247 Вызывает check(IsValid(LoadedDataLayerInstance))
1248 Вызывает LoadedExternalPackageDataLayerInstances.Add(LoadedDataLayerInstance)
```

<a id="sym-1361989"></a>

## AWorldDataLayers::PostLoad::__anoneb1403210f02

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1259 · function

```
AWorldDataLayers::PostLoad::__anoneb1403210f02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1259–1262

```
1258 Захват лямбды — [this]
1260 Вызывает UpdateAccelerationTable(DataLayerInstance, true)
1261 Возвращает true
```

<a id="sym-1361990"></a>

## AWorldDataLayers::UpdateAccelerationTable

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1267 · function

```
void AWorldDataLayers::UpdateAccelerationTable(const UDataLayerInstance * DataLayerInstance,bool bIsAdding)
```

AST · строки 1267–1289

```
1269 Если (bIsAdding)
1271   Вызывает InstanceNameToInstance.Add(DataLayerInstance->GetFName(), DataLayerInstance)
1273 Иначе
1275   Вызывает InstanceNameToInstance.Remove(DataLayerInstance->GetFName())
1278 Если (const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset())
1280   Если (bIsAdding)
1282     Вызывает AssetNameToInstance.Add(DataLayerAsset->GetPathName(), DataLayerInstance)
1284   Иначе
1286     Вызывает AssetNameToInstance.Remove(DataLayerAsset->GetPathName())
```

<a id="sym-1361991"></a>

## AWorldDataLayers::CanReferenceDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1294 · function

```
bool AWorldDataLayers::CanReferenceDataLayerAsset(const UDataLayerAsset * InDataLayerAsset,FText * OutFailureReason) const
```

AST · строки 1294–1337

```
1296 Объявляет — auto PassesAssetReferenceFiltering = [](const UObject* InReferencingObject, const UDataLayerAsset* InDataLayerAsset, FText* OutReason) { FAssetReferenceFilterContext AssetReferenceFilterContext; AssetReferenceFilterContext.AddReferencingAsset(FAssetData(InReferencingObject)); TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr; return AssetReferenceFilter.IsValid() ? AssetReferenceFilter->PassesFilter(FAssetData(InDataLayerAsset), OutReason) : true; };
1304 Объявляет — const UExternalDataLayerAsset* RootExternalDataLayerAsset = GetRootExternalDataLayerAsset();
1305 Объявляет — const UObject* ReferencingObject = RootExternalDataLayerAsset ? Cast<UObject>(RootExternalDataLayerAsset) : Cast<UObject>(this);
1306 Если (!PassesAssetReferenceFiltering(ReferencingObject, InDataLayerAsset, OutFailureReason))
1308   Возвращает false
1311 Иначе
1311   Если (InDataLayerAsset && (RootExternalDataLayerAsset == InDataLayerAsset))
1313     Объявляет — const UPackage* Package = GetPackage();
1314     Объявляет — const FString PackageName = !Package->GetLoadedPath().IsEmpty() ? Package->GetLoadedPath().GetPackageName() : Package->GetName();
1316     Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
1317     Объявляет — const FString AssetMountPoint = FPackageName::GetPackageMountPoint(InDataLayerAsset->GetPackage()->GetName()).ToString();
1318     Объявляет — const FString ThisMountPoint = FPackageName::GetPackageMountPoint(PackageName).ToString();
1319     Объявляет — TSharedPtr<IPlugin> AssetPlugin = PluginManager.FindPluginFromPath(AssetMountPoint);
1320     Объявляет — TSharedPtr<IPlugin> ThisPlugin = PluginManager.FindPluginFromPath(ThisMountPoint);
1321     Если (AssetPlugin != ThisPlugin)
1323       Если (OutFailureReason)
1325         Записывает в *OutFailureReason значение FText::Format(LOCTEXT("WorldDataLayerAndDataLayerAssetPluginMismatch", "{0} part of {1}'{2}' cannot be referenced by {3} part of {4}'{5}'."), FText::FromString(InDataLayerAsset->GetName()), FText::FromString(AssetPlugin.IsValid() ? TEXT("plugin ") : TEXT("")), FText::FromString(AssetMountPoint), FText::FromString(GetActorLabel()), FText::FromString(ThisPlugin.IsValid() ? TEXT("plugin ") : TEXT("")), FText::FromString(ThisMountPoint))
1333       Возвращает false
1336 Возвращает true
```

<a id="sym-1361992"></a>

## AWorldDataLayers::CanReferenceDataLayerAsset::__anoneb1403211002

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1297 · function

```
AWorldDataLayers::CanReferenceDataLayerAsset::__anoneb1403211002(const UObject* InReferencingObject, const UDataLayerAsset* InDataLayerAsset, FText* OutReason)
```

Лямбда AST · строки 1297–1302

```
1296 Захват лямбды — []
1298 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
1299 Вызывает AssetReferenceFilterContext.AddReferencingAsset(FAssetData(InReferencingObject))
1300 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
1301 Возвращает AssetReferenceFilter.IsValid() ? AssetReferenceFilter->PassesFilter(FAssetData(InDataLayerAsset), OutReason) : true
```

<a id="sym-1361993"></a>

## AWorldDataLayers::RemoveEditorDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1339 · function

```
void AWorldDataLayers::RemoveEditorDataLayers()
```

AST · строки 1339–1351

```
1341 Объявляет — TArray<UDataLayerInstance*> EditorDataLayers;
1342 Вызывает ForEachDataLayerInstance([&EditorDataLayers](UDataLayerInstance* DataLayerInstance) { if (!DataLayerInstance->IsRuntime()) { EditorDataLayers.Add(DataLayerInstance); } return true; })
1350 Вызывает RemoveDataLayers(EditorDataLayers)
```

<a id="sym-1361994"></a>

## AWorldDataLayers::RemoveEditorDataLayers::__anoneb1403211102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1343 · function

```
AWorldDataLayers::RemoveEditorDataLayers::__anoneb1403211102(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1343–1349

```
1342 Захват лямбды — [&EditorDataLayers]
1344 Если (!DataLayerInstance->IsRuntime())
1346   Вызывает EditorDataLayers.Add(DataLayerInstance)
1348 Возвращает true
```

<a id="sym-1361995"></a>

## AWorldDataLayers::IsSubWorldDataLayers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1353 · function

```
bool AWorldDataLayers::IsSubWorldDataLayers() const
```

AST · строки 1353–1358

```
1355 Объявляет — UWorld* ActorWorld = GetWorld();
1356 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
1357 Возвращает ActorWorld != nullptr && OuterWorld != nullptr && (OuterWorld->GetFName() != ActorWorld->GetFName())
```

<a id="sym-1361996"></a>

## AWorldDataLayers::IsReadOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1360 · function

```
bool AWorldDataLayers::IsReadOnly(FText * OutReason) const
```

AST · строки 1360–1377

```
1362 Если (IsSubWorldDataLayers())
1364   Объявляет — const UWorld* ActorWorld = GetWorld();
1365   Объявляет — const ULevel* CurrentLevel = (ActorWorld && ActorWorld->GetCurrentLevel() && !ActorWorld->GetCurrentLevel()->IsPersistentLevel()) ? ActorWorld->GetCurrentLevel() : nullptr;
1366   Объявляет — const bool bIsCurrentLevelWorldDataLayers = CurrentLevel && (CurrentLevel == GetLevel());
1367   Если (!bIsCurrentLevelWorldDataLayers)
1369     Если (OutReason)
1371       Записывает в *OutReason значение LOCTEXT("WorldDataLayersIsReadOnly", "WorldDataLayers actor is read-only, it's not the Current Level's WorldDataLayers.")
1373     Возвращает true
1376 Возвращает false
```

<a id="sym-1361997"></a>

## AWorldDataLayers::SupportsExternalPackageDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1379 · function

```
bool AWorldDataLayers::SupportsExternalPackageDataLayerInstances() const
```

AST · строки 1379–1383

```
1381 Объявляет — ULevel* Level = GetLevel();
1382 Возвращает Level && Level->bIsPartitioned && Level->IsUsingExternalObjects()
```

<a id="sym-1361998"></a>

## AWorldDataLayers::SetUseExternalPackageDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1385 · function

```
bool AWorldDataLayers::SetUseExternalPackageDataLayerInstances(bool bInNewValue,bool bInInteractiveMode)
```

AST · строки 1385–1444

```
1387 Если (HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
1389   Возвращает false
1392 Если (bUseExternalPackageDataLayerInstances == bInNewValue)
1394   Возвращает false
1397 Вызывает check(SupportsExternalPackageDataLayerInstances())
1398 Объявляет — const bool bInteractiveMode = bInInteractiveMode && !IsRunningCommandlet();
1401 Объявляет — UPackage* Package = GetExternalPackage();
1402 Если (Package == GetTransientPackage() || Package->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(Package->GetName()))
1406   Если (bInteractiveMode)
1408     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UseExternalPackageDataLayerInstancesSaveActor", "You need to save the WorldDataLayers actor before changing the `Use External Package Data Layer Instances` option."))
1410   Вызывает UE_LOGF(LogWorldPartition, Warning, "You need to save the WorldDataLayers actor before changing the `Use External Package Data Layer Instances` option.")
1411   Возвращает false
1414 Если (bInteractiveMode && !IsEmpty())
1416   Объявляет — FText MessageTitle(LOCTEXT("ConvertDataLayerInstancesExternalPackagingDialog", "Convert Data Layer Instances External Packaging"));
1417   Объявляет — FText Message(LOCTEXT("ConvertDataLayerInstancesExternalPackagingMsg", "Do you want to convert external packaging for all data layer instances?"));
1418   Объявляет — EAppReturnType::Type ConvertAnswer = FMessageDialog::Open(EAppMsgType::YesNo, Message, MessageTitle);
1419   Если (ConvertAnswer != EAppReturnType::Yes)
1421     Возвращает false
1425 Вызывает Modify()
1427 Перебор — for (UDataLayerInstance* DataLayerInstance : GetDataLayerInstances())
1429   Вызывает check(DataLayerInstance->GetDirectOuterWorldDataLayers() == this)
1430   Объявляет — UPackage* PreviousPackage = DataLayerInstance->GetPackage();
1431   Вызывает FExternalPackageHelper::SetPackagingMode(DataLayerInstance, this, bInNewValue)
1432   Вызывает UE_LOGF(LogWorldPartition, Display, "DataLayerInstance %ls changed package from %ls to %ls", *DataLayerInstance->GetPathName(), *PreviousPackage->GetName(), *DataLayerInstance->GetPackage()->GetName())
1437 Записывает в bUseExternalPackageDataLayerInstances значение bInNewValue
1438 Вызывает Swap(DataLayerInstances, ExternalPackageDataLayerInstances)
1441 Вызывает GEditor->ResetTransaction(LOCTEXT("EActorFolderObjectsResetTrans", "WorldDataLayers Use External Package Data Layer Instances"))
1443 Возвращает true
```

<a id="sym-1361999"></a>

## AWorldDataLayers::ResolveActorDescContainers

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1446 · function

```
void AWorldDataLayers::ResolveActorDescContainers()
```

AST · строки 1446–1454

```
1450 Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
1452   Вызывает DataLayerManager->ResolveActorDescContainersDataLayers()
```

<a id="sym-1362000"></a>

## AWorldDataLayers::PreEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1456 · function

```
void AWorldDataLayers::PreEditUndo()
```

AST · строки 1456–1460

```
1458 Вызывает Super::PreEditUndo()
1459 Записывает в CachedDataLayerInstances значение GetDataLayerInstances()
```

