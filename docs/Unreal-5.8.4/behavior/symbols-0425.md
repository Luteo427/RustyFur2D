# Записи 424001–425000

[По модулям](README.md) · [Предыдущий том](symbols-0424.md) · [Следующий том](symbols-0426.md)

<a id="sym-424001"></a>

## AJA::Private::DeviceConnection::SetFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 955 · function

```
void AJA::Private::DeviceConnection::SetFormat(NTV2Channel InChannel,NTV2VideoFormat InFormat)
```

AST · строки 955–965

```
957 Объявляет — AJAAutoLock Lock(&ChannelLock);
958 Записывает в NotMultiVideoFormat значение InFormat
960 Объявляет — auto FoundIterator = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Other) { return Other->Channel == InChannel; });
961 Если (FoundIterator != std::end(ChannelInfos))
963   Записывает в (*FoundIterator)->VideoFormat значение InFormat
```

<a id="sym-424002"></a>

## AJA::Private::DeviceConnection::SetFormat::__anonbb071be61002

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 960 · function

```
AJA::Private::DeviceConnection::SetFormat::__anonbb071be61002(const ChannelInfo* Other)
```

Лямбда AST · строки 960–960

```
960 Захват лямбды — [=]
960 Возвращает Other->Channel == InChannel
```

<a id="sym-424003"></a>

## AJA::Private::DeviceConnection::Lock_EnableChannel_SDILinkHelper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 967 · function

```
bool AJA::Private::DeviceConnection::Lock_EnableChannel_SDILinkHelper(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel) const
```

AST · строки 967–1025

```
970 Объявляет — const NTV2Channel TransportChannel = Helpers::GetTransportTypeChannel(InTransportType, InChannel);
971 Объявляет — const int32_t NumberOfChannels = Helpers::GetNumberOfLinkChannel(InTransportType);
972 Если (NumberOfChannels != 1)
974   Если (TransportChannel != InChannel)
976     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Can't do a %s on channel '%d'. Did you mean channel '%d'?" , Helpers::TransportTypeToString(InTransportType) , uint32_t(InChannel) + 1 , uint32_t(TransportChannel) + 1)
980     Возвращает false
988 Объявляет — const int32_t NewMinChannel = (int32_t)InChannel;
989 Объявляет — const int32_t NewMaxChannel = (int32_t)InChannel + Helpers::GetNumberOfLinkChannel(InTransportType) - 1;
990 Перебор — for (ChannelInfo* Itt : ChannelInfos)
992   Если (Itt->Channel == InChannel)
994     Если (Itt->TransportType != InTransportType)
996       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to enable the channel '%d' on device '%s' as a '%s' but channel '%d' was already enabled.\n" , int32_t(InChannel) + 1 , InCard->GetDisplayName().c_str() , Helpers::TransportTypeToString(InTransportType) , int32_t(Itt->Channel) + 1)
1001       Возвращает false
1004   Иначе
1006     Объявляет — const int32_t IttMinChannel = (int32_t)Itt->Channel;
1007     Объявляет — const int32_t IttMaxChannel = (int32_t)Itt->Channel + Helpers::GetNumberOfLinkChannel(Itt->TransportType) - 1;
1009     Объявляет — const bool bNewMinInConflict = NewMinChannel >= IttMinChannel && NewMinChannel <= IttMaxChannel;
1010     Объявляет — const bool bNewMaxInConflict = NewMaxChannel >= IttMinChannel && NewMaxChannel <= IttMaxChannel;
1011     Если (bNewMinInConflict || bNewMaxInConflict)
1013       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to enable the channel '%d' on device '%s' as a '%s' but it was already enabled as a '%s' by channel '%d'.\n" , uint32_t(InChannel) + 1 , InCard->GetDisplayName().c_str() , Helpers::TransportTypeToString(InTransportType) , Helpers::TransportTypeToString(Itt->TransportType) , uint32_t(Itt->Channel) + 1)
1019       Возвращает false
1024 Возвращает true
```

<a id="sym-424004"></a>

## AJA::Private::DeviceConnection::Lock_EnableChannel_Helper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1027 · function

```
bool AJA::Private::DeviceConnection::Lock_EnableChannel_Helper(CNTV2Card * InCard,ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool bIsInput,bool bConnectChannel,bool bIsAutoDetected,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,NTV2VideoFormat & OutFoundVideoFormat,FAjaHDROptions & InOutHDROptions)
```

AST · строки 1027–1269

```
1029 Объявляет — NTV2DeviceID DeviceId = Card->GetDeviceID();
1030 Если (InChannel >= ::NTV2DeviceGetNumFrameStores(DeviceId))
1032   Вызывает UE_LOGF(LogAjaCore, Error, "Device: The device '%s' doesn't support channel '%d'", InCard->GetDisplayName().c_str(), uint32_t(InChannel) + 1)
1033   Возвращает false
1036 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
1038 Если (bConnectChannel || bIsInput)
1040   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1042     Вызывает AJA_CHECK(InCard->EnableChannel(NTV2Channel(int32_t(InChannel) + ChannelIndex)))
1046 Записывает в OutFoundVideoFormat значение InDesiredInputFormat
1049 Если (LTCFrameRate != NTV2_FRAMERATE_INVALID)
1051   Объявляет — bool bIsMultiFormatEnabled = false;
1052   Вызывает AJA_CHECK(InCard->GetMultiFormatMode(bIsMultiFormatEnabled))
1053   Если (bIsMultiFormatEnabled)
1055     Если (InChannel == NTV2Channel::NTV2_CHANNEL1 && !::IsMultiFormatCompatible(LTCFrameRate, ::GetNTV2FrameRateFromVideoFormat(OutFoundVideoFormat)))
1057       Вызывает UE_LOGF(LogAjaCore, Error, "Device: The device '%s' does support Multi Format but channel %d requested format's frame rate ('%s') and it's not compatible with the LTC reference frame rate ('%s').", InCard->GetDisplayName().c_str(), uint32_t(InChannel) + 1, NTV2FrameRateToString(::GetNTV2FrameRateFromVideoFormat(OutFoundVideoFormat)).c_str(), NTV2FrameRateToString(LTCFrameRate).c_str())
1058       Возвращает false
1061   Иначе
1063     Если (LTCFrameRate != ::GetNTV2FrameRateFromVideoFormat(OutFoundVideoFormat))
1065       Вызывает UE_LOGF(LogAjaCore, Warning, "Device: The device '%s' doesn't support Multi Format and channel %d requested format's frame rate ('%s') and it's not the same as the LTC reference frame rate ('%s').", InCard->GetDisplayName().c_str(), uint32_t(InChannel) + 1, NTV2FrameRateToString(::GetNTV2FrameRateFromVideoFormat(OutFoundVideoFormat)).c_str(), NTV2FrameRateToString(LTCFrameRate).c_str())
1066       Возвращает false
1071 Если (NotMultiVideoFormat != NTV2_FORMAT_UNKNOWN && NotMultiVideoFormat != OutFoundVideoFormat)
1073   Объявляет — bool bIsMultiFormatEnabled = false;
1074   Вызывает AJA_CHECK(InCard->GetMultiFormatMode(bIsMultiFormatEnabled))
1076   Если (bIsMultiFormatEnabled)
1078     Если (!::IsMultiFormatCompatible(NotMultiVideoFormat, OutFoundVideoFormat))
1080       Вызывает UE_LOGF(LogAjaCore, Error, "Device: The device '%s' does support Multi Format but channel %d requested format ('%s') and it's not compatible with the previous format ('%s').", InCard->GetDisplayName().c_str(), uint32_t(InChannel) + 1, NTV2VideoFormatToString(OutFoundVideoFormat).c_str(), NTV2VideoFormatToString(NotMultiVideoFormat).c_str())
1081       Возвращает false
1084   Иначе
1084     Если (!bIsAutoDetected)
1086       Вызывает UE_LOGF(LogAjaCore, Error, "Device: The device '%s' doesn't support Multi Format and channel %d requested format ('%s') which is not the same as previous format ('%s').", InCard->GetDisplayName().c_str(), uint32_t(InChannel) + 1, NTV2VideoFormatToString(OutFoundVideoFormat).c_str(), NTV2VideoFormatToString(NotMultiVideoFormat).c_str())
1087       Возвращает false
1091 Если (InChannel != NTV2_CHANNEL1)
1094   Объявляет — NTV2FrameRate DeviceFramerate = NTV2_FRAMERATE_INVALID;
1095   Вызывает AJA_CHECK(InCard->GetFrameRate(DeviceFramerate))
1097   Объявляет — NTV2FrameRate NewVideoFormatFrameRate = GetNTV2FrameRateFromVideoFormat(OutFoundVideoFormat);
1099   Объявляет — NTV2FrameRate NewVideoFormatFrameRateFamily = GetFrameRateFamily(NewVideoFormatFrameRate);
1101   Если (GetFrameRateFamily(DeviceFramerate) != NewVideoFormatFrameRateFamily)
1104     Объявляет — AJAAutoLock AutoLock(&ChannelInfoLock);
1108     Перебор — for (ChannelInfo* Info : ChannelInfos)
1110       Если (Info)
1112         Объявляет — NTV2FrameRate ChannelVideoFormatFrameRate = GetNTV2FrameRateFromVideoFormat(Info->VideoFormat);
1113         Если (NewVideoFormatFrameRateFamily != GetFrameRateFamily(ChannelVideoFormatFrameRate))
1115           Вызывает UE_LOGF(LogAjaCore, Error, "Device: Can't enable channel %d device '%s' because its framerate doesn't match an existing channel's framerate family.", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str())
1116           Возвращает false
1121     Вызывает AJA_CHECK(InCard->SetFrameRate(NewVideoFormatFrameRate))
1126 Записывает в NotMultiVideoFormat значение OutFoundVideoFormat
1128 Объявляет — const bool bIsSDI = Helpers::IsSdiTransport(InTransportType);
1129 Объявляет — const bool bIsHDMI = Helpers::IsHdmiTransport(InTransportType);
1138 Если (bHasBiDirectionalSDI && bIsSDI)
1140   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1142     Вызывает AJA_CHECK(InCard->SetSDITransmitEnable(NTV2Channel(int32_t(InChannel) + ChannelIndex), !bIsInput))
1144   Вызывает AJATime::Sleep(50 * 12)
1147 Если (bIsInput && bIsSDI)
1149   Объявляет — std::string FailureReason;
1150   Если (!Helpers::GetInputVideoFormat(InCard, InTransportType, InChannel, InInputSource, InDesiredInputFormat, OutFoundVideoFormat, true, FailureReason))
1152     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Initialization of the input failed for channel %d on device '%s'. %s", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str(), FailureReason.c_str())
1153     Возвращает false
1156   Если (!Helpers::GetInputHDRMetadata(InCard, InChannel, InOutHDROptions))
1158     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Could not fetch HDR metadata from channel %d on device '%s'.", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str())
1159     Возвращает false
1164 Если (bIsInput)
1167   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1169     Вызывает AJA_CHECK(InCard->SetMode(NTV2Channel(int32_t(InChannel) + ChannelIndex), NTV2_MODE_CAPTURE))
1172 Иначе
1175   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1177     Вызывает AJA_CHECK(InCard->SetMode(NTV2Channel(int32_t(InChannel) + ChannelIndex), NTV2_MODE_DISPLAY))
1181 Объявляет — const NTV2FrameBufferFormat FrameBufferFormat = Helpers::ConvertPixelFormatToFrameBufferFormat(InUEPixelFormat);
1182 Вызывает AJA_CHECK(InCard->SetVideoFormat(OutFoundVideoFormat, AJA_RETAIL_DEFAULT, false, InChannel))
1184 Объявляет — const NTV2HDRXferChars EOTF = Helpers::ConvertToAjaHDRXferChars(InOutHDROptions.EOTF);
1185 Объявляет — const NTV2HDRColorimetry Colorimetry = Helpers::ConvertToAjaHDRColorimetry(InOutHDROptions.Gamut);
1186 Объявляет — const NTV2HDRLuminance Luminance = Helpers::ConvertToAjaHDRLuminance(InOutHDROptions.Luminance);
1188 Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1190   Вызывает AJA_CHECK(InCard->SetFrameBufferFormat(NTV2Channel(int32_t(InChannel) + ChannelIndex), FrameBufferFormat, AJA_RETAIL_DEFAULT, EOTF, Colorimetry, Luminance))
1194 Если (bConnectChannel)
1196   Если (bIsSDI)
1198     Объявляет — const bool bIsSignalRgb = false;
1199     Объявляет — const bool bWillUseKey = false;
1200     Вызывает Helpers::RouteSdiSignal(InCard, InTransportType, InChannel, OutFoundVideoFormat, FrameBufferFormat, bIsInput, bIsSignalRgb, bWillUseKey)
1202   Иначе
1202     Если (bIsHDMI)
1204       Вызывает Helpers::RouteHdmiSignal(InCard, InTransportType, InInputSource, InChannel, FrameBufferFormat, bIsInput)
1207 Иначе
1210   Если (bIsSDI && bIsInput)
1212     Объявляет — const bool bIsDS2 = false;
1213     Вызывает AJA_CHECK(InCard->Connect(::GetFrameBufferInputXptFromChannel(InChannel), ::GetSDIInputOutputXptFromChannel(InChannel, bIsDS2)))
1215   Иначе
1215     Если (bIsSDI && !bIsInput)
1217       Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(InChannel), ::GetFrameBufferOutputXptFromChannel(InChannel)))
1219     Иначе
1219       Если (bIsHDMI && bIsInput)
1221         Вызывает AJA_CHECK(InCard->Connect(::GetFrameBufferInputXptFromChannel(InChannel), ::GetInputSourceOutputXpt(::GetNTV2HDMIInputSourceForIndex((ULWord)InChannel))))
1223       Иначе
1223         Если (bIsHDMI && !bIsInput)
1225           Вызывает AJA_CHECK(InCard->Connect(::GetOutputDestInputXpt(NTV2_OUTPUTDESTINATION_HDMI), ::GetFrameBufferOutputXptFromChannel(InChannel)))
1230 Если (Helpers::IsTsiRouting(InTransportType))
1232   Вызывает AJA_CHECK(InCard->SetTsiFrameEnable(true, InChannel))
1234 Иначе
1234   Если (InTransportType == ETransportType::TT_SdiDual)
1236     Вызывает AJA_CHECK(InCard->SetSmpte372(true, InChannel))
1238   Иначе
1238     Если (InTransportType == ETransportType::TT_SdiQuadSQ)
1240       Вызывает AJA_CHECK(InCard->Set4kSquaresEnable(true, InChannel))
1243 Если (bIsInput && bIsHDMI)
1245   Объявляет — std::string FailureReason;
1246   Если (!Helpers::GetInputVideoFormat(InCard, InTransportType, InChannel, InInputSource, InDesiredInputFormat, OutFoundVideoFormat, true, FailureReason))
1248     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Initialization of the input failed for channel %d on device '%s'. %s", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str(), FailureReason.c_str())
1249     Возвращает false
1253 Если (InTimecodeFormat != ETimecodeFormat::TCF_None)
1256   Объявляет — const ULWord TimecodeFilter = 0xFF;
1257   Вызывает AJA_CHECK(InCard->SetRP188SourceFilter(InChannel, TimecodeFilter))
1258   Если (bIsInput)
1260     Вызывает AJA_CHECK(InCard->SetRP188Mode(InChannel, NTV2_RP188_INPUT))
1262   Иначе
1264     Вызывает AJA_CHECK(InCard->SetRP188Mode(InChannel, NTV2_RP188_OUTPUT))
1268 Возвращает true
```

<a id="sym-424005"></a>

## AJA::Private::DeviceConnection::Lock_SubscribeChannel_Helper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1271 · function

```
void AJA::Private::DeviceConnection::Lock_SubscribeChannel_Helper(CNTV2Card * InCard,NTV2Channel InChannel,bool InAsInput) const
```

AST · строки 1271–1283

```
1273 Если (InAsInput)
1275   Вызывает AJA_CHECK(InCard->EnableInputInterrupt(InChannel))
1276   Вызывает AJA_CHECK(InCard->SubscribeInputVerticalEvent(InChannel))
1278 Иначе
1280   Вызывает AJA_CHECK(InCard->EnableOutputInterrupt(InChannel))
1281   Вызывает AJA_CHECK(InCard->SubscribeOutputVerticalEvent(InChannel))
```

<a id="sym-424006"></a>

## AJA::Private::DeviceConnection::Lock_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1285 · function

```
bool AJA::Private::DeviceConnection::Lock_Initialize()
```

AST · строки 1285–1373

```
1287 Вызывает assert(Card == nullptr)
1289 Записывает в Card значение NewCNTV2Card(DeviceOption.DeviceIndex)
1292 Объявляет — ULWord CurrentAppFourCC(AJA_FOURCC('?', '?', '?', '?'));
1293 Объявляет — int32_t CurrentAppPID(0);
1294 Если (!Card->GetStreamingApplication(&CurrentAppFourCC, &CurrentAppPID))
1296   Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't get current stream using Aja. Something is wrong when tryin to access registers on device '%s'.", Card->GetDisplayName().c_str())
1297   Операция — delete Card
1298   Записывает в Card значение nullptr
1299   Возвращает false
1303 Если (!Card->AcquireStreamForApplication(UEAppType, static_cast<uint32_t>(AJAProcess::GetPid())))
1306   Если (CurrentAppPID)
1308     Объявляет — char FourCCBuffer[5];
1309     Ветка препроцессора — #if defined(AJA_LITTLE_ENDIAN)
1310       Записывает в FourCCBuffer[0] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[3]
1311       Записывает в FourCCBuffer[1] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[2]
1312       Записывает в FourCCBuffer[2] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[1]
1313       Записывает в FourCCBuffer[3] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[0]
1314       Ветка препроцессора — #else
1315         Записывает в FourCCBuffer[0] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[0]
1316         Записывает в FourCCBuffer[1] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[1]
1317         Записывает в FourCCBuffer[2] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[2]
1318         Записывает в FourCCBuffer[3] значение reinterpret_cast<const char*>(&CurrentAppFourCC)[3]
1320     Записывает в FourCCBuffer[4] значение '\0'
1322     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't acquire stream for Unreal Engine application on device '%s'. Used by application '%s' with PID '%d'.", Card->GetDisplayName().c_str(), FourCCBuffer, CurrentAppPID)
1324   Иначе
1326     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't acquire stream for Unreal Engine application on device '%s'.", Card->GetDisplayName().c_str())
1329   Операция — delete Card
1330   Записывает в Card значение nullptr
1331   Возвращает false
1335 Вызывает UE_LOGF(LogAjaCore, Display, "Connected to %s with SDK %d.%d.%d.%d", Card->GetDeviceVersionString().c_str(), AJA_NTV2_SDK_VERSION_MAJOR, AJA_NTV2_SDK_VERSION_MINOR, AJA_NTV2_SDK_VERSION_POINT, AJA_NTV2_SDK_BUILD_NUMBER)
1336 Если (AJA_NTV2_SDK_VERSION_MAJOR < 14)
1338   Вызывает UE_LOGF(LogAjaCore, Warning, "Unreal Engine's implementation of AJA support SDK 14 and up.")
1343 Записывает в TaskMode значение NTV2_STANDARD_TASKS
1344 Если (CurrentAppFourCC != UEAppType)
1346   Вызывает Card->GetEveryFrameServices(TaskMode)
1350 Вызывает Card->SetEveryFrameServices(NTV2_OEM_TASKS)
1352 Вызывает Card->ClearRouting()
1354 Вызывает ::Sleep(50*1)
1356 Объявляет — NTV2DeviceID DeviceId = Card->GetDeviceID();
1357 Записывает в bHasBiDirectionalSDI значение ::NTV2DeviceHasBiDirectionalSDI(DeviceId)
1359 Если (DeviceOption.bWantMultiFormatMode)
1361   Если (::NTV2DeviceCanDoMultiFormat(Card->GetDeviceID()))
1363     Объявляет — bool bEnabled = true;
1364     Вызывает Card->SetMultiFormatMode(bEnabled)
1366   Иначе
1368     Вызывает UE_LOGF(LogAjaCore, Warning, "Device: The device '%s' doesn't support Multi Format.", Card->GetDisplayName().c_str())
1372 Возвращает true
```

<a id="sym-424007"></a>

## AJA::Private::DeviceConnection::Lock_UnInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1375 · function

```
void AJA::Private::DeviceConnection::Lock_UnInitialize()
```

AST · строки 1375–1381

```
1377 Вызывает Card->SetEveryFrameServices(TaskMode)
1378 Вызывает Card->ReleaseStreamForApplication(UEAppType, static_cast<uint32_t>(AJAProcess::GetPid()))
1379 Операция — delete Card
1380 Записывает в Card значение nullptr
```

<a id="sym-424008"></a>

## AJA::Private::DeviceConnection::Lock_AcquireBaseFrameIndex

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1383 · function

```
uint32_t AJA::Private::DeviceConnection::Lock_AcquireBaseFrameIndex(NTV2Channel InChannel,NTV2VideoFormat InVideoFormat) const
```

AST · строки 1383–1397

```
1385 Объявляет — const uint32_t MaxValue = ::NTV2DeviceGetNumberFrameBuffers(Card->GetDeviceID());
1386 Объявляет — const uint32_t BaseFrameIndex = InChannel * NumberOfFrameToAquire * 4;
1388 Если (BaseFrameIndex < MaxValue)
1390   Возвращает BaseFrameIndex
1392 Иначе
1394   Вызывает UE_LOGF(LogAjaCore, Error, "Device: Too many Frames Indexes requested on device '%s'.\n", Card->GetDisplayName().c_str())
1395   Возвращает InvalidFrameBufferIndex
```

<a id="sym-424009"></a>

## AJA::Private::DeviceConnection::AddCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1399 · function

```
void AJA::Private::DeviceConnection::AddCommand(const std::shared_ptr<DeviceCommand> & Command)
```

AST · строки 1399–1403

```
1401 Вызывает Commands.Push(Command)
1402 Вызывает CommandEvent.Signal()
```

<a id="sym-424010"></a>

## AJA::Private::DeviceConnection::RemoveCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1405 · function

```
void AJA::Private::DeviceConnection::RemoveCommand(const std::shared_ptr<DeviceCommand> & Command)
```

Передаёт управление Commands.Erase с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 1405–1408

```
1407 Вызывает Commands.Erase(Command)
```

<a id="sym-424011"></a>

## AJA::Private::DeviceConnection::StaticThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1410 · function

```
void AJA::Private::DeviceConnection::StaticThread(AJAThread * pThread,void * pContext)
```

AST · строки 1410–1414

```
1412 Объявляет — DeviceConnection* DeviceContext = reinterpret_cast<DeviceConnection*>(pContext);
1413 Вызывает DeviceContext->Thread_CommandLoop()
```

<a id="sym-424012"></a>

## AJA::Private::DeviceConnection::Thread_CommandLoop

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1416 · function

```
void AJA::Private::DeviceConnection::Thread_CommandLoop()
```

AST · строки 1416–1446

```
1418 Цикл с условием — while (!bStopRequested)
1421   Вызывает CommandEvent.WaitForSignal()
1422   Вызывает CommandEvent.Clear()
1424   Если (bStopRequested)
1426     Завершает вызов без значения
1429   Цикл с условием — while (true)
1431     Объявляет — std::shared_ptr<DeviceCommand> NextCommand;
1432     Если (!Commands.Pop(NextCommand) && !NextCommand)
1434       Выходит из ближайшего цикла или switch — break;
1437     Объявляет — DeviceConnection::CommandList Command(*this);
1438     Вызывает NextCommand->Execute(Command)
1440     Если (bStopRequested)
1442       Завершает вызов без значения
```

<a id="sym-424013"></a>

## AJA::Private::DeviceCommand::DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 1450 · function

```
AJA::Private::DeviceCommand::DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection)
```

AST · строки 1450–1453

```
1451 Инициализирует — : Device(InConnection)
1452 Пустое тело функции.
```

<a id="sym-424014"></a>

## AJA::Private::DeviceConnection::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 36 · prototype

```
AJA::Private::DeviceConnection::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnVerticalInterrupt,uint32)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-424015"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::SyncThreadInfoThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 45 · prototype

```
AJA::Private::DeviceConnection::SyncThreadInfoThread::SyncThreadInfoThread(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo)
```

[Разбор связанной реализации](symbols-0424.md#sym-423956)

<a id="sym-424016"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::OnVerticalInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 47 · function

```
FOnVerticalInterrupt & AJA::Private::DeviceConnection::SyncThreadInfoThread::OnVerticalInterrupt()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnVerticalInterruptDelegate
```

<a id="sym-424017"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::WaitForVerticalInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 59 · prototype

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::WaitForVerticalInterrupt(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo,uint32 & OutSyncCount)
```

[Разбор связанной реализации](symbols-0424.md#sym-423957)

<a id="sym-424018"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::IsCurrentField

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 60 · prototype

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::IsCurrentField(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo,NTV2FieldID InFieldId=NTV2_FIELD0)
```

[Разбор связанной реализации](symbols-0424.md#sym-423958)

<a id="sym-424019"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::Wait_ExternalThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 61 · prototype

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::Wait_ExternalThread()
```

[Разбор связанной реализации](symbols-0424.md#sym-423959)

<a id="sym-424020"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::ThreadLoop

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 62 · prototype

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::ThreadLoop()
```

[Разбор связанной реализации](symbols-0424.md#sym-423960)

<a id="sym-424021"></a>

## AJA::Private::DeviceConnection::WaitForInputInfo::WaitForInput

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 72 · prototype

```
bool AJA::Private::DeviceConnection::WaitForInputInfo::WaitForInput()
```

[Разбор связанной реализации](symbols-0424.md#sym-423961)

<a id="sym-424022"></a>

## AJA::Private::DeviceConnection::WaitForInputInfo::NotifyAll

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 73 · prototype

```
void AJA::Private::DeviceConnection::WaitForInputInfo::NotifyAll()
```

[Разбор связанной реализации](symbols-0424.md#sym-423962)

<a id="sym-424023"></a>

## AJA::Private::DeviceConnection::ChannelInfo::ChannelInfo

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 78 · prototype

```
AJA::Private::DeviceConnection::ChannelInfo::ChannelInfo()
```

[Разбор связанной реализации](symbols-0424.md#sym-423963)

<a id="sym-424024"></a>

## AJA::Private::DeviceConnection::DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 97 · prototype

```
AJA::Private::DeviceConnection::DeviceConnection()
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424025"></a>

## AJA::Private::DeviceConnection::DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 98 · prototype

```
AJA::Private::DeviceConnection::DeviceConnection(const AJADeviceOptions & InDeviceOption)
```

[Разбор связанной реализации](symbols-0424.md#sym-423982)

<a id="sym-424026"></a>

## AJA::Private::DeviceConnection::~DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 99 · prototype

```
AJA::Private::DeviceConnection::~DeviceConnection()
```

[Разбор связанной реализации](symbols-0424.md#sym-423983)

<a id="sym-424027"></a>

## AJA::Private::DeviceConnection::DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 100 · prototype

```
AJA::Private::DeviceConnection::DeviceConnection(const DeviceConnection &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424028"></a>

## AJA::Private::DeviceConnection::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 101 · prototype

```
DeviceConnection & AJA::Private::DeviceConnection::operator =(const DeviceConnection &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424029"></a>

## AJA::Private::DeviceConnection::NewCNTV2Card

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 103 · prototype

```
CNTV2Card * AJA::Private::DeviceConnection::NewCNTV2Card(uint32_t InDeviceIndex)
```

[Разбор связанной реализации](symbols-0424.md#sym-423981)

<a id="sym-424030"></a>

## AJA::Private::DeviceConnection::SetOnInterruptEvent

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 116 · prototype

```
FDelegateHandle AJA::Private::DeviceConnection::SetOnInterruptEvent(NTV2Channel InChannel,AJA::Private::DeviceConnection::FOnVerticalInterrupt::FDelegate OnInterrupt)
```

[Разбор связанной реализации](symbols-0424.md#sym-423984)

Комментарий исходника

```
Set a callback to be invoked whenever the card sends a vertical interrupt signal.
@return a valid Delegate if the delegate was set correctly.
```

<a id="sym-424031"></a>

## AJA::Private::DeviceConnection::ClearOnInterruptEvent

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 117 · prototype

```
void AJA::Private::DeviceConnection::ClearOnInterruptEvent(NTV2Channel InChannel,FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0424.md#sym-423986)

<a id="sym-424032"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 118 · prototype

```
bool AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt(NTV2Channel InChannel,int32_t InRepeatCount=1,EInterruptType InInterrupt=EInterruptType::Auto)
```

[Разбор связанной реализации](symbols-0424.md#sym-423988)

<a id="sym-424033"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInputField

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 119 · prototype

```
bool AJA::Private::DeviceConnection::WaitForInputOrOutputInputField(NTV2Channel InChannel,int32_t InRepeatCount,NTV2FieldID & OutInputField)
```

[Разбор связанной реализации](symbols-0424.md#sym-423990)

<a id="sym-424034"></a>

## AJA::Private::DeviceConnection::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 120 · prototype

```
NTV2VideoFormat AJA::Private::DeviceConnection::GetVideoFormat(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423992)

<a id="sym-424035"></a>

## AJA::Private::DeviceConnection::GetBaseFrameBufferIndex

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 121 · prototype

```
uint32_t AJA::Private::DeviceConnection::GetBaseFrameBufferIndex(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423994)

<a id="sym-424036"></a>

## AJA::Private::DeviceConnection::WaitForInputFrameReceived

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 122 · prototype

```
bool AJA::Private::DeviceConnection::WaitForInputFrameReceived(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423996)

<a id="sym-424037"></a>

## AJA::Private::DeviceConnection::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 123 · prototype

```
void AJA::Private::DeviceConnection::OnInputFrameReceived(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423998)

<a id="sym-424038"></a>

## AJA::Private::DeviceConnection::GetCard

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 124 · function

```
CNTV2Card * AJA::Private::DeviceConnection::GetCard()
```

AST · строки 124–124

```
124 Возвращает Card
```

<a id="sym-424039"></a>

## AJA::Private::DeviceConnection::ClearFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 125 · prototype

```
void AJA::Private::DeviceConnection::ClearFormat()
```

[Разбор связанной реализации](symbols-0424.md#sym-424000)

<a id="sym-424040"></a>

## AJA::Private::DeviceConnection::SetFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 126 · prototype

```
void AJA::Private::DeviceConnection::SetFormat(NTV2Channel InChannel,NTV2VideoFormat InFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424001)

<a id="sym-424041"></a>

## AJA::Private::DeviceConnection::CommandList::CommandList

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 132 · prototype

```
AJA::Private::DeviceConnection::CommandList::CommandList(DeviceConnection &)
```

[Разбор связанной реализации](symbols-0424.md#sym-423964)

<a id="sym-424042"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 135 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::RegisterChannel(ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool bInAsInput,bool bInAsGenlock,bool bConnectChannel,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,bool bInAsOwner,bool bInIsAutoDetected)
```

[Разбор связанной реализации](symbols-0424.md#sym-423965)

<a id="sym-424043"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 137 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::RegisterChannel(ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool bInAsInput,bool bInAsGenlock,bool bConnectChannel,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,FAjaHDROptions & InOutHDROptions,bool bInAsOwner,bool bInIsAutoDetected)
```

[Разбор связанной реализации](symbols-0424.md#sym-423966)

Комментарий исходника

```
RegisterChannel override that handles HDR metadata.
```

<a id="sym-424044"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 138 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::UnregisterChannel(NTV2Channel InChannel,bool bInAsOwner)
```

[Разбор связанной реализации](symbols-0424.md#sym-423969)

<a id="sym-424045"></a>

## AJA::Private::DeviceConnection::CommandList::IsChannelConnect

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 140 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::IsChannelConnect(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423971)

<a id="sym-424046"></a>

## AJA::Private::DeviceConnection::CommandList::SetChannelConnected

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 141 · prototype

```
void AJA::Private::DeviceConnection::CommandList::SetChannelConnected(NTV2Channel InChannel,bool bConnected)
```

[Разбор связанной реализации](symbols-0424.md#sym-423973)

<a id="sym-424047"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 143 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc(EAnalogLTCSource InSource,NTV2FrameRate InFrameRate,bool bUseReferencePin)
```

[Разбор связанной реализации](symbols-0424.md#sym-423975)

<a id="sym-424048"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterAnalogLtc

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 144 · prototype

```
void AJA::Private::DeviceConnection::CommandList::UnregisterAnalogLtc(bool bUseReferencePin)
```

[Разбор связанной реализации](symbols-0424.md#sym-423977)

<a id="sym-424049"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterReference

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 146 · prototype

```
bool AJA::Private::DeviceConnection::CommandList::RegisterReference(EAJAReferenceType OutputReferenceType,NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423978)

<a id="sym-424050"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterReference

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 147 · prototype

```
void AJA::Private::DeviceConnection::CommandList::UnregisterReference(NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423979)

<a id="sym-424051"></a>

## AJA::Private::DeviceConnection::Lock_IsInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 156 · function

```
bool AJA::Private::DeviceConnection::Lock_IsInitialize() const
```

AST · строки 156–156

```
156 Возвращает ChannelInfos.size() != 0 || LTCFrameRate != NTV2_FRAMERATE_INVALID
```

<a id="sym-424052"></a>

## AJA::Private::DeviceConnection::Lock_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 157 · prototype

```
bool AJA::Private::DeviceConnection::Lock_Initialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424006)

<a id="sym-424053"></a>

## AJA::Private::DeviceConnection::Lock_UnInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 158 · prototype

```
void AJA::Private::DeviceConnection::Lock_UnInitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424007)

<a id="sym-424054"></a>

## AJA::Private::DeviceConnection::Lock_EnableChannel_SDILinkHelper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 160 · prototype

```
bool AJA::Private::DeviceConnection::Lock_EnableChannel_SDILinkHelper(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424003)

<a id="sym-424055"></a>

## AJA::Private::DeviceConnection::Lock_EnableChannel_Helper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 161 · prototype

```
bool AJA::Private::DeviceConnection::Lock_EnableChannel_Helper(CNTV2Card * InCard,ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool InAsInput,bool bConnectChannel,bool bIsAutoDetected,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,NTV2VideoFormat & OutFoundVideoFormat,FAjaHDROptions & InOutHDROptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424004)

<a id="sym-424056"></a>

## AJA::Private::DeviceConnection::Lock_SubscribeChannel_Helper

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 162 · prototype

```
void AJA::Private::DeviceConnection::Lock_SubscribeChannel_Helper(CNTV2Card * InCard,NTV2Channel InChannel,bool InAsInput) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424005)

<a id="sym-424057"></a>

## AJA::Private::DeviceConnection::Lock_AcquireBaseFrameIndex

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 164 · prototype

```
uint32_t AJA::Private::DeviceConnection::Lock_AcquireBaseFrameIndex(NTV2Channel InChannel,NTV2VideoFormat InVideoFormat) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424008)

<a id="sym-424058"></a>

## AJA::Private::DeviceConnection::AddCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 187 · prototype

```
void AJA::Private::DeviceConnection::AddCommand(const std::shared_ptr<DeviceCommand> & Command)
```

[Разбор связанной реализации](symbols-0425.md#sym-424009)

<a id="sym-424059"></a>

## AJA::Private::DeviceConnection::RemoveCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 188 · prototype

```
void AJA::Private::DeviceConnection::RemoveCommand(const std::shared_ptr<DeviceCommand> & Command)
```

[Разбор связанной реализации](symbols-0425.md#sym-424010)

<a id="sym-424060"></a>

## AJA::Private::DeviceConnection::StaticThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 198 · prototype

```
void AJA::Private::DeviceConnection::StaticThread(AJAThread * pThread,void * pContext)
```

[Разбор связанной реализации](symbols-0425.md#sym-424011)

<a id="sym-424061"></a>

## AJA::Private::DeviceConnection::Thread_CommandLoop

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 199 · prototype

```
void AJA::Private::DeviceConnection::Thread_CommandLoop()
```

[Разбор связанной реализации](symbols-0425.md#sym-424012)

<a id="sym-424062"></a>

## AJA::Private::DeviceCommand::DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 206 · prototype

```
AJA::Private::DeviceCommand::DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection)
```

[Разбор связанной реализации](symbols-0425.md#sym-424013)

<a id="sym-424063"></a>

## AJA::Private::DeviceCommand::~DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 207 · function

```
AJA::Private::DeviceCommand::~DeviceCommand()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-424064"></a>

## AJA::Private::DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 209 · prototype

```
void AJA::Private::DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424065"></a>

## AJA::Private::DeviceCache::GetDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 222 · prototype

```
std::shared_ptr<DeviceConnection> AJA::Private::DeviceCache::GetDevice(const AJADeviceOptions & InDeviceOption)
```

[Разбор связанной реализации](symbols-0424.md#sym-423954)

Комментарий исходника

```
This is a slow operation. Should be call from a thread
```

<a id="sym-424066"></a>

## AJA::Private::DeviceCache::RemoveDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Device.h, строка 223 · prototype

```
void AJA::Private::DeviceCache::RemoveDevice(const std::shared_ptr<DeviceConnection> & InDevice)
```

[Разбор связанной реализации](symbols-0424.md#sym-423955)

<a id="sym-424067"></a>

## AJA::Private::DeviceScanner::DeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.cpp, строка 15 · function

```
AJA::Private::DeviceScanner::DeviceScanner()
```

AST · строки 15–19

```
17 Записывает в Scanner значение new CNTV2DeviceScanner()
18 Вызывает Scanner->ScanHardware()
```

<a id="sym-424068"></a>

## AJA::Private::DeviceScanner::~DeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.cpp, строка 21 · function

```
AJA::Private::DeviceScanner::~DeviceScanner()
```

AST · строки 21–24

```
23 Операция — delete Scanner
```

<a id="sym-424069"></a>

## AJA::Private::DeviceScanner::GetNumDevices

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.cpp, строка 26 · function

```
int32_t AJA::Private::DeviceScanner::GetNumDevices() const
```

AST · строки 26–29

```
28 Возвращает (int32_t)Scanner->GetNumDevices()
```

<a id="sym-424070"></a>

## AJA::Private::DeviceScanner::GetDeviceTextId

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.cpp, строка 31 · function

```
bool AJA::Private::DeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,AJADeviceScanner::FormatedTextType & OutTextId) const
```

AST · строки 31–43

```
33 Объявляет — NTV2DeviceInfo DeviceInfo;
34 Если (!Scanner->GetDeviceInfo(InDeviceIndex, DeviceInfo, false))
36   Записывает в OutTextId[0] значение TEXT('\0')
37   Возвращает false
40 Объявляет — std::string DeviceName = NTV2DeviceIDToString(DeviceInfo.deviceID);
41 Вызывает MultiByteToWideChar(CP_UTF8, 0, &DeviceName[0], (int32_t)DeviceName.size() + 1, OutTextId, AJADeviceScanner::FormatedTextSize)
42 Возвращает true
```

<a id="sym-424071"></a>

## AJA::Private::DeviceScanner::GetDeviceInfo

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.cpp, строка 45 · function

```
bool AJA::Private::DeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,AJADeviceScanner::DeviceInfo & OutDeviceInfo) const
```

AST · строки 45–106

```
47 Объявляет — NTV2DeviceInfo DeviceInfo;
48 Если (!Scanner->GetDeviceInfo(InDeviceIndex, DeviceInfo, false))
50   Возвращает false
54 Объявляет — const bool bSupportedDeviceByUE = DeviceInfo.deviceID != DEVICE_ID_KONA4UFC;
55 Объявляет — const bool bIsSupportedBySDK = ::NTV2DeviceIsSupported(DeviceInfo.deviceID);
56 Объявляет — const bool bCanDoMessageSignaledInterrupts = ::NTV2DeviceCanDoMSI(DeviceInfo.deviceID);
58 Записывает в OutDeviceInfo.bIsSupported значение bIsSupportedBySDK && bCanDoMessageSignaledInterrupts && bSupportedDeviceByUE
60 Если (OutDeviceInfo.bIsSupported)
62   Объявляет — UWord NumFrameStores = ::NTV2DeviceGetNumFrameStores(DeviceInfo.deviceID);
63   Записывает в OutDeviceInfo.NumSdiInput значение FMath::Min(DeviceInfo.numVidInputs, NumFrameStores)
64   Записывает в OutDeviceInfo.NumSdiOutput значение FMath::Min(DeviceInfo.numVidOutputs, NumFrameStores)
65   Записывает в OutDeviceInfo.NumHdmiInput значение FMath::Min(DeviceInfo.numHDMIVidInputs, NumFrameStores)
66   Записывает в OutDeviceInfo.NumHdmiOutput значение FMath::Min(DeviceInfo.numHDMIVidOutputs, NumFrameStores)
69 Если (OutDeviceInfo.bIsSupported)
71   Записывает в OutDeviceInfo.bIsSupported значение OutDeviceInfo.NumSdiInput > 0 || OutDeviceInfo.NumHdmiInput > 0 || OutDeviceInfo.NumSdiOutput > 0
74 Если (OutDeviceInfo.bIsSupported)
76   Записывает в OutDeviceInfo.bCanFrameStore1DoPlayback значение ::NTV2DeviceCanDoFrameStore1Display(DeviceInfo.deviceID)
77   Записывает в OutDeviceInfo.bCanDoDualLink значение DeviceInfo.dualLinkSupport
78   Записывает в OutDeviceInfo.bCanDo2K значение DeviceInfo.has2KSupport
79   Записывает в OutDeviceInfo.bCanDo12GSdi значение ::NTV2DeviceCanDo12GSDI(DeviceInfo.deviceID)
80   Записывает в OutDeviceInfo.bCanDo12GRouting значение ::NTV2DeviceCanDo12gRouting(DeviceInfo.deviceID)
81   Записывает в OutDeviceInfo.bCanDoMultiFormat значение DeviceInfo.multiFormat
82   Записывает в OutDeviceInfo.bCanDoAlpha значение DeviceInfo.rgbAlphaOutputSupport
83   Записывает в OutDeviceInfo.bCanDo3GLevelConversion значение ::NTV2DeviceCanDo3GLevelConversion(DeviceInfo.deviceID)
84   Записывает в OutDeviceInfo.bCanDo4K значение DeviceInfo.has4KSupport
85   Записывает в OutDeviceInfo.bCanDoTSI значение DeviceInfo.has4KSupport && DeviceInfo.deviceID != DEVICE_ID_KONA5_4X12G
87   Записывает в OutDeviceInfo.bCanDoCustomAnc значение ::NTV2DeviceCanDoCustomAnc(DeviceInfo.deviceID)
88   Записывает в OutDeviceInfo.bCanDoLtc значение ::NTV2DeviceCanDoLTC(DeviceInfo.deviceID)
89   Записывает в OutDeviceInfo.bCanDoLtcInRefPort значение ::NTV2DeviceCanDoLTCInOnRefPort(DeviceInfo.deviceID)
90   Записывает в OutDeviceInfo.NumberOfLtcInput значение ::NTV2DeviceGetNumLTCInputs(DeviceInfo.deviceID)
91   Записывает в OutDeviceInfo.NumberOfLtcOutput значение ::NTV2DeviceGetNumLTCOutputs(DeviceInfo.deviceID)
93   Записывает в OutDeviceInfo.bSupportPixelFormat8bitYCBCR значение ::NTV2DeviceCanDoFrameBufferFormat(DeviceInfo.deviceID, Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat::PF_8BIT_YCBCR))
94   Записывает в OutDeviceInfo.bSupportPixelFormat8bitARGB значение ::NTV2DeviceCanDoFrameBufferFormat(DeviceInfo.deviceID, Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat::PF_8BIT_ARGB))
95   Записывает в OutDeviceInfo.bSupportPixelFormat10bitRGB значение ::NTV2DeviceCanDoFrameBufferFormat(DeviceInfo.deviceID, Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat::PF_10BIT_RGB))
96   Записывает в OutDeviceInfo.bSupportPixelFormat10bitYCBCR значение ::NTV2DeviceCanDoFrameBufferFormat(DeviceInfo.deviceID, Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat::PF_10BIT_YCBCR))
98   Если (OutDeviceInfo.NumSdiInput > 0 && !DeviceInfo.programmableCSCSupport)
100     Записывает в OutDeviceInfo.bSupportPixelFormat8bitARGB значение false
101     Записывает в OutDeviceInfo.bSupportPixelFormat10bitRGB значение false
105 Возвращает true
```

<a id="sym-424072"></a>

## AJA::Private::DeviceScanner::DeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 19 · prototype

```
AJA::Private::DeviceScanner::DeviceScanner()
```

[Разбор связанной реализации](symbols-0425.md#sym-424067)

<a id="sym-424073"></a>

## AJA::Private::DeviceScanner::~DeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 20 · prototype

```
AJA::Private::DeviceScanner::~DeviceScanner()
```

[Разбор связанной реализации](symbols-0425.md#sym-424068)

<a id="sym-424074"></a>

## AJA::Private::DeviceScanner::DeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 22 · prototype

```
AJA::Private::DeviceScanner::DeviceScanner(const DeviceScanner &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424075"></a>

## AJA::Private::DeviceScanner::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 23 · prototype

```
DeviceScanner & AJA::Private::DeviceScanner::operator =(const DeviceScanner &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424076"></a>

## AJA::Private::DeviceScanner::GetNumDevices

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 25 · prototype

```
int32_t AJA::Private::DeviceScanner::GetNumDevices() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424069)

<a id="sym-424077"></a>

## AJA::Private::DeviceScanner::GetDeviceTextId

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 26 · prototype

```
bool AJA::Private::DeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,AJADeviceScanner::FormatedTextType & OutTextId) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424070)

<a id="sym-424078"></a>

## AJA::Private::DeviceScanner::GetDeviceInfo

Plugins/Media/AjaMedia/Source/Aja/Private/DeviceScanner.h, строка 27 · prototype

```
bool AJA::Private::DeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,AJADeviceScanner::DeviceInfo & OutDeviceInfo) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424071)

<a id="sym-424079"></a>

## AJA::Private::Helpers::ConvertTimecodeFromRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 9 · function

```
FTimecode AJA::Private::Helpers::ConvertTimecodeFromRP188(const RP188_STRUCT & InRP188,const NTV2VideoFormat InVideoFormat)
```

AST · строки 9–13

```
11 Объявляет — NTV2_RP188 Value(InRP188);
12 Возвращает ConvertTimecodeFromRP188(Value, InVideoFormat)
```

<a id="sym-424080"></a>

## AJA::Private::Helpers::ConvertTimecodeFromRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 15 · function

```
FTimecode AJA::Private::Helpers::ConvertTimecodeFromRP188(const NTV2_RP188 & InRP188,const NTV2VideoFormat InVideoFormat)
```

AST · строки 15–63

```
17 Объявляет — FTimecode Result;
19 Объявляет — const TimecodeFormat TcFormat = ConvertToTimecodeFormat(InVideoFormat);
21 Если (InRP188.fDBB == 0xffffffff)
22   Возвращает Result
24 Объявляет — ULWord TC0_31 = InRP188.fLo;
25 Объявляет — ULWord TC32_63 = InRP188.fHi;
27 Объявляет — const bool _bDropFrameFlag = (TC0_31 >> 10) & 0x01;
28 Объявляет — const bool bIsGreaterThan30 = (TcFormat == kTCFormat60fps || TcFormat == kTCFormat60fpsDF || TcFormat == kTCFormat48fps || TcFormat == kTCFormat50fps);
29 Объявляет — const bool bIsPal = (TcFormat == kTCFormat25fps || TcFormat == kTCFormat50fps);
30 Объявляет — const bool bIsInterlaced = !::IsProgressivePicture(InVideoFormat);
31 Объявляет — const bool bFieldID = (bIsPal ? ((TC32_63 & BIT_27) != 0) : ((TC0_31 & BIT_27) != 0));
33 Объявляет — static const int8_t bcd[] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '0', '0', '0', '0', '0' };
35 Объявляет — int8_t UnitFrames;
36 Объявляет — int8_t TensFrames;
37 Если (bIsGreaterThan30 || bIsInterlaced)
40   Объявляет — const int32_t NumFrames = (((((TC0_31 >> 8) & 0x3) * 10) + (TC0_31 & 0xF)) * 2);
41   Записывает в UnitFrames значение bcd[NumFrames % 10]
42   Записывает в TensFrames значение bcd[NumFrames / 10]
44 Иначе
46   Записывает в UnitFrames значение bcd[(TC0_31) & 0xF]
47   Записывает в TensFrames значение bcd[(TC0_31 >> 8) & 0x3]
49 Объявляет — int8_t UnitSeconds = bcd[(TC0_31 >> 16) & 0xF];
50 Объявляет — int8_t TensSeconds = bcd[(TC0_31 >> 24) & 0x7];
52 Объявляет — int8_t UnitMinutes = bcd[(TC32_63) & 0xF];
53 Объявляет — int8_t TensMinutes = bcd[(TC32_63 >> 8) & 0x7];
54 Объявляет — int8_t UnitHours = bcd[(TC32_63 >> 16) & 0xF];
55 Объявляет — int8_t TensHours = bcd[(TC32_63 >> 24) & 0x3];
57 Записывает в Result.Frames значение (UnitFrames - 0x30) + ((TensFrames - 0x30) * 10)
58 Записывает в Result.Seconds значение (UnitSeconds - 0x30) + ((TensSeconds - 0x30) * 10)
59 Записывает в Result.Minutes значение (UnitMinutes - 0x30) + ((TensMinutes - 0x30) * 10)
60 Записывает в Result.Hours значение (UnitHours - 0x30) + ((TensHours - 0x30) * 10)
61 Записывает в Result.bDropFrame значение _bDropFrameFlag
62 Возвращает Result
```

<a id="sym-424081"></a>

## AJA::Private::Convert2BCD

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 65 · function

```
void AJA::Private::Convert2BCD(uint32_t inValue,uint32_t & outHigh,uint32_t & outLow)
```

AST · строки 65–70

```
67 Записывает в outLow значение inValue % 10
68 Обновляет inValue операцией /= с 10
69 Записывает в outHigh значение inValue % 10
```

<a id="sym-424082"></a>

## AJA::Private::Helpers::ConvertTimecodeToRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 72 · function

```
NTV2_RP188 AJA::Private::Helpers::ConvertTimecodeToRP188(const FTimecode & Timecode)
```

AST · строки 72–96

```
74 Объявляет — uint32_t HH, HL;
75 Вызывает Convert2BCD(Timecode.Hours, HH, HL)
76 Объявляет — uint32_t MH, ML;
77 Вызывает Convert2BCD(Timecode.Minutes, MH, ML)
78 Объявляет — uint32_t SH, SL;
79 Вызывает Convert2BCD(Timecode.Seconds, SH, SL)
80 Объявляет — uint32_t FH, FL;
81 Вызывает Convert2BCD(Timecode.Frames, FH, FL)
83 Объявляет — NTV2_RP188 Result;
86 Записывает в Result.fDBB значение 0xff070000
87 Записывает в Result.fHi значение (HH << 24) + (HL << 16) + (MH << 8) + (ML)
88 Записывает в Result.fLo значение (SH << 24) + (SL << 16) + (FH << 8) + (FL)
90 Если (Timecode.bDropFrame)
92   Обновляет Result.fLo операцией |= с 0x01 << 10
95 Возвращает Result
```

<a id="sym-424083"></a>

## AJA::Private::Helpers::ConvertPixelFormatToFrameBufferFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 98 · function

```
NTV2FrameBufferFormat AJA::Private::Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat InPixelFormat)
```

AST · строки 98–112

```
100 Выбор ветви — switch (InPixelFormat)
102   Ветка EPixelFormat::PF_8BIT_YCBCR
103     Возвращает NTV2_FBF_8BIT_YCBCR
104   Ветка EPixelFormat::PF_10BIT_RGB
105     Возвращает NTV2_FBF_10BIT_RGB
106   Ветка EPixelFormat::PF_10BIT_YCBCR
107     Возвращает NTV2_FBF_10BIT_YCBCR
108   Ветка EPixelFormat::PF_8BIT_ARGB
109   Ветка default
110     Возвращает NTV2_FBF_ARGB
```

<a id="sym-424084"></a>

## AJA::Private::Helpers::ConvertFrameBufferFormatToPixelFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 114 · function

```
EPixelFormat AJA::Private::Helpers::ConvertFrameBufferFormatToPixelFormat(NTV2FrameBufferFormat InPixelFormat)
```

AST · строки 114–128

```
116 Выбор ветви — switch (InPixelFormat)
118   Ветка NTV2_FBF_8BIT_YCBCR
119     Возвращает EPixelFormat::PF_8BIT_YCBCR
120   Ветка NTV2_FBF_10BIT_RGB
121     Возвращает EPixelFormat::PF_10BIT_RGB
122   Ветка NTV2_FBF_10BIT_YCBCR
123     Возвращает EPixelFormat::PF_10BIT_YCBCR
124   Ветка NTV2_FBF_ARGB
125   Ветка default
126     Возвращает EPixelFormat::PF_8BIT_ARGB
```

<a id="sym-424085"></a>

## AJA::Private::Helpers::ConvertToPixelFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 130 · function

```
AJA_PixelFormat AJA::Private::Helpers::ConvertToPixelFormat(EPixelFormat InPixelFormat)
```

AST · строки 130–144

```
132 Выбор ветви — switch (InPixelFormat)
134   Ветка EPixelFormat::PF_8BIT_YCBCR
135     Возвращает AJA_PixelFormat_YCbCr8
136   Ветка EPixelFormat::PF_10BIT_RGB
137     Возвращает AJA_PixelFormat_RGB10
138   Ветка EPixelFormat::PF_10BIT_YCBCR
139     Возвращает AJA_PixelFormat_YCbCr10
140   Ветка EPixelFormat::PF_8BIT_ARGB
141   Ветка default
142     Возвращает AJA_PixelFormat_ARGB8
```

<a id="sym-424086"></a>

## AJA::Private::Helpers::ConvertToAjaHDRXferChars

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 146 · function

```
NTV2HDRXferChars AJA::Private::Helpers::ConvertToAjaHDRXferChars(EAjaHDRMetadataEOTF HDRXferChars)
```

AST · строки 146–159

```
148 Выбор ветви — switch(HDRXferChars)
150   Ветка EAjaHDRMetadataEOTF::PQ
151     Возвращает NTV2_VPID_TC_PQ
152   Ветка EAjaHDRMetadataEOTF::HLG
153     Возвращает NTV2_VPID_TC_HLG
154   Ветка EAjaHDRMetadataEOTF::SDR
155     Возвращает NTV2_VPID_TC_SDR_TV
156   Ветка default
157     Возвращает NTV2_VPID_TC_Unspecified
```

<a id="sym-424087"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRXferChars

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 161 · function

```
EAjaHDRMetadataEOTF AJA::Private::Helpers::ConvertFromAjaHDRXferChars(NTV2HDRXferChars HDRXferChars)
```

AST · строки 161–174

```
163 Выбор ветви — switch(HDRXferChars)
165   Ветка NTV2_VPID_TC_PQ
166     Возвращает EAjaHDRMetadataEOTF::PQ
167   Ветка NTV2_VPID_TC_HLG
168     Возвращает EAjaHDRMetadataEOTF::HLG
169   Ветка NTV2_VPID_TC_SDR_TV
170     Возвращает EAjaHDRMetadataEOTF::SDR
171   Ветка default
172     Возвращает EAjaHDRMetadataEOTF::Unspecified
```

<a id="sym-424088"></a>

## AJA::Private::Helpers::ConvertToAjaHDRColorimetry

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 176 · function

```
NTV2HDRColorimetry AJA::Private::Helpers::ConvertToAjaHDRColorimetry(EAjaHDRMetadataGamut HDRColorimetry)
```

AST · строки 176–187

```
178 Выбор ветви — switch (HDRColorimetry)
180   Ветка EAjaHDRMetadataGamut::Rec709
181     Возвращает NTV2_VPID_Color_Rec709
182   Ветка EAjaHDRMetadataGamut::Rec2020
183     Возвращает NTV2_VPID_Color_UHDTV
184   Ветка default
185     Возвращает NTV2_VPID_Color_Unknown
```

<a id="sym-424089"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRColorimetry

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 189 · function

```
EAjaHDRMetadataGamut AJA::Private::Helpers::ConvertFromAjaHDRColorimetry(NTV2HDRColorimetry HDRColorimetry)
```

AST · строки 189–200

```
191 Выбор ветви — switch (HDRColorimetry)
193   Ветка NTV2_VPID_Color_Rec709
194     Возвращает EAjaHDRMetadataGamut::Rec709
195   Ветка NTV2_VPID_Color_UHDTV
196     Возвращает EAjaHDRMetadataGamut::Rec2020
197   Ветка default
198     Возвращает EAjaHDRMetadataGamut::Invalid
```

<a id="sym-424090"></a>

## AJA::Private::Helpers::ConvertToAjaHDRLuminance

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 202 · function

```
NTV2HDRLuminance AJA::Private::Helpers::ConvertToAjaHDRLuminance(EAjaHDRMetadataLuminance HDRLuminance)
```

AST · строки 202–214

```
204 Выбор ветви — switch (HDRLuminance)
206   Ветка EAjaHDRMetadataLuminance::ICtCp
207     Возвращает NTV2_VPID_Luminance_ICtCp
208   Ветка EAjaHDRMetadataLuminance::YCbCr
209     Возвращает NTV2_VPID_Luminance_YCbCr
210   Ветка default
211     Вызывает checkNoEntry()
212     Возвращает NTV2_VPID_Luminance_YCbCr
```

<a id="sym-424091"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRLuminance

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 216 · function

```
EAjaHDRMetadataLuminance AJA::Private::Helpers::ConvertFromAjaHDRLuminance(NTV2HDRLuminance HDRLuminance)
```

AST · строки 216–228

```
218 Выбор ветви — switch (HDRLuminance)
220   Ветка NTV2_VPID_Luminance_ICtCp
221     Возвращает EAjaHDRMetadataLuminance::ICtCp
222   Ветка NTV2_VPID_Luminance_YCbCr
223     Возвращает EAjaHDRMetadataLuminance::YCbCr
224   Ветка default
225     Вызывает checkNoEntry()
226     Возвращает EAjaHDRMetadataLuminance::YCbCr
```

<a id="sym-424092"></a>

## AJA::Private::Helpers::ConvertToFrameRate

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 230 · function

```
NTV2FrameRate AJA::Private::Helpers::ConvertToFrameRate(uint32_t InNumerator,uint32_t InDenominator)
```

AST · строки 230–252

```
232 Если (InNumerator == 120 && InDenominator == 1)
232   Возвращает NTV2_FRAMERATE_12000
233 Если (InNumerator == 120000 && InDenominator == 1001)
233   Возвращает NTV2_FRAMERATE_11988
234 Если (InNumerator == 60 && InDenominator == 1)
234   Возвращает NTV2_FRAMERATE_6000
235 Если (InNumerator == 60000 && InDenominator == 1001)
235   Возвращает NTV2_FRAMERATE_5994
236 Если (InNumerator == 50 && InDenominator == 1)
236   Возвращает NTV2_FRAMERATE_5000
237 Если (InNumerator == 48 && InDenominator == 1)
237   Возвращает NTV2_FRAMERATE_4800
238 Если (InNumerator == 48000 && InDenominator == 1001)
238   Возвращает NTV2_FRAMERATE_4795
239 Если (InNumerator == 30 && InDenominator == 1)
239   Возвращает NTV2_FRAMERATE_3000
240 Если (InNumerator == 30000 && InDenominator == 1001)
240   Возвращает NTV2_FRAMERATE_2997
241 Если (InNumerator == 25 && InDenominator == 1)
241   Возвращает NTV2_FRAMERATE_2500
242 Если (InNumerator == 24 && InDenominator == 1)
242   Возвращает NTV2_FRAMERATE_2400
243 Если (InNumerator == 24000 && InDenominator == 1001)
243   Возвращает NTV2_FRAMERATE_2398
244 Если (InNumerator == 19 && InDenominator == 1)
244   Возвращает NTV2_FRAMERATE_1900
245 Если (InNumerator == 19000 && InDenominator == 1001)
245   Возвращает NTV2_FRAMERATE_1898
246 Если (InNumerator == 18 && InDenominator == 1)
246   Возвращает NTV2_FRAMERATE_1800
247 Если (InNumerator == 18000 && InDenominator == 1001)
247   Возвращает NTV2_FRAMERATE_1798
248 Если (InNumerator == 15 && InDenominator == 1)
248   Возвращает NTV2_FRAMERATE_1500
249 Если (InNumerator == 15000 && InDenominator == 1001)
249   Возвращает NTV2_FRAMERATE_1498
251 Возвращает NTV2_FRAMERATE_UNKNOWN
```

<a id="sym-424093"></a>

## AJA::Private::Helpers::ConvertToUnrealFramerate

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 254 · function

```
FFrameRate AJA::Private::Helpers::ConvertToUnrealFramerate(NTV2VideoFormat InVideoFormat)
```

AST · строки 254–272

```
256 Объявляет — FFrameRate Result;
257 Выбор ветви — switch (::GetNTV2FrameRateFromVideoFormat(InVideoFormat))
259   Ветка NTV2_FRAMERATE_6000
259     Записывает в Result значение FFrameRate(60,1)
259     Выходит из ближайшего цикла или switch — break;
260   Ветка NTV2_FRAMERATE_5994
260     Записывает в Result значение FFrameRate(60000,1001)
260     Выходит из ближайшего цикла или switch — break;
261   Ветка NTV2_FRAMERATE_4800
261     Записывает в Result значение FFrameRate(48,1)
261     Выходит из ближайшего цикла или switch — break;
262   Ветка NTV2_FRAMERATE_4795
262     Записывает в Result значение FFrameRate(48000, 1001)
262     Выходит из ближайшего цикла или switch — break;
263   Ветка NTV2_FRAMERATE_3000
263     Записывает в Result значение FFrameRate(30,1)
263     Выходит из ближайшего цикла или switch — break;
264   Ветка NTV2_FRAMERATE_2997
264     Записывает в Result значение FFrameRate(30000, 1001)
264     Выходит из ближайшего цикла или switch — break;
265   Ветка NTV2_FRAMERATE_2500
265     Записывает в Result значение FFrameRate(25, 1)
265     Выходит из ближайшего цикла или switch — break;
266   Ветка NTV2_FRAMERATE_2400
266     Записывает в Result значение FFrameRate(24, 1)
266     Выходит из ближайшего цикла или switch — break;
267   Ветка NTV2_FRAMERATE_2398
267     Записывает в Result значение FFrameRate(24000, 1001)
267     Выходит из ближайшего цикла или switch — break;
268   Ветка NTV2_FRAMERATE_5000
268     Записывает в Result значение FFrameRate(50, 1)
268     Выходит из ближайшего цикла или switch — break;
269   Ветка default
269     Выходит из ближайшего цикла или switch — break;
271 Возвращает Result
```

<a id="sym-424094"></a>

## AJA::Private::Helpers::ConvertToTimecodeFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 274 · function

```
TimecodeFormat AJA::Private::Helpers::ConvertToTimecodeFormat(NTV2VideoFormat InVideoFormat)
```

AST · строки 274–292

```
276 Объявляет — TimecodeFormat Result = kTCFormatUnknown;
277 Выбор ветви — switch (::GetNTV2FrameRateFromVideoFormat(InVideoFormat))
279   Ветка NTV2_FRAMERATE_6000
279     Записывает в Result значение kTCFormat60fps
279     Выходит из ближайшего цикла или switch — break;
280   Ветка NTV2_FRAMERATE_5994
280     Записывает в Result значение kTCFormat60fpsDF
280     Выходит из ближайшего цикла или switch — break;
281   Ветка NTV2_FRAMERATE_4800
281     Записывает в Result значение kTCFormat48fps
281     Выходит из ближайшего цикла или switch — break;
282   Ветка NTV2_FRAMERATE_4795
282     Записывает в Result значение kTCFormat48fps
282     Выходит из ближайшего цикла или switch — break;
283   Ветка NTV2_FRAMERATE_3000
283     Записывает в Result значение kTCFormat30fps
283     Выходит из ближайшего цикла или switch — break;
284   Ветка NTV2_FRAMERATE_2997
284     Записывает в Result значение kTCFormat30fpsDF
284     Выходит из ближайшего цикла или switch — break;
285   Ветка NTV2_FRAMERATE_2500
285     Записывает в Result значение kTCFormat25fps
285     Выходит из ближайшего цикла или switch — break;
286   Ветка NTV2_FRAMERATE_2400
286     Записывает в Result значение kTCFormat24fps
286     Выходит из ближайшего цикла или switch — break;
287   Ветка NTV2_FRAMERATE_2398
287     Записывает в Result значение kTCFormat24fps
287     Выходит из ближайшего цикла или switch — break;
288   Ветка NTV2_FRAMERATE_5000
288     Записывает в Result значение kTCFormat50fps
288     Выходит из ближайшего цикла или switch — break;
289   Ветка default
289     Выходит из ближайшего цикла или switch — break;
291 Возвращает Result
```

<a id="sym-424095"></a>

## AJA::Private::GetRP188RegisterForInput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 295 · function

```
ULWord AJA::Private::GetRP188RegisterForInput(const NTV2Channel inInputSource)
```

AST · строки 295–309

```
297 Выбор ветви — switch (inInputSource)
299   Ветка NTV2Channel::NTV2_CHANNEL1
299     Возвращает kRegRP188InOut1DBB
300   Ветка NTV2Channel::NTV2_CHANNEL2
300     Возвращает kRegRP188InOut2DBB
301   Ветка NTV2Channel::NTV2_CHANNEL3
301     Возвращает kRegRP188InOut3DBB
302   Ветка NTV2Channel::NTV2_CHANNEL4
302     Возвращает kRegRP188InOut4DBB
303   Ветка NTV2Channel::NTV2_CHANNEL5
303     Возвращает kRegRP188InOut5DBB
304   Ветка NTV2Channel::NTV2_CHANNEL6
304     Возвращает kRegRP188InOut6DBB
305   Ветка NTV2Channel::NTV2_CHANNEL7
305     Возвращает kRegRP188InOut7DBB
306   Ветка NTV2Channel::NTV2_CHANNEL8
306     Возвращает kRegRP188InOut8DBB
307   Ветка default
307     Возвращает 0
```

<a id="sym-424096"></a>

## AJA::Private::Helpers::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 311 · function

```
bool AJA::Private::Helpers::GetTimecode(CNTV2Card * InCard,NTV2Channel InChannel,const NTV2VideoFormat InVideoFormat,uint32_t InFrameIndex,ETimecodeFormat InTimecodeFormat,bool bInLogError,FTimecode & OutTimecode)
```

AST · строки 311–327

```
313 Вызывает assert(InCard)
315 Объявляет — ULWord TimecodePresent;
316 Вызывает AJA_CHECK(InCard->ReadRegister(GetRP188RegisterForInput(InChannel), TimecodePresent))
317 Если (!Helpers::IsDesiredTimecodePresent(InCard, InChannel, InTimecodeFormat, TimecodePresent, bInLogError))
319   Возвращает false
322 Объявляет — NTV2_RP188 TimecodeValue;
323 Вызывает AJA_CHECK(InCard->GetRP188Data(InChannel, TimecodeValue))
325 Записывает в OutTimecode значение Helpers::ConvertTimecodeFromRP188(TimecodeValue, InVideoFormat)
326 Возвращает true
```

<a id="sym-424097"></a>

## AJA::Private::Helpers::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 329 · function

```
bool AJA::Private::Helpers::GetTimecode(CNTV2Card * InCard,EAnalogLTCSource AnalogLTCInput,const NTV2VideoFormat InVideoFormat,bool bInLogError,FTimecode & OutTimecode)
```

AST · строки 329–355

```
331 Объявляет — bool bPresent = true;
332 Вызывает InCard->GetLTCInputPresent(bPresent, (UWord)AnalogLTCInput)
334 Если (!bPresent)
336   Если (bInLogError)
338     Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: The timecode type is not present for LTC Input '%d' on device '%s'.\n", uint32_t(AnalogLTCInput)+1, InCard->GetDisplayName().c_str())
340   Возвращает false
343 Объявляет — RP188_STRUCT TimecodeValue;
344 Если (!InCard->ReadAnalogLTCInput((UWord)AnalogLTCInput, TimecodeValue))
346   Если (bInLogError)
348     Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: The timecode type is not present for LTC Input '%d' on device '%s'.\n", uint32_t(AnalogLTCInput) + 1, InCard->GetDisplayName().c_str())
350   Возвращает false
353 Записывает в OutTimecode значение Helpers::ConvertTimecodeFromRP188(TimecodeValue, InVideoFormat)
354 Возвращает true
```

<a id="sym-424098"></a>

## AJA::Private::Helpers::GetTimecodeFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 357 · function

```
ETimecodeFormat AJA::Private::Helpers::GetTimecodeFormat(CNTV2Card * InCard,NTV2Channel InChannel)
```

AST · строки 357–381

```
359 Объявляет — ULWord TimecodePresent;
360 Вызывает AJA_CHECK(InCard->ReadRegister(GetRP188RegisterForInput(InChannel), TimecodePresent))
371 Если (TimecodePresent == 0xFFFFFFFF || (TimecodePresent & BIT_16) == 0)
373   Возвращает ETimecodeFormat::TCF_None
376 Если (((TimecodePresent & BIT_1) != 0) || ((TimecodePresent & BIT_19) != 0))
378   Возвращает ETimecodeFormat::TCF_VITC1
380 Возвращает ETimecodeFormat::TCF_LTC
```

<a id="sym-424099"></a>

## AJA::Private::Helpers::TryVideoFormatIndexToNTV2VideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 383 · function

```
bool AJA::Private::Helpers::TryVideoFormatIndexToNTV2VideoFormat(FAJAVideoFormat InVideoFormatIndex,NTV2VideoFormat & OutFoundVideoFormat)
```

AST · строки 383–387

```
385 Записывает в OutFoundVideoFormat значение static_cast<NTV2VideoFormat>(InVideoFormatIndex)
386 Возвращает NTV2_IS_VALID_VIDEO_FORMAT(OutFoundVideoFormat)
```

<a id="sym-424100"></a>

## AJA::Private::Helpers::GetInputVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 389 · function

```
std::optional<NTV2VideoFormat> AJA::Private::Helpers::GetInputVideoFormat(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2InputSource InInputSource,NTV2VideoFormat InExpectedVideoFormat,bool bSetSDIConversion,std::string & OutFailedReason)
```

AST · строки 389–454

```
391 Объявляет — std::optional<NTV2VideoFormat> OptionalFormat;
392 Объявляет — NTV2VideoFormat FoundVideoFormat;
394 Вызывает assert(InCard)
395 Объявляет — const bool ForRetailDisplay = true;
397 Объявляет — bool bIsProgressive = ::IsProgressivePicture(InExpectedVideoFormat);
398 Записывает в FoundVideoFormat значение InCard->GetInputVideoFormat(InInputSource, bIsProgressive)
400 Если (FoundVideoFormat == NTV2_FORMAT_UNKNOWN)
402   Записывает в OutFailedReason значение "Unknown video format."
403   Возвращает OptionalFormat
407 Объявляет — const bool bQuad = (InTransportType == ETransportType::TT_SdiQuadSQ || InTransportType == ETransportType::TT_SdiQuadTSI) && NTV2_IS_QUAD_FRAME_FORMAT(InExpectedVideoFormat);
408 Если (bQuad)
410   Записывает в FoundVideoFormat значение ::GetQuadSizedVideoFormat(FoundVideoFormat)
413 Объявляет — const bool b372DualLink = InTransportType == ETransportType::TT_SdiDual && NTV2_IS_372_DUALLINK_FORMAT(InExpectedVideoFormat);
414 Если (b372DualLink)
416   Записывает в FoundVideoFormat значение Get372Format(FoundVideoFormat)
423 Объявляет — const bool bIsSingleTSI = InTransportType == ETransportType::TT_SdiSingle4kTSI;
424 Если (bIsSingleTSI)
426   Записывает в FoundVideoFormat значение GetSDI4kTSIFormat(FoundVideoFormat)
429 Если (FoundVideoFormat == NTV2_FORMAT_UNKNOWN)
431   Записывает в OutFailedReason значение "Unknown video format after Transport Type."
432   Возвращает OptionalFormat
435 Если (InTransportType != ETransportType::TT_SdiDual && Helpers::IsSdiTransport(InTransportType))
437   Если (bSetSDIConversion)
439     Вызывает SetSDIInLevelBtoLevelAConversion(InCard, InTransportType, InChannel, FoundVideoFormat, FoundVideoFormat)
441   Иначе
444     Объявляет — bool bIs3Gb = false;
445     Вызывает InCard->GetSDIInput3GbPresent(bIs3Gb, InChannel)
446     Если (bIs3Gb)
448       Записывает в FoundVideoFormat значение GetLevelA(FoundVideoFormat)
452 Записывает в OptionalFormat значение FoundVideoFormat
453 Возвращает OptionalFormat
```

<a id="sym-424101"></a>

## AJA::Private::Helpers::CompareFormats

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 456 · function

```
bool AJA::Private::Helpers::CompareFormats(NTV2VideoFormat LHS,NTV2VideoFormat & RHS,std::string & OutFailedReason)
```

AST · строки 456–481

```
458 Объявляет — const bool ForRetailDisplay = true;
459 Объявляет — const NTV2FrameRate LHSFrameRate = GetNTV2FrameRateFromVideoFormat(LHS);
460 Объявляет — const NTV2FrameRate RHSFrameRate = GetNTV2FrameRateFromVideoFormat(LHS);
461 Если (LHSFrameRate != RHSFrameRate)
463   Записывает в OutFailedReason значение "The expected frame rate doesn't match the detected frame rate.\n  Expected: "
464   Вызывает OutFailedReason.append(NTV2FrameRateToString(LHSFrameRate, ForRetailDisplay))
465   Вызывает OutFailedReason.append(" Detected: ")
466   Вызывает OutFailedReason.append(NTV2FrameRateToString(RHSFrameRate, ForRetailDisplay))
467   Возвращает false
470 Объявляет — const NTV2Standard LHSStandard = GetNTV2StandardFromVideoFormat(LHS);
471 Объявляет — const NTV2Standard RHSStandard = GetNTV2StandardFromVideoFormat(RHS);
472 Если (LHSStandard != RHSStandard)
474   Записывает в OutFailedReason значение "The expected standard doesn't match the detected standard.\n  Expected: "
475   Вызывает OutFailedReason.append(NTV2StandardToString(LHSStandard, ForRetailDisplay))
476   Вызывает OutFailedReason.append(" Detected: ")
477   Вызывает OutFailedReason.append(NTV2StandardToString(RHSStandard, ForRetailDisplay))
478   Возвращает false
480 Возвращает true
```

<a id="sym-424102"></a>

## AJA::Private::Helpers::GetInputVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 483 · function

```
bool AJA::Private::Helpers::GetInputVideoFormat(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2InputSource InInputSource,NTV2VideoFormat InExpectedVideoFormat,NTV2VideoFormat & OutFoundVideoFormat,bool bSetSDIConversion,std::string & OutFailedReason,bool bEnforceExpectedFormat)
```

AST · строки 483–497

```
485 Объявляет — std::optional<NTV2VideoFormat> VideoFormat = GetInputVideoFormat(InCard, InTransportType, InChannel, InInputSource, InExpectedVideoFormat, bSetSDIConversion, OutFailedReason);
486 Если (VideoFormat.has_value())
488   Записывает в OutFoundVideoFormat значение VideoFormat.value()
489   Если (bEnforceExpectedFormat)
491     Возвращает CompareFormats(InExpectedVideoFormat, OutFoundVideoFormat, OutFailedReason)
493   Возвращает true
496 Возвращает false
```

<a id="sym-424103"></a>

## AJA::Private::Helpers::GetInputHDRMetadata

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 499 · function

```
bool AJA::Private::Helpers::GetInputHDRMetadata(CNTV2Card * InCard,NTV2Channel InChannel,FAjaHDROptions & OutHDRMetadata)
```

AST · строки 499–519

```
501 Объявляет — NTV2VPIDTransferCharacteristics EOTF = NTV2VPIDTransferCharacteristics::NTV2_VPID_TC_SDR_TV;
502 Объявляет — NTV2VPIDColorimetry Colorimetry = NTV2VPIDColorimetry::NTV2_VPID_Color_Rec709;
503 Объявляет — NTV2VPIDLuminance Luminance = NTV2VPIDLuminance::NTV2_VPID_Luminance_YCbCr;
505 Объявляет — const bool bSuccess = InCard->GetVPIDTransferCharacteristics(EOTF, InChannel) && InCard->GetVPIDColorimetry(Colorimetry, InChannel) && InCard->GetVPIDLuminance(Luminance, InChannel);
509 Если (!bSuccess)
511   Возвращает false
514 Записывает в OutHDRMetadata.EOTF значение ConvertFromAjaHDRXferChars(EOTF)
515 Записывает в OutHDRMetadata.Gamut значение ConvertFromAjaHDRColorimetry(Colorimetry)
516 Записывает в OutHDRMetadata.Luminance значение ConvertFromAjaHDRLuminance(Luminance)
518 Возвращает true
```

<a id="sym-424104"></a>

## AJA::Private::Helpers::SetSDIOutLevelAtoLevelBConversion

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 521 · function

```
bool AJA::Private::Helpers::SetSDIOutLevelAtoLevelBConversion(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InFormat,bool bValue)
```

AST · строки 521–535

```
523 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
525 Объявляет — bool bDoLevelConversion = ::NTV2DeviceCanDo3GLevelConversion(InCard->GetDeviceID()) && !::IsVideoFormatB(InFormat);
526 Если (bDoLevelConversion)
528   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
530     Вызывает InCard->SetSDIOutLevelAtoLevelBConversion(NTV2Channel(int32_t(InChannel) + ChannelIndex), bValue)
534 Возвращает bDoLevelConversion
```

<a id="sym-424105"></a>

## AJA::Private::Helpers::SetSDIInLevelBtoLevelAConversion

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 537 · function

```
void AJA::Private::Helpers::SetSDIInLevelBtoLevelAConversion(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InFormat,NTV2VideoFormat & OutFormat)
```

AST · строки 537–569

```
539 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
542 Объявляет — bool bIs3Gb = false;
543 Вызывает InCard->GetSDIInput3GbPresent(bIs3Gb, InChannel)
544 Если (bIs3Gb)
546   Записывает в OutFormat значение GetLevelA(InFormat)
547   Если (OutFormat != InFormat)
549     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
551       Вызывает InCard->SetSDIInLevelBtoLevelAConversion(NTV2Channel(int32_t(InChannel) + ChannelIndex), true)
554   Иначе
556     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
558       Вызывает InCard->SetSDIInLevelBtoLevelAConversion(NTV2Channel(int32_t(InChannel) + ChannelIndex), false)
562 Иначе
564   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
566     Вызывает InCard->SetSDIInLevelBtoLevelAConversion(NTV2Channel(int32_t(InChannel) + ChannelIndex), false)
```

<a id="sym-424106"></a>

## AJA::Private::Helpers::RouteSdiSignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 571 · function

```
void AJA::Private::Helpers::RouteSdiSignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InVideoFormat,NTV2FrameBufferFormat InPixelFormat,bool bIsInput,bool bIsInputColorRgb,bool bWillUseKey)
```

AST · строки 571–777

```
573 Объявляет — const bool bIsRGB = ::IsRGBFormat(InPixelFormat);
574 Объявляет — const bool bIsSDI = Helpers::IsSdiTransport(InTransportType);
575 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
576 Объявляет — const bool bUseCscRouting = bWillUseKey || bIsRGB != bIsInputColorRgb;
578 Вызывает AJA_CHECK(bIsSDI)
580 Если (bIsInput)
582   Если (InTransportType == ETransportType::TT_SdiSingle || InTransportType == ETransportType::TT_SdiDual || InTransportType == ETransportType::TT_SdiQuadSQ)
584     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
586       Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
588       Объявляет — const bool bIsKey = false;
589       Объявляет — const bool bIs425 = false;
590       Объявляет — const bool bIsDS2 = false;
591       Объявляет — const bool bIsBInput = false;
593       Объявляет — const NTV2OutputCrosspointID sdiInputWidgetOutputXpt = ::GetSDIInputOutputXptFromChannel(Channel, bIsDS2);
594       Объявляет — const NTV2InputCrosspointID frameBufferInputXpt = ::GetFrameBufferInputXptFromChannel(Channel, bIsBInput);
596       Если (bUseCscRouting)
598         Объявляет — const NTV2InputCrosspointID cscWidgetVideoInputXpt = ::GetCSCInputXptFromChannel(Channel, bIsKey);
599         Объявляет — const NTV2OutputCrosspointID cscWidgetRGBOutputXpt = ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB);
601         Вызывает AJA_CHECK(InCard->Connect(frameBufferInputXpt, cscWidgetRGBOutputXpt))
602         Вызывает AJA_CHECK(InCard->Connect(cscWidgetVideoInputXpt, sdiInputWidgetOutputXpt))
604       Иначе
606         Вызывает AJA_CHECK(InCard->Connect(frameBufferInputXpt, sdiInputWidgetOutputXpt))
610   Иначе
610     Если (InTransportType == ETransportType::TT_SdiQuadTSI)
612       Объявляет — bool bDo4TSI = true;
614       Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
616         Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
617         Объявляет — const NTV2Channel ContextChannel = (NTV2Channel)(Channel / 2);
618         Объявляет — const bool bIsBInput = ChannelIndex % 2 == 1;
619         Объявляет — const bool bIsDS2 = bDo4TSI ? false : bIsBInput;
620         Объявляет — const bool bIsKey = false;
622         Если (bUseCscRouting)
624           Вызывает AJA_CHECK(InCard->Connect(::GetCSCInputXptFromChannel(Channel, bIsKey), ::GetSDIInputOutputXptFromChannel(bDo4TSI ? Channel : ContextChannel, bIsDS2)))
625           Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(Channel), ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB)))
626           Вызывает AJA_CHECK(InCard->Connect(::GetFrameBufferInputXptFromChannel(ContextChannel, bIsBInput), Get425MuxOutput(Channel, bIsRGB)))
628         Иначе
630           Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(Channel), ::GetSDIInputOutputXptFromChannel(bDo4TSI ? Channel : ContextChannel, bIsDS2)))
631           Вызывает AJA_CHECK(InCard->Connect(::GetFrameBufferInputXptFromChannel(ContextChannel, bIsBInput), Get425MuxOutput(Channel, bIsRGB)))
635     Иначе
635       Если (InTransportType == ETransportType::TT_SdiSingle4kTSI)
637         Объявляет — const int32_t ChannelValue = InChannel;
638         Объявляет — const int32_t MuxOffset = (ChannelValue / 2) * 4;
643         Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
645           Объявляет — const int32_t ChannelOffset = ChannelIndex / 2;
646           Объявляет — const NTV2Channel FrameStoreChannel = NTV2Channel(ChannelValue + ChannelOffset);
647           Объявляет — const NTV2Channel InputChannel = NTV2Channel(ChannelIndex);
648           Объявляет — const NTV2Channel MuxChannel = NTV2Channel(ChannelIndex + MuxOffset);
651           Объявляет — constexpr bool bIsDS2 = false;
652           Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(MuxChannel), ::GetSDIInputOutputXptFromChannel(InputChannel, bIsDS2)))
654           Объявляет — const bool bIsBInput = ChannelIndex % 2 == 1;
655           Вызывает AJA_CHECK(InCard->Connect(::GetFrameBufferInputXptFromChannel(FrameStoreChannel, bIsBInput), Get425MuxOutput(MuxChannel, bIsRGB)))
658       Иначе
660         Вызывает UE_LOGF(LogAjaCore, Warning, "RouteSignal: This input routing is not supported. %s.\n", Helpers::TransportTypeToString(InTransportType))
663 Иначе
666   Вызывает InCard->SetSDIOut6GEnable(InChannel, false)
667   Вызывает InCard->SetSDIOut12GEnable(InChannel, false)
669   Если (InTransportType == ETransportType::TT_SdiSingle || InTransportType == ETransportType::TT_SdiDual || InTransportType == ETransportType::TT_SdiQuadSQ)
671     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
673       Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
675       Объявляет — const bool bIsDS2 = false;
676       Объявляет — const bool bIs425 = false;
677       Объявляет — const bool bIsKey = false;
678       Объявляет — const NTV2OutputCrosspointID fsVidOutXpt = ::GetFrameBufferOutputXptFromChannel(Channel, bIsRGB, bIs425);
679       Объявляет — const NTV2InputCrosspointID sdiOutputWidgetInputXpt = ::GetSDIOutputInputXpt(Channel, bIsDS2);
681       Объявляет — const NTV2InputCrosspointID cscVidInpXpt = ::GetCSCInputXptFromChannel(Channel, bIsKey);
682       Объявляет — const NTV2OutputCrosspointID cscVidOutXpt = ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB);
684       Если (bUseCscRouting)
686         Вызывает AJA_CHECK(InCard->Connect(cscVidInpXpt, fsVidOutXpt))
687         Вызывает AJA_CHECK(InCard->Connect(sdiOutputWidgetInputXpt, cscVidOutXpt))
689       Иначе
691         Вызывает AJA_CHECK(InCard->Connect(sdiOutputWidgetInputXpt, fsVidOutXpt))
695   Иначе
695     Если (InTransportType == ETransportType::TT_SdiQuadTSI)
697       Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
699         Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
701         Вызывает InCard->SetSDIOut12GEnable(Channel, false)
703         Объявляет — const bool bIsDS2 = false;
704         Объявляет — const bool bIsKey = false;
706         Если (bUseCscRouting)
708           Вызывает AJA_CHECK(InCard->Connect(::GetCSCInputXptFromChannel(Channel, bIsKey), Get425MuxOutput(Channel, bIsRGB)))
709           Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(Channel, bIsDS2), ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB)))
711         Иначе
713           Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(Channel, bIsDS2), Get425MuxOutput(Channel, bIsRGB)))
716         Объявляет — const bool bIs425 = ChannelIndex % 2 == 1;
717         Объявляет — const NTV2Channel ContextChannel = (NTV2Channel)(Channel / 2);
718         Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(Channel), ::GetFrameBufferOutputXptFromChannel(ContextChannel, bIsRGB, bIs425)))
721     Иначе
721       Если (InTransportType == ETransportType::TT_SdiSingle4kTSI && InChannel < NTV2_CHANNEL5)
723         Объявляет — const int32_t ChannelValue = InChannel;
724         Объявляет — const int32_t MuxOffset = (ChannelValue / 2) * 4;
726         Объявляет — const bool bIsHighFrameRate = NTV2_IS_4K_HFR_VIDEO_FORMAT(InVideoFormat);
727         Если (bIsHighFrameRate)
732           Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
734             Объявляет — const int32_t ChannelOffset = ChannelIndex / 2;
735             Объявляет — const NTV2Channel FrameStoreChannel = NTV2Channel(ChannelValue + ChannelOffset);
736             Объявляет — const NTV2Channel OutputChannel = NTV2Channel(ChannelIndex);
737             Объявляет — const NTV2Channel MuxChannel = NTV2Channel(ChannelIndex + MuxOffset);
740             Объявляет — constexpr bool bIsDS2 = false;
741             Вызывает InCard->Disconnect(::GetSDIOutputInputXpt(OutputChannel, bIsDS2))
742             Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(OutputChannel, bIsDS2), Get425MuxOutput(MuxChannel, bIsRGB)))
744             Объявляет — const bool bIs425 = ChannelIndex % 2 == 1;
745             Вызывает InCard->Disconnect(Get425MuxInput(MuxChannel))
746             Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(MuxChannel), ::GetFrameBufferOutputXptFromChannel(FrameStoreChannel, bIsRGB, bIs425)))
749           Вызывает InCard->SetSDIOut12GEnable(InChannel, true)
751         Иначе
753           Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
755             Объявляет — const int32_t ChannelOffset = ChannelIndex / 2;
756             Объявляет — const NTV2Channel OutputChannel = NTV2Channel(ChannelValue + ChannelOffset);
757             Объявляет — const NTV2Channel MuxChannel = NTV2Channel(ChannelIndex + MuxOffset);
760             Объявляет — const bool bIsDS2 = ChannelIndex % 2 == 1;
761             Вызывает InCard->Disconnect(::GetSDIOutputInputXpt(OutputChannel, bIsDS2))
762             Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(OutputChannel, bIsDS2), Get425MuxOutput(MuxChannel, bIsRGB)))
764             Объявляет — const bool bIs425 = ChannelIndex % 2 == 1;
765             Вызывает InCard->Disconnect(Get425MuxInput(MuxChannel))
766             Вызывает AJA_CHECK(InCard->Connect(Get425MuxInput(MuxChannel), ::GetFrameBufferOutputXptFromChannel(OutputChannel, bIsRGB, bIs425)))
769           Вызывает InCard->SetSDIOut6GEnable(InChannel, true)
772       Иначе
774         Вызывает UE_LOGF(LogAjaCore, Warning, "RouteSignal: This output routing is not supported. %s.\n", Helpers::TransportTypeToString(InTransportType))
```

<a id="sym-424107"></a>

## AJA::Private::Helpers::RouteHdmiSignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 779 · function

```
void AJA::Private::Helpers::RouteHdmiSignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,NTV2FrameBufferFormat InPixelFormat,bool bIsInput)
```

AST · строки 779–928

```
781 Объявляет — const bool bIsRGB = ::IsRGBFormat(InPixelFormat);
782 Объявляет — const bool bIsKey = false;
783 Объявляет — const bool bIsSDI_DS2 = false;
784 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
786 Объявляет — const bool bIsHDMI = Helpers::IsHdmiTransport(InTransportType);
787 Вызывает AJA_CHECK(bIsHDMI)
789 Объявляет — NTV2LHIHDMIColorSpace InputColor = NTV2_LHIHDMIColorSpaceYCbCr;
790 Если (bIsInput)
792   Вызывает AJA_CHECK(InCard->GetHDMIInputColor(InputColor, InChannel))
794 Иначе
796   Объявляет — const NTV2HDMIColorSpace OutColorSpace = bIsRGB ? NTV2_HDMIColorSpaceRGB : NTV2_HDMIColorSpaceYCbCr;
797   Вызывает AJA_CHECK(InCard->SetHDMIOutColorSpace(OutColorSpace))
800 Объявляет — const bool bIsInputRGB = InputColor == NTV2_LHIHDMIColorSpaceRGB;
801 Объявляет — const bool bUseCscRouting = bIsRGB != bIsInputRGB;
803 Если (bIsInput)
805   Если (InTransportType == ETransportType::TT_Hdmi)
807     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
809       Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
810       Объявляет — UWord HDMI_Quadrant = ChannelIndex;
812       Объявляет — const NTV2OutputCrosspointID InputWidgetOutputXpt = ::GetInputSourceOutputXpt(InInputSource, bIsSDI_DS2, bIsInputRGB, HDMI_Quadrant);
813       Объявляет — const NTV2InputCrosspointID FrameBufferInputXpt = ::GetFrameBufferInputXptFromChannel(Channel);
814       Объявляет — const NTV2InputCrosspointID cscWidgetVideoInputXpt = ::GetCSCInputXptFromChannel(Channel);
815       Объявляет — const NTV2OutputCrosspointID cscWidgetOutputXpt = ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB);
817       Если (bUseCscRouting)
819         Вызывает AJA_CHECK(InCard->Connect(FrameBufferInputXpt, cscWidgetOutputXpt))
820         Вызывает AJA_CHECK(InCard->Connect(cscWidgetVideoInputXpt, InputWidgetOutputXpt))
822       Иначе
824         Вызывает AJA_CHECK(InCard->Connect(FrameBufferInputXpt, InputWidgetOutputXpt))
828   Иначе
828     Если (InTransportType == ETransportType::TT_Hdmi4kTSI)
830       Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
832         Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
834         Объявляет — const UWord BaseQuadrantIndex = ChannelIndex % 2 == 0 ? 0 : 2;
836         Цикл — for (UWord QuadrantIndex = BaseQuadrantIndex; QuadrantIndex < BaseQuadrantIndex + 2; QuadrantIndex++)
838           Объявляет — const bool bIsBInput = QuadrantIndex % 2 == 1;
840           Объявляет — const NTV2OutputCrosspointID InputWidgetOutputXpt = ::GetInputSourceOutputXpt(InInputSource, bIsSDI_DS2, bIsInputRGB, QuadrantIndex);
841           Объявляет — const NTV2InputCrosspointID FrameBufferInputXpt = ::GetFrameBufferInputXptFromChannel(Channel, bIsBInput);
843           Объявляет — const int32_t BaseChannelForCSC = InChannel == NTV2_CHANNEL1 ? 0 : 4;
844           Объявляет — const NTV2Channel ChannelForCSC = (NTV2Channel)(BaseChannelForCSC + int32_t(QuadrantIndex));
845           Объявляет — const NTV2InputCrosspointID cscWidgetVideoInputXpt = ::GetCSCInputXptFromChannel(ChannelForCSC);
846           Объявляет — const NTV2OutputCrosspointID cscWidgetOutputXpt = ::GetCSCOutputXptFromChannel(ChannelForCSC, bIsKey, bIsRGB);
848           Если (bUseCscRouting)
850             Вызывает AJA_CHECK(InCard->Connect(FrameBufferInputXpt, Get4KHDMI425MuxOutput(InInputSource, QuadrantIndex, bIsRGB)))
851             Вызывает AJA_CHECK(InCard->Connect(Get4KHDMI425MuxInput(InInputSource, QuadrantIndex), cscWidgetOutputXpt))
852             Вызывает AJA_CHECK(InCard->Connect(cscWidgetVideoInputXpt, InputWidgetOutputXpt))
854           Иначе
856             Вызывает AJA_CHECK(InCard->Connect(FrameBufferInputXpt, Get4KHDMI425MuxOutput(InInputSource, QuadrantIndex, bIsRGB)))
857             Вызывает AJA_CHECK(InCard->Connect(Get4KHDMI425MuxInput(InInputSource, QuadrantIndex), InputWidgetOutputXpt))
863 Иначе
865   Если (InTransportType == ETransportType::TT_Hdmi)
867     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
869       Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
870       Объявляет — UWord HDMI_Quadrant = ChannelIndex;
872       Объявляет — const bool bIs425 = ChannelIndex % 2 == 1;
874       Объявляет — const NTV2OutputCrosspointID VidOutXpt = ::GetFrameBufferOutputXptFromChannel(Channel, bIsRGB, bIs425);
875       Объявляет — const NTV2InputCrosspointID cscVidInpXpt = ::GetCSCInputXptFromChannel(Channel);
876       Объявляет — const NTV2OutputCrosspointID cscVidOutXpt = ::GetCSCOutputXptFromChannel(Channel, bIsKey, bIsRGB);
877       Объявляет — const NTV2InputCrosspointID OutputVidInpXpt = ::GetOutputDestInputXpt(NTV2_OUTPUTDESTINATION_HDMI, bIsSDI_DS2, HDMI_Quadrant);
879       Если (bUseCscRouting)
881         Вызывает AJA_CHECK(InCard->Connect(cscVidInpXpt, VidOutXpt))
882         Вызывает AJA_CHECK(InCard->Connect(OutputVidInpXpt, cscVidOutXpt))
884       Иначе
886         Вызывает AJA_CHECK(InCard->Connect(OutputVidInpXpt, VidOutXpt))
890   Иначе
890     Если (InTransportType == ETransportType::TT_Hdmi4kTSI)
892       Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
894         Объявляет — const NTV2Channel Channel = NTV2Channel(int32_t(InChannel) + ChannelIndex);
895         Объявляет — UWord HDMI_Quadrant = ChannelIndex;
897         Объявляет — const UWord BaseQuadrantIndex = ChannelIndex % 2 == 0 ? 0 : 2;
899         Цикл — for (UWord QuadrantIndex = BaseQuadrantIndex; QuadrantIndex < BaseQuadrantIndex + 2; QuadrantIndex++)
901           Объявляет — const bool bIs425 = QuadrantIndex % 2 == 1;
903           Объявляет — const int32_t BaseChannelForCSC = InChannel == NTV2_CHANNEL1 ? 0 : 4;
904           Объявляет — const NTV2Channel ChannelForCSC = (NTV2Channel)(BaseChannelForCSC + int32_t(QuadrantIndex));
906           Объявляет — const NTV2OutputCrosspointID VidOutXpt = ::GetFrameBufferOutputXptFromChannel(Channel, bIsRGB, bIs425);
907           Объявляет — const NTV2InputCrosspointID cscVidInpXpt = ::GetCSCInputXptFromChannel(ChannelForCSC);
908           Объявляет — const NTV2OutputCrosspointID cscVidOutXpt = ::GetCSCOutputXptFromChannel(ChannelForCSC, bIsKey, bIsRGB);
909           Объявляет — const NTV2InputCrosspointID OutputVidInpXpt = ::GetOutputDestInputXpt(NTV2_OUTPUTDESTINATION_HDMI, bIsSDI_DS2, QuadrantIndex);
912           Если (bUseCscRouting)
914             Вызывает AJA_CHECK(InCard->Connect(cscVidInpXpt, VidOutXpt))
915             Вызывает AJA_CHECK(InCard->Connect(Get4KHDMI425MuxInput(InInputSource, QuadrantIndex), cscVidOutXpt))
916             Вызывает AJA_CHECK(InCard->Connect(OutputVidInpXpt, Get4KHDMI425MuxOutput(InInputSource, QuadrantIndex, bIsRGB)))
919           Иначе
921             Вызывает AJA_CHECK(InCard->Connect(OutputVidInpXpt, Get4KHDMI425MuxOutput(InInputSource, QuadrantIndex, bIsRGB)))
922             Вызывает AJA_CHECK(InCard->Connect(Get4KHDMI425MuxInput(InInputSource, QuadrantIndex), VidOutXpt))
```

<a id="sym-424108"></a>

## AJA::Private::Helpers::RouteKeySignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 930 · function

```
void AJA::Private::Helpers::RouteKeySignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2Channel InKeyChannel,NTV2FrameBufferFormat InPixelFormat,bool bIsInput)
```

AST · строки 930–965

```
932 Объявляет — const bool bIsRGB = ::IsRGBFormat(InPixelFormat);
933 Объявляет — const bool bIsKey = true;
934 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(InTransportType);
936 Если (Helpers::IsSdiTransport(InTransportType))
938   Если (bIsInput)
940     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
942       Объявляет — const NTV2Channel ChannelItt = NTV2Channel(int32_t(InChannel) + ChannelIndex);
943       Объявляет — const NTV2Channel KeyChannelItt = NTV2Channel(int32_t(InKeyChannel) + ChannelIndex);
945       Объявляет — const bool bIsDS2 = false;
946       Вызывает AJA_CHECK(InCard->Connect(::GetCSCInputXptFromChannel(InChannel, bIsKey), ::GetSDIInputOutputXptFromChannel(KeyChannelItt, bIsDS2)))
949   Иначе
951     Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
953       Объявляет — const NTV2Channel ChannelItt = NTV2Channel(int32_t(InChannel) + ChannelIndex);
954       Объявляет — const NTV2Channel KeyChannelItt = NTV2Channel(int32_t(InKeyChannel) + ChannelIndex);
956       Объявляет — const bool bIsDS2 = false;
957       Вызывает AJA_CHECK(InCard->Connect(::GetSDIOutputInputXpt(KeyChannelItt, bIsDS2), ::GetCSCOutputXptFromChannel(ChannelItt, bIsKey, bIsRGB)))
961 Иначе
963   Вызывает UE_LOGF(LogAjaCore, Warning, "RouteKeySignal: Key routing is not supported. %s.\n", Helpers::TransportTypeToString(InTransportType))
```

<a id="sym-424109"></a>

## AJA::Private::Helpers::Get425MuxInput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 967 · function

```
NTV2InputCrosspointID AJA::Private::Helpers::Get425MuxInput(const NTV2Channel inChannel)
```

AST · строки 967–980

```
969 Объявляет — static const NTV2InputCrosspointID g425MuxInput[] = { NTV2_Xpt425Mux1AInput, NTV2_Xpt425Mux1BInput, NTV2_Xpt425Mux2AInput, NTV2_Xpt425Mux2BInput, NTV2_Xpt425Mux3AInput, NTV2_Xpt425Mux3BInput, NTV2_Xpt425Mux4AInput, NTV2_Xpt425Mux4BInput };
972 Если (NTV2_IS_VALID_CHANNEL(inChannel))
974   Возвращает g425MuxInput[inChannel]
976 Иначе
978   Возвращает NTV2_INPUT_CROSSPOINT_INVALID
```

<a id="sym-424110"></a>

## AJA::Private::Helpers::Get425MuxOutput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 982 · function

```
NTV2OutputCrosspointID AJA::Private::Helpers::Get425MuxOutput(const NTV2Channel inChannel,const bool inIsRGB)
```

AST · строки 982–997

```
984 Объявляет — static const NTV2OutputCrosspointID g425MuxOutputYUV[] = { NTV2_Xpt425Mux1AYUV, NTV2_Xpt425Mux1BYUV, NTV2_Xpt425Mux2AYUV, NTV2_Xpt425Mux2BYUV, NTV2_Xpt425Mux3AYUV, NTV2_Xpt425Mux3BYUV, NTV2_Xpt425Mux4AYUV, NTV2_Xpt425Mux4BYUV };
986 Объявляет — static const NTV2OutputCrosspointID g425MuxOutputRGB[] = { NTV2_Xpt425Mux1ARGB, NTV2_Xpt425Mux1BRGB, NTV2_Xpt425Mux2ARGB, NTV2_Xpt425Mux2BRGB, NTV2_Xpt425Mux3ARGB, NTV2_Xpt425Mux3BRGB, NTV2_Xpt425Mux4ARGB, NTV2_Xpt425Mux4BRGB };
989 Если (NTV2_IS_VALID_CHANNEL(inChannel))
991   Возвращает inIsRGB ? g425MuxOutputRGB[inChannel] : g425MuxOutputYUV[inChannel]
993 Иначе
995   Возвращает NTV2_OUTPUT_CROSSPOINT_INVALID
```

<a id="sym-424111"></a>

## AJA::Private::Helpers::Get4KHDMI425MuxOutput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 999 · function

```
NTV2OutputCrosspointID AJA::Private::Helpers::Get4KHDMI425MuxOutput(const NTV2InputSource InInputSource,const UWord inQuadrant,const bool inIsRGB)
```

AST · строки 999–1019

```
1001 Объявляет — static const NTV2OutputCrosspointID g425MuxOutputYUV[] = { NTV2_Xpt425Mux1AYUV, NTV2_Xpt425Mux1BYUV, NTV2_Xpt425Mux2AYUV, NTV2_Xpt425Mux2BYUV, NTV2_Xpt425Mux3AYUV, NTV2_Xpt425Mux3BYUV, NTV2_Xpt425Mux4AYUV, NTV2_Xpt425Mux4BYUV };
1003 Объявляет — static const NTV2OutputCrosspointID g425MuxOutputRGB[] = { NTV2_Xpt425Mux1ARGB, NTV2_Xpt425Mux1BRGB, NTV2_Xpt425Mux2ARGB, NTV2_Xpt425Mux2BRGB, NTV2_Xpt425Mux3ARGB, NTV2_Xpt425Mux3BRGB, NTV2_Xpt425Mux4ARGB, NTV2_Xpt425Mux4BRGB };
1006 Объявляет — constexpr int32_t NumElements = sizeof(g425MuxOutputYUV) / sizeof(NTV2OutputCrosspointID);
1008 Если (NTV2_INPUT_SOURCE_IS_HDMI(InInputSource))
1010   Если (InInputSource != NTV2_INPUTSOURCE_HDMI1 && InInputSource != NTV2_INPUTSOURCE_HDMI2)
1012     Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: 4K HDMI is only supported in inputs 1 and 2.\n")
1013     Возвращает NTV2_OUTPUT_CROSSPOINT_INVALID
1017 Объявляет — const size_t Index = InInputSource == NTV2_INPUTSOURCE_HDMI1 ? inQuadrant : inQuadrant + 4;
1018 Возвращает inIsRGB ? g425MuxOutputRGB[Index] : g425MuxOutputYUV[Index]
```

<a id="sym-424112"></a>

## AJA::Private::Helpers::Get4KHDMI425MuxInput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1021 · function

```
NTV2InputCrosspointID AJA::Private::Helpers::Get4KHDMI425MuxInput(const NTV2InputSource InInputSource,const UWord inQuadrant)
```

AST · строки 1021–1041

```
1023 Объявляет — static const NTV2InputCrosspointID g425MuxInput[] = { NTV2_Xpt425Mux1AInput, NTV2_Xpt425Mux1BInput, NTV2_Xpt425Mux2AInput, NTV2_Xpt425Mux2BInput, NTV2_Xpt425Mux3AInput, NTV2_Xpt425Mux3BInput, NTV2_Xpt425Mux4AInput, NTV2_Xpt425Mux4BInput };
1026 Объявляет — constexpr int32_t NumElements = sizeof(g425MuxInput) / sizeof(NTV2OutputCrosspointID);
1028 Если (InInputSource != NTV2_INPUTSOURCE_HDMI1 && InInputSource != NTV2_INPUTSOURCE_HDMI2)
1030   Возвращает NTV2_INPUT_CROSSPOINT_INVALID
1033 Объявляет — const size_t Index = InInputSource == NTV2_INPUTSOURCE_HDMI1 ? inQuadrant : inQuadrant + 4;
1035 Если (Index >= NumElements)
1037   Возвращает NTV2_INPUT_CROSSPOINT_INVALID
1040 Возвращает g425MuxInput[Index]
```

<a id="sym-424113"></a>

## AJA::Private::Helpers::ConvertTransportForDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1043 · function

```
bool AJA::Private::Helpers::ConvertTransportForDevice(CNTV2Card * InCard,uint32_t DeviceIndex,ETransportType & InOutTransportType,NTV2VideoFormat DesiredVideoFormat)
```

AST · строки 1043–1073

```
1046 Если ((InOutTransportType == ETransportType::TT_SdiSingle || InOutTransportType == ETransportType::TT_Hdmi) && (::Is4KFormat(DesiredVideoFormat)))
1048   Объявляет — NTV2DeviceID DeviceID = DEVICE_ID_NOTFOUND;
1049   Если (InCard)
1051     Записывает в DeviceID значение InCard->GetDeviceID()
1053   Иначе
1055     Объявляет — CNTV2DeviceScanner Scanner;
1056     Вызывает Scanner.ScanHardware()
1058     Объявляет — NTV2DeviceInfo DeviceInfo;
1059     Если (!Scanner.GetDeviceInfo(DeviceIndex, DeviceInfo, false))
1061       Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: Device not found.\n")
1062       Возвращает false
1064     Записывает в DeviceID значение DeviceInfo.deviceID
1067   Если (!::NTV2DeviceCanDo12gRouting(DeviceID))
1069     Записывает в InOutTransportType значение InOutTransportType == ETransportType::TT_SdiSingle ? ETransportType::TT_SdiSingle4kTSI : ETransportType::TT_Hdmi4kTSI
1072 Возвращает true
```

<a id="sym-424114"></a>

## AJA::Private::Helpers::GetTransportTypeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1075 · function

```
NTV2Channel AJA::Private::Helpers::GetTransportTypeChannel(ETransportType InTransportType,NTV2Channel InChannel)
```

AST · строки 1075–1136

```
1082 Если (InTransportType == ETransportType::TT_SdiSingle || InTransportType == ETransportType::TT_Hdmi)
1084   Возвращает InChannel
1086 Иначе
1086   Если (InTransportType == ETransportType::TT_SdiDual)
1088     Выбор ветви — switch (InChannel)
1090       Ветка NTV2Channel::NTV2_CHANNEL1
1091       Ветка NTV2Channel::NTV2_CHANNEL2
1092         Возвращает NTV2Channel::NTV2_CHANNEL1
1093       Ветка NTV2Channel::NTV2_CHANNEL3
1094       Ветка NTV2Channel::NTV2_CHANNEL4
1095         Возвращает NTV2Channel::NTV2_CHANNEL3
1096       Ветка NTV2Channel::NTV2_CHANNEL5
1097       Ветка NTV2Channel::NTV2_CHANNEL6
1098         Возвращает NTV2Channel::NTV2_CHANNEL5
1099       Ветка NTV2Channel::NTV2_CHANNEL7
1100       Ветка NTV2Channel::NTV2_CHANNEL8
1101         Возвращает NTV2Channel::NTV2_CHANNEL7
1103     Возвращает NTV2Channel::NTV2_CHANNEL_INVALID
1105   Иначе
1105     Если (InTransportType == ETransportType::TT_SdiQuadSQ || InTransportType == ETransportType::TT_SdiQuadTSI)
1107       Выбор ветви — switch (InChannel)
1109         Ветка NTV2Channel::NTV2_CHANNEL1
1110         Ветка NTV2Channel::NTV2_CHANNEL2
1111         Ветка NTV2Channel::NTV2_CHANNEL3
1112         Ветка NTV2Channel::NTV2_CHANNEL4
1113           Возвращает NTV2Channel::NTV2_CHANNEL1
1114         Ветка NTV2Channel::NTV2_CHANNEL5
1115         Ветка NTV2Channel::NTV2_CHANNEL6
1116         Ветка NTV2Channel::NTV2_CHANNEL7
1117         Ветка NTV2Channel::NTV2_CHANNEL8
1118           Возвращает NTV2Channel::NTV2_CHANNEL5
1120       Возвращает NTV2Channel::NTV2_CHANNEL_INVALID
1122     Иначе
1122       Если (InTransportType == ETransportType::TT_Hdmi4kTSI || InTransportType == ETransportType::TT_SdiSingle4kTSI)
1124         Выбор ветви — switch(InChannel)
1126           Ветка NTV2Channel::NTV2_CHANNEL1
1127           Ветка NTV2Channel::NTV2_CHANNEL2
1128             Возвращает NTV2Channel::NTV2_CHANNEL1
1129           Ветка NTV2Channel::NTV2_CHANNEL3
1130           Ветка NTV2Channel::NTV2_CHANNEL4
1131             Возвращает NTV2Channel::NTV2_CHANNEL3
1133         Возвращает NTV2Channel::NTV2_CHANNEL_INVALID
1135 Возвращает InChannel
```

<a id="sym-424115"></a>

## AJA::Private::Helpers::GetNumberOfLinkChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1138 · function

```
int32_t AJA::Private::Helpers::GetNumberOfLinkChannel(ETransportType InTransportType)
```

AST · строки 1138–1151

```
1140 Выбор ветви — switch (InTransportType)
1142   Ветка AJA::ETransportType::TT_SdiSingle
1142     Возвращает 1
1143   Ветка AJA::ETransportType::TT_SdiSingle4kTSI
1143     Возвращает 2
1144   Ветка AJA::ETransportType::TT_SdiDual
1144     Возвращает 2
1145   Ветка AJA::ETransportType::TT_SdiQuadSQ
1145     Возвращает 4
1146   Ветка AJA::ETransportType::TT_SdiQuadTSI
1146     Возвращает 4
1147   Ветка AJA::ETransportType::TT_Hdmi
1147     Возвращает 1
1148   Ветка AJA::ETransportType::TT_Hdmi4kTSI
1148     Возвращает 2
1150 Возвращает 0
```

<a id="sym-424116"></a>

## AJA::Private::Helpers::IsTsiRouting

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1153 · function

```
bool AJA::Private::Helpers::IsTsiRouting(ETransportType InTransportType)
```

AST · строки 1153–1169

```
1155 Выбор ветви — switch (InTransportType)
1157   Ветка AJA::ETransportType::TT_SdiSingle4kTSI
1158   Ветка AJA::ETransportType::TT_SdiQuadTSI
1159   Ветка AJA::ETransportType::TT_Hdmi4kTSI
1160     Возвращает true
1162   Ветка AJA::ETransportType::TT_SdiSingle
1163   Ветка AJA::ETransportType::TT_SdiDual
1164   Ветка AJA::ETransportType::TT_SdiQuadSQ
1165   Ветка AJA::ETransportType::TT_Hdmi
1166     Возвращает false
1168 Возвращает false
```

<a id="sym-424117"></a>

## AJA::Private::Helpers::IsSdiTransport

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1171 · function

```
bool AJA::Private::Helpers::IsSdiTransport(ETransportType InTransportType)
```

AST · строки 1171–1186

```
1173 Выбор ветви — switch (InTransportType)
1175   Ветка AJA::ETransportType::TT_SdiSingle
1176   Ветка AJA::ETransportType::TT_SdiSingle4kTSI
1177   Ветка AJA::ETransportType::TT_SdiDual
1178   Ветка AJA::ETransportType::TT_SdiQuadSQ
1179   Ветка AJA::ETransportType::TT_SdiQuadTSI
1180     Возвращает true
1181   Ветка AJA::ETransportType::TT_Hdmi
1182   Ветка AJA::ETransportType::TT_Hdmi4kTSI
1183     Возвращает false
1185 Возвращает false
```

<a id="sym-424118"></a>

## AJA::Private::Helpers::IsHdmiTransport

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1188 · function

```
bool AJA::Private::Helpers::IsHdmiTransport(ETransportType InTransportType)
```

AST · строки 1188–1203

```
1190 Выбор ветви — switch (InTransportType)
1192   Ветка AJA::ETransportType::TT_Hdmi
1193   Ветка AJA::ETransportType::TT_Hdmi4kTSI
1194     Возвращает true
1195   Ветка AJA::ETransportType::TT_SdiSingle
1196   Ветка AJA::ETransportType::TT_SdiSingle4kTSI
1197   Ветка AJA::ETransportType::TT_SdiDual
1198   Ветка AJA::ETransportType::TT_SdiQuadSQ
1199   Ветка AJA::ETransportType::TT_SdiQuadTSI
1200     Возвращает false
1202 Возвращает false
```

<a id="sym-424119"></a>

## AJA::Private::Helpers::TransportTypeToString

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1205 · function

```
const char * AJA::Private::Helpers::TransportTypeToString(ETransportType InTransportType)
```

AST · строки 1205–1218

```
1207 Выбор ветви — switch (InTransportType)
1209   Ветка AJA::ETransportType::TT_SdiSingle
1209     Возвращает "Single link"
1210   Ветка AJA::ETransportType::TT_SdiSingle4kTSI
1210     Возвращает "Single link (TSI)"
1211   Ветка AJA::ETransportType::TT_SdiDual
1211     Возвращает "Dual link"
1212   Ветка AJA::ETransportType::TT_SdiQuadSQ
1212     Возвращает "Quad link (SQ)"
1213   Ветка AJA::ETransportType::TT_SdiQuadTSI
1213     Возвращает "Quad link (TSI)"
1214   Ветка AJA::ETransportType::TT_Hdmi
1214     Возвращает "HDMI"
1215   Ветка AJA::ETransportType::TT_Hdmi4kTSI
1215     Возвращает "HDMI (TSI)"
1217 Возвращает "<Invalid>"
```

<a id="sym-424120"></a>

## AJA::Private::Helpers::ReferenceTypeToString

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1220 · function

```
const char * AJA::Private::Helpers::ReferenceTypeToString(EAJAReferenceType InReferenceType)
```

AST · строки 1220–1229

```
1222 Выбор ветви — switch (InReferenceType)
1224   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL
1224     Возвращает "External"
1225   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_FREERUN
1225     Возвращает "Free Run"
1226   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_INPUT
1226     Возвращает "Input"
1228 Возвращает "<Invalid>"
```

<a id="sym-424121"></a>

## AJA::Private::Helpers::Get372Format

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1231 · function

```
NTV2VideoFormat AJA::Private::Helpers::Get372Format(NTV2VideoFormat InFormat)
```

AST · строки 1231–1245

```
1233 Выбор ветви — switch (InFormat)
1235   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_2500_2
1235     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_5000_B
1236   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_2997_2
1236     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_5994_B
1237   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_3000_2
1237     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_6000_B
1238   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_2K_2398
1238     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4795_B
1239   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_2K_2400
1239     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4800_B
1240   Ветка NTV2VideoFormat::NTV2_FORMAT_1080psf_2K_2500
1240     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_5000_B
1244 Возвращает NTV2VideoFormat::NTV2_FORMAT_UNKNOWN
```

<a id="sym-424122"></a>

## AJA::Private::Helpers::GetLevelA

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1247 · function

```
NTV2VideoFormat AJA::Private::Helpers::GetLevelA(NTV2VideoFormat InFormat)
```

AST · строки 1247–1261

```
1249 Выбор ветви — switch (InFormat)
1251   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_5000_B
1251     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_5000_A
1252   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_5994_B
1252     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_5994_A
1253   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_6000_B
1253     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_6000_A
1254   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4795_B
1254     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4795_A
1255   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4800_B
1255     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_4800_A
1256   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_2K_5000_B
1256     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_5000_A
1257   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_2K_5994_B
1257     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_5994_A
1258   Ветка NTV2VideoFormat::NTV2_FORMAT_1080p_2K_6000_B
1258     Возвращает NTV2VideoFormat::NTV2_FORMAT_1080p_2K_6000_A
1260 Возвращает InFormat
```

<a id="sym-424123"></a>

## AJA::Private::Helpers::GetSDI4kTSIFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1263 · function

```
NTV2VideoFormat AJA::Private::Helpers::GetSDI4kTSIFormat(NTV2VideoFormat InFormat)
```

AST · строки 1263–1282

```
1265 Выбор ветви — switch (InFormat)
1267   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_2398
1267     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_2398
1268   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_2400
1268     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_2400
1269   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_2500
1269     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_2500
1270   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_2997
1270     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_2997
1271   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_3000
1271     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_3000
1272   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_5000
1272     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_5000
1273   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_5994
1273     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_5994
1274   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160p_6000
1274     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080p_6000
1275   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160psf_2398
1275     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080psf_2398
1276   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160psf_2400
1276     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080psf_2400
1277   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160psf_2500
1277     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080psf_2500
1278   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160psf_2997
1278     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080psf_2997
1279   Ветка NTV2VideoFormat::NTV2_FORMAT_3840x2160psf_3000
1279     Возвращает NTV2VideoFormat::NTV2_FORMAT_4x1920x1080psf_3000
1281 Возвращает InFormat
```

<a id="sym-424124"></a>

## AJA::Private::Helpers::IsCurrentInputField

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1284 · function

```
bool AJA::Private::Helpers::IsCurrentInputField(CNTV2Card * InCard,NTV2Channel InChannel,NTV2FieldID InFieldId)
```

AST · строки 1284–1303

```
1286 Вызывает assert(InCard)
1288 Объявляет — ULWord RegisterNumber = kRegStatus;
1289 Объявляет — ULWord BitShift = 0;
1292 Объявляет — static ULWord regNum[] = { kRegStatus, kRegStatus, kRegStatus2, kRegStatus2, kRegStatus2, kRegStatus2, kRegStatus2, kRegStatus2, 0 };
1293 Объявляет — static ULWord bitShift[] = { 21, 19, 21, 19, 17, 15, 13, 3, 0 };
1295 Записывает в RegisterNumber значение regNum[InChannel]
1296 Записывает в BitShift значение bitShift[InChannel]
1299 Объявляет — ULWord StatusValue(0);
1300 Вызывает InCard->ReadRegister(RegisterNumber, StatusValue)
1301 Объявляет — NTV2FieldID CurrentFieldID = (static_cast <NTV2FieldID>((StatusValue >> BitShift) & 0x1));
1302 Возвращает (CurrentFieldID == InFieldId)
```

<a id="sym-424125"></a>

## AJA::Private::Helpers::IsCurrentOutputField

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1305 · function

```
bool AJA::Private::Helpers::IsCurrentOutputField(CNTV2Card * InCard,NTV2Channel InChannel,NTV2FieldID InFieldId)
```

AST · строки 1305–1324

```
1307 Вызывает assert(InCard)
1309 Объявляет — ULWord RegisterNumber = kRegStatus;
1310 Объявляет — ULWord BitShift = 0;
1313 Объявляет — static ULWord regNum[] = { kRegStatus, kRegStatus, kRegStatus, kRegStatus, kRegStatus2, kRegStatus2, kRegStatus2, kRegStatus2, 0 };
1314 Объявляет — static ULWord bitShift[] = { 23, 5, 3, 1, 9, 7, 5, 3, 0 };
1316 Записывает в RegisterNumber значение regNum[InChannel]
1317 Записывает в BitShift значение bitShift[InChannel]
1320 Объявляет — ULWord StatusValue(0);
1321 Вызывает InCard->ReadRegister(RegisterNumber, StatusValue)
1322 Объявляет — NTV2FieldID CurrentFieldID = (static_cast <NTV2FieldID>((StatusValue >> BitShift) & 0x1));
1323 Возвращает (CurrentFieldID == InFieldId)
```

<a id="sym-424126"></a>

## AJA::Private::Helpers::AdjustTimecodeForUE

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1326 · function

```
AJA::FTimecode AJA::Private::Helpers::AdjustTimecodeForUE(CNTV2Card * InCard,NTV2Channel InChannel,NTV2VideoFormat InVideoFormat,const FTimecode & InTimecode,const FTimecode & InPreviousTimecode,ULWord & InOutPreviousVerticalInterruptCount)
```

AST · строки 1326–1357

```
1328 Вызывает assert(InCard)
1330 Объявляет — FTimecode AdjustedTimecode = InTimecode;
1333 Объявляет — const TimecodeFormat TcFormat = ConvertToTimecodeFormat(InVideoFormat);
1334 Объявляет — const bool bIsGreaterThan30 = (TcFormat == kTCFormat60fps || TcFormat == kTCFormat60fpsDF || TcFormat == kTCFormat48fps || TcFormat == kTCFormat50fps);
1335 Объявляет — const bool bIsInterlaced = !::IsProgressivePicture(InVideoFormat);
1337 Если (bIsGreaterThan30 || bIsInterlaced)
1339   Объявляет — ULWord NewInterruptCount = 0;
1340   Вызывает InCard->GetInputVerticalInterruptCount(NewInterruptCount, InChannel)
1343   Если (InPreviousTimecode == InTimecode)
1345     Если (NewInterruptCount != InOutPreviousVerticalInterruptCount)
1347       Операция — ++AdjustedTimecode.Frames
1350   Иначе
1352     Записывает в InOutPreviousVerticalInterruptCount значение NewInterruptCount
1356 Возвращает AdjustedTimecode
```

<a id="sym-424127"></a>

## AJA::Private::Helpers::AdjustTimecodeFromUE

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1359 · function

```
AJA::FTimecode AJA::Private::Helpers::AdjustTimecodeFromUE(NTV2VideoFormat InVideoFormat,const FTimecode & InTimecode)
```

AST · строки 1359–1373

```
1361 Объявляет — FTimecode OutputTimecode = InTimecode;
1363 Объявляет — const TimecodeFormat TcFormat = ConvertToTimecodeFormat(InVideoFormat);
1364 Объявляет — const bool bIsGreaterThan30 = (TcFormat == kTCFormat60fps || TcFormat == kTCFormat60fpsDF || TcFormat == kTCFormat48fps || TcFormat == kTCFormat50fps);
1365 Объявляет — const bool bIsInterlaced = !::IsProgressivePicture(InVideoFormat);
1367 Если (bIsGreaterThan30 || bIsInterlaced)
1369   Обновляет OutputTimecode.Frames операцией /= с 2
1372 Возвращает OutputTimecode
```

<a id="sym-424128"></a>

## AJA::Private::Helpers::IsDesiredTimecodePresent

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1375 · function

```
bool AJA::Private::Helpers::IsDesiredTimecodePresent(CNTV2Card * InCard,NTV2Channel InChannel,ETimecodeFormat InDesiredFormat,const ULWord InDBBRegister,bool bInLogError)
```

AST · строки 1375–1426

```
1386 Если (InDBBRegister == 0xFFFFFFFF || (InDBBRegister & BIT_16) == 0)
1388   Если (bInLogError)
1390     Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: There is no timecode present for channel '%d' on device '%s'.\n", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str())
1392   Возвращает false
1395 Объявляет — const ULWord TimecodeTypeMask = BIT_0 | BIT_1;
1396 Объявляет — bool bIsPresent = false;
1397 Выбор ветви — switch (InDesiredFormat)
1399   Ветка ETimecodeFormat::TCF_LTC
1401     Записывает в bIsPresent значение (InDBBRegister & TimecodeTypeMask) == 0
1402     Если (!bIsPresent)
1404       Если (bInLogError)
1406         Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: The timecode type is not present for channel '%d' on device '%s'.\n", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str())
1409     Выходит из ближайшего цикла или switch — break;
1411   Ветка ETimecodeFormat::TCF_VITC1
1413     Записывает в bIsPresent значение (InDBBRegister & TimecodeTypeMask) == 1 || (InDBBRegister & BIT_1) == 2
1414     Если (!bIsPresent)
1416       Если (bInLogError)
1418         Вызывает UE_LOGF(LogAjaCore, Warning, "AJA: The timecode type is not present for channel '%d' on device '%s'.\n", uint32_t(InChannel) + 1, InCard->GetDisplayName().c_str())
1421     Выходит из ближайшего цикла или switch — break;
1425 Возвращает bIsPresent
```

<a id="sym-424129"></a>

## AJA::Private::Helpers::GetOverrideChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.cpp, строка 1428 · function

```
NTV2Channel AJA::Private::Helpers::GetOverrideChannel(NTV2InputSource InInputSource,NTV2Channel InChannel,ETransportType InTransportType)
```

AST · строки 1428–1435

```
1430 Если (InInputSource == NTV2_INPUTSOURCE_HDMI2 && InTransportType == ETransportType::TT_Hdmi4kTSI)
1432   Возвращает NTV2_CHANNEL3
1434 Возвращает InChannel
```

<a id="sym-424130"></a>

## AJA::Private::Helpers::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 81 · prototype

```
bool AJA::Private::Helpers::GetTimecode(CNTV2Card * InCard,NTV2Channel InChannel,const NTV2VideoFormat InVideoFormat,uint32_t InFrameIndex,ETimecodeFormat InTimecodeFormat,bool bLogError,FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424096)

<a id="sym-424131"></a>

## AJA::Private::Helpers::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 82 · prototype

```
bool AJA::Private::Helpers::GetTimecode(CNTV2Card * InCard,EAnalogLTCSource AnalogLTCInput,const NTV2VideoFormat InVideoFormat,bool bInLogError,FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424097)

<a id="sym-424132"></a>

## AJA::Private::Helpers::GetTimecodeFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 83 · prototype

```
ETimecodeFormat AJA::Private::Helpers::GetTimecodeFormat(CNTV2Card * InCard,NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424098)

<a id="sym-424133"></a>

## AJA::Private::Helpers::ConvertTimecodeFromRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 88 · prototype

```
FTimecode AJA::Private::Helpers::ConvertTimecodeFromRP188(const RP188_STRUCT & InRP188,const NTV2VideoFormat InVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424079)

Комментарий исходника

```
Output timecode will be usable directly by UE.
If frame rate is greater than 30, frame number will be expanded to have a linear frame number up to frame rate -1. i.e. 0, 1, 2.., 59
```

<a id="sym-424134"></a>

## AJA::Private::Helpers::ConvertTimecodeFromRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 89 · prototype

```
FTimecode AJA::Private::Helpers::ConvertTimecodeFromRP188(const NTV2_RP188 & InRP188,const NTV2VideoFormat InVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424080)

<a id="sym-424135"></a>

## AJA::Private::Helpers::ConvertTimecodeToRP188

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 90 · prototype

```
NTV2_RP188 AJA::Private::Helpers::ConvertTimecodeToRP188(const FTimecode & Timecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424082)

<a id="sym-424136"></a>

## AJA::Private::Helpers::ConvertPixelFormatToFrameBufferFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 92 · prototype

```
NTV2FrameBufferFormat AJA::Private::Helpers::ConvertPixelFormatToFrameBufferFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424083)

<a id="sym-424137"></a>

## AJA::Private::Helpers::ConvertFrameBufferFormatToPixelFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 93 · prototype

```
EPixelFormat AJA::Private::Helpers::ConvertFrameBufferFormatToPixelFormat(NTV2FrameBufferFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424084)

<a id="sym-424138"></a>

## AJA::Private::Helpers::ConvertToPixelFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 94 · prototype

```
AJA_PixelFormat AJA::Private::Helpers::ConvertToPixelFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424085)

<a id="sym-424139"></a>

## AJA::Private::Helpers::ConvertToAjaHDRXferChars

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 97 · prototype

```
NTV2HDRXferChars AJA::Private::Helpers::ConvertToAjaHDRXferChars(EAjaHDRMetadataEOTF HDRXferChars)
```

[Разбор связанной реализации](symbols-0425.md#sym-424086)

Комментарий исходника

```
Convert HDR transfer characteristics from Unreal to Aja format.
```

<a id="sym-424140"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRXferChars

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 99 · prototype

```
EAjaHDRMetadataEOTF AJA::Private::Helpers::ConvertFromAjaHDRXferChars(NTV2HDRXferChars XferChar)
```

[Разбор связанной реализации](symbols-0425.md#sym-424087)

Комментарий исходника

```
Convert HDR transfer characteristics from Aja to Unreal format.
```

<a id="sym-424141"></a>

## AJA::Private::Helpers::ConvertToAjaHDRColorimetry

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 101 · prototype

```
NTV2HDRColorimetry AJA::Private::Helpers::ConvertToAjaHDRColorimetry(EAjaHDRMetadataGamut Colorimetry)
```

[Разбор связанной реализации](symbols-0425.md#sym-424088)

Комментарий исходника

```
Convert HDR colorimetry from Unreal to Aja format.
```

<a id="sym-424142"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRColorimetry

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 103 · prototype

```
EAjaHDRMetadataGamut AJA::Private::Helpers::ConvertFromAjaHDRColorimetry(NTV2HDRColorimetry)
```

[Разбор связанной реализации](symbols-0425.md#sym-424089)

Комментарий исходника

```
Convert HDR colorimetry from Aja to unreal format.
```

<a id="sym-424143"></a>

## AJA::Private::Helpers::ConvertToAjaHDRLuminance

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 105 · prototype

```
NTV2HDRLuminance AJA::Private::Helpers::ConvertToAjaHDRLuminance(EAjaHDRMetadataLuminance HDRLuminance)
```

[Разбор связанной реализации](symbols-0425.md#sym-424090)

Комментарий исходника

```
Convert HDR luminance from Unreal to Aja format.
```

<a id="sym-424144"></a>

## AJA::Private::Helpers::ConvertFromAjaHDRLuminance

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 107 · prototype

```
EAjaHDRMetadataLuminance AJA::Private::Helpers::ConvertFromAjaHDRLuminance(NTV2HDRLuminance AjaHDRLuminance)
```

[Разбор связанной реализации](symbols-0425.md#sym-424091)

Комментарий исходника

```
Convert HDR luminance from Aja to Unreal format.
```

<a id="sym-424145"></a>

## AJA::Private::Helpers::ConvertToFrameRate

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 109 · prototype

```
NTV2FrameRate AJA::Private::Helpers::ConvertToFrameRate(uint32_t InNumerator,uint32_t InDenominator)
```

[Разбор связанной реализации](symbols-0425.md#sym-424092)

<a id="sym-424146"></a>

## AJA::Private::Helpers::ConvertToUnrealFramerate

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 110 · prototype

```
FFrameRate AJA::Private::Helpers::ConvertToUnrealFramerate(NTV2VideoFormat InVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424093)

<a id="sym-424147"></a>

## AJA::Private::Helpers::ConvertToTimecodeFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 111 · prototype

```
TimecodeFormat AJA::Private::Helpers::ConvertToTimecodeFormat(NTV2VideoFormat InVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424094)

<a id="sym-424148"></a>

## AJA::Private::Helpers::TryVideoFormatIndexToNTV2VideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 113 · prototype

```
bool AJA::Private::Helpers::TryVideoFormatIndexToNTV2VideoFormat(FAJAVideoFormat InVideoFormatIndex,NTV2VideoFormat & OutFoundVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424099)

<a id="sym-424149"></a>

## AJA::Private::Helpers::GetInputVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 114 · prototype

```
bool AJA::Private::Helpers::GetInputVideoFormat(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2InputSource InInputSource,NTV2VideoFormat InExpectedVideoFormat,NTV2VideoFormat & OutFoundVideoFormat,bool bSetSDIConversion,std::string & OutFailedReason,bool bEnforceExpectedFormat=true)
```

[Разбор связанной реализации](symbols-0425.md#sym-424102)

<a id="sym-424150"></a>

## AJA::Private::Helpers::GetInputHDRMetadata

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 116 · prototype

```
bool AJA::Private::Helpers::GetInputHDRMetadata(CNTV2Card * InCard,NTV2Channel InChannel,FAjaHDROptions & OutHDRMetadata)
```

[Разбор связанной реализации](symbols-0425.md#sym-424103)

Комментарий исходника

```
Fetch HDR Metadata from VPID registers.
```

<a id="sym-424151"></a>

## AJA::Private::Helpers::GetInputVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 117 · prototype

```
std::optional<NTV2VideoFormat> AJA::Private::Helpers::GetInputVideoFormat(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2InputSource InInputSource,NTV2VideoFormat InExpectedVideoFormat,bool bSetSDIConversion,std::string & OutFailedReason)
```

[Разбор связанной реализации](symbols-0425.md#sym-424100)

<a id="sym-424152"></a>

## AJA::Private::Helpers::CompareFormats

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 118 · prototype

```
bool AJA::Private::Helpers::CompareFormats(NTV2VideoFormat LHS,NTV2VideoFormat & RHS,std::string & OutFailedReason)
```

[Разбор связанной реализации](symbols-0425.md#sym-424101)

<a id="sym-424153"></a>

## AJA::Private::Helpers::RouteSdiSignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 119 · prototype

```
void AJA::Private::Helpers::RouteSdiSignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InVideoFormat,NTV2FrameBufferFormat InPixelFormat,bool bIsInput,bool bIsInputColorRgb,bool bWillUseKey)
```

[Разбор связанной реализации](symbols-0425.md#sym-424106)

<a id="sym-424154"></a>

## AJA::Private::Helpers::RouteHdmiSignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 120 · prototype

```
void AJA::Private::Helpers::RouteHdmiSignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2InputSource InputSource,NTV2Channel InChannel,NTV2FrameBufferFormat InPixelFormat,bool bIsInput)
```

[Разбор связанной реализации](symbols-0425.md#sym-424107)

<a id="sym-424155"></a>

## AJA::Private::Helpers::RouteKeySignal

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 121 · prototype

```
void AJA::Private::Helpers::RouteKeySignal(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2Channel InKeyChannel,NTV2FrameBufferFormat InPixelFormat,bool bIsInput)
```

[Разбор связанной реализации](symbols-0425.md#sym-424108)

<a id="sym-424156"></a>

## AJA::Private::Helpers::Get425MuxInput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 122 · prototype

```
NTV2InputCrosspointID AJA::Private::Helpers::Get425MuxInput(const NTV2Channel inChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424109)

<a id="sym-424157"></a>

## AJA::Private::Helpers::Get425MuxOutput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 123 · prototype

```
NTV2OutputCrosspointID AJA::Private::Helpers::Get425MuxOutput(const NTV2Channel inChannel,const bool inIsRGB)
```

[Разбор связанной реализации](symbols-0425.md#sym-424110)

<a id="sym-424158"></a>

## AJA::Private::Helpers::Get4KHDMI425MuxInput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 124 · prototype

```
NTV2InputCrosspointID AJA::Private::Helpers::Get4KHDMI425MuxInput(const NTV2InputSource InInputSource,const UWord inQuadrant)
```

[Разбор связанной реализации](symbols-0425.md#sym-424112)

<a id="sym-424159"></a>

## AJA::Private::Helpers::Get4KHDMI425MuxOutput

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 125 · prototype

```
NTV2OutputCrosspointID AJA::Private::Helpers::Get4KHDMI425MuxOutput(const NTV2InputSource InInputSource,const UWord inQuadrant,const bool inIsRGB)
```

[Разбор связанной реализации](symbols-0425.md#sym-424111)

<a id="sym-424160"></a>

## AJA::Private::Helpers::SetSDIOutLevelAtoLevelBConversion

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 127 · prototype

```
bool AJA::Private::Helpers::SetSDIOutLevelAtoLevelBConversion(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InFormat,bool bValue)
```

[Разбор связанной реализации](symbols-0425.md#sym-424104)

<a id="sym-424161"></a>

## AJA::Private::Helpers::SetSDIInLevelBtoLevelAConversion

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 128 · prototype

```
void AJA::Private::Helpers::SetSDIInLevelBtoLevelAConversion(CNTV2Card * InCard,ETransportType InTransportType,NTV2Channel InChannel,NTV2VideoFormat InFormat,NTV2VideoFormat & OutFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424105)

<a id="sym-424162"></a>

## AJA::Private::Helpers::ConvertTransportForDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 130 · prototype

```
bool AJA::Private::Helpers::ConvertTransportForDevice(CNTV2Card * InCard,uint32_t DeviceIndex,ETransportType & InOutTransportType,NTV2VideoFormat DesiredVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424113)

<a id="sym-424163"></a>

## AJA::Private::Helpers::GetTransportTypeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 132 · prototype

```
NTV2Channel AJA::Private::Helpers::GetTransportTypeChannel(ETransportType InTransportType,NTV2Channel InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424114)

<a id="sym-424164"></a>

## AJA::Private::Helpers::GetNumberOfLinkChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 133 · prototype

```
int32_t AJA::Private::Helpers::GetNumberOfLinkChannel(ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424115)

<a id="sym-424165"></a>

## AJA::Private::Helpers::IsTsiRouting

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 134 · prototype

```
bool AJA::Private::Helpers::IsTsiRouting(ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424116)

<a id="sym-424166"></a>

## AJA::Private::Helpers::IsSdiTransport

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 135 · prototype

```
bool AJA::Private::Helpers::IsSdiTransport(ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424117)

<a id="sym-424167"></a>

## AJA::Private::Helpers::IsHdmiTransport

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 136 · prototype

```
bool AJA::Private::Helpers::IsHdmiTransport(ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424118)

<a id="sym-424168"></a>

## AJA::Private::Helpers::TransportTypeToString

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 137 · prototype

```
const char * AJA::Private::Helpers::TransportTypeToString(ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424119)

<a id="sym-424169"></a>

## AJA::Private::Helpers::ReferenceTypeToString

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 138 · prototype

```
const char * AJA::Private::Helpers::ReferenceTypeToString(EAJAReferenceType InReferenceType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424120)

<a id="sym-424170"></a>

## AJA::Private::Helpers::Get372Format

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 140 · prototype

```
NTV2VideoFormat AJA::Private::Helpers::Get372Format(NTV2VideoFormat InFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424121)

<a id="sym-424171"></a>

## AJA::Private::Helpers::GetLevelA

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 141 · prototype

```
NTV2VideoFormat AJA::Private::Helpers::GetLevelA(NTV2VideoFormat InFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424122)

<a id="sym-424172"></a>

## AJA::Private::Helpers::GetSDI4kTSIFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 142 · prototype

```
NTV2VideoFormat AJA::Private::Helpers::GetSDI4kTSIFormat(NTV2VideoFormat InFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424123)

<a id="sym-424173"></a>

## AJA::Private::Helpers::IsCurrentInputField

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 144 · prototype

```
bool AJA::Private::Helpers::IsCurrentInputField(CNTV2Card * InCard,NTV2Channel InChannel,NTV2FieldID InFieldId)
```

[Разбор связанной реализации](symbols-0425.md#sym-424124)

<a id="sym-424174"></a>

## AJA::Private::Helpers::IsCurrentOutputField

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 145 · prototype

```
bool AJA::Private::Helpers::IsCurrentOutputField(CNTV2Card * InCard,NTV2Channel InChannel,NTV2FieldID InFieldId)
```

[Разбор связанной реализации](symbols-0425.md#sym-424125)

<a id="sym-424175"></a>

## AJA::Private::Helpers::AdjustTimecodeForUE

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 147 · prototype

```
FTimecode AJA::Private::Helpers::AdjustTimecodeForUE(CNTV2Card * InCard,NTV2Channel InChannel,NTV2VideoFormat InVideoFormat,const FTimecode & InTimecode,const FTimecode & InPreviousTimecode,ULWord & InOutPreviousVerticalInterruptCount)
```

[Разбор связанной реализации](symbols-0425.md#sym-424126)

<a id="sym-424176"></a>

## AJA::Private::Helpers::AdjustTimecodeFromUE

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 148 · prototype

```
FTimecode AJA::Private::Helpers::AdjustTimecodeFromUE(NTV2VideoFormat InVideoFormat,const FTimecode & InTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424127)

<a id="sym-424177"></a>

## AJA::Private::Helpers::IsDesiredTimecodePresent

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 149 · prototype

```
bool AJA::Private::Helpers::IsDesiredTimecodePresent(CNTV2Card * InCard,NTV2Channel InChannel,ETimecodeFormat InDesiredFormat,const ULWord InDBBRegister,bool bInLogError)
```

[Разбор связанной реализации](symbols-0425.md#sym-424128)

<a id="sym-424178"></a>

## AJA::Private::Helpers::GetOverrideChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Helpers.h, строка 151 · prototype

```
NTV2Channel AJA::Private::Helpers::GetOverrideChannel(NTV2InputSource InInputSource,NTV2Channel InChannel,ETransportType InTransportType)
```

[Разбор связанной реализации](symbols-0425.md#sym-424129)

<a id="sym-424179"></a>

## AJA::Private::InputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 13 · function

```
bool AJA::Private::InputChannel::Initialize(const AJADeviceOptions & InDeviceOption,const AJAInputOutputChannelOptions & InOptions)
```

AST · строки 13–28

```
15 Вызывает Uninitialize()
16 Записывает в ChannelThread значение std::make_shared<InputChannelThread>(this, InDeviceOption, InOptions)
18 Объявляет — bool bResult = ChannelThread->CanInitialize();
19 Если (bResult)
21   Записывает в Device значение DeviceCache::GetDevice(InDeviceOption)
22   Объявляет — std::shared_ptr<IOChannelInitialize_DeviceCommand> SharedCommand(new IOChannelInitialize_DeviceCommand(Device, ChannelThread));
23   Записывает в InitializeCommand значение SharedCommand
24   Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
27 Возвращает bResult
```

<a id="sym-424180"></a>

## AJA::Private::InputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 30 · function

```
void AJA::Private::InputChannel::Uninitialize()
```

AST · строки 30–53

```
32 Если (ChannelThread)
34   Объявляет — std::shared_ptr<IOChannelInitialize_DeviceCommand> SharedCommand = InitializeCommand.lock();
35   Если (SharedCommand && Device)
37     Вызывает Device->RemoveCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
40   Вызывает ChannelThread->Uninitialize()
42   Если (Device)
44     Объявляет — std::shared_ptr<IOChannelUninitialize_DeviceCommand> UninitializeCommand;
45     Вызывает UninitializeCommand.reset(new IOChannelUninitialize_DeviceCommand(Device, ChannelThread))
46     Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(UninitializeCommand))
50 Вызывает InitializeCommand.reset()
51 Вызывает ChannelThread.reset()
52 Вызывает Device.reset()
```

<a id="sym-424181"></a>

## AJA::Private::InputChannel::GetCurrentAutoCirculateStatus

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 55 · function

```
AUTOCIRCULATE_STATUS AJA::Private::InputChannel::GetCurrentAutoCirculateStatus() const
```

AST · строки 55–62

```
57 Если (ChannelThread)
59   Возвращает ChannelThread->GetCurrentAutoCirculateStatus()
61 Возвращает AUTOCIRCULATE_STATUS()
```

<a id="sym-424182"></a>

## AJA::Private::InputChannel::GetOptions

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 64 · function

```
const AJAInputOutputChannelOptions & AJA::Private::InputChannel::GetOptions() const
```

Возвращает результат ChannelThread->GetOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает ChannelThread->GetOptions()
```

<a id="sym-424183"></a>

## AJA::Private::InputChannel::GetDeviceOptions

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 69 · function

```
const AJADeviceOptions & AJA::Private::InputChannel::GetDeviceOptions() const
```

Границы Ctags · строки 69–72

```
71 Возвращает ChannelThread->DeviceOption
```

<a id="sym-424184"></a>

## AJA::Private::InputChannelThread::InputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 76 · function

```
AJA::Private::InputChannelThread::InputChannelThread(InputChannel * InOwner,const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

AST · строки 76–84

```
77 Инициализирует — : Super(InDevice, InOptions) , AncBuffer(nullptr) , AncF2Buffer(nullptr) , AudioBuffer(nullptr) , VideoBuffer(nullptr) , PingPongDropCount(0) , Owner(InOwner)
84 Пустое тело функции.
```

<a id="sym-424185"></a>

## AJA::Private::InputChannelThread::~InputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 86 · function

```
AJA::Private::InputChannelThread::~InputChannelThread()
```

AST · строки 86–92

```
88 Вызывает AJA_CHECK(AncBuffer == nullptr)
89 Вызывает AJA_CHECK(AncF2Buffer == nullptr)
90 Вызывает AJA_CHECK(AudioBuffer == nullptr)
91 Вызывает AJA_CHECK(VideoBuffer == nullptr)
```

<a id="sym-424186"></a>

## AJA::Private::InputChannelThread::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 94 · function

```
void AJA::Private::InputChannelThread::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 94–119

```
96 Если (AncBuffer)
98   Вызывает AJAMemory::FreeAligned(AncBuffer)
100 Если (AncF2Buffer)
102   Вызывает AJAMemory::FreeAligned(AncF2Buffer)
104 Если (AudioBuffer)
106   Вызывает AJAMemory::FreeAligned(AudioBuffer)
108 Если (VideoBuffer)
110   Вызывает AJAMemory::FreeAligned(VideoBuffer)
113 Записывает в AncBuffer значение nullptr
114 Записывает в AncF2Buffer значение nullptr
115 Записывает в AudioBuffer значение nullptr
116 Записывает в VideoBuffer значение nullptr
118 Вызывает Super::DeviceThread_Destroy(InCommandList)
```

<a id="sym-424187"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 121 · function

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

AST · строки 121–149

```
123 Вызывает AJA_CHECK(AncBuffer == nullptr)
124 Объявляет — bool bResult = Super::DeviceThread_ConfigureAnc(InCommandList);
126 Если (AncBufferSize > 0)
128   Вызывает AJA_CHECK(UseAncillary())
129   Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
130     Записывает в AncBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AncBufferSize + 1, AJA_PAGE_SIZE)
131     Записывает в AncBuffer[AncBufferSize] значение AJA_TEST_MEMORY_END_TAG
132     Ветка препроцессора — #else
133       Записывает в AncBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AncBufferSize, AJA_PAGE_SIZE)
137 Если (AncF2BufferSize > 0)
139   Вызывает AJA_CHECK(UseAncillaryField2())
140   Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
141     Записывает в AncF2Buffer значение (uint8_t*)AJAMemory::AllocateAligned(AncF2BufferSize + 1, AJA_PAGE_SIZE)
142     Записывает в AncF2Buffer[AncF2BufferSize] значение AJA_TEST_MEMORY_END_TAG
143     Ветка препроцессора — #else
144       Записывает в AncF2Buffer значение (uint8_t*)AJAMemory::AllocateAligned(AncF2BufferSize, AJA_PAGE_SIZE)
148 Возвращает bResult
```

<a id="sym-424188"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 151 · function

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

AST · строки 151–166

```
153 Вызывает AJA_CHECK(AudioBuffer == nullptr)
154 Объявляет — bool bResult = Super::DeviceThread_ConfigureAudio(InCommandList);
156 Если (AudioBufferSize > 0)
158   Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
159     Записывает в AudioBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AudioBufferSize + 1, AJA_PAGE_SIZE)
160     Записывает в AudioBuffer[AudioBufferSize] значение AJA_TEST_MEMORY_END_TAG
161     Ветка препроцессора — #else
162       Записывает в AudioBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AudioBufferSize, AJA_PAGE_SIZE)
165 Возвращает bResult
```

<a id="sym-424189"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 168 · function

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

AST · строки 168–184

```
170 Вызывает AJA_CHECK(VideoBuffer == nullptr)
171 Объявляет — bool bResult = Super::DeviceThread_ConfigureVideo(InCommandList);
173 Если (VideoBufferSize > 0)
175   Вызывает AJA_CHECK(UseVideo())
176   Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
177     Записывает в VideoBuffer значение (uint8_t*)AJAMemory::AllocateAligned(VideoBufferSize + 1, AJA_PAGE_SIZE)
178     Записывает в VideoBuffer[VideoBufferSize] значение AJA_TEST_MEMORY_END_TAG
179     Ветка препроцессора — #else
180       Записывает в VideoBuffer значение (uint8_t*)AJAMemory::AllocateAligned(VideoBufferSize, AJA_PAGE_SIZE)
183 Возвращает bResult
```

<a id="sym-424190"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAutoCirculate

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 186 · function

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAutoCirculate(DeviceConnection::CommandList & InCommandList)
```

AST · строки 186–248

```
188 Объявляет — NTV2DeviceID DeviceId = GetDevice().GetDeviceID();
189 Если (!::NTV2DeviceCanDoCapture(DeviceId))
191   Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: The device '%s' couldn't not capture.", GetDevice().GetDisplayName().c_str())
192   Возвращает false
195 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(GetOptions().TransportType);
196 Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
198   Вызывает GetDevice().AutoCirculateStop(NTV2Channel(int32_t(Channel) + ChannelIndex))
203 Объявляет — ULWord OptionFlags = (UseTimecode() ? AUTOCIRCULATE_WITH_RP188 : 0);
204 Обновляет OptionFlags операцией |= с (UseAncillary() || UseAncillaryField2() ? AUTOCIRCULATE_WITH_ANC : 0)
205 Объявляет — UByte FrameCount = 0;
206 Объявляет — UByte FirstFrame = BaseFrameIndex;
207 Объявляет — UByte EndFrame = FirstFrame + DeviceConnection::NumberOfFrameForAutoCirculate - 1;
209 Вызывает AJA_CHECK(GetDevice().AutoCirculateInitForInput(Channel, FrameCount, AudioSystem, OptionFlags, 1, FirstFrame, EndFrame))
211 Вызывает AJA_CHECK(GetDevice().AutoCirculateStart(Channel))
213 Объявляет — uint32_t Counter = 0;
214 Объявляет — bool bRunning = true;
215 Цикл с условием — while (bRunning && !bStopRequested)
217   Объявляет — AUTOCIRCULATE_STATUS ChannelStatus;
218   Записывает в bRunning значение GetDevice().AutoCirculateGetStatus(Channel, ChannelStatus)
219   Если (!bRunning)
221     Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't get the status for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
222     Записывает в bRunning значение false
225   Если (ChannelStatus.IsRunning())
227     Возвращает true
230   Объявляет — const DWORD SleepMilli = 10;
231   Объявляет — const DWORD TimeoutMilli = 2000;
232   Если (Counter * SleepMilli > TimeoutMilli)
234     Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't get the Channel running for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
235     Записывает в bRunning значение false
238   Операция — ++Counter
239   Вызывает ::Sleep(SleepMilli)
242 Если (!bRunning)
244   Вызывает AJA_CHECK(GetDevice().AutoCirculateStop(Channel))
247 Возвращает bRunning
```

<a id="sym-424191"></a>

## AJA::Private::InputChannelThread::Thread_AutoCirculateLoop

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 250 · function

```
void AJA::Private::InputChannelThread::Thread_AutoCirculateLoop()
```

AST · строки 250–492

```
252 Объявляет — FTimecode PreviousTimecode;
253 Объявляет — ULWord PreviousVerticalInterruptCount = 0;
254 Объявляет — AUTOCIRCULATE_TRANSFER Transfer;
255 Объявляет — bool bRunning = true;
257 Объявляет — bool bLogTimecodeError = true;
259 Цикл с условием — while (bRunning && !bStopRequested)
261   Объявляет — AUTOCIRCULATE_STATUS ChannelStatus;
262   Записывает в bRunning значение GetDevice().AutoCirculateGetStatus(Channel, ChannelStatus)
263   Если (!bRunning)
265     Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't get the status for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
266     Выходит из ближайшего цикла или switch — break;
269   Если (ChannelStatus.IsRunning() && ChannelStatus.HasAvailableInputFrame())
272     Объявляет — AJARequestInputBufferData RequestInputData;
273     Записывает в RequestInputData.bIsProgressivePicture значение ::IsProgressivePicture(VideoFormat)
274     Если (AncBuffer || AncF2Buffer)
276       Записывает в RequestInputData.AncBufferSize значение AncBufferSize
277       Записывает в RequestInputData.AncF2BufferSize значение AncF2BufferSize
279     Если (AudioBuffer)
281       Записывает в RequestInputData.AudioBufferSize значение AudioBufferSize
283     Если (VideoBuffer && ::IsProgressivePicture(VideoFormat))
285       Записывает в RequestInputData.VideoBufferSize значение VideoBufferSize
288     Объявляет — AJARequestedInputBufferData RequestedBuffer;
290     Объявляет — AJAAutoLock AutoLock(&Lock);
291     Если (GetOptions().CallbackInterface)
293       Записывает в bRunning значение GetOptions().CallbackInterface->OnRequestInputBuffer(RequestInputData, RequestedBuffer)
298     Объявляет — AJAAncillaryFrameData AncillaryData;
299     Если (AncBuffer || AncF2Buffer)
301       Вызывает AJA_CHECK(UseAncillary() || UseAncillaryField2())
302       Вызывает AJA_CHECK(AncBufferSize > 0 || AncF2BufferSize > 0)
303       Записывает в AncillaryData.AncBuffer значение RequestedBuffer.AncBuffer ? RequestedBuffer.AncBuffer : AncBuffer
304       Записывает в AncillaryData.AncF2Buffer значение RequestedBuffer.AncBuffer ? RequestedBuffer.AncF2Buffer : AncF2Buffer
305       Вызывает Transfer.SetAncBuffers(reinterpret_cast<ULWord*>(AncillaryData.AncBuffer), AncBufferSize, reinterpret_cast<ULWord*>(AncillaryData.AncF2Buffer), AncF2BufferSize)
309     Объявляет — AJAAudioFrameData AudioData;
310     Если (AudioBuffer)
312       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
313         Вызывает AJA_CHECK(AudioBuffer[AudioBufferSize] == AJA_TEST_MEMORY_END_TAG)
315       Вызывает AJA_CHECK(NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
316       Вызывает AJA_CHECK(UseAudio())
317       Вызывает AJA_CHECK(AudioBufferSize > 0)
318       Записывает в AudioData.AudioBuffer значение RequestedBuffer.AudioBuffer ? RequestedBuffer.AudioBuffer : AudioBuffer
319       Вызывает Transfer.SetAudioBuffer(reinterpret_cast<ULWord*>(AudioData.AudioBuffer), AudioBufferSize)
321       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
322         Вызывает AJA_CHECK(AudioBuffer[AudioBufferSize] == AJA_TEST_MEMORY_END_TAG)
327     Объявляет — AJAVideoFrameData VideoData;
328     Записывает в VideoData.HDROptions значение GetOptions().HDROptions
330     Если (VideoBuffer)
332       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
333         Вызывает AJA_CHECK(VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
335       Вызывает AJA_CHECK(UseVideo())
336       Вызывает AJA_CHECK(VideoBufferSize > 0)
337       Записывает в VideoData.VideoBuffer значение RequestedBuffer.VideoBuffer ? RequestedBuffer.VideoBuffer : VideoBuffer
338       Вызывает Transfer.SetVideoBuffer(reinterpret_cast<ULWord*>(VideoData.VideoBuffer), VideoBufferSize)
340       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
341         Вызывает AJA_CHECK(VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
345     Записывает в bRunning значение GetDevice().AutoCirculateTransfer(Channel, Transfer)
346     Если (!bRunning)
348       Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't transfer the buffer for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
349       Выходит из ближайшего цикла или switch — break;
352     Объявляет — FTimecode Timecode;
353     Если (UseTimecode())
356       Объявляет — NTV2_RP188 InputTimeCode;
357       Объявляет — const bool bUseLTCTimecode = GetOptions().TimecodeFormat == ETimecodeFormat::TCF_LTC;
358       Вызывает Transfer.GetInputTimeCode(InputTimeCode, NTV2ChannelToTimecodeIndex(Channel, bUseLTCTimecode))
360       Если (Helpers::IsDesiredTimecodePresent(Device->GetCard(), Channel, GetOptions().TimecodeFormat, InputTimeCode.fDBB, bLogTimecodeError))
362         Объявляет — const FTimecode ConvertedTimecode = Helpers::ConvertTimecodeFromRP188(InputTimeCode, VideoFormat);
363         Записывает в Timecode значение Helpers::AdjustTimecodeForUE(Device->GetCard(), Channel, VideoFormat, ConvertedTimecode, PreviousTimecode, PreviousVerticalInterruptCount)
364         Записывает в PreviousTimecode значение ConvertedTimecode
366       Иначе
368         Записывает в bLogTimecodeError значение false
373     Если (!bStopRequested && GetOptions().CallbackInterface)
375       Объявляет — AJAInputFrameData InputFrameData;
376       Записывает в InputFrameData.FramesDropped значение ChannelStatus.acFramesDropped
377       Записывает в InputFrameData.Timecode значение Timecode
379       Если (AncillaryData.AncBuffer)
381         Записывает в AncillaryData.AncBufferSize значение Transfer.GetAncByteCount(false)
384       Если (AncillaryData.AncF2Buffer)
386         Записывает в AncillaryData.AncF2BufferSize значение Transfer.GetAncByteCount(true)
389       Если (AudioData.AudioBuffer)
391         Объявляет — NTV2FrameRate FrameRate = NTV2_FRAMERATE_INVALID;
392         Вызывает AJA_CHECK(GetDevice().GetFrameRate(FrameRate, Channel))
394         Объявляет — NTV2AudioRate AudioRate = NTV2_AUDIO_RATE_INVALID;
395         Вызывает AJA_CHECK(GetDevice().GetAudioRate(AudioRate, AudioSystem))
397         Объявляет — ULWord NumChannels;
398         Вызывает AJA_CHECK(GetDevice().GetNumberAudioChannels(NumChannels, AudioSystem))
400         Записывает в AudioData.AudioBufferSize значение NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem) ? Transfer.GetCapturedAudioByteCount() : 0
401         Записывает в AudioData.NumChannels значение NumChannels
402         Записывает в AudioData.AudioRate значение AudioRate == NTV2_AUDIO_96K ? 96000 : 48000
403         Записывает в AudioData.NumSamples значение ::GetAudioSamplesPerFrame(FrameRate, AudioRate)
406       Если (VideoData.VideoBuffer)
408         Объявляет — EVerifyFormatResult Result = VerifyFormat();
409         Если (Result == EVerifyFormatResult::Failure)
411           Если (!GetOptions().bAutoDetectFormat)
413             Записывает в bRunning значение false
414             Выходит из ближайшего цикла или switch — break;
418         Если (Result == EVerifyFormatResult::FormatChange)
420           Выходит из ближайшего цикла или switch — break;
423         Если (Result == EVerifyFormatResult::Success)
425           Записывает в VideoData.VideoFormatIndex значение VideoFormat
426           Записывает в VideoData.VideoBufferSize значение VideoBufferSize
427           Записывает в VideoData.Width значение FormatDescriptor.GetRasterWidth()
428           Записывает в VideoData.Height значение FormatDescriptor.GetRasterHeight()
429           Записывает в VideoData.Stride значение FormatDescriptor.GetBytesPerRow()
430           Записывает в VideoData.PixelFormat значение Helpers::ConvertFrameBufferFormatToPixelFormat(FormatDescriptor.GetPixelFormat())
432           Записывает в VideoData.bIsProgressivePicture значение ::IsProgressivePicture(VideoFormat)
433           Вызывает BurnTimecode(Timecode, VideoData.VideoBuffer)
438       Объявляет — AJAAutoLock AutoLock(&Lock);
439       Если (GetOptions().CallbackInterface)
441         Записывает в bRunning значение GetOptions().CallbackInterface->OnInputFrameReceived(InputFrameData, AncillaryData, AudioData, VideoData)
445       Вызывает Device->OnInputFrameReceived(Channel)
448     Объявляет — bool bWaitResult = Device->WaitForInputOrOutputInterrupt(Channel);
449     Если (!bWaitResult)
451       Если (!Options.bAutoDetectFormat && Options.bStopOnTimeout)
453         Вызывает AJA_CHECK(false)
455       Иначе
457         Вызывает UE_LOGF(LogAjaCore, Warning, "AutoCirculate: The device '%s' missed an interrupt signal.", GetDevice().GetDisplayName().c_str())
461   Иначе
463     Объявляет — EVerifyFormatResult Result = VerifyFormat();
464     Если (Result == EVerifyFormatResult::Failure)
466       Если (!GetOptions().bAutoDetectFormat && GetOptions().bStopOnTimeout)
468         Записывает в bRunning значение false
469         Выходит из ближайшего цикла или switch — break;
473     Если (Result == EVerifyFormatResult::FormatChange)
475       Выходит из ближайшего цикла или switch — break;
478     Вызывает ::Sleep(0)
482 Вызывает GetDevice().AutoCirculateStop(Channel)
484 Если (!bStopRequested)
486   Объявляет — AJAAutoLock AutoLock(&Lock);
487   Если (GetOptions().CallbackInterface)
489     Вызывает GetOptions().CallbackInterface->OnCompletion(bRunning)
```

<a id="sym-424192"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigurePingPong

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 495 · function

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigurePingPong(DeviceConnection::CommandList & InCommandList)
```

AST · строки 495–513

```
497 Объявляет — NTV2DeviceID DeviceId = GetDevice().GetDeviceID();
498 Если (!::NTV2DeviceCanDoCapture(DeviceId))
500   Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: The device '%s' couldn't not capture.", GetDevice().GetDisplayName().c_str())
501   Возвращает false
504 Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
506   Вызывает GetDevice().StopAudioInput(AudioSystem)
507   Вызывает GetDevice().SetAudioCaptureEnable(AudioSystem, true)
510 Вызывает AJA_CHECK(Device->WaitForInputOrOutputInterrupt(Channel, 10))
512 Возвращает true
```

<a id="sym-424193"></a>

## AJA::Private::InputChannelThread::Thread_PingPongLoop

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 516 · function

```
void AJA::Private::InputChannelThread::Thread_PingPongLoop()
```

AST · строки 516–835

```
518 Объявляет — FTimecode PreviousTimecode;
519 Объявляет — ULWord PreviousVerticalInterruptCount = 0;
520 Объявляет — uint32_t AudioReadOffset = 0;
521 Объявляет — uint32_t AudioOutWrapAddress = 0;
522 Объявляет — uint32_t AudioInLastAddress = 0;
523 Объявляет — uint32_t AudioInWrapAddress = 0;
524 Объявляет — uint32_t AudioBytesCaptured = 0;
525 Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
527   Вызывает AJA_CHECK(GetDevice().GetAudioReadOffset(AudioReadOffset, AudioSystem))
528   Вызывает AJA_CHECK(GetDevice().GetAudioWrapAddress(AudioOutWrapAddress, AudioSystem))
529   Записывает в AudioInLastAddress значение AudioReadOffset
530   Записывает в AudioInWrapAddress значение AudioOutWrapAddress + AudioReadOffset
535 Объявляет — uint32_t CurrentInFrame = 0;
536 Обновляет CurrentInFrame операцией ^= с 1
537 Вызывает AJA_CHECK(GetDevice().SetInputFrame(Channel, BaseFrameIndex + CurrentInFrame))
539 Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
541   Вызывает GetDevice().StartAudioInput(AudioSystem)
544 Объявляет — bool bTimecodeIssue = false;
545 Объявляет — bool bRunning = true;
546 Объявляет — bool bNoFormatDetected = false;
548 Объявляет — bool bLogTimecodeError = true;
550 Цикл с условием — while (bRunning && !bStopRequested)
553   Объявляет — bool bWaitResult = Device->WaitForInputOrOutputInterrupt(Channel);
554   Если (!bWaitResult)
556     Если (!Options.bAutoDetectFormat && Options.bStopOnTimeout)
558       Записывает в bRunning значение false
559       Вызывает AJA_CHECK(false)
561     Иначе
563       Вызывает UE_LOGF(LogAjaCore, Warning, "PingPong: The device '%s' missed an interrupt signal.", GetDevice().GetDisplayName().c_str())
564       Вызывает ::Sleep(0)
565       Переходит к следующей итерации — continue;
569   Если (!bRunning)
571     Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: Can't wait for the input field for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
572     Выходит из ближайшего цикла или switch — break;
576   Обновляет CurrentInFrame операцией ^= с 1
579   Объявляет — AJARequestInputBufferData RequestInputData;
580   Записывает в RequestInputData.bIsProgressivePicture значение ::IsProgressivePicture(VideoFormat)
581   Если (AncBuffer || AncF2Buffer)
583     Записывает в RequestInputData.AncBufferSize значение AncBufferSize
584     Записывает в RequestInputData.AncF2BufferSize значение AncF2BufferSize
586   Если (AudioBuffer)
588     Записывает в RequestInputData.AudioBufferSize значение AudioBufferSize
590   Если (VideoBuffer && ::IsProgressivePicture(VideoFormat))
592     Записывает в RequestInputData.VideoBufferSize значение VideoBufferSize
595   Объявляет — AJARequestedInputBufferData RequestedBuffer;
597   Объявляет — AJAAutoLock AutoLock(&Lock);
598   Если (GetOptions().CallbackInterface)
600     Записывает в bRunning значение GetOptions().CallbackInterface->OnRequestInputBuffer(RequestInputData, RequestedBuffer)
605   Объявляет — AJAAncillaryFrameData AncillaryData;
606   Если (AncBuffer)
608     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
609       Вызывает AJA_CHECK(AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
612     Вызывает AJA_CHECK(UseAncillary())
613     Вызывает AJA_CHECK(AncBufferSize > 0)
614     Записывает в AncillaryData.AncF2Buffer значение RequestedBuffer.AncBuffer ? RequestedBuffer.AncF2Buffer : AncF2Buffer
615     Объявляет — NTV2_POINTER AncBufferPointer(AncillaryData.AncBuffer, AncillaryData.AncBufferSize);
616     Объявляет — NTV2_POINTER AncF2BufferPointer(AncillaryData.AncF2Buffer, AncillaryData.AncF2BufferSize);
617     Записывает в bRunning значение bRunning && GetDevice().DMAWriteAnc(BaseFrameIndex + CurrentInFrame, AncBufferPointer, AncF2BufferPointer)
619     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
620       Вызывает AJA_CHECK(AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
625   Если (AncF2Buffer)
627     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
628       Вызывает AJA_CHECK(AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
631     Вызывает AJA_CHECK(UseAncillary())
632     Вызывает AJA_CHECK(AncBufferSize > 0)
633     Записывает в AncillaryData.AncF2Buffer значение RequestedBuffer.AncBuffer ? RequestedBuffer.AncF2Buffer : AncF2Buffer
634     Объявляет — NTV2_POINTER AncBufferPointer(AncillaryData.AncBuffer, AncillaryData.AncBufferSize);
635     Объявляет — NTV2_POINTER AncF2BufferPointer(AncillaryData.AncF2Buffer, AncillaryData.AncF2BufferSize);
636     Записывает в bRunning значение bRunning && GetDevice().DMAWriteAnc(BaseFrameIndex + CurrentInFrame, AncBufferPointer, AncF2BufferPointer)
638     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
639       Вызывает AJA_CHECK(AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
645   Объявляет — AJAAudioFrameData AudioData;
646   Если (AudioBuffer)
648     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
649       Вызывает AJA_CHECK(AudioBuffer[AudioBufferSize] == AJA_TEST_MEMORY_END_TAG)
651     Вызывает AJA_CHECK(UseAudio())
652     Вызывает AJA_CHECK(AudioBufferSize > 0)
655     Объявляет — uint32_t CurrentAudioInAddress = 0;
656     Вызывает AJA_CHECK(GetDevice().ReadAudioLastIn(CurrentAudioInAddress, NTV2AudioSystem(Channel)))
657     Обновляет CurrentAudioInAddress операцией &= с ~0x3
658     Обновляет CurrentAudioInAddress операцией += с AudioReadOffset
660     Записывает в AudioData.AudioBuffer значение RequestedBuffer.AudioBuffer ? RequestedBuffer.AudioBuffer : AudioBuffer
661     Если (CurrentAudioInAddress < AudioInLastAddress)
665       Записывает в AudioBytesCaptured значение AudioInWrapAddress - AudioInLastAddress
667       Записывает в bRunning значение bRunning && GetDevice().DMAReadAudio(AudioSystem, reinterpret_cast<ULWord*>(AudioData.AudioBuffer), AudioInLastAddress, AudioBytesCaptured)
670       Записывает в bRunning значение bRunning && GetDevice().DMAReadAudio(AudioSystem, reinterpret_cast<ULWord*>(AudioData.AudioBuffer + AudioBytesCaptured), AudioReadOffset, CurrentAudioInAddress - AudioReadOffset)
672       Обновляет AudioBytesCaptured операцией += с CurrentAudioInAddress - AudioReadOffset
674     Иначе
676       Записывает в AudioBytesCaptured значение CurrentAudioInAddress - AudioInLastAddress
678       Если (AudioBytesCaptured > 0)
681         Записывает в bRunning значение bRunning && GetDevice().DMAReadAudio(AudioSystem, reinterpret_cast<ULWord*>(AudioData.AudioBuffer), AudioInLastAddress, AudioBytesCaptured)
685     Записывает в AudioInLastAddress значение CurrentAudioInAddress
686     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
687       Вызывает AJA_CHECK(AudioBuffer[AudioBufferSize] == AJA_TEST_MEMORY_END_TAG)
692   Объявляет — AJAVideoFrameData VideoData;
693   Записывает в VideoData.HDROptions значение GetOptions().HDROptions
695   Если (VideoBuffer)
697     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
698       Вызывает AJA_CHECK(VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
701     Вызывает AJA_CHECK(UseVideo())
702     Вызывает AJA_CHECK(VideoBufferSize > 0)
703     Записывает в VideoData.VideoBuffer значение RequestedBuffer.VideoBuffer ? RequestedBuffer.VideoBuffer : VideoBuffer
704     Записывает в bRunning значение bRunning && GetDevice().DMAReadFrame(BaseFrameIndex+CurrentInFrame, reinterpret_cast<ULWord*>(VideoData.VideoBuffer), VideoBufferSize)
706     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
707       Вызывает AJA_CHECK(VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
711   Если (!bRunning)
713     Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: Can't do the DMA frame transfer for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
714     Выходит из ближайшего цикла или switch — break;
718   Объявляет — FTimecode Timecode;
719   Если (UseTimecode() && !bTimecodeIssue)
721     Объявляет — FTimecode ConvertedTimecode;
722     Записывает в bTimecodeIssue значение !Helpers::GetTimecode(GetDevicePtr(), Channel, VideoFormat, BaseFrameIndex + CurrentInFrame, GetOptions().TimecodeFormat, bLogTimecodeError, ConvertedTimecode)
723     Записывает в Timecode значение Helpers::AdjustTimecodeForUE(Device->GetCard(), Channel, VideoFormat, ConvertedTimecode, PreviousTimecode, PreviousVerticalInterruptCount)
724     Записывает в PreviousTimecode значение ConvertedTimecode
726   Иначе
728     Записывает в bLogTimecodeError значение false
733   Объявляет — uint32_t ReadBackIn;
734   Вызывает GetDevice().GetInputFrame(Channel, ReadBackIn)
735   Если (ReadBackIn == BaseFrameIndex+CurrentInFrame)
737     Операция — ++PingPongDropCount
741   Если (!bStopRequested && GetOptions().CallbackInterface)
743     Объявляет — AJAInputFrameData InputFrameData;
744     Записывает в InputFrameData.FramesDropped значение PingPongDropCount
745     Записывает в InputFrameData.Timecode значение Timecode
747     Если (AncBuffer)
749       Записывает в AncillaryData.AncBuffer значение AncBuffer
750       Записывает в AncillaryData.AncBufferSize значение AncBufferSize
752     Если (AncF2Buffer)
754       Записывает в AncillaryData.AncF2Buffer значение AncF2Buffer
755       Записывает в AncillaryData.AncF2BufferSize значение AncF2BufferSize
758     Если (AudioBuffer)
760       Объявляет — NTV2FrameRate FrameRate = NTV2_FRAMERATE_INVALID;
761       Вызывает AJA_CHECK(GetDevice().GetFrameRate(FrameRate, Channel))
763       Объявляет — NTV2AudioRate AudioRate = NTV2_AUDIO_RATE_INVALID;
764       Вызывает AJA_CHECK(GetDevice().GetAudioRate(AudioRate, AudioSystem))
766       Объявляет — ULWord NumChannels;
767       Вызывает AJA_CHECK(GetDevice().GetNumberAudioChannels(NumChannels, AudioSystem))
769       Записывает в AudioData.AudioBuffer значение AudioBuffer
770       Записывает в AudioData.AudioBufferSize значение AudioBytesCaptured
771       Записывает в AudioData.NumChannels значение NumChannels
772       Записывает в AudioData.AudioRate значение AudioRate == NTV2_AUDIO_96K ? 96000 : 48000
773       Записывает в AudioData.NumSamples значение ::GetAudioSamplesPerFrame(FrameRate, AudioRate)
776     Если (VideoBuffer)
778       Объявляет — EVerifyFormatResult Result = VerifyFormat();
779       Если (Result == EVerifyFormatResult::Failure)
781         Если (!GetOptions().bAutoDetectFormat)
783           Записывает в bRunning значение false
784           Выходит из ближайшего цикла или switch — break;
788       Если (Result == EVerifyFormatResult::FormatChange)
790         Выходит из ближайшего цикла или switch — break;
793       Если (Result == EVerifyFormatResult::Success)
795         Записывает в VideoData.VideoFormatIndex значение VideoFormat
796         Записывает в VideoData.VideoBuffer значение VideoBuffer
797         Записывает в VideoData.VideoBufferSize значение VideoBufferSize
798         Записывает в VideoData.Width значение FormatDescriptor.GetRasterWidth()
799         Записывает в VideoData.Height значение FormatDescriptor.GetRasterHeight()
800         Записывает в VideoData.Stride значение FormatDescriptor.GetBytesPerRow()
801         Записывает в VideoData.PixelFormat значение Helpers::ConvertFrameBufferFormatToPixelFormat(FormatDescriptor.GetPixelFormat())
802         Записывает в VideoData.bIsProgressivePicture значение ::IsProgressivePicture(VideoFormat)
803         Вызывает BurnTimecode(Timecode, VideoBuffer)
808     Объявляет — AJAAutoLock AutoLock(&Lock);
809     Если (GetOptions().CallbackInterface)
811       Записывает в bRunning значение GetOptions().CallbackInterface->OnInputFrameReceived(InputFrameData, AncillaryData, AudioData, VideoData)
815     Вызывает Device->OnInputFrameReceived(Channel)
817     Если (!bRunning)
819       Выходит из ближайшего цикла или switch — break;
824   Вызывает AJA_CHECK(GetDevice().SetInputFrame(Channel, BaseFrameIndex+CurrentInFrame))
827 Если (!bStopRequested)
829   Объявляет — AJAAutoLock AutoLock(&Lock);
830   Если (GetOptions().CallbackInterface)
832     Вызывает GetOptions().CallbackInterface->OnCompletion(bRunning)
```

<a id="sym-424194"></a>

## AJA::Private::InputChannelThread::VerifyFormat

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.cpp, строка 837 · function

```
InputChannelThread::EVerifyFormatResult AJA::Private::InputChannelThread::VerifyFormat()
```

AST · строки 837–948

```
839 Объявляет — static std::string AutoCirculate = "AutoCirculate";
840 Объявляет — static std::string PingPong = "PingPong";
842 Объявляет — const std::string* ModeName = GetOptions().bUseAutoCirculating ? &AutoCirculate : &PingPong;
844 Объявляет — std::string FailureReason;
845 Объявляет — std::optional<NTV2VideoFormat> FoundFormat = Helpers::GetInputVideoFormat(GetDevicePtr(), GetOptions().TransportType, Channel, InputSource, VideoFormat, false, FailureReason);
846 Если (!FoundFormat.has_value())
848   Объявляет — bool bAutoDetectFormat = GetOptions().bAutoDetectFormat;
849   Объявляет — const DWORD SleepMilli = 10;
850   Объявляет — const DWORD TimeoutMilli = 2000;
851   Объявляет — uint32_t Counter = 0;
853   Цикл с условием — while (Counter * SleepMilli < TimeoutMilli)
855     Записывает в FoundFormat значение Helpers::GetInputVideoFormat(GetDevicePtr(), GetOptions().TransportType, Channel, InputSource, VideoFormat, false, FailureReason)
856     Если (Counter * SleepMilli > TimeoutMilli)
858       Вызывает UE_LOGF(LogAjaCore, Error, "%s: Can't get the Channel running for channel %d on device %s.\n", ModeName->c_str(), uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
859       Выходит из ближайшего цикла или switch — break;
862     Если (FoundFormat.has_value())
865       Если (bAutoDetectFormat)
867         Записывает в VideoFormat значение FoundFormat.value()
868         Записывает в Options.VideoFormatIndex значение FAJAVideoFormat(FoundFormat.value())
869         Вызывает Device->SetFormat(Channel, FoundFormat.value())
871       Выходит из ближайшего цикла или switch — break;
874     Обновляет Counter операцией += с SleepMilli
875     Вызывает ::Sleep(SleepMilli)
879   Если (!FoundFormat.has_value())
882     Если (!bAutoDetectFormat)
884       Вызывает UE_LOGF(LogAjaCore, Error, "%s: Could not detect format for channel %d on device %s. %s\n" , ModeName->c_str() , uint32_t(Channel) + 1 , GetDevice().GetDisplayName().c_str() , FailureReason.c_str() )
892     Возвращает EVerifyFormatResult::Failure
896 Если (!Helpers::CompareFormats(DesiredVideoFormat, FoundFormat.value(), FailureReason))
898   Если (GetOptions().bAutoDetectFormat)
900     Объявляет — DeviceConnection::CommandList CommandList(*Device);
902     Объявляет — std::shared_ptr<InputChannelThread> SharedThis;
903     Если (Owner)
905       Записывает в SharedThis значение Owner->ChannelThread
908     Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor NewFormatDescriptor = AJA::AJAVideoFormats::GetVideoFormat(FoundFormat.value());
909     Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor OldFormatDescriptor = AJA::AJAVideoFormats::GetVideoFormat(DesiredVideoFormat);
911     Объявляет — const bool bStandardChange = (OldFormatDescriptor.bIsInterlacedStandard != NewFormatDescriptor.bIsInterlacedStandard || OldFormatDescriptor.bIsProgressiveStandard != NewFormatDescriptor.bIsProgressiveStandard || OldFormatDescriptor.bIsPsfStandard != NewFormatDescriptor.bIsPsfStandard);
915     Если (bStandardChange && GetOptions().CallbackInterface)
917       Записывает в Options.VideoFormatIndex значение FAJAVideoFormat(FoundFormat.value())
918       Вызывает Device->SetFormat(Channel, FoundFormat.value())
919       Вызывает GetOptions().CallbackInterface->OnFormatChange(FoundFormat.value())
920       Возвращает EVerifyFormatResult::FormatChange
923     Объявляет — std::shared_ptr<IOChannelInitialize_DeviceCommand> InitializeCommand = std::make_shared<IOChannelInitialize_DeviceCommand>(Device, SharedThis);
924     Объявляет — std::shared_ptr<IOChannelUninitialize_DeviceCommand> UninitializeCommand = std::make_shared<IOChannelUninitialize_DeviceCommand>(Device, SharedThis);
926     Записывает в Options.VideoFormatIndex значение FAJAVideoFormat(FoundFormat.value())
927     Вызывает Device->SetFormat(Channel, FoundFormat.value())
928     Вызывает Device->AddCommand(UninitializeCommand)
929     Вызывает Device->AddCommand(InitializeCommand)
931     Возвращает EVerifyFormatResult::FormatChange
933   Иначе
935     Вызывает UE_LOGF(LogAjaCore, Error, "%s: The VideoFormat changed for channel %d on device %s. %s\n" , ModeName->c_str() , uint32_t(Channel) + 1 , GetDevice().GetDisplayName().c_str() , FailureReason.c_str() )
943     Возвращает EVerifyFormatResult::Failure
947 Возвращает EVerifyFormatResult::Success
```

<a id="sym-424195"></a>

## AJA::Private::InputChannel::InputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 19 · prototype

```
AJA::Private::InputChannel::InputChannel()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-424196"></a>

## AJA::Private::InputChannel::InputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 20 · prototype

```
AJA::Private::InputChannel::InputChannel(const InputChannel &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424197"></a>

## AJA::Private::InputChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 21 · prototype

```
InputChannel & AJA::Private::InputChannel::operator =(const InputChannel &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424198"></a>

## AJA::Private::InputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 23 · prototype

```
bool AJA::Private::InputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

[Разбор связанной реализации](symbols-0425.md#sym-424179)

<a id="sym-424199"></a>

## AJA::Private::InputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 24 · prototype

```
void AJA::Private::InputChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424180)

<a id="sym-424200"></a>

## AJA::Private::InputChannel::GetCurrentAutoCirculateStatus

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 26 · prototype

```
AUTOCIRCULATE_STATUS AJA::Private::InputChannel::GetCurrentAutoCirculateStatus() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424181)

<a id="sym-424201"></a>

## AJA::Private::InputChannel::GetOptions

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 27 · prototype

```
const AJAInputOutputChannelOptions & AJA::Private::InputChannel::GetOptions() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424182)

<a id="sym-424202"></a>

## AJA::Private::InputChannel::GetDeviceOptions

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 28 · prototype

```
const AJADeviceOptions & AJA::Private::InputChannel::GetDeviceOptions() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424183)

<a id="sym-424203"></a>

## AJA::Private::InputChannelThread::InputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 44 · prototype

```
AJA::Private::InputChannelThread::InputChannelThread(InputChannel * InOwner,const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424184)

<a id="sym-424204"></a>

## AJA::Private::InputChannelThread::~InputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 45 · prototype

```
AJA::Private::InputChannelThread::~InputChannelThread()
```

[Разбор связанной реализации](symbols-0425.md#sym-424185)

<a id="sym-424205"></a>

## AJA::Private::InputChannelThread::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 47 · prototype

```
void AJA::Private::InputChannelThread::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424186)

<a id="sym-424206"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 50 · prototype

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424187)

<a id="sym-424207"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 51 · prototype

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424188)

<a id="sym-424208"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 52 · prototype

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424189)

<a id="sym-424209"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigureAutoCirculate

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 54 · prototype

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigureAutoCirculate(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424190)

<a id="sym-424210"></a>

## AJA::Private::InputChannelThread::DeviceThread_ConfigurePingPong

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 55 · prototype

```
bool AJA::Private::InputChannelThread::DeviceThread_ConfigurePingPong(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424192)

<a id="sym-424211"></a>

## AJA::Private::InputChannelThread::Thread_AutoCirculateLoop

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 57 · prototype

```
void AJA::Private::InputChannelThread::Thread_AutoCirculateLoop()
```

[Разбор связанной реализации](symbols-0425.md#sym-424191)

<a id="sym-424212"></a>

## AJA::Private::InputChannelThread::Thread_PingPongLoop

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 58 · prototype

```
void AJA::Private::InputChannelThread::Thread_PingPongLoop()
```

[Разбор связанной реализации](symbols-0425.md#sym-424193)

<a id="sym-424213"></a>

## AJA::Private::InputChannelThread::VerifyFormat

Plugins/Media/AjaMedia/Source/Aja/Private/InputChannel.h, строка 75 · prototype

```
EVerifyFormatResult AJA::Private::InputChannelThread::VerifyFormat()
```

[Разбор связанной реализации](symbols-0425.md#sym-424194)

<a id="sym-424214"></a>

## AJA::Private::OutputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 35 · function

```
bool AJA::Private::OutputChannel::Initialize(const AJADeviceOptions & InDeviceOption,const AJAInputOutputChannelOptions & InOptions)
```

AST · строки 35–52

```
37 Объявляет — TPromise<void> CompletionPromise;
38 Вызывает Uninitialize(MoveTemp(CompletionPromise))
40 Вызывает ChannelThread.reset(new OutputChannelThread(InDeviceOption, InOptions))
42 Объявляет — bool bResult = ChannelThread->CanInitialize();
43 Если (bResult)
45   Записывает в Device значение DeviceCache::GetDevice(InDeviceOption)
46   Объявляет — std::shared_ptr<IOChannelInitialize_DeviceCommand> SharedCommand(new IOChannelInitialize_DeviceCommand(Device, ChannelThread));
47   Записывает в InitializeCommand значение SharedCommand
48   Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
51 Возвращает bResult
```

<a id="sym-424215"></a>

## AJA::Private::OutputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 54 · function

```
void AJA::Private::OutputChannel::Uninitialize(TPromise<void> CompletionPromise)
```

AST · строки 54–92

```
56 Если (ChannelThread)
58   Если (Device)
61     Вызывает Device->ClearFormat()
64   Объявляет — std::shared_ptr<IOChannelInitialize_DeviceCommand> SharedCommand = InitializeCommand.lock();
65   Если (SharedCommand && Device)
67     Вызывает Device->RemoveCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
70   Вызывает ChannelThread->Uninitialize()
72   Если (Device)
74     Объявляет — std::shared_ptr<IOChannelUninitialize_DeviceCommand> UninitializeCommand;
75     Вызывает UninitializeCommand.reset(new IOChannelUninitialize_DeviceCommand(Device, ChannelThread, MoveTemp(CompletionPromise)))
76     Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(UninitializeCommand))
78   Иначе
81     Вызывает CompletionPromise.SetValue()
84 Иначе
86   Вызывает CompletionPromise.SetValue()
89 Вызывает InitializeCommand.reset()
90 Вызывает ChannelThread.reset()
91 Вызывает Device.reset()
```

<a id="sym-424216"></a>

## AJA::Private::OutputChannel::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 94 · function

```
bool AJA::Private::OutputChannel::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InAncillaryBuffer,uint32_t InAncillaryBufferSize)
```

AST · строки 94–101

```
96 Если (ChannelThread)
98   Возвращает ChannelThread->SetAncillaryFrameData(InFrameData, InAncillaryBuffer, InAncillaryBufferSize)
100 Возвращает false
```

<a id="sym-424217"></a>

## AJA::Private::OutputChannel::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 103 · function

```
bool AJA::Private::OutputChannel::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InAudioBuffer,uint32_t InAudioBufferSize)
```

AST · строки 103–110

```
105 Если (ChannelThread)
107   Возвращает ChannelThread->SetAudioFrameData(InFrameData, InAudioBuffer, InAudioBufferSize)
109 Возвращает false
```

<a id="sym-424218"></a>

## AJA::Private::OutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 112 · function

```
bool AJA::Private::OutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InVideoBuffer,uint32_t InVideoBufferSize)
```

AST · строки 112–119

```
114 Если (ChannelThread)
116   Возвращает ChannelThread->SetVideoFrameData(InFrameData, InVideoBuffer, InVideoBufferSize)
118 Возвращает false
```

<a id="sym-424219"></a>

## AJA::Private::OutputChannel::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 121 · function

```
bool AJA::Private::OutputChannel::DMAWriteAudio(const uint8_t * InAudioBufer,int32_t InAudioBufferSize)
```

AST · строки 121–128

```
123 Если (ChannelThread)
125   Возвращает ChannelThread->DMAWriteAudio(InAudioBufer, InAudioBufferSize)
127 Возвращает false
```

<a id="sym-424220"></a>

## AJA::Private::OutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 130 · function

```
bool AJA::Private::OutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

AST · строки 130–137

```
132 Если (ChannelThread)
134   Возвращает ChannelThread->SetVideoFrameData(InFrameData, RHITexture)
136 Возвращает false
```

<a id="sym-424221"></a>

## AJA::Private::OutputChannel::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 139 · function

```
bool AJA::Private::OutputChannel::ShouldCaptureThisFrame(::FTimecode Timeocode,uint32 SourceFrameNumber)
```

AST · строки 139–146

```
141 Если (ChannelThread)
143   Возвращает ChannelThread->ShouldCaptureThisFrame(Timeocode, SourceFrameNumber)
145 Возвращает false
```

<a id="sym-424222"></a>

## AJA::Private::OutputChannel::GetOutputDimension

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 148 · function

```
bool AJA::Private::OutputChannel::GetOutputDimension(uint32_t & OutWidth,uint32_t & OutHeight) const
```

AST · строки 148–158

```
150 Объявляет — NTV2FormatDescriptor FormatDescriptor = ChannelThread->FormatDescriptor;
151 Объявляет — bool bResult = FormatDescriptor.IsValid();
152 Если (bResult)
154   Записывает в OutWidth значение ChannelThread->FormatDescriptor.GetRasterWidth()
155   Записывает в OutHeight значение ChannelThread->FormatDescriptor.GetRasterHeight()
157 Возвращает bResult
```

<a id="sym-424223"></a>

## AJA::Private::OutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 160 · function

```
int32_t AJA::Private::OutputChannel::GetNumAudioSamplesPerFrame(const AJAOutputFrameBufferData & InFrameData) const
```

AST · строки 160–172

```
162 Если (ChannelThread && Device && Device->GetCard())
164   Объявляет — NTV2FrameRate FrameRate = NTV2_FRAMERATE_INVALID;
165   Вызывает AJA_CHECK(Device->GetCard()->GetFrameRate(FrameRate, ChannelThread->Channel))
168   Возвращает ::GetAudioSamplesPerFrame(FrameRate, NTV2_AUDIO_48K, InFrameData.FrameIdentifier)
171 Возвращает 0
```

<a id="sym-424224"></a>

## AJA::Private::OutputChannelThread::Frame::Frame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 176 · function

```
AJA::Private::OutputChannelThread::Frame::Frame()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 176–183

```
182 Вызывает Clear()
```

<a id="sym-424225"></a>

## AJA::Private::OutputChannelThread::Frame::~Frame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 185 · function

```
AJA::Private::OutputChannelThread::Frame::~Frame()
```

Границы Ctags · строки 185–203

```
187 Если (AncBuffer)
189   Вызывает AJAMemory::FreeAligned(AncBuffer)
191 Если (AncF2Buffer)
193   Вызывает AJAMemory::FreeAligned(AncF2Buffer)
195 Если (AudioBuffer)
197   Вызывает AJAMemory::FreeAligned(AudioBuffer)
199 Если (VideoBuffer)
201   Вызывает AJAMemory::FreeAligned(VideoBuffer)
```

<a id="sym-424226"></a>

## AJA::Private::OutputChannelThread::Frame::Clear

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 205 · function

```
void AJA::Private::OutputChannelThread::Frame::Clear()
```

Границы Ctags · строки 205–218

```
207 Записывает в CopiedAncBufferSize значение 0
208 Записывает в CopiedAncF2BufferSize значение 0
209 Записывает в CopiedAudioBufferSize значение 0
210 Записывает в CopiedVideoBufferSize значение 0
211 Записывает в FrameIdentifier значение AJAOutputFrameBufferData::InvalidFrameIdentifier
212 Записывает в FrameIdentifierF2 значение AJAOutputFrameBufferData::InvalidFrameIdentifier
213 Записывает в bAncLineFilled значение false
214 Записывает в bAncF2LineFilled значение false
215 Записывает в bAudioLineFilled значение false
216 Записывает в bVideoLineFilled значение false
217 Записывает в bVideoF2LineFilled значение false
```

<a id="sym-424227"></a>

## AJA::Private::OutputChannelThread::OutputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 222 · function

```
AJA::Private::OutputChannelThread::OutputChannelThread(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

AST · строки 222–251

```
223 Инициализирует — : Super(InDevice, InOptions) , PingPongDropCount(0) , LostFrameCounter(0) , bIsSSE2Available(IsSSE2Available()) , bIsFieldAEven(true) , bIsFirstFetch(true) , bInterlacedTest_ExpectFirstLineToBeWhite(false) , InterlacedTest_FrameCounter(0)
232 Если (FGPUTextureTransferModule::Get().IsEnabled() && FGPUTextureTransferModule::Get().IsInitialized())
234   Записывает в TextureTransfer значение FGPUTextureTransferModule::Get().GetTextureTransfer()
237 Если (InOptions.OutputNumberOfBuffers > 0)
239   Вызывает AllFrames.reserve(InOptions.OutputNumberOfBuffers)
240   Цикл — for (uint32_t Index = 0; Index < InOptions.OutputNumberOfBuffers; ++Index)
242     Объявляет — Frame* NewFrame = new Frame();
243     Вызывает AllFrames.push_back(NewFrame)
244     Вызывает FrameReadyToWrite.push_back(NewFrame)
248 Записывает в FrameAvailableEvent значение FPlatformProcess::GetSynchEventFromPool()
249 Записывает в bOutputWithReduceWaiting значение CVarAjaPingPongVersion.GetValueOnAnyThread() == 1
250 Записывает в bTraceDebugMarkers значение CVarAjaShowDebugMarkers.GetValueOnAnyThread()
```

<a id="sym-424228"></a>

## AJA::Private::OutputChannelThread::~OutputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 253 · function

```
AJA::Private::OutputChannelThread::~OutputChannelThread()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами FrameAvailableEvent. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает FPlatformProcess::ReturnSynchEventToPool(FrameAvailableEvent)
```

<a id="sym-424229"></a>

## AJA::Private::OutputChannelThread::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 258 · function

```
bool AJA::Private::OutputChannelThread::CanInitialize() const
```

AST · строки 258–261

```
260 Возвращает Super::CanInitialize() && AllFrames.size() >= 1
```

<a id="sym-424230"></a>

## AJA::Private::OutputChannelThread::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 263 · function

```
void AJA::Private::OutputChannelThread::Uninitialize()
```

AST · строки 263–291

```
265 Вызывает ChannelThreadBase::Uninitialize()
267 Если (InterruptEventHandle.IsValid())
269   Вызывает Device->ClearOnInterruptEvent(Channel, InterruptEventHandle)
272 Если (TextureTransfer && GetOptions().bUseGPUDMA)
274   Объявляет — std::vector<uint8_t*> BuffersToClear;
275   Вызывает BuffersToClear.reserve(AllFrames.size())
276   Вызывает std::transform(AllFrames.cbegin(), AllFrames.cend(), std::back_inserter(BuffersToClear), [](Frame* InFrame) { return InFrame->VideoBuffer; })
279   Вызывает ENQUEUE_RENDER_COMMAND(ClearGPUDirectBuffers)( [BuffersToClear = std::move(BuffersToClear), TextureTransferPtr = TextureTransfer](FRHICommandListImmediate& RHICmdList) { if (TextureTransferPtr) { for (uint8* BufferAddress : BuffersToClear) { TextureTransferPtr->UnregisterBuffer(BufferAddress); } } })
```

<a id="sym-424231"></a>

## AJA::Private::OutputChannelThread::Uninitialize::__anon9f70be600102

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 276 · function

```
AJA::Private::OutputChannelThread::Uninitialize::__anon9f70be600102(Frame* InFrame)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — []
276 Возвращает InFrame->VideoBuffer
```

<a id="sym-424232"></a>

## AJA::Private::OutputChannelThread::Uninitialize::__anon9f70be600202

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 281 · function

```
AJA::Private::OutputChannelThread::Uninitialize::__anon9f70be600202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 281–289

```
280 Захват лямбды — [BuffersToClear = std::move(BuffersToClear), TextureTransferPtr = TextureTransfer]
282 Если (TextureTransferPtr)
284   Перебор — for (uint8* BufferAddress : BuffersToClear)
286     Вызывает TextureTransferPtr->UnregisterBuffer(BufferAddress)
```

<a id="sym-424233"></a>

## AJA::Private::OutputChannelThread::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 293 · function

```
void AJA::Private::OutputChannelThread::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 293–301

```
295 Перебор — for (Frame* IttFrame : AllFrames)
297   Операция — delete IttFrame
299 Вызывает AllFrames.clear()
300 Вызывает Super::DeviceThread_Destroy(InCommandList)
```

<a id="sym-424234"></a>

## AJA::Private::OutputChannelThread::FetchAvailableWritingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 305 · function

```
OutputChannelThread::Frame * AJA::Private::OutputChannelThread::FetchAvailableWritingFrame(const AJAOutputFrameBufferData & InFrameData)
```

AST · строки 305–477

```
307 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
309 Объявляет — Frame* AvailableWritingFrame = nullptr;
311 Объявляет — AJAAutoLock AutoLock(&FrameLock);
313 Объявляет — bool bInitFrameIdentifier = false;
316 Цикл — for (auto Begin = FrameReadyToWrite.begin(); Begin != FrameReadyToWrite.end(); ++Begin)
318   Объявляет — Frame* FrameItt = *Begin;
319   Если (bIsProgressive && FrameItt->FrameIdentifier == InFrameData.FrameIdentifier)
321     Записывает в AvailableWritingFrame значение FrameItt
322     Выходит из ближайшего цикла или switch — break;
324   Если (!bIsProgressive && FrameItt->FrameIdentifierF2 == InFrameData.FrameIdentifier)
326     Записывает в AvailableWritingFrame значение FrameItt
327     Выходит из ближайшего цикла или switch — break;
332 Если (AvailableWritingFrame == nullptr && !bIsProgressive)
335   Цикл — for (auto Begin = FrameReadyToWrite.begin(); Begin != FrameReadyToWrite.end(); ++Begin)
337     Объявляет — Frame* FrameItt = *Begin;
338     Если (FrameItt->FrameIdentifier != AJAOutputFrameBufferData::InvalidFrameIdentifier && FrameItt->FrameIdentifierF2 == AJAOutputFrameBufferData::InvalidFrameIdentifier)
340       Если (FrameItt->FrameIdentifier + 1 == InFrameData.FrameIdentifier)
342         Если (GetOptions().bOutputInterlacedFieldsTimecodeNeedToMatch)
344           Если (FrameItt->Timecode == InFrameData.Timecode)
346             Записывает в AvailableWritingFrame значение FrameItt
347             Записывает в bInitFrameIdentifier значение true
348             Выходит из ближайшего цикла или switch — break;
351         Иначе
353           Записывает в AvailableWritingFrame значение FrameItt
354           Записывает в bInitFrameIdentifier значение true
355           Выходит из ближайшего цикла или switch — break;
364 Если (AvailableWritingFrame == nullptr && !bIsProgressive && !GetOptions().bOutputInterlacedFieldsTimecodeNeedToMatch)
366   Если (!GetOptions().bOutputInterlaceOnEvenFrames)
368     Если (!InFrameData.bEvenFrame)
372       Операция — ++LostFrameCounter
373       Возвращает nullptr
378 Если (AvailableWritingFrame == nullptr)
381   Цикл — for (auto Begin = FrameReadyToWrite.begin(); Begin != FrameReadyToWrite.end(); ++Begin)
383     Объявляет — Frame* FrameItt = *Begin;
384     Если (FrameItt->FrameIdentifier == AJAOutputFrameBufferData::InvalidFrameIdentifier)
386       Вызывает AJA_CHECK(FrameItt->FrameIdentifierF2 == AJAOutputFrameBufferData::InvalidFrameIdentifier)
387       Записывает в AvailableWritingFrame значение FrameItt
388       Записывает в bInitFrameIdentifier значение true
390       Выходит из ближайшего цикла или switch — break;
395 Если (AvailableWritingFrame == nullptr)
398   Если (FrameReadyToWrite.size() > 0)
400     Записывает в AvailableWritingFrame значение FrameReadyToWrite[0]
401     Объявляет — uint32_t OldestNumber = AvailableWritingFrame->FrameIdentifier;
403     Объявляет — auto Begin = FrameReadyToWrite.begin();
404     Операция — ++Begin
405     Цикл — for (; Begin != FrameReadyToWrite.end(); ++Begin)
407       Объявляет — Frame* FrameItt = *Begin;
408       Если (FrameItt->FrameIdentifier > OldestNumber)
410         Записывает в AvailableWritingFrame значение FrameItt
411         Записывает в OldestNumber значение FrameItt->FrameIdentifier
417     Вызывает AvailableWritingFrame->Clear()
418     Записывает в bInitFrameIdentifier значение true
420     Операция — ++LostFrameCounter
457 Если (AvailableWritingFrame && bInitFrameIdentifier)
459   Если (AvailableWritingFrame->FrameIdentifier == AJAOutputFrameBufferData::InvalidFrameIdentifier)
461     Записывает в AvailableWritingFrame->FrameIdentifier значение InFrameData.FrameIdentifier
462     Записывает в AvailableWritingFrame->Timecode значение InFrameData.Timecode
463     Если (bIsProgressive)
465       Записывает в AvailableWritingFrame->FrameIdentifierF2 значение InFrameData.FrameIdentifier
468   Иначе
470     Записывает в AvailableWritingFrame->FrameIdentifierF2 значение InFrameData.FrameIdentifier
471     Записывает в AvailableWritingFrame->Timecode2 значение InFrameData.Timecode
476 Возвращает AvailableWritingFrame
```

<a id="sym-424235"></a>

## AJA::Private::OutputChannelThread::Thread_FetchAvailableReadingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 479 · function

```
OutputChannelThread::Frame * AJA::Private::OutputChannelThread::Thread_FetchAvailableReadingFrame()
```

AST · строки 479–509

```
481 Объявляет — Frame* AvailableReadingFrame = nullptr;
483 Объявляет — AJAAutoLock AutoLock(&FrameLock);
484 Если (!FrameReadyToRead.empty())
487   Записывает в AvailableReadingFrame значение FrameReadyToRead[0]
488   Объявляет — uint32_t OldestNumber = AvailableReadingFrame->FrameIdentifier;
489   Объявляет — auto OldestItt = std::begin(FrameReadyToRead);
491   Объявляет — auto Begin = OldestItt;
492   Операция — ++Begin
493   Объявляет — auto End = std::end(FrameReadyToRead);
494   Цикл — for (; Begin != End; ++Begin)
496     Объявляет — Frame* FrameItt = *Begin;
497     Если (FrameItt->FrameIdentifier < OldestNumber)
499       Записывает в AvailableReadingFrame значение FrameItt
500       Записывает в OldestNumber значение FrameItt->FrameIdentifier
501       Записывает в OldestItt значение Begin
505   Вызывает FrameReadyToRead.erase(OldestItt)
508 Возвращает AvailableReadingFrame
```

<a id="sym-424236"></a>

## AJA::Private::OutputChannelThread::IsFrameReadyToBeRead

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 511 · function

```
bool AJA::Private::OutputChannelThread::IsFrameReadyToBeRead(Frame * InFrame)
```

AST · строки 511–536

```
513 Если (InFrame->FrameIdentifier == AJAOutputFrameBufferData::InvalidFrameIdentifier)
515   Вызывает InFrame->Clear()
516   Возвращает false
518 Если (UseAncillary() && (!InFrame->bAncLineFilled || InFrame->CopiedAncBufferSize == 0))
520   Возвращает false
522 Если (UseAncillaryField2() && (!InFrame->bAncF2LineFilled || InFrame->CopiedAncF2BufferSize == 0))
524   Возвращает false
527 Если (UseAudio() && !InFrame->bAudioLineFilled && !GetOptions().bDirectlyWriteAudio)
529   Возвращает false
531 Если (UseVideo() && (!InFrame->bVideoF2LineFilled || !InFrame->bVideoLineFilled || InFrame->CopiedVideoBufferSize == 0))
533   Возвращает false
535 Возвращает true
```

<a id="sym-424237"></a>

## AJA::Private::OutputChannelThread::PushWhenFrameReady

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 538 · function

```
void AJA::Private::OutputChannelThread::PushWhenFrameReady(Frame * InFrame)
```

AST · строки 538–551

```
540 Объявляет — AJAAutoLock AutoLock(&FrameLock);
541 Если (IsFrameReadyToBeRead(InFrame))
543   Объявляет — auto FoundItt = std::find(std::begin(FrameReadyToWrite), std::end(FrameReadyToWrite), InFrame);
544   Если (FoundItt != std::end(FrameReadyToWrite))
546     Вызывает FrameReadyToWrite.erase(FoundItt)
547     Вызывает FrameReadyToRead.push_back(InFrame)
548     Вызывает FrameAvailableEvent->Trigger()
```

<a id="sym-424238"></a>

## AJA::Private::OutputChannelThread::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 553 · function

```
bool AJA::Private::OutputChannelThread::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InAncillaryBuffer,uint32_t InAncillaryBufferSize)
```

AST · строки 553–611

```
555 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
557 Если (!UseAncillary())
559   Возвращает false
562 Если (InAncillaryBuffer == nullptr || InAncillaryBufferSize > AncBufferSize || (!bIsProgressive && InAncillaryBufferSize > AncF2BufferSize))
564   Вызывает UE_LOGF(LogAjaCore, Error, "SetFrameData: Can't set the ancillary. The buffer is invalid or the buffer size is not the same as the AJA for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
565   Возвращает false
568 Объявляет — Frame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrameData);
569 Если (!AvailableWritingFrame)
571   Возвращает false
574 Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
575   Вызывает AJA_CHECK(AvailableWritingFrame->AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
576   Вызывает AJA_CHECK(AncF2BufferSize == 0 || AvailableWritingFrame->AncF2Buffer[AncF2BufferSize] == AJA_TEST_MEMORY_END_TAG)
579 Если (bIsProgressive)
581   Вызывает memcpy(AvailableWritingFrame->AncBuffer, InAncillaryBuffer, InAncillaryBufferSize)
582   Записывает в AvailableWritingFrame->bAncLineFilled значение true
583   Записывает в AvailableWritingFrame->bAncF2LineFilled значение true
584   Записывает в AvailableWritingFrame->CopiedAncBufferSize значение InAncillaryBufferSize
586 Иначе
588   Объявляет — bool bField1 = AvailableWritingFrame->FrameIdentifier == InFrameData.FrameIdentifier;
589   Если (bField1)
591     Вызывает memcpy(AvailableWritingFrame->AncBuffer, InAncillaryBuffer, InAncillaryBufferSize)
592     Записывает в AvailableWritingFrame->bAncLineFilled значение true
593     Записывает в AvailableWritingFrame->CopiedAncBufferSize значение InAncillaryBufferSize
595   Иначе
597     Вызывает memcpy(AvailableWritingFrame->AncF2Buffer, InAncillaryBuffer, InAncillaryBufferSize)
598     Записывает в AvailableWritingFrame->bAncF2LineFilled значение true
599     Записывает в AvailableWritingFrame->CopiedAncF2BufferSize значение InAncillaryBufferSize
603 Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
604   Вызывает AJA_CHECK(AvailableWritingFrame->AncBuffer[AncBufferSize] == AJA_TEST_MEMORY_END_TAG)
605   Вызывает AJA_CHECK(AncF2BufferSize == 0 || AvailableWritingFrame->AncF2Buffer[AncF2BufferSize] == AJA_TEST_MEMORY_END_TAG)
608 Вызывает PushWhenFrameReady(AvailableWritingFrame)
610 Возвращает true
```

<a id="sym-424239"></a>

## AJA::Private::OutputChannelThread::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 613 · function

```
bool AJA::Private::OutputChannelThread::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InAudioBuffer,uint32_t InAudioBufferSize)
```

AST · строки 613–646

```
615 Если (!UseAudio())
617   Возвращает false
620 Если (InAudioBufferSize > AudioBufferSize)
622   Вызывает UE_LOGF(LogAjaCore, Error, "SetAudioFrameData: Can't set the audio. The buffer size is not the same as the AJA Audio Format for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
623   Возвращает false
626 Объявляет — Frame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrameData);
627 Если (!AvailableWritingFrame)
629   Возвращает false
632 Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
633   Вызывает AJA_CHECK(AvailableWritingFrame->Audio[AudioBufferSize] == AJA_TEST_MEMORY_END_TAG)
636 Если (InAudioBuffer && InAudioBufferSize != 0 && ensure(AvailableWritingFrame->AudioBuffer))
638   Вызывает memcpy(AvailableWritingFrame->AudioBuffer, InAudioBuffer, InAudioBufferSize)
641 Записывает в AvailableWritingFrame->bAudioLineFilled значение true
642 Записывает в AvailableWritingFrame->CopiedAudioBufferSize значение InAudioBufferSize
643 Вызывает PushWhenFrameReady(AvailableWritingFrame)
645 Возвращает true
```

<a id="sym-424240"></a>

## AJA::Private::OutputChannelThread::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 648 · function

```
bool AJA::Private::OutputChannelThread::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InVideoBuffer,uint32_t InVideoBufferSize)
```

AST · строки 648–727

```
650 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
652 Если (!UseVideo())
654   Возвращает false
657 Если (InVideoBuffer == nullptr || InVideoBufferSize > VideoBufferSize)
659   Вызывает UE_LOGF(LogAjaCore, Error, "SetVideoFrameData: Can't set the video. The buffer is invalid or the buffer size is not the same as the AJA Video Format for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
660   Возвращает false
663 Объявляет — Frame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrameData);
664 Если (!AvailableWritingFrame)
666   Если (bTraceDebugMarkers)
668     Вызывает TRACE_BOOKMARK(TEXT("Aja: Dropped frame %d"), InFrameData.FrameIdentifier)
670   Возвращает false
673 Объявляет — ULWord Height = FormatDescriptor.GetRasterHeight();
674 Объявляет — ULWord Stride = FormatDescriptor.GetBytesPerRow();
675 Вызывает AJA_CHECK(InVideoBufferSize <= Stride*Height)
677 Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
678   Вызывает AJA_CHECK(AvailableWritingFrame->VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
681 Если (bIsProgressive)
684   Если (bIsSSE2Available && IsCorrectlyAlignedForSSE2MemCpy(AvailableWritingFrame->VideoBuffer, InVideoBuffer, InVideoBufferSize))
686     Вызывает SSE2MemCpy(AvailableWritingFrame->VideoBuffer, InVideoBuffer, InVideoBufferSize)
688   Иначе
690     Вызывает memcpy(AvailableWritingFrame->VideoBuffer, InVideoBuffer, InVideoBufferSize)
692   Записывает в AvailableWritingFrame->bVideoLineFilled значение true
693   Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
695 Иначе
698   Объявляет — bool bField1 = AvailableWritingFrame->FrameIdentifier == InFrameData.FrameIdentifier;
699   Цикл — for (ULWord IndexY = bField1 ? 0 : 1; IndexY < Height; IndexY += 2)
701     Вызывает memcpy(AvailableWritingFrame->VideoBuffer + (Stride*IndexY), InVideoBuffer + (Stride*IndexY), Stride)
703   Если (bField1)
705     Записывает в AvailableWritingFrame->bVideoLineFilled значение true
707   Иначе
709     Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
713 Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
714   Вызывает AJA_CHECK(AvailableWritingFrame->VideoBuffer[VideoBufferSize] == AJA_TEST_MEMORY_END_TAG)
717 Записывает в AvailableWritingFrame->CopiedVideoBufferSize значение InVideoBufferSize
719 Вызывает PushWhenFrameReady(AvailableWritingFrame)
721 Если (bTraceDebugMarkers)
723   Вызывает TRACE_BOOKMARK(TEXT("Aja: Pushed [%d] (Frame %d)"), InFrameData.FrameIdentifier, InFrameData.Timecode.Frames)
726 Возвращает true
```

<a id="sym-424241"></a>

## AJA::Private::OutputChannelThread::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 729 · function

```
bool AJA::Private::OutputChannelThread::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

AST · строки 729–812

```
731 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
733 Если (!bIsProgressive)
735   Вызывает UE_LOGF(LogAjaCore, Error, "SetVideoFrameData: Can't set the video, GPUTextureTransfer is not supported with interlaced video for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
736   Возвращает false
739 Если (!UseVideo())
741   Возвращает false
744 Если (!RHITexture)
746   Вызывает UE_LOGF(LogAjaCore, Error, "SetVideoFrameData: Can't set the video. The RHI texture is invalid for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
747   Возвращает false
750 Если (!TextureTransfer || !GetOptions().bUseGPUDMA)
752   Вызывает UE_LOGF(LogAjaCore, Error, "SetVideoFrameData: Can't set the video. GPU DMA was not setup correctly for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
753   Возвращает false
757 Объявляет — Frame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrameData);
758 Если (!AvailableWritingFrame)
760   Возвращает false
764 Объявляет — const ULWord Stride = FormatDescriptor.GetBytesPerRow();
765 Объявляет — ULWord Width = Stride / 4;
767 Если (GetOptions().PixelFormat == EPixelFormat::PF_10BIT_YCBCR)
770   Обновляет Width операцией /= с 4
773 Объявляет — const ULWord Height = FormatDescriptor.GetRasterHeight();
775 Если (!bDMABuffersRegistered)
777   Перебор — for (Frame* IttFrame : AllFrames)
779     Объявляет — UE::GPUTextureTransfer::FRegisterDMABufferArgs Args;
780     Записывает в Args.Height значение Height
781     Записывает в Args.Width значение Width
782     Записывает в Args.Stride значение Stride
783     Записывает в Args.Buffer значение IttFrame->VideoBuffer
785     Если (GetOptions().PixelFormat == EPixelFormat::PF_8BIT_YCBCR || GetOptions().PixelFormat == EPixelFormat::PF_8BIT_ARGB || GetOptions().PixelFormat == EPixelFormat::PF_10BIT_RGB)
789       Записывает в Args.PixelFormat значение UE::GPUTextureTransfer::EPixelFormat::PF_8Bit
791     Иначе
793       Записывает в Args.PixelFormat значение UE::GPUTextureTransfer::EPixelFormat::PF_10Bit
796     Вызывает TextureTransfer->RegisterBuffer(Args)
799   Записывает в bDMABuffersRegistered значение true
802 Записывает в AvailableWritingFrame->bVideoLineFilled значение true
803 Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
805 Объявляет — const UE::GPUTextureTransfer::ETransferDirection Direction = UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU;
806 Вызывает TextureTransfer->TransferTexture(AvailableWritingFrame->VideoBuffer, (FRHITexture*)RHITexture, Direction)
808 Записывает в AvailableWritingFrame->CopiedVideoBufferSize значение VideoBufferSize
809 Вызывает PushWhenFrameReady(AvailableWritingFrame)
811 Возвращает true
```

<a id="sym-424242"></a>

## AJA::Private::OutputChannelThread::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 814 · function

```
bool AJA::Private::OutputChannelThread::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 SourceFrameNumber)
```

AST · строки 814–850

```
816 Объявляет — const bool bInterlace = !::IsProgressivePicture(VideoFormat) && !Options.bOutputInterlaceAsProgressive;
818 Если (bInterlace && Timecode.Frames % 2 != 0 && GetOptions().bOutputInterlaceOnEvenFrames)
822   Перебор — for (Frame* Frame : FrameReadyToWrite)
824     Если (Frame->FrameIdentifier != AJAOutputFrameBufferData::InvalidFrameIdentifier && Frame->FrameIdentifierF2 == AJAOutputFrameBufferData::InvalidFrameIdentifier)
826       Если (Frame->FrameIdentifier + 1 == SourceFrameNumber)
828         Возвращает true
833   Если (!FrameReadyToWrite.size())
835     Вызывает UE_LOGF(LogAjaCore, Verbose, "Skipping output because no writable frame is available.")
837   Иначе
839     Перебор — for (Frame* Frame : FrameReadyToWrite)
841       Вызывает UE_LOGF(LogAjaCore, VeryVerbose, "\t F1: %d, F2: %d", Frame->FrameIdentifier, Frame->FrameIdentifierF2)
846   Возвращает false
849 Возвращает true
```

<a id="sym-424243"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 852 · function

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

AST · строки 852–888

```
854 Объявляет — bool bResult = Super::DeviceThread_ConfigureAnc(InCommandList);
856 Если (AncBufferSize > 0 || AncF2BufferSize > 0)
858   Объявляет — AJAAutoLock AutoLock(&FrameLock);
859   Перебор — for (Frame* IttFrame : AllFrames)
861     Вызывает AJA_CHECK(IttFrame->AncBuffer == nullptr)
862     Вызывает AJA_CHECK(IttFrame->AncF2Buffer == nullptr)
864     Если (AncBufferSize > 0)
866       Вызывает AJA_CHECK(UseAncillary())
867       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
868         Записывает в IttFrame->AncBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AncBufferSize + 1, AJA_PAGE_SIZE)
869         Записывает в IttFrame->AncBuffer[AncBufferSize] значение AJA_TEST_MEMORY_END_TAG
870         Ветка препроцессора — #else
871           Записывает в IttFrame->AncBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AncBufferSize, AJA_PAGE_SIZE)
875     Если (AncF2BufferSize > 0)
877       Вызывает AJA_CHECK(UseAncillaryField2())
878       Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
879         Записывает в IttFrame->AncF2Buffer значение (uint8_t*)AJAMemory::AllocateAligned(AncF2BufferSize + 1, AJA_PAGE_SIZE)
880         Записывает в IttFrame->AncF2Buffer[AncF2BufferSize] значение AJA_TEST_MEMORY_END_TAG
881         Ветка препроцессора — #else
882           Записывает в IttFrame->AncF2Buffer значение (uint8_t*)AJAMemory::AllocateAligned(AncF2BufferSize, AJA_PAGE_SIZE)
887 Возвращает bResult
```

<a id="sym-424244"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 890 · function

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

AST · строки 890–929

```
892 Объявляет — bool bResult = Super::DeviceThread_ConfigureAudio(InCommandList);
893 Если (bResult && UseAudio())
895   Объявляет — NTV2FrameRate CardFrameRate = NTV2_FRAMERATE_INVALID;
896   Вызывает AJA_CHECK(Device->GetCard()->GetFrameRate(CardFrameRate, Channel))
897   Записывает в NumSamplesPerFrame значение ::GetAudioSamplesPerFrame(CardFrameRate, NTV2_AUDIO_48K)
899   Если (ensureMsgf(AudioBufferSize > 0, TEXT("Audio could not be initialized.")))
901     Если (!GetOptions().bDirectlyWriteAudio)
903       Объявляет — AJAAutoLock AutoLock(&FrameLock);
904       Перебор — for (Frame* IttFrame : AllFrames)
906         Вызывает AJA_CHECK(IttFrame->AudioBuffer == nullptr)
907         Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
908           Записывает в IttFrame->AudioBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AudioBufferSize + 1, AJA_PAGE_SIZE)
909           Записывает в IttFrame->AudioBuffer[AudioBufferSize] значение AJA_TEST_MEMORY_END_TAG
910           Ветка препроцессора — #else
911             Записывает в IttFrame->AudioBuffer значение (uint8_t*)AJAMemory::AllocateAligned(AudioBufferSize, AJA_PAGE_SIZE)
913         Вызывает memset(IttFrame->AudioBuffer, 0, AudioBufferSize)
917     Если (GetOptions().bUseAutoCirculating)
919       Обновляет bResult операцией &= с GetDevice().StartAudioOutput(AudioSystem)
920       Если (bResult == false)
922         Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureAudio: Could not start audio output for audio system %d for channel %d on device %s.", uint32_t(AudioSystem), uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
928 Возвращает bResult
```

<a id="sym-424245"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 931 · function

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

AST · строки 931–953

```
933 Объявляет — bool bResult = Super::DeviceThread_ConfigureVideo(InCommandList);
935 Записывает в FrameRate значение Helpers::ConvertToUnrealFramerate(DesiredVideoFormat)
937 Если (VideoBufferSize > 0)
939   Объявляет — AJAAutoLock AutoLock(&FrameLock);
940   Перебор — for (Frame* IttFrame : AllFrames)
942     Вызывает AJA_CHECK(IttFrame->VideoBuffer == nullptr)
943     Ветка препроцессора — #if AJA_TEST_MEMORY_BUFFER
944       Записывает в IttFrame->VideoBuffer значение (uint8_t*)AJAMemory::AllocateAligned(VideoBufferSize + 1, AJA_PAGE_SIZE)
945       Записывает в IttFrame->VideoBuffer[VideoBufferSize] значение AJA_TEST_MEMORY_END_TAG
946       Ветка препроцессора — #else
947         Записывает в IttFrame->VideoBuffer значение (uint8_t*)AJAMemory::AllocateAligned(VideoBufferSize, AJA_PAGE_SIZE)
952 Возвращает bResult
```

<a id="sym-424246"></a>

## AJA::Private::OutputChannelThread::Thread_PushAvailableReadingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 955 · function

```
void AJA::Private::OutputChannelThread::Thread_PushAvailableReadingFrame(Frame * InCurrentReadingFrame)
```

AST · строки 955–961

```
958 Объявляет — AJAAutoLock AutoLock(&FrameLock);
959 Вызывает InCurrentReadingFrame->Clear()
960 Вызывает FrameReadyToWrite.push_back(InCurrentReadingFrame)
```

<a id="sym-424247"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAutoCirculate

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 963 · function

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAutoCirculate(DeviceConnection::CommandList & InCommandList)
```

AST · строки 963–987

```
965 Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(GetOptions().TransportType);
966 Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
968   Объявляет — const NTV2Channel ChannelItt = NTV2Channel(int32_t(Channel) + ChannelIndex);
969   Вызывает AJA_CHECK(GetDevice().AutoCirculateStop(ChannelItt))
974 Объявляет — ULWord OptionFlags = (UseTimecode() ? AUTOCIRCULATE_WITH_RP188 : 0);
975 Обновляет OptionFlags операцией |= с (UseAncillary() || UseAncillaryField2() ? AUTOCIRCULATE_WITH_ANC : 0)
976 Объявляет — UByte FrameCount = 0;
977 Объявляет — UByte FirstFrame = BaseFrameIndex;
978 Объявляет — UByte EndFrame = FirstFrame + DeviceConnection::NumberOfFrameForAutoCirculate - 1;
980 Вызывает AJA_CHECK(GetDevice().AutoCirculateInitForOutput(Channel, FrameCount, AudioSystem, OptionFlags, 1, FirstFrame, EndFrame))
982 Вызывает AJA_CHECK(GetDevice().AutoCirculateStart(Channel))
984 Вызывает AJA_CHECK(Device->WaitForInputOrOutputInterrupt(Channel))
986 Возвращает true
```

<a id="sym-424248"></a>

## AJA::Private::OutputChannelThread::Thread_AutoCirculateLoop

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 989 · function

```
void AJA::Private::OutputChannelThread::Thread_AutoCirculateLoop()
```

AST · строки 989–1172

```
991 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
992 Объявляет — bool bRunning = true;
993 Объявляет — bool bSleep = true;
995 Объявляет — AUTOCIRCULATE_TRANSFER Transfer;
996 Цикл с условием — while (bRunning && !bStopRequested)
998   Объявляет — bool bIsValidWaitForOutput = true;
999   Если (bSleep)
1003     Вызывает ::Sleep(0)
1005   Иначе
1007     Если (bIsProgressive)
1009       Записывает в bRunning значение Device->WaitForInputOrOutputInterrupt(Channel)
1011     Иначе
1014       Объявляет — NTV2FieldID FieldId = NTV2_FIELD_INVALID;
1015       Записывает в bRunning значение Device->WaitForInputOrOutputInputField(Channel, 1, FieldId)
1016       Записывает в bIsValidWaitForOutput значение (bRunning && FieldId == NTV2_FIELD0)
1020   Если (!bRunning)
1022     Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't wait for the output field for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1023     Если (GetOptions().bStopOnTimeout)
1025       Выходит из ближайшего цикла или switch — break;
1027     Иначе
1029       Записывает в bRunning значение true
1033   Объявляет — AUTOCIRCULATE_STATUS ChannelStatus;
1034   Записывает в bRunning значение GetDevice().AutoCirculateGetStatus(Channel, ChannelStatus)
1035   Если (!bRunning)
1037     Вызывает UE_LOGF(LogAjaCore, Error, "AutoCirculate: Can't get the status for output channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1038     Выходит из ближайшего цикла или switch — break;
1041   Если (bStopRequested)
1044     Записывает в bRunning значение false
1045     Выходит из ближайшего цикла или switch — break;
1048   Если (!bIsValidWaitForOutput)
1050     Объявляет — AJAAutoLock AutoLock(&Lock);
1051     Если (GetOptions().CallbackInterface)
1053       Вызывает GetOptions().CallbackInterface->OnOutputFrameStarted()
1055     Переходит к следующей итерации — continue;
1058   Записывает в bSleep значение true
1059   Если (ChannelStatus.CanAcceptMoreOutputFrames())
1061     Записывает в bSleep значение false
1063     Объявляет — AJAAutoLock AutoLock(&Lock);
1064     Если (GetOptions().CallbackInterface)
1066       Вызывает GetOptions().CallbackInterface->OnOutputFrameStarted()
1070     Объявляет — Frame* AvailableReadingFrame = Thread_FetchAvailableReadingFrame();
1071     Если (AvailableReadingFrame)
1073       Вызывает Thread_TestInterlacedOutput(AvailableReadingFrame)
1076       Объявляет — AJAOutputFrameData FrameData;
1077       Записывает в FrameData.FramesDropped значение ChannelStatus.acFramesDropped
1078       Записывает в FrameData.FramesLost значение LostFrameCounter
1080       Записывает в bSleep значение false
1082       Если ((UseAncillary() && AvailableReadingFrame->CopiedAncBufferSize) || (UseAncillaryField2() && AvailableReadingFrame->CopiedAncF2BufferSize))
1084         Объявляет — ULWord* Ancillary = UseAncillary() ? reinterpret_cast<ULWord*>(AvailableReadingFrame->AncBuffer) : nullptr;
1085         Объявляет — ULWord AncillarySize = UseAncillary() ? AvailableReadingFrame->CopiedAncBufferSize : 0;
1086         Объявляет — ULWord* AncillaryF2 = UseAncillaryField2() ? reinterpret_cast<ULWord*>(AvailableReadingFrame->AncF2Buffer) : nullptr;
1087         Объявляет — ULWord AncillaryF2Size = UseAncillaryField2() ? AvailableReadingFrame->CopiedAncF2BufferSize : 0;
1088         Вызывает Transfer.SetAncBuffers(Ancillary, AncBufferSize, AncillaryF2, AncF2BufferSize)
1091       Если (UseAudio() && AvailableReadingFrame->CopiedAudioBufferSize)
1093         Вызывает Transfer.SetAudioBuffer(reinterpret_cast<ULWord*>(AvailableReadingFrame->AudioBuffer), AvailableReadingFrame->CopiedAudioBufferSize)
1096       Если (UseVideo() && AvailableReadingFrame->CopiedVideoBufferSize && TextureTransfer && GetOptions().bUseGPUDMA)
1098         Объявляет — const UE::GPUTextureTransfer::ETransferDirection Direction = UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU;
1099         Вызывает TextureTransfer->BeginSync(AvailableReadingFrame->VideoBuffer, Direction)
1102       Если (UseVideo() && AvailableReadingFrame->CopiedVideoBufferSize)
1104         Если (bIsProgressive)
1106           Вызывает BurnTimecode(AvailableReadingFrame->Timecode, AvailableReadingFrame->VideoBuffer)
1108         Иначе
1110           Вызывает BurnTimecode(AvailableReadingFrame->Timecode, AvailableReadingFrame->Timecode2, AvailableReadingFrame->VideoBuffer)
1112         Вызывает Transfer.SetVideoBuffer(reinterpret_cast<ULWord*>(AvailableReadingFrame->VideoBuffer), AvailableReadingFrame->CopiedVideoBufferSize)
1115       Если (UseTimecode())
1117         Записывает в FrameData.Timecode значение AvailableReadingFrame->Timecode
1118         Объявляет — const FTimecode ConvertedTimecode = Helpers::AdjustTimecodeFromUE(VideoFormat, AvailableReadingFrame->Timecode);
1119         Объявляет — NTV2_RP188 Timecode = Helpers::ConvertTimecodeToRP188(ConvertedTimecode);
1120         Вызывает Transfer.SetOutputTimeCode(Timecode, NTV2ChannelToTimecodeIndex(Channel))
1123       Вызывает AJA_CHECK(GetDevice().AutoCirculateTransfer(Channel, Transfer))
1124       Если (UseVideo() && AvailableReadingFrame->CopiedVideoBufferSize && TextureTransfer && GetOptions().bUseGPUDMA)
1126         Вызывает TextureTransfer->EndSync(AvailableReadingFrame->VideoBuffer)
1129       Вызывает Thread_PushAvailableReadingFrame(AvailableReadingFrame)
1132       Объявляет — AJAAutoLock AutoLock(&Lock);
1133       Если (GetOptions().CallbackInterface)
1135         Записывает в bRunning значение GetOptions().CallbackInterface->OnOutputFrameCopied(FrameData)
1139       Если (!bRunning)
1141         Выходит из ближайшего цикла или switch — break;
1147 Вызывает AJA_CHECK(GetDevice().AutoCirculateStop(Channel))
1151 Объявляет — NTV2TestPatternGen testPatternGen;
1152 Объявляет — NTV2Buffer testPatternBuffer;
1154 Вызывает testPatternGen.DrawTestPattern(NTV2TestPatternSelect::NTV2_TestPatt_ColorBars100, FormatDescriptor, testPatternBuffer)
1158 Цикл — for (UByte FrameIndex = BaseFrameIndex; FrameIndex < BaseFrameIndex + DeviceConnection::NumberOfFrameForAutoCirculate; ++FrameIndex)
1160   Вызывает GetDevice().DMAWriteFrame(FrameIndex, reinterpret_cast <uint32_t *> (testPatternBuffer.GetHostPointer()), uint32_t(testPatternBuffer.GetByteCount()))
1164 Если (!bStopRequested)
1166   Объявляет — AJAAutoLock AutoLock(&Lock);
1167   Если (GetOptions().CallbackInterface)
1169     Вызывает GetOptions().CallbackInterface->OnCompletion(bRunning)
```

<a id="sym-424249"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigurePingPong

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1174 · function

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigurePingPong(DeviceConnection::CommandList & InCommandList)
```

AST · строки 1174–1246

```
1176 Объявляет — Frame* CurrentFrame = nullptr;
1178 Объявляет — AJAAutoLock AutoLock(&FrameLock);
1179 Если (AllFrames.size() == 0)
1181   Возвращает false
1183 Записывает в CurrentFrame значение AllFrames.front()
1186 Вызывает ThreadLock_PingPongOutputLoop_Memset0(CurrentFrame)
1188 Вызывает Device->WaitForInputOrOutputInterrupt(Channel)
1190 Если (bTraceDebugMarkers)
1192   Записывает в InterruptEventHandle значение Device->SetOnInterruptEvent(Channel, DeviceConnection::FOnVerticalInterrupt::FDelegate::CreateRaw(this, &OutputChannelThread::OnVerticalInterrupt))
1195 Если (CVarAjaPreRollMethod.GetValueOnAnyThread() == 0)
1198   Объявляет — const int32_t NumOutputFrameIndex = 2;
1199   Цикл — for (int32_t Index = 0; Index < NumOutputFrameIndex; ++Index)
1201     Вызывает AJA_CHECK(GetDevice().SetOutputFrame(Channel, BaseFrameIndex + Index))
1204     Если (UseAncillary())
1206       Объявляет — NTV2_POINTER AncBufferPointer(CurrentFrame->AncBuffer, CurrentFrame->CopiedAncBufferSize);
1207       Вызывает GetDevice().DMAWriteAnc(Index, AncBufferPointer)
1209     Если (UseAncillaryField2())
1211       Объявляет — NTV2_POINTER AncF2BufferPointer(CurrentFrame->AncF2Buffer, CurrentFrame->CopiedAncF2BufferSize);
1212       Вызывает GetDevice().DMAWriteAnc(Index, AncF2BufferPointer)
1214     Если (UseAudio())
1216       Вызывает GetDevice().DMAWriteAudio(AudioSystem, reinterpret_cast<ULWord*>(CurrentFrame->AudioBuffer), 0, CurrentFrame->CopiedAudioBufferSize)
1217       Обновляет CurrentAudioWriteOffset операцией += с CurrentFrame->CopiedAudioBufferSize
1219     Если (UseVideo())
1221       Вызывает AJA_CHECK(GetDevice().DMAWriteFrame(BaseFrameIndex + Index, reinterpret_cast<ULWord*>(CurrentFrame->VideoBuffer), CurrentFrame->CopiedVideoBufferSize, Channel))
1223       Если (TextureTransfer && GetOptions().bUseGPUDMA)
1225         Вызывает TextureTransfer->EndSync(CurrentFrame->VideoBuffer)
1228     Вызывает Device->WaitForInputOrOutputInterrupt(Channel)
1231   Объявляет — ULWord VBICount = 0;
1232   Вызывает AJA_CHECK(GetDevice().GetOutputVerticalInterruptCount(VBICount, Channel))
1235   Записывает в BufferFreeIndex[0] значение VBICount + 2
1236   Записывает в BufferFreeIndex[1] значение BufferFreeIndex[0] + 1
1240   Объявляет — uint32_t CurrentOutFrame = 0;
1241   Обновляет CurrentOutFrame операцией ^= с 1
1242   Вызывает AJA_CHECK(GetDevice().SetOutputFrame(Channel, BaseFrameIndex + CurrentOutFrame))
1245 Возвращает true
```

<a id="sym-424250"></a>

## AJA::Private::OutputChannelThread::ThreadLock_PingPongOutputLoop_Memset0

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1248 · function

```
void AJA::Private::OutputChannelThread::ThreadLock_PingPongOutputLoop_Memset0(Frame * InCurrentReadingFrame)
```

AST · строки 1248–1270

```
1250 Если (InCurrentReadingFrame->AncBuffer)
1252   Вызывает AJA_CHECK(UseAncillary())
1253   Вызывает memset(InCurrentReadingFrame->AncBuffer, 0, AncBufferSize)
1255 Если (InCurrentReadingFrame->AncF2Buffer)
1257   Вызывает AJA_CHECK(UseAncillaryField2())
1258   Вызывает memset(InCurrentReadingFrame->AncF2Buffer, 0, AncF2BufferSize)
1260 Если (InCurrentReadingFrame->AudioBuffer)
1262   Вызывает AJA_CHECK(UseAudio())
1263   Вызывает memset(InCurrentReadingFrame->AudioBuffer, 0, AudioBufferSize)
1265 Если (InCurrentReadingFrame->VideoBuffer)
1267   Вызывает AJA_CHECK(UseVideo())
1268   Вызывает memset(InCurrentReadingFrame->VideoBuffer, 0, VideoBufferSize)
```

<a id="sym-424251"></a>

## AJA::Private::OutputChannelThread::Thread_PingPongLoop

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1273 · function

```
void AJA::Private::OutputChannelThread::Thread_PingPongLoop()
```

AST · строки 1273–1568

```
1275 Объявляет — bool bHaveOutputOnce = false;
1276 Объявляет — const bool bIsProgressive = ::IsProgressivePicture(VideoFormat) || Options.bOutputInterlaceAsProgressive;
1278 Объявляет — uint32_t CurrentOutFrame = 0;
1280 Обновляет CurrentOutFrame операцией ^= с 1
1282 Если (TextureTransfer)
1284   Вызывает TextureTransfer->ThreadPrep()
1287 Объявляет — uint32_t LastFrameDropCount = 0;
1288 Объявляет — auto LogDropFrames = [&LastFrameDropCount, this]() { UE_LOGF(LogAjaCore, Warning, "PingPong: Dropped %d frames while outputting on channel %d on device %s.\n", LastFrameDropCount, uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str()); };
1293 Объявляет — bool bRunning = true;
1294 Цикл с условием — while (bRunning && !bStopRequested)
1296   Если (bOutputWithReduceWaiting)
1298     Объявляет — const double MaxWaitTime = FrameRate.AsInterval();
1300     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AjaOutputChannelThread::WaitingForAvailableFrame)
1301     Если (!FrameAvailableEvent->Wait(MaxWaitTime * 1000))
1303       Операция — LastFrameDropCount++
1304       Переходит к следующей итерации — continue;
1310   Объявляет — bool bIsValidWaitForOutput = true;
1311   Если (bIsProgressive)
1313     Если (bOutputWithReduceWaiting)
1315       Объявляет — ULWord VBICount = 0;
1316       Вызывает AJA_CHECK(GetDevice().GetOutputVerticalInterruptCount(VBICount, Channel))
1319       Объявляет — const uint32 OffScreenBuffer = CurrentOutFrame ^ 1;
1321       Если (VBICount + 2 == BufferFreeIndex[CurrentOutFrame])
1323         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AjaOutputChannelThread::DroppedFrame)
1325         Если (Frame* AvailableReadingFrame = Thread_FetchAvailableReadingFrame())
1327           Вызывает Thread_PushAvailableReadingFrame(AvailableReadingFrame)
1330         Переходит к следующей итерации — continue;
1332       Иначе
1332         Если (VBICount < BufferFreeIndex[OffScreenBuffer])
1335           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AjaOutputChannelThread::WaitForInputOrOutputInterrupt)
1336           Записывает в bRunning значение Device->WaitForInputOrOutputInterrupt(Channel)
1339     Иначе
1341       Записывает в bRunning значение Device->WaitForInputOrOutputInterrupt(Channel)
1344   Иначе
1347     Объявляет — NTV2FieldID FieldId = NTV2_FIELD_INVALID;
1348     Записывает в bRunning значение Device->WaitForInputOrOutputInputField(Channel, 1, FieldId)
1349     Записывает в bIsValidWaitForOutput значение (bRunning && FieldId == NTV2_FIELD0)
1352   Объявляет — FScopeLock DeviceLock(&DeviceCriticalSection);
1354   Если (!bRunning)
1356     Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: Can't wait for the output field for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1357     Если (GetOptions().bStopOnTimeout)
1359       Выходит из ближайшего цикла или switch — break;
1361     Иначе
1363       Записывает в bRunning значение true
1367   Если (bStopRequested)
1370     Записывает в bRunning значение false
1371     Выходит из ближайшего цикла или switch — break;
1375   Объявляет — AJAAutoLock AutoLock(&Lock);
1376   Если (GetOptions().CallbackInterface)
1378     Вызывает GetOptions().CallbackInterface->OnOutputFrameStarted()
1382   Если (!bIsValidWaitForOutput)
1384     Переходит к следующей итерации — continue;
1387   Объявляет — Frame* AvailableReadingFrame = Thread_FetchAvailableReadingFrame();
1388   Если (AvailableReadingFrame)
1390     Если (LastFrameDropCount != 0)
1392       Вызывает LogDropFrames()
1393       Записывает в LastFrameDropCount значение 0
1396     Вызывает Thread_TestInterlacedOutput(AvailableReadingFrame)
1399     Обновляет CurrentOutFrame операцией ^= с 1
1403     Объявляет — uint32_t ReadBackIn;
1404     Вызывает AJA_CHECK(GetDevice().GetOutputFrame(Channel, ReadBackIn))
1405     Если (ReadBackIn == BaseFrameIndex + CurrentOutFrame && bHaveOutputOnce)
1407       Операция — ++PingPongDropCount
1410     Объявляет — AJAOutputFrameData FrameData;
1411     Записывает в FrameData.FramesDropped значение PingPongDropCount
1412     Записывает в FrameData.FramesLost значение LostFrameCounter
1414     Если (AvailableReadingFrame->CopiedAncBufferSize > 0)
1416       Объявляет — NTV2_POINTER AncBufferPointer(AvailableReadingFrame->AncBuffer, AvailableReadingFrame->CopiedAncBufferSize);
1417       Записывает в bRunning значение bRunning && GetDevice().DMAWriteAnc(CurrentOutFrame, AncBufferPointer)
1420     Если (AvailableReadingFrame->CopiedAncF2BufferSize > 0)
1422       Объявляет — NTV2_POINTER AncF2BufferPointer(AvailableReadingFrame->AncF2Buffer, AvailableReadingFrame->CopiedAncF2BufferSize);
1423       Записывает в bRunning значение bRunning && GetDevice().DMAWriteAnc(CurrentOutFrame, AncF2BufferPointer)
1426     Объявляет — ULWord VBICount = 0;
1427     Вызывает AJA_CHECK(GetDevice().GetOutputVerticalInterruptCount(VBICount, Channel))
1430     Если (AvailableReadingFrame->CopiedVideoBufferSize > 0)
1432       Если (bIsProgressive)
1434         Вызывает BurnTimecode(AvailableReadingFrame->Timecode, AvailableReadingFrame->VideoBuffer)
1436       Иначе
1438         Вызывает BurnTimecode(AvailableReadingFrame->Timecode, AvailableReadingFrame->Timecode2, AvailableReadingFrame->VideoBuffer)
1441       Если (TextureTransfer && GetOptions().bUseGPUDMA)
1443         Объявляет — const UE::GPUTextureTransfer::ETransferDirection Direction = UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU;
1444         Вызывает TextureTransfer->BeginSync(AvailableReadingFrame->VideoBuffer, Direction)
1448       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AjaOutputChannelThread::DMAWriteFrame)
1449       Записывает в bRunning значение bRunning && GetDevice().DMAWriteFrame(BaseFrameIndex + CurrentOutFrame, reinterpret_cast<ULWord*>(AvailableReadingFrame->VideoBuffer), AvailableReadingFrame->CopiedVideoBufferSize, Channel)
1452       Если (TextureTransfer && GetOptions().bUseGPUDMA)
1454         Вызывает TextureTransfer->EndSync(AvailableReadingFrame->VideoBuffer)
1458     Если (UseAudio() && AvailableReadingFrame->CopiedAudioBufferSize && !GetOptions().bDirectlyWriteAudio)
1460       Обновляет bRunning операцией &= с Thread_HandleAudio(TEXT("PingPong"), AvailableReadingFrame)
1463     Если (!bRunning)
1465       Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: Can't do the DMA frame transfer for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1466       Выходит из ближайшего цикла или switch — break;
1470     Если (UseTimecode())
1472       Записывает в FrameData.Timecode значение AvailableReadingFrame->Timecode
1475       Объявляет — const FTimecode ConvertedTimecode = Helpers::AdjustTimecodeFromUE(VideoFormat, AvailableReadingFrame->Timecode);
1476       Объявляет — NTV2_RP188 Timecode = Helpers::ConvertTimecodeToRP188(ConvertedTimecode);
1478       Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(GetOptions().TransportType);
1480       Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
1482         Объявляет — const NTV2Channel ChannelItt = NTV2Channel(int32_t(Channel) + ChannelIndex);
1483         Вызывает AJA_CHECK(GetDevice().SetRP188Data(ChannelItt, Timecode))
1490     Если (bTraceDebugMarkers)
1492       Вызывает TRACE_BOOKMARK(TEXT("Aja: SetOutputFrame [%d] (Buffer %d)"), AvailableReadingFrame->FrameIdentifier, CurrentOutFrame)
1495     Вызывает AJA_CHECK(GetDevice().SetOutputFrame(Channel, BaseFrameIndex + CurrentOutFrame))
1497     Если (!bRunning)
1499       Вызывает UE_LOGF(LogAjaCore, Error, "PingPong: Can't do the DMA frame transfer for channel %d on device %s.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1500       Вызывает Thread_PushAvailableReadingFrame(AvailableReadingFrame)
1501       Выходит из ближайшего цикла или switch — break;
1505     Объявляет — uint32 FrameAvailableVBICount = VBICount + 2;
1506     Записывает в BufferFreeIndex[CurrentOutFrame] значение FrameAvailableVBICount
1507     Записывает в BufferFrameIdMapping[CurrentOutFrame] значение AvailableReadingFrame->FrameIdentifier
1509     Вызывает Thread_PushAvailableReadingFrame(AvailableReadingFrame)
1510     Записывает в bHaveOutputOnce значение true
1513     Объявляет — AJAAutoLock AutoLock(&Lock);
1514     Если (GetOptions().CallbackInterface)
1516       Записывает в bRunning значение GetOptions().CallbackInterface->OnOutputFrameCopied(FrameData)
1520   Иначе
1520     Если (GetOptions().bDisplayWarningIfDropFrames)
1522       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OutputChannel::NoFramesAvailable)
1524       Если (UseAudio() && !GetOptions().bDirectlyWriteAudio)
1526         Вызывает Thread_HandleLostFrameAudio()
1529       Объявляет — static constexpr uint32 NumMaxFrameBeforeWarning = 50;
1531       Операция — LastFrameDropCount++
1532       Если (LastFrameDropCount > NumMaxFrameBeforeWarning)
1534         Вызывает LogDropFrames()
1535         Записывает в LastFrameDropCount значение 0
1542 Объявляет — NTV2TestPatternGen testPatternGen;
1543 Объявляет — NTV2Buffer testPatternBuffer;
1545 Вызывает testPatternGen.DrawTestPattern(NTV2TestPatternSelect::NTV2_TestPatt_ColorBars100, FormatDescriptor, testPatternBuffer)
1549 Обновляет CurrentOutFrame операцией ^= с 1
1550 Вызывает GetDevice().DMAWriteFrame(BaseFrameIndex + CurrentOutFrame, reinterpret_cast <uint32_t*> (testPatternBuffer.GetHostPointer()), uint32_t(testPatternBuffer.GetByteCount()))
1551 Обновляет CurrentOutFrame операцией ^= с 1
1552 Вызывает GetDevice().DMAWriteFrame(BaseFrameIndex + CurrentOutFrame, reinterpret_cast <uint32_t*> (testPatternBuffer.GetHostPointer()), uint32_t(testPatternBuffer.GetByteCount()))
1555 Если (!bStopRequested)
1557   Объявляет — AJAAutoLock AutoLock(&Lock);
1558   Если (GetOptions().CallbackInterface)
1560     Вызывает GetOptions().CallbackInterface->OnCompletion(bRunning)
1564 Если (TextureTransfer)
1566   Вызывает TextureTransfer->ThreadCleanup()
```

<a id="sym-424252"></a>

## AJA::Private::OutputChannelThread::Thread_PingPongLoop::__anon9f70be600302

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1289 · function

```
AJA::Private::OutputChannelThread::Thread_PingPongLoop::__anon9f70be600302()
```

Лямбда AST · строки 1289–1291

```
1288 Захват лямбды — [&LastFrameDropCount, this]
1290 Вызывает UE_LOGF(LogAjaCore, Warning, "PingPong: Dropped %d frames while outputting on channel %d on device %s.\n", LastFrameDropCount, uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
```

<a id="sym-424253"></a>

## AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1570 · function

```
void AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput(Frame * InFrame)
```

AST · строки 1570–1605

```
1572 Если (!GetOptions().bTEST_OutputInterlaced)
1574   Завершает вызов без значения
1577 Операция — struct FUYV422Format { uint8_t V; uint8_t Y1; uint8_t U; uint8_t Y0; }
1584 Объявляет — auto IsLineWhite = [](const FUYV422Format* pLine) -> bool { return pLine->Y0 >= 0x0 && pLine->Y0 < 0x20 && pLine->Y1 >= 0x0 && pLine->Y1 < 0x20; };
1585 Объявляет — const FUYV422Format* pFirstLine = reinterpret_cast<const FUYV422Format*>(InFrame->VideoBuffer);
1586 Объявляет — const FUYV422Format* pSecondLine = pFirstLine + FormatDescriptor.GetBytesPerRow()/sizeof(FUYV422Format);
1588 Если (InterlacedTest_FrameCounter == 0)
1590   Записывает в bInterlacedTest_ExpectFirstLineToBeWhite значение IsLineWhite(pFirstLine)
1593 Объявляет — bool bIsFirstLineWhite = IsLineWhite(pFirstLine);
1594 Объявляет — bool pIsSecondLineWhite = IsLineWhite(pSecondLine);
1595 Если (bIsFirstLineWhite == pIsSecondLineWhite)
1597   Вызывает UE_LOGF(LogAjaCore, Error, "INTERLACED TEST - The 2 lines are the same color. %d\n", InterlacedTest_FrameCounter)
1599 Если (bIsFirstLineWhite != bInterlacedTest_ExpectFirstLineToBeWhite)
1601   Записывает в bInterlacedTest_ExpectFirstLineToBeWhite значение !bInterlacedTest_ExpectFirstLineToBeWhite
1602   Вызывает UE_LOGF(LogAjaCore, Error, "INTERLACED TEST - The lines has swap color. %d\n", InterlacedTest_FrameCounter)
1604 Операция — ++InterlacedTest_FrameCounter
```

<a id="sym-424254"></a>

## AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput::__anon9f70be600402

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1584 · function

```
bool AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput::__anon9f70be600402(const FUYV422Format* pLine)
```

Лямбда AST · строки 1584–1584

```
1584 Захват лямбды — []
1584 Возвращает pLine->Y0 >= 0x0 && pLine->Y0 < 0x20 && pLine->Y1 >= 0x0 && pLine->Y1 < 0x20
```

<a id="sym-424255"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffset

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1607 · function

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffset(int32 & OutAudioOffset)
```

AST · строки 1607–1627

```
1609 Объявляет — bool bSuccess = true;
1610 Объявляет — ULWord AudioWrapOffset = 0;
1611 Объявляет — ULWord PlayHeadPosition = 0;
1613 Обновляет bSuccess операцией &= с GetDevice().GetAudioWrapAddress(AudioWrapOffset)
1614 Обновляет bSuccess операцией &= с GetDevice().ReadAudioLastOut(PlayHeadPosition)
1617 Если (CurrentAudioWriteOffset > PlayHeadPosition)
1619   Записывает в OutAudioOffset значение CurrentAudioWriteOffset - PlayHeadPosition
1621 Иначе
1623   Записывает в OutAudioOffset значение (AudioWrapOffset - PlayHeadPosition) + CurrentAudioWriteOffset
1626 Возвращает bSuccess
```

<a id="sym-424256"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSeconds

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1630 · function

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSeconds(double & OutAudioOffset)
```

AST · строки 1630–1640

```
1632 Объявляет — int32 OffsetInBytes = 0;
1633 Если (Thread_GetAudioOffset(OffsetInBytes))
1635   Записывает в OutAudioOffset значение (OffsetInBytes / sizeof(int32)) / 48000.f / Options.NumberOfAudioChannel
1636   Возвращает true
1639 Возвращает false
```

<a id="sym-424257"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSamples

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1642 · function

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSamples(int32 & OutAudioOffset)
```

AST · строки 1642–1652

```
1644 Объявляет — int32 OffsetInBytes = 0;
1645 Если (Thread_GetAudioOffset(OffsetInBytes))
1647   Записывает в OutAudioOffset значение FMath::RoundToInt32((float)OffsetInBytes / Options.NumberOfAudioChannel / sizeof(int32))
1648   Возвращает true
1651 Возвращает false
```

<a id="sym-424258"></a>

## AJA::Private::OutputChannelThread::Thread_TransferAudioBuffer

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1655 · function

```
bool AJA::Private::OutputChannelThread::Thread_TransferAudioBuffer(const uint8 * InBuffer,int32 InBufferSize)
```

AST · строки 1655–1690

```
1657 Объявляет — bool bSuccess = true;
1659 Объявляет — ULWord AudioWrapOffset = 0;
1661 Обновляет bSuccess операцией &= с GetDevice().GetAudioWrapAddress(AudioWrapOffset)
1663 Если (CurrentAudioWriteOffset + InBufferSize < AudioWrapOffset)
1666   Обновляет bSuccess операцией &= с GetDevice().DMAWriteAudio(AudioSystem, reinterpret_cast<const ULWord*>(InBuffer), CurrentAudioWriteOffset, InBufferSize)
1667   Обновляет CurrentAudioWriteOffset операцией += с InBufferSize
1669 Иначе
1672   Объявляет — ULWord BytesUntilBufferEnd = AudioWrapOffset - CurrentAudioWriteOffset;
1673   Объявляет — LWord RemainingBytes = InBufferSize - BytesUntilBufferEnd;
1675   Если (RemainingBytes < 0)
1677     Записывает в RemainingBytes значение 0
1680   Обновляет bSuccess операцией &= с GetDevice().DMAWriteAudio(AudioSystem, reinterpret_cast<const ULWord*>(InBuffer), CurrentAudioWriteOffset, BytesUntilBufferEnd)
1681   Если (RemainingBytes > 0)
1683     Обновляет bSuccess операцией &= с GetDevice().DMAWriteAudio(AudioSystem, reinterpret_cast<const ULWord*>(InBuffer + BytesUntilBufferEnd), 0, RemainingBytes)
1686   Записывает в CurrentAudioWriteOffset значение RemainingBytes
1689 Возвращает bSuccess
```

<a id="sym-424259"></a>

## AJA::Private::OutputChannelThread::Thread_HandleAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1692 · function

```
bool AJA::Private::OutputChannelThread::Thread_HandleAudio(const FString & OutputMethod,Frame * AvailableReadingFrame)
```

AST · строки 1692–1759

```
1694 Объявляет — bool bAudioTransferWasSuccessful = true;
1696 Объявляет — bool bAudioSuccess = true;
1698 Объявляет — bool bAudioOutputRunning = false;
1699 Обновляет bAudioSuccess операцией &= с GetDevice().IsAudioOutputRunning(AudioSystem, bAudioOutputRunning)
1701 Объявляет — bool bIsPaused = false;
1702 Обновляет bAudioSuccess операцией &= с GetDevice().GetAudioOutputPause(AudioSystem, bIsPaused)
1704 Если (bIsPaused && bAudioOutputRunning && !Thread_ShouldPauseAudioOutput())
1706   Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls: Resuming audio output.", *OutputMethod)
1707   Объявляет — bool bPausePlayback = false;
1708   Обновляет bAudioSuccess операцией &= с GetDevice().SetAudioOutputPause(AudioSystem, bPausePlayback)
1709   Записывает в bIsPaused значение true
1711 Иначе
1711   Если (!bAudioOutputRunning)
1715     Объявляет — ULWord WrapOffset = 0;
1716     Обновляет bAudioSuccess операцией &= с GetDevice().GetAudioWrapAddress(WrapOffset)
1718     Объявляет — int32 NumOffsetFrames = 1;
1719     Объявляет — int32 InitialOffset = Options.NumberOfAudioChannel * NumSamplesPerFrame * NumOffsetFrames * sizeof(int32);
1721     Записывает в CurrentAudioWriteOffset значение InitialOffset
1723     Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls: Starting audio output.", *OutputMethod)
1724     Обновляет bAudioSuccess операцией &= с GetDevice().StartAudioOutput(AudioSystem)
1727 Если (bAudioSuccess)
1729   Объявляет — double OffsetInSeconds = 0;
1730   Обновляет bAudioSuccess операцией &= с Thread_GetAudioOffsetInSeconds(OffsetInSeconds)
1731   Объявляет — ULWord PlayHeadPosition = 0;
1732   Обновляет bAudioSuccess операцией &= с GetDevice().ReadAudioLastOut(PlayHeadPosition, AudioSystem)
1733   Записывает в AudioPlayheadLastPosition значение PlayHeadPosition
1735   Вызывает SET_FLOAT_STAT(STAT_AjaMediaCapture_Audio_Delay, OffsetInSeconds)
1736   Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls: Play head: %d, Write Head: %d, Offset: %f", *OutputMethod, AudioPlayheadLastPosition.load(), CurrentAudioWriteOffset.load(), OffsetInSeconds)
1738   Обновляет bAudioTransferWasSuccessful операцией &= с Thread_TransferAudioBuffer(AvailableReadingFrame->AudioBuffer, AvailableReadingFrame->CopiedAudioBufferSize)
1740   Объявляет — int32 OffsetInSamples = 0;
1741   Обновляет bAudioSuccess операцией &= с Thread_GetAudioOffsetInSamples(OffsetInSamples)
1743   Если (bAudioSuccess && Thread_ShouldPauseAudioOutput())
1745     Вызывает UE_LOGF(LogAjaCore, Warning, "%ls: Audio play head is catching up to write head for channel %d on device %s.\n", *OutputMethod, uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
1747     Объявляет — bool bPausePlayout = true;
1748     Вызывает GetDevice().SetAudioOutputPause(AudioSystem, bPausePlayout)
1750     Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls Pausing audio output because the play head is catching up to the write head. Last playhead position: %d", *OutputMethod, AudioPlayheadLastPosition.load())
1753 Иначе
1755   Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls Audio output failed.", *OutputMethod)
1758 Возвращает bAudioTransferWasSuccessful
```

<a id="sym-424260"></a>

## AJA::Private::OutputChannelThread::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1761 · function

```
bool AJA::Private::OutputChannelThread::DMAWriteAudio(const uint8_t * InAudioBuffer,int32_t BufferSize)
```

AST · строки 1761–1813

```
1763 Если (!Device || !Device->GetCard())
1765   Возвращает false
1768 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OutputChannelThread::DMAWriteAudio)
1769 Объявляет — FScopeLock DeviceLock(&DeviceCriticalSection);
1771 Объявляет — bool bAudioSuccess = true;
1773 Объявляет — bool bAudioOutputRunning = false;
1774 Обновляет bAudioSuccess операцией &= с GetDevice().IsAudioOutputRunning(AudioSystem, bAudioOutputRunning)
1776 Вызывает UE_CLOGF(!bAudioSuccess, LogAjaCore, Verbose, "IsAudioOutputRunning returned false.")
1778 Объявляет — bool bIsPaused = false;
1779 Обновляет bAudioSuccess операцией &= с GetDevice().GetAudioOutputPause(AudioSystem, bIsPaused)
1781 Вызывает UE_CLOGF(!bAudioSuccess, LogAjaCore, Verbose, "GetAudioOutputPause returned false.")
1784 Если (!bAudioOutputRunning)
1787   Объявляет — ULWord WrapOffset = 0;
1788   Обновляет bAudioSuccess операцией &= с GetDevice().GetAudioWrapAddress(WrapOffset)
1790   Объявляет — constexpr int32 NumOffsetFrames = 4;
1791   Объявляет — const int32 InitialOffset = Options.NumberOfAudioChannel * NumSamplesPerFrame * NumOffsetFrames * sizeof(int32);
1793   Записывает в CurrentAudioWriteOffset значение InitialOffset
1795   Вызывает UE_LOGF(LogAjaCore, Verbose, "PingPong: Starting audio output.")
1796   Обновляет bAudioSuccess операцией &= с GetDevice().StartAudioOutput(AudioSystem)
1799 Объявляет — double OffsetInSeconds = 0;
1800 Обновляет bAudioSuccess операцией &= с Thread_GetAudioOffsetInSeconds(OffsetInSeconds)
1801 Вызывает UE_CLOGF(!bAudioSuccess, LogAjaCore, Verbose, "Thread_GetAudioOffsetInSeconds returned false.")
1802 Объявляет — ULWord PlayHeadPosition = 0;
1803 Обновляет bAudioSuccess операцией &= с GetDevice().ReadAudioLastOut(PlayHeadPosition, AudioSystem)
1804 Вызывает UE_CLOGF(!bAudioSuccess, LogAjaCore, Verbose, "ReadAudioLastOut returned false.")
1806 Записывает в AudioPlayheadLastPosition значение PlayHeadPosition
1807 Вызывает SET_FLOAT_STAT(STAT_AjaMediaCapture_Audio_Delay, OffsetInSeconds)
1808 Вызывает UE_LOGF(LogAjaCore, Verbose, "%ls: Play head: %d, Write Head: %d, Offset: %f", TEXT("PingPong"), AudioPlayheadLastPosition.load(), CurrentAudioWriteOffset.load(), OffsetInSeconds)
1810 Обновляет bAudioSuccess операцией &= с Thread_TransferAudioBuffer(InAudioBuffer, BufferSize)
1812 Возвращает bAudioSuccess
```

<a id="sym-424261"></a>

## AJA::Private::OutputChannelThread::Thread_HandleLostFrameAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1816 · function

```
bool AJA::Private::OutputChannelThread::Thread_HandleLostFrameAudio()
```

AST · строки 1816–1837

```
1818 Объявляет — bool bAudioSuccess = true;
1819 Объявляет — bool bAudioOutputRunning = false;
1820 Обновляет bAudioSuccess операцией &= с GetDevice().IsAudioOutputRunning(AudioSystem, bAudioOutputRunning)
1822 Если (bAudioOutputRunning)
1825   Объявляет — int32 OffsetInSeconds = 0;
1826   Обновляет bAudioSuccess операцией &= с Thread_GetAudioOffsetInSamples(OffsetInSeconds)
1828   Если (bAudioSuccess && Thread_ShouldPauseAudioOutput())
1830     Объявляет — constexpr bool bPausePlayout = true;
1831     Обновляет bAudioSuccess операцией &= с GetDevice().SetAudioOutputPause(AudioSystem, bPausePlayout)
1832     Вызывает UE_LOGF(LogAjaCore, Warning, "Pausing audio output. Last playhead position: %d", AudioPlayheadLastPosition.load())
1836 Возвращает bAudioSuccess
```

<a id="sym-424262"></a>

## AJA::Private::OutputChannelThread::Thread_ShouldPauseAudioOutput

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1839 · function

```
bool AJA::Private::OutputChannelThread::Thread_ShouldPauseAudioOutput()
```

AST · строки 1839–1850

```
1841 Объявляет — constexpr int32 AudioBufferZoneInFrames = 1;
1842 Объявляет — int32 OffsetInSamples = 0;
1843 Вызывает Thread_GetAudioOffsetInSamples(OffsetInSamples)
1845 Если (OffsetInSamples <= (int32) NumSamplesPerFrame * AudioBufferZoneInFrames)
1847   Возвращает true
1849 Возвращает false
```

<a id="sym-424263"></a>

## AJA::Private::OutputChannelThread::OnVerticalInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.cpp, строка 1852 · function

```
void AJA::Private::OutputChannelThread::OnVerticalInterrupt(uint32 SyncCount) const
```

AST · строки 1852–1876

```
1854 Объявляет — uint32 FrameId = 0;
1855 Объявляет — uint8 BufferId = 0;
1857 Если (BufferFreeIndex[0] == SyncCount)
1859   Записывает в FrameId значение BufferFrameIdMapping[0]
1860   Записывает в BufferId значение 0
1862 Иначе
1862   Если (BufferFreeIndex[1] == SyncCount)
1864     Записывает в FrameId значение BufferFrameIdMapping[1]
1865     Записывает в BufferId значение 1
1868 Если (FrameId != 0)
1870   Вызывает TRACE_BOOKMARK(TEXT("Aja: Finish SDI transfer frame [%d] (Buffer: %d)"), FrameId, BufferId)
1872 Иначе
1872   Если (BufferFrameIdMapping[0] != 0 && BufferFrameIdMapping[1] != 0)
1874     Вызывает TRACE_BOOKMARK(TEXT("Aja VBI [%d] (Dropped frame)"), SyncCount)
```

<a id="sym-424264"></a>

## AJA::Private::OutputChannel::OutputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 25 · prototype

```
AJA::Private::OutputChannel::OutputChannel()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-424265"></a>

## AJA::Private::OutputChannel::OutputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 26 · prototype

```
AJA::Private::OutputChannel::OutputChannel(const OutputChannel &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424266"></a>

## AJA::Private::OutputChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 27 · prototype

```
OutputChannel & AJA::Private::OutputChannel::operator =(const OutputChannel &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424267"></a>

## AJA::Private::OutputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 29 · prototype

```
bool AJA::Private::OutputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

[Разбор связанной реализации](symbols-0425.md#sym-424214)

<a id="sym-424268"></a>

## AJA::Private::OutputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 30 · prototype

```
void AJA::Private::OutputChannel::Uninitialize(TPromise<void> CompletionPromise)
```

[Разбор связанной реализации](symbols-0425.md#sym-424215)

<a id="sym-424269"></a>

## AJA::Private::OutputChannel::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 32 · prototype

```
bool AJA::Private::OutputChannel::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AncillaryBuffer,uint32_t AncillaryBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424216)

<a id="sym-424270"></a>

## AJA::Private::OutputChannel::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 33 · prototype

```
bool AJA::Private::OutputChannel::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InAudioBuffer,uint32_t InAudioBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424217)

<a id="sym-424271"></a>

## AJA::Private::OutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 34 · prototype

```
bool AJA::Private::OutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * InVideoBuffer,uint32_t InVideoBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424218)

<a id="sym-424272"></a>

## AJA::Private::OutputChannel::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 35 · prototype

```
bool AJA::Private::OutputChannel::DMAWriteAudio(const uint8_t * InAudioBuffer,int32_t InAudioBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424219)

<a id="sym-424273"></a>

## AJA::Private::OutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 36 · prototype

```
bool AJA::Private::OutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424220)

<a id="sym-424274"></a>

## AJA::Private::OutputChannel::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 37 · prototype

```
bool AJA::Private::OutputChannel::ShouldCaptureThisFrame(::FTimecode Timeocode,uint32 SourceFrameNumber)
```

[Разбор связанной реализации](symbols-0425.md#sym-424221)

<a id="sym-424275"></a>

## AJA::Private::OutputChannel::GetOutputDimension

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 38 · prototype

```
bool AJA::Private::OutputChannel::GetOutputDimension(uint32_t & OutWidth,uint32_t & OutHeight) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424222)

<a id="sym-424276"></a>

## AJA::Private::OutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 39 · prototype

```
int32_t AJA::Private::OutputChannel::GetNumAudioSamplesPerFrame(const AJAOutputFrameBufferData & InFrameData) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424223)

<a id="sym-424277"></a>

## AJA::Private::OutputChannelThread::OutputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 59 · prototype

```
AJA::Private::OutputChannelThread::OutputChannelThread(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424227)

<a id="sym-424278"></a>

## AJA::Private::OutputChannelThread::~OutputChannelThread

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 60 · prototype

```
AJA::Private::OutputChannelThread::~OutputChannelThread()
```

[Разбор связанной реализации](symbols-0425.md#sym-424228)

<a id="sym-424279"></a>

## AJA::Private::OutputChannelThread::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 62 · prototype

```
bool AJA::Private::OutputChannelThread::CanInitialize() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424229)

<a id="sym-424280"></a>

## AJA::Private::OutputChannelThread::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 63 · prototype

```
void AJA::Private::OutputChannelThread::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424230)

<a id="sym-424281"></a>

## AJA::Private::OutputChannelThread::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 64 · prototype

```
void AJA::Private::OutputChannelThread::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424233)

<a id="sym-424282"></a>

## AJA::Private::OutputChannelThread::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 66 · prototype

```
bool AJA::Private::OutputChannelThread::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AncillaryBuffer,uint32_t AncillaryBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424238)

<a id="sym-424283"></a>

## AJA::Private::OutputChannelThread::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 67 · prototype

```
bool AJA::Private::OutputChannelThread::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AudioBuffer,uint32_t AudioBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424239)

<a id="sym-424284"></a>

## AJA::Private::OutputChannelThread::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 68 · prototype

```
bool AJA::Private::OutputChannelThread::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * VideoBuffer,uint32_t VideoBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424240)

<a id="sym-424285"></a>

## AJA::Private::OutputChannelThread::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 69 · prototype

```
bool AJA::Private::OutputChannelThread::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424241)

<a id="sym-424286"></a>

## AJA::Private::OutputChannelThread::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 70 · prototype

```
bool AJA::Private::OutputChannelThread::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 SourceFrameNumber)
```

[Разбор связанной реализации](symbols-0425.md#sym-424242)

<a id="sym-424287"></a>

## AJA::Private::OutputChannelThread::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 71 · prototype

```
bool AJA::Private::OutputChannelThread::DMAWriteAudio(const uint8_t * InAudioBuffer,int32_t BufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424260)

<a id="sym-424288"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 74 · prototype

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424243)

<a id="sym-424289"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 75 · prototype

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424244)

<a id="sym-424290"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 76 · prototype

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424245)

<a id="sym-424291"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigureAutoCirculate

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 78 · prototype

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigureAutoCirculate(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424247)

<a id="sym-424292"></a>

## AJA::Private::OutputChannelThread::DeviceThread_ConfigurePingPong

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 79 · prototype

```
bool AJA::Private::OutputChannelThread::DeviceThread_ConfigurePingPong(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424249)

<a id="sym-424293"></a>

## AJA::Private::OutputChannelThread::Thread_AutoCirculateLoop

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 81 · prototype

```
void AJA::Private::OutputChannelThread::Thread_AutoCirculateLoop()
```

[Разбор связанной реализации](symbols-0425.md#sym-424248)

<a id="sym-424294"></a>

## AJA::Private::OutputChannelThread::Thread_PingPongLoop

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 82 · prototype

```
void AJA::Private::OutputChannelThread::Thread_PingPongLoop()
```

[Разбор связанной реализации](symbols-0425.md#sym-424251)

<a id="sym-424295"></a>

## AJA::Private::OutputChannelThread::IsFrameReadyToBeRead

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 85 · prototype

```
bool AJA::Private::OutputChannelThread::IsFrameReadyToBeRead(Frame * InFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424236)

<a id="sym-424296"></a>

## AJA::Private::OutputChannelThread::PushWhenFrameReady

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 86 · prototype

```
void AJA::Private::OutputChannelThread::PushWhenFrameReady(Frame * InFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424237)

<a id="sym-424297"></a>

## AJA::Private::OutputChannelThread::FetchAvailableWritingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 87 · prototype

```
Frame * AJA::Private::OutputChannelThread::FetchAvailableWritingFrame(const AJAOutputFrameBufferData & InFrameData)
```

[Разбор связанной реализации](symbols-0425.md#sym-424234)

<a id="sym-424298"></a>

## AJA::Private::OutputChannelThread::Thread_FetchAvailableReadingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 88 · prototype

```
Frame * AJA::Private::OutputChannelThread::Thread_FetchAvailableReadingFrame()
```

[Разбор связанной реализации](symbols-0425.md#sym-424235)

<a id="sym-424299"></a>

## AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 89 · prototype

```
void AJA::Private::OutputChannelThread::Thread_TestInterlacedOutput(Frame * InFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424253)

<a id="sym-424300"></a>

## AJA::Private::OutputChannelThread::Thread_PushAvailableReadingFrame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 91 · prototype

```
void AJA::Private::OutputChannelThread::Thread_PushAvailableReadingFrame(Frame * InCurrentReadingFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424246)

<a id="sym-424301"></a>

## AJA::Private::OutputChannelThread::ThreadLock_PingPongOutputLoop_Memset0

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 92 · prototype

```
void AJA::Private::OutputChannelThread::ThreadLock_PingPongOutputLoop_Memset0(Frame * InCurrentReadingFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424250)

<a id="sym-424302"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffset

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 95 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffset(int32 & OutAudioOffset)
```

[Разбор связанной реализации](symbols-0425.md#sym-424255)

Комментарий исходника

```
Get the number of bytes separating the audio write and play head.
```

<a id="sym-424303"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSeconds

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 96 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSeconds(double & OutAudioOffset)
```

[Разбор связанной реализации](symbols-0425.md#sym-424256)

<a id="sym-424304"></a>

## AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSamples

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 97 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_GetAudioOffsetInSamples(int32 & OutAudioOffset)
```

[Разбор связанной реализации](symbols-0425.md#sym-424257)

<a id="sym-424305"></a>

## AJA::Private::OutputChannelThread::Thread_TransferAudioBuffer

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 98 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_TransferAudioBuffer(const uint8 * InBuffer,int32 InBufferSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424258)

<a id="sym-424306"></a>

## AJA::Private::OutputChannelThread::Thread_HandleAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 99 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_HandleAudio(const FString & OutputMethod,Frame * AvailableReadingFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424259)

<a id="sym-424307"></a>

## AJA::Private::OutputChannelThread::Thread_HandleLostFrameAudio

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 100 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_HandleLostFrameAudio()
```

[Разбор связанной реализации](symbols-0425.md#sym-424261)

<a id="sym-424308"></a>

## AJA::Private::OutputChannelThread::Thread_ShouldPauseAudioOutput

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 101 · prototype

```
bool AJA::Private::OutputChannelThread::Thread_ShouldPauseAudioOutput()
```

[Разбор связанной реализации](symbols-0425.md#sym-424262)

<a id="sym-424309"></a>

## AJA::Private::OutputChannelThread::OnVerticalInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 104 · prototype

```
void AJA::Private::OutputChannelThread::OnVerticalInterrupt(uint32 SyncCount) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424263)

Комментарий исходника

```
Callback on the vertical interrupt used to keep track of which buffers are currently outputting and to trace debug information.
```

<a id="sym-424310"></a>

## AJA::Private::OutputChannelThread::Frame::Frame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 108 · prototype

```
AJA::Private::OutputChannelThread::Frame::Frame()
```

[Разбор связанной реализации](symbols-0425.md#sym-424224)

<a id="sym-424311"></a>

## AJA::Private::OutputChannelThread::Frame::~Frame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 109 · prototype

```
AJA::Private::OutputChannelThread::Frame::~Frame()
```

[Разбор связанной реализации](symbols-0425.md#sym-424225)

<a id="sym-424312"></a>

## AJA::Private::OutputChannelThread::Frame::Frame

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 110 · prototype

```
AJA::Private::OutputChannelThread::Frame::Frame(const Frame &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424313"></a>

## AJA::Private::OutputChannelThread::Frame::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 111 · prototype

```
Frame & AJA::Private::OutputChannelThread::Frame::operator =(const Frame &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424314"></a>

## AJA::Private::OutputChannelThread::Frame::Clear

Plugins/Media/AjaMedia/Source/Aja/Private/OutputChannel.h, строка 133 · prototype

```
void AJA::Private::OutputChannelThread::Frame::Clear()
```

[Разбор связанной реализации](symbols-0425.md#sym-424226)

<a id="sym-424315"></a>

## AJA::Private::IsSSE2Available

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.cpp, строка 21 · function

```
bool AJA::Private::IsSSE2Available()
```

AST · строки 21–30

```
23 Ветка препроцессора — #ifdef SSE2_MEM_CPY
24   Объявляет — int CPUInfo[4];
25   Вызывает __cpuid(CPUInfo, 1)
26   Возвращает (CPUInfo[3] & (1 << 26)) != 0
27   Ветка препроцессора — #else
28     Возвращает false
```

<a id="sym-424316"></a>

## AJA::Private::IsCorrectlyAlignedForSSE2MemCpy

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.cpp, строка 32 · function

```
bool AJA::Private::IsCorrectlyAlignedForSSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

AST · строки 32–39

```
34 Ветка препроцессора — #ifdef SSE2_MEM_CPY
35   Возвращает (((unsigned long long)(InDst) & 15) == 0) && (((unsigned long long)(InSrc) & 15) == 0) && ((InSize & 127) == 0)
36   Ветка препроцессора — #else
37     Возвращает false
```

<a id="sym-424317"></a>

## AJA::Private::SSE2MemCpy

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.cpp, строка 41 · function

```
void AJA::Private::SSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

AST · строки 41–74

```
43 Ветка препроцессора — #ifdef SSE2_MEM_CPY
44   Объявляет — __m128i* Dst = (__m128i*)InDst;
45   Объявляет — __m128i* Src = (__m128i*)InSrc;
47   Записывает в InSize значение InSize >> 7
48   Цикл — for (unsigned int i = 0; i < InSize; i++)
50     Вызывает _mm_prefetch((char *)(Src + 8), 0)
51     Вызывает _mm_prefetch((char *)(Src + 10), 0)
52     Вызывает _mm_prefetch((char *)(Src + 12), 0)
53     Вызывает _mm_prefetch((char *)(Src + 14), 0)
54     Объявляет — __m128i m0 = _mm_load_si128(Src + 0);
55     Объявляет — __m128i m1 = _mm_load_si128(Src + 1);
56     Объявляет — __m128i m2 = _mm_load_si128(Src + 2);
57     Объявляет — __m128i m3 = _mm_load_si128(Src + 3);
58     Объявляет — __m128i m4 = _mm_load_si128(Src + 4);
59     Объявляет — __m128i m5 = _mm_load_si128(Src + 5);
60     Объявляет — __m128i m6 = _mm_load_si128(Src + 6);
61     Объявляет — __m128i m7 = _mm_load_si128(Src + 7);
62     Вызывает _mm_stream_si128(Dst + 0, m0)
63     Вызывает _mm_stream_si128(Dst + 1, m1)
64     Вызывает _mm_stream_si128(Dst + 2, m2)
65     Вызывает _mm_stream_si128(Dst + 3, m3)
66     Вызывает _mm_stream_si128(Dst + 4, m4)
67     Вызывает _mm_stream_si128(Dst + 5, m5)
68     Вызывает _mm_stream_si128(Dst + 6, m6)
69     Вызывает _mm_stream_si128(Dst + 7, m7)
70     Обновляет Src операцией += с 8
71     Обновляет Dst операцией += с 8
```

<a id="sym-424318"></a>

## AJA::Private::IsSSE2Available

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.h, строка 7 · prototype

```
bool AJA::Private::IsSSE2Available()
```

[Разбор связанной реализации](symbols-0425.md#sym-424315)

<a id="sym-424319"></a>

## AJA::Private::IsCorrectlyAlignedForSSE2MemCpy

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.h, строка 8 · prototype

```
bool AJA::Private::IsCorrectlyAlignedForSSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424316)

<a id="sym-424320"></a>

## AJA::Private::SSE2MemCpy

Plugins/Media/AjaMedia/Source/Aja/Private/SSE2MemCpy.h, строка 9 · prototype

```
void AJA::Private::SSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424317)

<a id="sym-424321"></a>

## AJA::Private::SyncChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 15 · function

```
bool AJA::Private::SyncChannel::Initialize(const AJADeviceOptions & InDeviceOption,const AJASyncChannelOptions & InSyncOptions)
```

AST · строки 15–30

```
17 Вызывает Uninitialize()
18 Вызывает SyncImplementation.reset(new SyncChannelImpl(InDeviceOption, InSyncOptions))
20 Объявляет — bool bResult = SyncImplementation->CanInitialize();
21 Если (bResult)
23   Записывает в Device значение DeviceCache::GetDevice(InDeviceOption)
24   Объявляет — std::shared_ptr<SyncChannelInitialize_DeviceCommand> SharedCommand(new SyncChannelInitialize_DeviceCommand(Device, SyncImplementation));
25   Записывает в InitializeCommand значение SharedCommand
26   Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
29 Возвращает bResult
```

<a id="sym-424322"></a>

## AJA::Private::SyncChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 32 · function

```
void AJA::Private::SyncChannel::Uninitialize()
```

AST · строки 32–55

```
34 Если (SyncImplementation)
36   Объявляет — std::shared_ptr<SyncChannelInitialize_DeviceCommand> SharedCommand = InitializeCommand.lock();
37   Если (SharedCommand && Device)
39     Вызывает Device->RemoveCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
42   Вызывает SyncImplementation->Uninitialize()
44   Если (Device)
46     Объявляет — std::shared_ptr<SyncChannelUninitialize_DeviceCommand> UninitializeCommand;
47     Вызывает UninitializeCommand.reset(new SyncChannelUninitialize_DeviceCommand(Device, SyncImplementation))
48     Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(UninitializeCommand))
52 Вызывает InitializeCommand.reset()
53 Вызывает SyncImplementation.reset()
54 Вызывает Device.reset()
```

<a id="sym-424323"></a>

## AJA::Private::SyncChannel::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 57 · function

```
bool AJA::Private::SyncChannel::WaitForSync()
```

AST · строки 57–64

```
59 Если (SyncImplementation)
61   Возвращает SyncImplementation->WaitForSync()
63 Возвращает false
```

<a id="sym-424324"></a>

## AJA::Private::SyncChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 66 · function

```
bool AJA::Private::SyncChannel::GetTimecode(FTimecode & OutTimecode)
```

AST · строки 66–73

```
68 Если (SyncImplementation)
70   Возвращает SyncImplementation->GetTimecode(OutTimecode)
72 Возвращает false
```

<a id="sym-424325"></a>

## AJA::Private::SyncChannel::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 75 · function

```
bool AJA::Private::SyncChannel::GetSyncCount(uint32_t & OutCount) const
```

AST · строки 75–82

```
77 Если (SyncImplementation)
79   Возвращает SyncImplementation->GetSyncCount(OutCount)
81 Возвращает false
```

<a id="sym-424326"></a>

## AJA::Private::SyncChannel::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 84 · function

```
bool AJA::Private::SyncChannel::GetVideoFormat(NTV2VideoFormat & OutVideoFormat)
```

AST · строки 84–91

```
86 Если (SyncImplementation)
88   Возвращает SyncImplementation->GetVideoFormat(OutVideoFormat)
90 Возвращает false
```

<a id="sym-424327"></a>

## AJA::Private::SyncChannelInitialize_DeviceCommand::SyncChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 95 · function

```
AJA::Private::SyncChannelInitialize_DeviceCommand::SyncChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<SyncChannelImpl> & InChannel)
```

AST · строки 95–98

```
96 Инициализирует — : DeviceCommand(InConnection) , SyncImplementation(InChannel)
98 Пустое тело функции.
```

<a id="sym-424328"></a>

## AJA::Private::SyncChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 100 · function

```
void AJA::Private::SyncChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 100–111

```
102 Объявляет — std::shared_ptr<SyncChannelImpl> Shared = SyncImplementation.lock();
103 Если (Shared)
105   Если (!Shared->Thread_Initialize(InCommandList))
107     Вызывает Shared->Thread_Destroy(InCommandList)
110 Вызывает SyncImplementation.reset()
```

<a id="sym-424329"></a>

## AJA::Private::SyncChannelUninitialize_DeviceCommand::SyncChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 115 · function

```
AJA::Private::SyncChannelUninitialize_DeviceCommand::SyncChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<SyncChannelImpl> & InChannel)
```

AST · строки 115–118

```
116 Инициализирует — : DeviceCommand(InConnection) , SyncImplementation(InChannel)
118 Пустое тело функции.
```

<a id="sym-424330"></a>

## AJA::Private::SyncChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 120 · function

```
void AJA::Private::SyncChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 120–125

```
123 Вызывает SyncImplementation->Thread_Destroy(InCommandList)
124 Вызывает SyncImplementation.reset()
```

<a id="sym-424331"></a>

## AJA::Private::SyncChannelImpl::SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 129 · function

```
AJA::Private::SyncChannelImpl::SyncChannelImpl(const AJADeviceOptions & InDevice,const AJASyncChannelOptions & InOptions)
```

AST · строки 129–151

```
130 Инициализирует — : DeviceOption(InDevice) , SyncOption(InOptions) //, Card(nullptr) , Channel(NTV2Channel::NTV2_CHANNEL_INVALID) , DesiredVideoFormat(NTV2VideoFormat::NTV2_FORMAT_UNKNOWN) , BaseFrameIndex(0) , bRegisterChannel(false) , bRegisterReference(false) , bHaveTimecodeIssue(false) , PreviousVerticalInterruptCount(0) , bStopRequested(false)
142 Если (InOptions.ChannelIndex > NTV2_MAX_NUM_CHANNELS || InOptions.ChannelIndex < 1)
144   Вызывает UE_LOGF(LogAjaCore, Error, "SyncChannel: The port index '%d' is invalid.\n", InOptions.ChannelIndex)
146 Иначе
148   Записывает в Channel значение (NTV2Channel)(InOptions.ChannelIndex - 1)
149   Записывает в InputSource значение GetNTV2InputSourceForIndex(Channel, Helpers::IsHdmiTransport(InOptions.TransportType) ? NTV2_INPUTSOURCES_HDMI : NTV2_INPUTSOURCES_SDI)
```

<a id="sym-424332"></a>

## AJA::Private::SyncChannelImpl::~SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 153 · function

```
AJA::Private::SyncChannelImpl::~SyncChannelImpl()
```

AST · строки 153–156

```
154 Пустое тело функции.
```

<a id="sym-424333"></a>

## AJA::Private::SyncChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 158 · function

```
bool AJA::Private::SyncChannelImpl::CanInitialize() const
```

Результат определяет оператор != для левого операнда Channel и правого операнда NTV2_CHANNEL_INVALID.

AST · строки 158–161

```
160 Возвращает Channel != NTV2_CHANNEL_INVALID
```

<a id="sym-424334"></a>

## AJA::Private::SyncChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 163 · function

```
bool AJA::Private::SyncChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

AST · строки 163–168

```
165 Объявляет — bool bResult = Thread_Configure(InCommandList);
166 Вызывает Thread_OnInitializationCompleted(bResult)
167 Возвращает bResult
```

<a id="sym-424335"></a>

## AJA::Private::SyncChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 170 · function

```
void AJA::Private::SyncChannelImpl::Uninitialize()
```

AST · строки 170–175

```
172 Объявляет — AJAAutoLock AutoLock(&Lock);
173 Записывает в SyncOption.CallbackInterface значение nullptr
174 Записывает в bStopRequested значение true
```

<a id="sym-424336"></a>

## AJA::Private::SyncChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 177 · function

```
void AJA::Private::SyncChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 177–199

```
179 Если (Device)
181   Если (bRegisterReference)
183     Вызывает InCommandList.UnregisterReference(Channel)
186   Если (bRegisterChannel)
188     Объявляет — bool bAsOwner = false;
189     Вызывает InCommandList.UnregisterChannel(Channel, bAsOwner)
195 Вызывает Device.reset()
197 Записывает в bRegisterReference значение false
198 Записывает в bRegisterChannel значение false
```

<a id="sym-424337"></a>

## AJA::Private::SyncChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 201 · function

```
void AJA::Private::SyncChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

AST · строки 201–208

```
203 Объявляет — AJAAutoLock AutoLock(&Lock);
204 Если (SyncOption.CallbackInterface && !bStopRequested)
206   Вызывает SyncOption.CallbackInterface->OnInitializationCompleted(bSucceed)
```

<a id="sym-424338"></a>

## AJA::Private::SyncChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 210 · function

```
bool AJA::Private::SyncChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

AST · строки 210–293

```
212 Если (bStopRequested)
214   Возвращает false
216 Если (!CanInitialize())
218   Возвращает false
221 Вызывает assert(Device == nullptr)
222 Записывает в Device значение DeviceCache::GetDevice(DeviceOption)
223 Если (Device == nullptr)
225   Возвращает false
228 Если (bStopRequested)
230   Возвращает false
240 Если (bStopRequested)
242   Возвращает false
245 Если (!Helpers::TryVideoFormatIndexToNTV2VideoFormat(SyncOption.VideoFormatIndex, DesiredVideoFormat))
247   Вызывает UE_LOGF(LogAjaCore, Error, "SyncChannel: The expected video format is invalid for %d.\n", uint32_t(Channel) + 1)
248   Возвращает false
251 Если (!Helpers::ConvertTransportForDevice(Device->GetCard(), DeviceOption.DeviceIndex, SyncOption.TransportType, DesiredVideoFormat))
253   Возвращает false
256 Объявляет — const bool bRegisteredAsInput = !SyncOption.bOutput;
257 Объявляет — constexpr bool bConnectChannel = false;
258 Объявляет — constexpr bool bAsOwner = false;
259 Объявляет — constexpr bool bAsGenlock = true;
260 Объявляет — const EPixelFormat DefaultPixelFormat = EPixelFormat::PF_8BIT_YCBCR;
261 Если (!InCommandList.RegisterChannel(SyncOption.TransportType, InputSource, Channel, bRegisteredAsInput, bAsGenlock, bConnectChannel, SyncOption.TimecodeFormat, DefaultPixelFormat, DesiredVideoFormat, bAsOwner, SyncOption.bAutoDetectFormat))
263   Возвращает false
265 Записывает в bRegisterChannel значение true
267 Если (SyncOption.bOutput)
269   Если (!InCommandList.RegisterReference(EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL, Channel))
271     Возвращает false
273   Записывает в bRegisterReference значение true
276 Если (bStopRequested)
278   Возвращает false
281 Если (!Device->WaitForInputOrOutputInterrupt(Channel, 12 * 2))
283   Вызывает UE_LOGF(LogAjaCore, Error, "SyncChannel: Was not able to lock on device %s for channel %d.\n", GetDevice().GetDisplayName().c_str(), uint32_t(Channel) + 1)
284   Возвращает false
287 Если (bStopRequested)
289   Возвращает false
292 Возвращает true
```

<a id="sym-424339"></a>

## AJA::Private::SyncChannelImpl::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 295 · function

```
bool AJA::Private::SyncChannelImpl::WaitForSync()
```

AST · строки 295–352

```
297 Если (!SyncOption.bOutput)
299   Объявляет — std::string FailureReason;
300   Объявляет — const NTV2InputSource Input = Helpers::IsHdmiTransport(SyncOption.TransportType) ? GetNTV2HDMIInputSourceForIndex(Channel) : GetNTV2InputSourceForIndex(Channel);
301   Объявляет — std::optional<NTV2VideoFormat> FoundFormat = Helpers::GetInputVideoFormat(Device->GetCard(), SyncOption.TransportType, Channel, Input, DesiredVideoFormat, false, FailureReason);
303   Если (!FoundFormat.has_value())
305     Вызывает UE_LOGF(LogAjaCore, Error, "Sync: The VideoFormat was invalid for channel %d on device %s. %s\n" , uint32_t(Channel) + 1 , GetDevice().GetDisplayName().c_str() , FailureReason.c_str() )
310     Возвращает false
313   Если (!Helpers::CompareFormats(DesiredVideoFormat, FoundFormat.value(), FailureReason))
315     Если (SyncOption.bAutoDetectFormat)
317       Записывает в DesiredVideoFormat значение FoundFormat.value()
318       Вызывает Device->SetFormat(Channel, FoundFormat.value())
320     Иначе
322       Вызывает UE_LOGF(LogAjaCore, Error, "Sync: The VideoFormat changed for channel %d on device %s. %s\n" , uint32_t(Channel) + 1 , GetDevice().GetDisplayName().c_str() , FailureReason.c_str() )
327       Возвращает false
332 Объявляет — bool bResult = true;
333 Если (SyncOption.bWaitForFrameToBeReady)
335   Записывает в bResult значение Device->WaitForInputFrameReceived(Channel)
337 Иначе
340   Объявляет — const DeviceConnection::EInterruptType InterruptType = ::IsPSF(DesiredVideoFormat) ? DeviceConnection::EInterruptType::InputField : DeviceConnection::EInterruptType::VerticalInterrupt;
341   Записывает в bResult значение Device->WaitForInputOrOutputInterrupt(Channel, 1, InterruptType)
344 Если (!bResult && !SyncOption.bStopOnCardTimeout)
347   Вызывает UE_LOGF(LogAjaCore, Error, "SyncChannel: Was not able to wait for an interrupt signal on device %s for channel %d.\n", GetDevice().GetDisplayName().c_str(), uint32_t(Channel) + 1)
348   Записывает в bResult значение true
351 Возвращает bResult
```

<a id="sym-424340"></a>

## AJA::Private::SyncChannelImpl::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 354 · function

```
bool AJA::Private::SyncChannelImpl::GetTimecode(FTimecode & OutTimecode)
```

AST · строки 354–376

```
356 Если (!SyncOption.bOutput)
358   Объявляет — uint32_t ReadBackIn;
359   Если (SyncOption.TimecodeFormat != ETimecodeFormat::TCF_None && !bHaveTimecodeIssue)
361     Вызывает AJA_CHECK(GetDevice().GetInputFrame(Channel, ReadBackIn))
362     Обновляет ReadBackIn операцией ^= с 1
364     Объявляет — FTimecode NewTimecode;
365     Объявляет — constexpr bool bLogError = true;
366     Записывает в bHaveTimecodeIssue значение !Helpers::GetTimecode(Device->GetCard(), Channel, DesiredVideoFormat, ReadBackIn, SyncOption.TimecodeFormat, bLogError, NewTimecode)
368     Записывает в OutTimecode значение Helpers::AdjustTimecodeForUE(Device->GetCard(), Channel, DesiredVideoFormat, NewTimecode, PreviousTimecode, PreviousVerticalInterruptCount)
369     Записывает в PreviousTimecode значение NewTimecode
371     Возвращает !bHaveTimecodeIssue
375 Возвращает false
```

<a id="sym-424341"></a>

## AJA::Private::SyncChannelImpl::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 378 · function

```
bool AJA::Private::SyncChannelImpl::GetSyncCount(uint32_t & OutCount) const
```

AST · строки 378–388

```
380 Если (!SyncOption.bOutput)
382   Возвращает Device->GetCard()->GetInputVerticalInterruptCount(OutCount, Channel)
384 Иначе
386   Возвращает Device->GetCard()->GetOutputVerticalInterruptCount(OutCount, Channel)
```

<a id="sym-424342"></a>

## AJA::Private::SyncChannelImpl::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.cpp, строка 390 · function

```
bool AJA::Private::SyncChannelImpl::GetVideoFormat(NTV2VideoFormat & OutVideoFormat)
```

AST · строки 390–424

```
393 Если (SyncOption.bOutput)
395   Записывает в OutVideoFormat значение Device->GetCard()->GetReferenceVideoFormat()
396   Возвращает OutVideoFormat != NTV2_FORMAT_UNKNOWN
401 Объявляет — std::string FailureReason;
402 Объявляет — NTV2InputSource LocalInputSource;
404 Если (Helpers::IsHdmiTransport(SyncOption.TransportType))
406   Записывает в LocalInputSource значение GetNTV2HDMIInputSourceForIndex(Channel)
408 Иначе
410   Записывает в LocalInputSource значение GetNTV2InputSourceForIndex(Channel)
413 Объявляет — constexpr bool bSetSDIConversion = false;
415 Возвращает Helpers::GetInputVideoFormat( Device->GetCard(), SyncOption.TransportType, Channel, LocalInputSource, DesiredVideoFormat, OutVideoFormat, bSetSDIConversion, FailureReason)
```

<a id="sym-424343"></a>

## AJA::Private::SyncChannel::SyncChannel

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 24 · prototype

```
AJA::Private::SyncChannel::SyncChannel()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-424344"></a>

## AJA::Private::SyncChannel::SyncChannel

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 25 · prototype

```
AJA::Private::SyncChannel::SyncChannel(const SyncChannel &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424345"></a>

## AJA::Private::SyncChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 26 · prototype

```
SyncChannel & AJA::Private::SyncChannel::operator =(const SyncChannel &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424346"></a>

## AJA::Private::SyncChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 28 · prototype

```
bool AJA::Private::SyncChannel::Initialize(const AJADeviceOptions & InDevice,const AJASyncChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424321)

<a id="sym-424347"></a>

## AJA::Private::SyncChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 29 · prototype

```
void AJA::Private::SyncChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424322)

<a id="sym-424348"></a>

## AJA::Private::SyncChannel::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 31 · prototype

```
bool AJA::Private::SyncChannel::WaitForSync()
```

[Разбор связанной реализации](symbols-0425.md#sym-424323)

<a id="sym-424349"></a>

## AJA::Private::SyncChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 32 · prototype

```
bool AJA::Private::SyncChannel::GetTimecode(FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424324)

<a id="sym-424350"></a>

## AJA::Private::SyncChannel::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 33 · prototype

```
bool AJA::Private::SyncChannel::GetSyncCount(uint32_t & OutCount) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424325)

<a id="sym-424351"></a>

## AJA::Private::SyncChannel::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 34 · prototype

```
bool AJA::Private::SyncChannel::GetVideoFormat(NTV2VideoFormat & OutVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424326)

<a id="sym-424352"></a>

## AJA::Private::SyncChannelInitialize_DeviceCommand::SyncChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 46 · prototype

```
AJA::Private::SyncChannelInitialize_DeviceCommand::SyncChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<SyncChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424327)

<a id="sym-424353"></a>

## AJA::Private::SyncChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 48 · prototype

```
void AJA::Private::SyncChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424328)

<a id="sym-424354"></a>

## AJA::Private::SyncChannelUninitialize_DeviceCommand::SyncChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 57 · prototype

```
AJA::Private::SyncChannelUninitialize_DeviceCommand::SyncChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<SyncChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424329)

<a id="sym-424355"></a>

## AJA::Private::SyncChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 59 · prototype

```
void AJA::Private::SyncChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424330)

<a id="sym-424356"></a>

## AJA::Private::SyncChannelImpl::SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 70 · prototype

```
AJA::Private::SyncChannelImpl::SyncChannelImpl()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424357"></a>

## AJA::Private::SyncChannelImpl::SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 71 · prototype

```
AJA::Private::SyncChannelImpl::SyncChannelImpl(const AJADeviceOptions & InDevice,const AJASyncChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424331)

<a id="sym-424358"></a>

## AJA::Private::SyncChannelImpl::SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 72 · prototype

```
AJA::Private::SyncChannelImpl::SyncChannelImpl(const SyncChannelImpl &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424359"></a>

## AJA::Private::SyncChannelImpl::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 73 · prototype

```
SyncChannelImpl & AJA::Private::SyncChannelImpl::operator =(const SyncChannelImpl &)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424360"></a>

## AJA::Private::SyncChannelImpl::~SyncChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 74 · prototype

```
AJA::Private::SyncChannelImpl::~SyncChannelImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424332)

<a id="sym-424361"></a>

## AJA::Private::SyncChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 76 · prototype

```
bool AJA::Private::SyncChannelImpl::CanInitialize() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424333)

<a id="sym-424362"></a>

## AJA::Private::SyncChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 77 · prototype

```
bool AJA::Private::SyncChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424334)

<a id="sym-424363"></a>

## AJA::Private::SyncChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 78 · prototype

```
void AJA::Private::SyncChannelImpl::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424335)

<a id="sym-424364"></a>

## AJA::Private::SyncChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 79 · prototype

```
void AJA::Private::SyncChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424336)

<a id="sym-424365"></a>

## AJA::Private::SyncChannelImpl::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 81 · prototype

```
bool AJA::Private::SyncChannelImpl::WaitForSync()
```

[Разбор связанной реализации](symbols-0425.md#sym-424339)

<a id="sym-424366"></a>

## AJA::Private::SyncChannelImpl::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 82 · prototype

```
bool AJA::Private::SyncChannelImpl::GetTimecode(FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424340)

<a id="sym-424367"></a>

## AJA::Private::SyncChannelImpl::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 83 · prototype

```
bool AJA::Private::SyncChannelImpl::GetSyncCount(uint32_t & OutCount) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424341)

<a id="sym-424368"></a>

## AJA::Private::SyncChannelImpl::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 84 · prototype

```
bool AJA::Private::SyncChannelImpl::GetVideoFormat(NTV2VideoFormat & OutVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424342)

<a id="sym-424369"></a>

## AJA::Private::SyncChannelImpl::GetDevice

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 87 · function

```
CNTV2Card & AJA::Private::SyncChannelImpl::GetDevice()
```

Границы Ctags · строки 87–87

```
87 Возвращает *Device->GetCard()
```

<a id="sym-424370"></a>

## AJA::Private::SyncChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 113 · prototype

```
bool AJA::Private::SyncChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424338)

<a id="sym-424371"></a>

## AJA::Private::SyncChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/SyncChannel.h, строка 114 · prototype

```
void AJA::Private::SyncChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424337)

<a id="sym-424372"></a>

## AJA::Private::ThreadSafeQueue::Push

Plugins/Media/AjaMedia/Source/Aja/Private/ThreadSafeQueue.h, строка 19 · function

```
void AJA::Private::ThreadSafeQueue::Push(const T & InValue)
```

AST · строки 19–23

```
21 Объявляет — AJAAutoLock AutoLock(&Lock);
22 Вызывает List.push_back(InValue)
```

<a id="sym-424373"></a>

## AJA::Private::ThreadSafeQueue::Pop

Plugins/Media/AjaMedia/Source/Aja/Private/ThreadSafeQueue.h, строка 25 · function

```
bool AJA::Private::ThreadSafeQueue::Pop(T & OutValue)
```

AST · строки 25–35

```
27 Объявляет — AJAAutoLock AutoLock(&Lock);
28 Если (!List.empty())
30   Записывает в OutValue значение List.front()
31   Вызывает List.erase(List.begin())
32   Возвращает true
34 Возвращает false
```

<a id="sym-424374"></a>

## AJA::Private::ThreadSafeQueue::Erase

Plugins/Media/AjaMedia/Source/Aja/Private/ThreadSafeQueue.h, строка 37 · function

```
void AJA::Private::ThreadSafeQueue::Erase(const T & InValue)
```

AST · строки 37–45

```
39 Объявляет — AJAAutoLock AutoLock(&Lock);
40 Объявляет — auto Found = std::find(List.begin(), List.end(), InValue);
41 Если (Found != List.end())
43   Вызывает List.erase(Found)
```

<a id="sym-424375"></a>

## AJA::Private::ThreadSafeQueue::Size

Plugins/Media/AjaMedia/Source/Aja/Private/ThreadSafeQueue.h, строка 47 · function

```
size_t AJA::Private::ThreadSafeQueue::Size() const
```

Возвращает результат List.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает List.size()
```

<a id="sym-424376"></a>

## AJA::Private::TimecodeChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 14 · function

```
bool AJA::Private::TimecodeChannel::Initialize(const AJADeviceOptions & InDeviceOption,const AJATimecodeChannelOptions & InTimecodeOptions)
```

AST · строки 14–29

```
16 Вызывает Uninitialize()
17 Вызывает TimecodeImplementation.reset(new TimecodeChannelImpl(InDeviceOption, InTimecodeOptions))
19 Объявляет — bool bResult = TimecodeImplementation->CanInitialize();
20 Если (bResult)
22   Записывает в Device значение DeviceCache::GetDevice(InDeviceOption)
23   Объявляет — std::shared_ptr<TimecodeChannelInitialize_DeviceCommand> SharedCommand(new TimecodeChannelInitialize_DeviceCommand(Device, TimecodeImplementation));
24   Записывает в InitializeCommand значение SharedCommand
25   Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
28 Возвращает bResult
```

<a id="sym-424377"></a>

## AJA::Private::TimecodeChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 31 · function

```
void AJA::Private::TimecodeChannel::Uninitialize()
```

AST · строки 31–54

```
33 Если (TimecodeImplementation)
35   Объявляет — std::shared_ptr<TimecodeChannelInitialize_DeviceCommand> SharedCommand = InitializeCommand.lock();
36   Если (SharedCommand && Device)
38     Вызывает Device->RemoveCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
41   Вызывает TimecodeImplementation->Uninitialize()
43   Если (Device)
45     Объявляет — std::shared_ptr<TimecodeChannelUninitialize_DeviceCommand> UninitializeCommand;
46     Вызывает UninitializeCommand.reset(new TimecodeChannelUninitialize_DeviceCommand(Device, TimecodeImplementation))
47     Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(UninitializeCommand))
51 Вызывает InitializeCommand.reset()
52 Вызывает TimecodeImplementation.reset()
53 Вызывает Device.reset()
```

<a id="sym-424378"></a>

## AJA::Private::TimecodeChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 56 · function

```
bool AJA::Private::TimecodeChannel::GetTimecode(FTimecode & OutTimecode)
```

AST · строки 56–63

```
58 Если (TimecodeImplementation)
60   Возвращает TimecodeImplementation->GetTimecode(OutTimecode)
62 Возвращает false
```

<a id="sym-424379"></a>

## AJA::Private::TimecodeChannelInitialize_DeviceCommand::TimecodeChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 67 · function

```
AJA::Private::TimecodeChannelInitialize_DeviceCommand::TimecodeChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<TimecodeChannelImpl> & InChannel)
```

AST · строки 67–70

```
68 Инициализирует — : DeviceCommand(InConnection) , TimecodeImplementation(InChannel)
70 Пустое тело функции.
```

<a id="sym-424380"></a>

## AJA::Private::TimecodeChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 72 · function

```
void AJA::Private::TimecodeChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 72–83

```
74 Объявляет — std::shared_ptr<TimecodeChannelImpl> Shared = TimecodeImplementation.lock();
75 Если (Shared)
77   Если (!Shared->Thread_Initialize(InCommandList))
79     Вызывает Shared->Thread_Destroy(InCommandList)
82 Вызывает TimecodeImplementation.reset()
```

<a id="sym-424381"></a>

## AJA::Private::TimecodeChannelUninitialize_DeviceCommand::TimecodeChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 87 · function

```
AJA::Private::TimecodeChannelUninitialize_DeviceCommand::TimecodeChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<TimecodeChannelImpl> & InChannel)
```

AST · строки 87–90

```
88 Инициализирует — : DeviceCommand(InConnection) , TimecodeImplementation(InChannel)
90 Пустое тело функции.
```

<a id="sym-424382"></a>

## AJA::Private::TimecodeChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 92 · function

```
void AJA::Private::TimecodeChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 92–97

```
95 Вызывает TimecodeImplementation->Thread_Destroy(InCommandList)
96 Вызывает TimecodeImplementation.reset()
```

<a id="sym-424383"></a>

## AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 101 · function

```
AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl(const AJADeviceOptions & InDevice,const AJATimecodeChannelOptions & InOptions)
```

AST · строки 101–126

```
102 Инициализирует — : DeviceOption(InDevice) , TimecodeOption(InOptions) //, Card(nullptr) , Channel(NTV2Channel::NTV2_CHANNEL_INVALID) , DesiredVideoFormat(NTV2VideoFormat::NTV2_FORMAT_UNKNOWN) , bRegisteredDedicatedLTC(false) , bRegisteredReferenceLTC(false) , bRegisteredChannel(false) , bHaveTimecodeIssue(false) , PreviousVerticalInterruptCount(0) , bStopRequested(false)
114 Если (!TimecodeOption.bUseDedicatedPin)
116   Если (InOptions.ChannelIndex > NTV2_MAX_NUM_CHANNELS || InOptions.ChannelIndex < 1)
118     Вызывает UE_LOGF(LogAjaCore, Error, "SyncChannel: The port index '%d' is invalid.\n", InOptions.ChannelIndex)
120   Иначе
122     Записывает в Channel значение (NTV2Channel)(InOptions.ChannelIndex - 1)
123     Записывает в InputSource значение GetNTV2InputSourceForIndex(Channel, Helpers::IsHdmiTransport(InOptions.TransportType) ? NTV2_INPUTSOURCES_HDMI : NTV2_INPUTSOURCES_SDI)
```

<a id="sym-424384"></a>

## AJA::Private::TimecodeChannelImpl::~TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 128 · function

```
AJA::Private::TimecodeChannelImpl::~TimecodeChannelImpl()
```

AST · строки 128–131

```
129 Пустое тело функции.
```

<a id="sym-424385"></a>

## AJA::Private::TimecodeChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 133 · function

```
bool AJA::Private::TimecodeChannelImpl::CanInitialize() const
```

AST · строки 133–136

```
135 Возвращает TimecodeOption.bUseDedicatedPin || (Channel != NTV2_CHANNEL_INVALID)
```

<a id="sym-424386"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 138 · function

```
bool AJA::Private::TimecodeChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

AST · строки 138–143

```
140 Объявляет — bool bResult = Thread_Configure(InCommandList);
141 Вызывает Thread_OnInitializationCompleted(bResult)
142 Возвращает bResult
```

<a id="sym-424387"></a>

## AJA::Private::TimecodeChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 145 · function

```
void AJA::Private::TimecodeChannelImpl::Uninitialize()
```

AST · строки 145–150

```
147 Объявляет — AJAAutoLock AutoLock(&Lock);
148 Записывает в TimecodeOption.CallbackInterface значение nullptr
149 Записывает в bStopRequested значение true
```

<a id="sym-424388"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 152 · function

```
void AJA::Private::TimecodeChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 152–175

```
154 Если (Device)
156   Если (bRegisteredChannel)
158     Объявляет — const bool bAsOwner = false;
159     Вызывает InCommandList.UnregisterChannel(Channel, bAsOwner)
162   Если (bRegisteredDedicatedLTC)
164     Вызывает InCommandList.UnregisterAnalogLtc(bRegisteredReferenceLTC)
170 Вызывает Device.reset()
172 Записывает в bRegisteredReferenceLTC значение false
173 Записывает в bRegisteredChannel значение false
174 Операция — bRegisteredDedicatedLTC
```

<a id="sym-424389"></a>

## AJA::Private::TimecodeChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 177 · function

```
void AJA::Private::TimecodeChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

AST · строки 177–184

```
179 Объявляет — AJAAutoLock AutoLock(&Lock);
180 Если (TimecodeOption.CallbackInterface && !bStopRequested)
182   Вызывает TimecodeOption.CallbackInterface->OnInitializationCompleted(bSucceed)
```

<a id="sym-424390"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 186 · function

```
bool AJA::Private::TimecodeChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

AST · строки 186–286

```
188 Если (bStopRequested)
190   Возвращает false
192 Если (!CanInitialize())
194   Возвращает false
197 Вызывает assert(Device == nullptr)
198 Записывает в Device значение DeviceCache::GetDevice(DeviceOption)
199 Если (Device == nullptr)
201   Возвращает false
204 Если (bStopRequested)
206   Возвращает false
216 Если (bStopRequested)
218   Возвращает false
221 Если (TimecodeOption.bUseDedicatedPin)
224   Объявляет — EAnalogLTCSource LtcSource = EAnalogLTCSource::LTC1;
225   Выбор ветви — switch (TimecodeOption.LTCSourceIndex)
227     Ветка 1
227       Записывает в LtcSource значение EAnalogLTCSource::LTC1
227       Выходит из ближайшего цикла или switch — break;
228     Ветка 2
228       Записывает в LtcSource значение EAnalogLTCSource::LTC2
228       Выходит из ближайшего цикла или switch — break;
229     Ветка default
230       Вызывает UE_LOGF(LogAjaCore, Error, "TimecodeChannel: The LTC source Index is invalid on device %s.\n", GetDevice().GetDisplayName().c_str())
231       Возвращает false
234   Если (!InCommandList.RegisterAnalogLtc(LtcSource, Helpers::ConvertToFrameRate(TimecodeOption.LTCFrameRateNumerator, TimecodeOption.LTCFrameRateDenominator), TimecodeOption.bReadTimecodeFromReferenceIn))
236     Возвращает false
238   Записывает в bRegisteredDedicatedLTC значение true
239   Записывает в bRegisteredReferenceLTC значение TimecodeOption.bReadTimecodeFromReferenceIn
241 Иначе
243   Записывает в bRegisteredDedicatedLTC значение false
245   Если (!Helpers::TryVideoFormatIndexToNTV2VideoFormat(TimecodeOption.VideoFormatIndex, DesiredVideoFormat))
247     Вызывает UE_LOGF(LogAjaCore, Error, "TimecodeChannel: The expected video format is invalid for %d.\n", uint32_t(Channel) + 1)
248     Возвращает false
251   Если (!Helpers::ConvertTransportForDevice(Device->GetCard(), DeviceOption.DeviceIndex, TimecodeOption.TransportType, DesiredVideoFormat))
253     Возвращает false
256   Объявляет — constexpr bool bRegisteredAsInput = true;
257   Объявляет — constexpr bool bConnectChannel = false;
258   Объявляет — constexpr bool bAsOwner = false;
259   Объявляет — constexpr bool bAsGenlock = false;
261   Объявляет — const EPixelFormat DefaultPixelFormat = EPixelFormat::PF_8BIT_YCBCR;
262   Если (!InCommandList.RegisterChannel(TimecodeOption.TransportType, InputSource, Channel, bRegisteredAsInput, bAsGenlock, bConnectChannel, TimecodeOption.TimecodeFormat, DefaultPixelFormat, DesiredVideoFormat, bAsOwner, TimecodeOption.bAutoDetectFormat))
264     Возвращает false
266   Записывает в bRegisteredChannel значение true
268   Если (bStopRequested)
270     Возвращает false
273   Если (!Device->WaitForInputOrOutputInterrupt(Channel, 12 * 2))
275     Вызывает UE_LOGF(LogAjaCore, Error, "TimecodeChannel: Was not able to lock on device %s for channel %d.\n", GetDevice().GetDisplayName().c_str(), uint32_t(Channel) + 1)
276     Возвращает false
280 Если (bStopRequested)
282   Возвращает false
285 Возвращает true
```

<a id="sym-424391"></a>

## AJA::Private::TimecodeChannelImpl::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.cpp, строка 288 · function

```
bool AJA::Private::TimecodeChannelImpl::GetTimecode(FTimecode & OutTimecode)
```

AST · строки 288–325

```
290 Если (std::chrono::system_clock::now() - LastLogTime > SecondsBetweenLogs)
292   Записывает в bLogTimecodeError значение true
295 Если (!bHaveTimecodeIssue)
297   Если (TimecodeOption.bUseDedicatedPin)
300     Записывает в bHaveTimecodeIssue значение !Helpers::GetTimecode(Device->GetCard(), TimecodeOption.LTCSourceIndex == 1 ? EAnalogLTCSource::LTC1 : EAnalogLTCSource::LTC2, NTV2VideoFormat::NTV2_FORMAT_UNKNOWN, bLogTimecodeError, OutTimecode)
301     Возвращает !bHaveTimecodeIssue
303   Иначе
303     Если (TimecodeOption.TimecodeFormat != ETimecodeFormat::TCF_None)
305       Объявляет — uint32_t ReadBackIn;
306       Вызывает AJA_CHECK(GetDevice().GetInputFrame(Channel, ReadBackIn))
307       Обновляет ReadBackIn операцией ^= с 1
309       Объявляет — FTimecode NewTimecode;
310       Записывает в bHaveTimecodeIssue значение !Helpers::GetTimecode(Device->GetCard(), Channel, DesiredVideoFormat, ReadBackIn, TimecodeOption.TimecodeFormat, bLogTimecodeError, NewTimecode)
312       Записывает в OutTimecode значение Helpers::AdjustTimecodeForUE(Device->GetCard(), Channel, DesiredVideoFormat, NewTimecode, PreviousTimecode, PreviousVerticalInterruptCount)
313       Записывает в PreviousTimecode значение NewTimecode
315       Возвращает !bHaveTimecodeIssue
319 Если (bHaveTimecodeIssue)
321   Записывает в LastLogTime значение std::chrono::system_clock::now()
324 Возвращает bHaveTimecodeIssue
```

<a id="sym-424392"></a>

## AJA::Private::TimecodeChannel::TimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 26 · prototype

```
AJA::Private::TimecodeChannel::TimecodeChannel()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-424393"></a>

## AJA::Private::TimecodeChannel::TimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 27 · prototype

```
AJA::Private::TimecodeChannel::TimecodeChannel(const TimecodeChannel &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424394"></a>

## AJA::Private::TimecodeChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 28 · prototype

```
TimecodeChannel & AJA::Private::TimecodeChannel::operator =(const TimecodeChannel &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424395"></a>

## AJA::Private::TimecodeChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 30 · prototype

```
bool AJA::Private::TimecodeChannel::Initialize(const AJADeviceOptions & InDevice,const AJATimecodeChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424376)

<a id="sym-424396"></a>

## AJA::Private::TimecodeChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 31 · prototype

```
void AJA::Private::TimecodeChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424377)

<a id="sym-424397"></a>

## AJA::Private::TimecodeChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 33 · prototype

```
bool AJA::Private::TimecodeChannel::GetTimecode(FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424378)

<a id="sym-424398"></a>

## AJA::Private::TimecodeChannelInitialize_DeviceCommand::TimecodeChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 45 · prototype

```
AJA::Private::TimecodeChannelInitialize_DeviceCommand::TimecodeChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<TimecodeChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424379)

<a id="sym-424399"></a>

## AJA::Private::TimecodeChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 47 · prototype

```
void AJA::Private::TimecodeChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424380)

<a id="sym-424400"></a>

## AJA::Private::TimecodeChannelUninitialize_DeviceCommand::TimecodeChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 56 · prototype

```
AJA::Private::TimecodeChannelUninitialize_DeviceCommand::TimecodeChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<TimecodeChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0425.md#sym-424381)

<a id="sym-424401"></a>

## AJA::Private::TimecodeChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 58 · prototype

```
void AJA::Private::TimecodeChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424382)

<a id="sym-424402"></a>

## AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 69 · prototype

```
AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424403"></a>

## AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 70 · prototype

```
AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl(const AJADeviceOptions & InDevice,const AJATimecodeChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424383)

<a id="sym-424404"></a>

## AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 71 · prototype

```
AJA::Private::TimecodeChannelImpl::TimecodeChannelImpl(const TimecodeChannelImpl &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424405"></a>

## AJA::Private::TimecodeChannelImpl::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 72 · prototype

```
TimecodeChannelImpl & AJA::Private::TimecodeChannelImpl::operator =(const TimecodeChannelImpl &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424406"></a>

## AJA::Private::TimecodeChannelImpl::~TimecodeChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 73 · prototype

```
AJA::Private::TimecodeChannelImpl::~TimecodeChannelImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424384)

<a id="sym-424407"></a>

## AJA::Private::TimecodeChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 75 · prototype

```
bool AJA::Private::TimecodeChannelImpl::CanInitialize() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424385)

<a id="sym-424408"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 76 · prototype

```
bool AJA::Private::TimecodeChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424386)

<a id="sym-424409"></a>

## AJA::Private::TimecodeChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 77 · prototype

```
void AJA::Private::TimecodeChannelImpl::Uninitialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424387)

<a id="sym-424410"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 78 · prototype

```
void AJA::Private::TimecodeChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424388)

<a id="sym-424411"></a>

## AJA::Private::TimecodeChannelImpl::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 80 · prototype

```
bool AJA::Private::TimecodeChannelImpl::GetTimecode(FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424391)

<a id="sym-424412"></a>

## AJA::Private::TimecodeChannelImpl::GetDevice

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 83 · function

```
CNTV2Card & AJA::Private::TimecodeChannelImpl::GetDevice()
```

Границы Ctags · строки 83–83

```
83 Возвращает *Device->GetCard()
```

<a id="sym-424413"></a>

## AJA::Private::TimecodeChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 108 · prototype

```
bool AJA::Private::TimecodeChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0425.md#sym-424390)

<a id="sym-424414"></a>

## AJA::Private::TimecodeChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/TimecodeChannel.h, строка 109 · prototype

```
void AJA::Private::TimecodeChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424389)

<a id="sym-424415"></a>

## AJA::Private::VideoFormatsScanner::VideoFormatsScanner

Plugins/Media/AjaMedia/Source/Aja/Private/VideoFormats.cpp, строка 13 · function

```
AJA::Private::VideoFormatsScanner::VideoFormatsScanner(int32_t InDeviceId)
```

AST · строки 13–29

```
15 Объявляет — std::unique_ptr<CNTV2DeviceScanner> Scanner = std::make_unique<CNTV2DeviceScanner>();
16 Если (InDeviceId < Scanner->GetNumDevices())
18   Объявляет — NTV2DeviceInfo DeviceInfo;
19   Вызывает Scanner->GetDeviceInfo(InDeviceId, DeviceInfo, true)
21   Объявляет — NTV2VideoFormatSet SetFormats;
22   Вызывает ::NTV2DeviceGetSupportedVideoFormats(DeviceInfo.deviceID, SetFormats)
24   Перебор — for (const NTV2VideoFormat Format : SetFormats)
26     Вызывает FormatList.emplace_back(GetVideoFormat(Format))
```

<a id="sym-424416"></a>

## AJA::Private::VideoFormatsScanner::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/VideoFormats.cpp, строка 31 · function

```
AJAVideoFormats::VideoFormatDescriptor AJA::Private::VideoFormatsScanner::GetVideoFormat(FAJAVideoFormat InAjaVideoFormat)
```

AST · строки 31–82

```
33 Объявляет — NTV2VideoFormat AjaVideoFormat = static_cast<NTV2VideoFormat>(InAjaVideoFormat);
34 Если (!NTV2_IS_VALID_VIDEO_FORMAT(AjaVideoFormat))
36   Возвращает AJAVideoFormats::VideoFormatDescriptor()
39 Объявляет — AJAVideoFormats::VideoFormatDescriptor NewFormat;
40 Записывает в NewFormat.VideoFormatIndex значение AjaVideoFormat
41 Вызывает ::GetFramesPerSecond(::GetNTV2FrameRateFromVideoFormat(AjaVideoFormat), NewFormat.FrameRateNumerator, NewFormat.FrameRateDenominator)
42 Записывает в NewFormat.ResolutionWidth значение ::GetDisplayWidth(AjaVideoFormat)
43 Записывает в NewFormat.ResolutionHeight значение ::GetDisplayHeight(AjaVideoFormat)
44 Записывает в NewFormat.bIsProgressiveStandard значение ::IsProgressiveTransport(AjaVideoFormat)
45 Записывает в NewFormat.bIsInterlacedStandard значение !::IsProgressivePicture(AjaVideoFormat)
46 Записывает в NewFormat.bIsPsfStandard значение ::IsPSF(AjaVideoFormat)
47 Записывает в NewFormat.bIsVideoFormatA значение ::IsVideoFormatA(AjaVideoFormat)
48 Записывает в NewFormat.bIsVideoFormatB значение ::IsVideoFormatB(AjaVideoFormat)
49 Записывает в NewFormat.bIs372DualLink значение NTV2_IS_372_DUALLINK_FORMAT(AjaVideoFormat)
50 Записывает в NewFormat.bIsSD значение NTV2_IS_SD_VIDEO_FORMAT(AjaVideoFormat)
51 Записывает в NewFormat.bIsHD значение NTV2_IS_HD_VIDEO_FORMAT(AjaVideoFormat)
52 Записывает в NewFormat.bIs2K значение ::Is2KFormat(AjaVideoFormat)
53 Записывает в NewFormat.bIs4K значение ::Is4KFormat(AjaVideoFormat)
54 Записывает в NewFormat.bIsValid значение true
57 Если (NewFormat.bIs372DualLink)
59   Выбор ветви — switch (InAjaVideoFormat)
61     Ветка NTV2_FORMAT_1080p_5000_B
62     Ветка NTV2_FORMAT_1080p_2K_5000_B
63       Вызывает ::GetFramesPerSecond(NTV2_FRAMERATE_5000, NewFormat.FrameRateNumerator, NewFormat.FrameRateDenominator)
64       Выходит из ближайшего цикла или switch — break;
65     Ветка NTV2_FORMAT_1080p_5994_B
66     Ветка NTV2_FORMAT_1080p_2K_5994_B
67       Вызывает ::GetFramesPerSecond(NTV2_FRAMERATE_5994, NewFormat.FrameRateNumerator, NewFormat.FrameRateDenominator)
68       Выходит из ближайшего цикла или switch — break;
69     Ветка NTV2_FORMAT_1080p_6000_B
70     Ветка NTV2_FORMAT_1080p_2K_6000_B
71       Вызывает ::GetFramesPerSecond(NTV2_FRAMERATE_6000, NewFormat.FrameRateNumerator, NewFormat.FrameRateDenominator)
72       Выходит из ближайшего цикла или switch — break;
73     Ветка NTV2_FORMAT_1080p_2K_4800_B
74     Ветка NTV2_FORMAT_1080p_2K_4795_B
75       Выходит из ближайшего цикла или switch — break;
76     Ветка default
77       Вызывает AJA_CHECK(false)
81 Возвращает NewFormat
```

<a id="sym-424417"></a>

## AJA::Private::VideoFormatsScanner::VideoFormatsScanner

Plugins/Media/AjaMedia/Source/Aja/Private/VideoFormats.h, строка 19 · prototype

```
AJA::Private::VideoFormatsScanner::VideoFormatsScanner(int32_t InDeviceId)
```

[Разбор связанной реализации](symbols-0425.md#sym-424415)

<a id="sym-424418"></a>

## AJA::Private::VideoFormatsScanner::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/VideoFormats.h, строка 21 · prototype

```
AJAVideoFormats::VideoFormatDescriptor AJA::Private::VideoFormatsScanner::GetVideoFormat(FAJAVideoFormat InAjaVideoFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424416)

<a id="sym-424419"></a>

## AJA::FTimecode::FTimecode

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 62 · prototype

```
AJA::FTimecode::FTimecode()
```

[Разбор связанной реализации](symbols-0424.md#sym-423778)

<a id="sym-424420"></a>

## AJA::FTimecode::operator ==

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 63 · prototype

```
bool AJA::FTimecode::operator ==(const FTimecode & Other) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423779)

<a id="sym-424421"></a>

## AJA::AJADeviceScanner::AJADeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 129 · prototype

```
AJA::AJADeviceScanner::AJADeviceScanner()
```

[Разбор связанной реализации](symbols-0424.md#sym-423782)

<a id="sym-424422"></a>

## AJA::AJADeviceScanner::~AJADeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 130 · prototype

```
AJA::AJADeviceScanner::~AJADeviceScanner()
```

[Разбор связанной реализации](symbols-0424.md#sym-423783)

<a id="sym-424423"></a>

## AJA::AJADeviceScanner::AJADeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 132 · prototype

```
AJA::AJADeviceScanner::AJADeviceScanner(const AJADeviceScanner &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424424"></a>

## AJA::AJADeviceScanner::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 133 · prototype

```
AJADeviceScanner & AJA::AJADeviceScanner::operator =(const AJADeviceScanner &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424425"></a>

## AJA::AJADeviceScanner::GetNumDevices

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 135 · prototype

```
int32_t AJA::AJADeviceScanner::GetNumDevices() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423784)

<a id="sym-424426"></a>

## AJA::AJADeviceScanner::GetDeviceTextId

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 136 · prototype

```
bool AJA::AJADeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,FormatedTextType & OutTextId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-424427"></a>

## AJA::AJADeviceScanner::GetDeviceInfo

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 137 · prototype

```
bool AJA::AJADeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,DeviceInfo & OutDeviceInfo) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423786)

<a id="sym-424428"></a>

## AJA::AJAVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 149 · prototype

```
AJA::AJAVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor()
```

[Разбор связанной реализации](symbols-0424.md#sym-423787)

<a id="sym-424429"></a>

## AJA::AJAVideoFormats::AJAVideoFormats

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 170 · prototype

```
AJA::AJAVideoFormats::AJAVideoFormats(int32_t InDeviceId)
```

[Разбор связанной реализации](symbols-0424.md#sym-423788)

<a id="sym-424430"></a>

## AJA::AJAVideoFormats::~AJAVideoFormats

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 171 · prototype

```
AJA::AJAVideoFormats::~AJAVideoFormats()
```

[Разбор связанной реализации](symbols-0424.md#sym-423789)

<a id="sym-424431"></a>

## AJA::AJAVideoFormats::AJAVideoFormats

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 173 · prototype

```
AJA::AJAVideoFormats::AJAVideoFormats(const AJAVideoFormats &)
```

Явное объявление · строки 173–173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424432"></a>

## AJA::AJAVideoFormats::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 174 · prototype

```
AJAVideoFormats & AJA::AJAVideoFormats::operator =(const AJAVideoFormats &)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424433"></a>

## AJA::AJAVideoFormats::GetNumSupportedFormat

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 176 · prototype

```
int32_t AJA::AJAVideoFormats::GetNumSupportedFormat() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423790)

<a id="sym-424434"></a>

## AJA::AJAVideoFormats::GetSupportedFormat

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 177 · prototype

```
VideoFormatDescriptor AJA::AJAVideoFormats::GetSupportedFormat(int32_t InIndex) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423791)

<a id="sym-424435"></a>

## AJA::AJAVideoFormats::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 178 · prototype

```
VideoFormatDescriptor AJA::AJAVideoFormats::GetVideoFormat(FAJAVideoFormat InVideoFormatIndex)
```

[Разбор связанной реализации](symbols-0424.md#sym-423792)

<a id="sym-424436"></a>

## AJA::AJAVideoFormats::VideoFormatToString

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 179 · prototype

```
std::string AJA::AJAVideoFormats::VideoFormatToString(FAJAVideoFormat InVideoFormatIndex)
```

[Разбор связанной реализации](symbols-0424.md#sym-423793)

<a id="sym-424437"></a>

## AJA::AJAVideoFormats::VideoFormatToString

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 180 · prototype

```
bool AJA::AJAVideoFormats::VideoFormatToString(FAJAVideoFormat InVideoFormatIndex,char * OutCStr,uint32_t MaxLen)
```

[Разбор связанной реализации](symbols-0424.md#sym-423794)

<a id="sym-424438"></a>

## AJA::AJADeviceOptions::AJADeviceOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 190 · function

```
AJA::AJADeviceOptions::AJADeviceOptions(uint32_t InChannelIndex)
```

AST · строки 190–193

```
191 Инициализирует — : DeviceIndex(InChannelIndex) , bWantMultiFormatMode(true)
193 Пустое тело функции.
```

<a id="sym-424439"></a>

## AJA::IAJASyncChannelCallbackInterface::IAJASyncChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 203 · prototype

```
AJA::IAJASyncChannelCallbackInterface::IAJASyncChannelCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423795)

<a id="sym-424440"></a>

## AJA::IAJASyncChannelCallbackInterface::~IAJASyncChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 204 · prototype

```
AJA::IAJASyncChannelCallbackInterface::~IAJASyncChannelCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423796)

<a id="sym-424441"></a>

## AJA::IAJASyncChannelCallbackInterface::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 206 · prototype

```
void AJA::IAJASyncChannelCallbackInterface::OnInitializationCompleted(bool bSucceed)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424442"></a>

## AJA::AJASyncChannelOptions::AJASyncChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 211 · prototype

```
AJA::AJASyncChannelOptions::AJASyncChannelOptions(const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423797)

<a id="sym-424443"></a>

## AJA::AJASyncChannel::AJASyncChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 228 · prototype

```
AJA::AJASyncChannel::AJASyncChannel(AJASyncChannel &)
```

Явное объявление · строки 228–228

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424444"></a>

## AJA::AJASyncChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 229 · prototype

```
AJASyncChannel & AJA::AJASyncChannel::operator =(AJASyncChannel &)
```

Явное объявление · строки 229–229

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424445"></a>

## AJA::AJASyncChannel::AJASyncChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 231 · prototype

```
AJA::AJASyncChannel::AJASyncChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423798)

<a id="sym-424446"></a>

## AJA::AJASyncChannel::~AJASyncChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 232 · prototype

```
AJA::AJASyncChannel::~AJASyncChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423801)

<a id="sym-424447"></a>

## AJA::AJASyncChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 235 · prototype

```
bool AJA::AJASyncChannel::Initialize(const AJADeviceOptions & InDevice,const AJASyncChannelOptions & InOption)
```

[Разбор связанной реализации](symbols-0424.md#sym-423799)

<a id="sym-424448"></a>

## AJA::AJASyncChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 236 · prototype

```
void AJA::AJASyncChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423800)

<a id="sym-424449"></a>

## AJA::AJASyncChannel::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 239 · prototype

```
bool AJA::AJASyncChannel::WaitForSync() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423802)

Комментарий исходника

```
Only available if the initialization succeeded
```

<a id="sym-424450"></a>

## AJA::AJASyncChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 240 · prototype

```
bool AJA::AJASyncChannel::GetTimecode(FTimecode & OutTimecode) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423803)

<a id="sym-424451"></a>

## AJA::AJASyncChannel::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 241 · prototype

```
bool AJA::AJASyncChannel::GetSyncCount(uint32_t & OutCount) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423804)

<a id="sym-424452"></a>

## AJA::AJASyncChannel::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 242 · prototype

```
bool AJA::AJASyncChannel::GetVideoFormat(FAJAVideoFormat & OutVideoFormat)
```

[Разбор связанной реализации](symbols-0424.md#sym-423805)

<a id="sym-424453"></a>

## AJA::IAJATimecodeChannelCallbackInterface::IAJATimecodeChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 252 · prototype

```
AJA::IAJATimecodeChannelCallbackInterface::IAJATimecodeChannelCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423806)

<a id="sym-424454"></a>

## AJA::IAJATimecodeChannelCallbackInterface::~IAJATimecodeChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 253 · prototype

```
AJA::IAJATimecodeChannelCallbackInterface::~IAJATimecodeChannelCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423807)

<a id="sym-424455"></a>

## AJA::IAJATimecodeChannelCallbackInterface::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 255 · prototype

```
void AJA::IAJATimecodeChannelCallbackInterface::OnInitializationCompleted(bool bSucceed)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424456"></a>

## AJA::AJATimecodeChannelOptions::AJATimecodeChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 260 · prototype

```
AJA::AJATimecodeChannelOptions::AJATimecodeChannelOptions(const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423808)

<a id="sym-424457"></a>

## AJA::AJATimecodeChannel::AJATimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 283 · prototype

```
AJA::AJATimecodeChannel::AJATimecodeChannel(AJATimecodeChannel &)
```

Явное объявление · строки 283–283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424458"></a>

## AJA::AJATimecodeChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 284 · prototype

```
AJATimecodeChannel & AJA::AJATimecodeChannel::operator =(AJATimecodeChannel &)
```

Явное объявление · строки 284–284

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424459"></a>

## AJA::AJATimecodeChannel::AJATimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 286 · prototype

```
AJA::AJATimecodeChannel::AJATimecodeChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423809)

<a id="sym-424460"></a>

## AJA::AJATimecodeChannel::~AJATimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 287 · prototype

```
AJA::AJATimecodeChannel::~AJATimecodeChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423812)

<a id="sym-424461"></a>

## AJA::AJATimecodeChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 290 · prototype

```
bool AJA::AJATimecodeChannel::Initialize(const AJADeviceOptions & InDevice,const AJATimecodeChannelOptions & InOption)
```

[Разбор связанной реализации](symbols-0424.md#sym-423810)

<a id="sym-424462"></a>

## AJA::AJATimecodeChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 291 · prototype

```
void AJA::AJATimecodeChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423811)

<a id="sym-424463"></a>

## AJA::AJATimecodeChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 294 · prototype

```
bool AJA::AJATimecodeChannel::GetTimecode(FTimecode & OutTimecode) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423813)

Комментарий исходника

```
Only available if the initialization succeeded
```

<a id="sym-424464"></a>

## AJA::AJAInputFrameData::AJAInputFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 350 · prototype

```
AJA::AJAInputFrameData::AJAInputFrameData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423814)

<a id="sym-424465"></a>

## AJA::AJAOutputFrameData::AJAOutputFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 358 · prototype

```
AJA::AJAOutputFrameData::AJAOutputFrameData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423815)

<a id="sym-424466"></a>

## AJA::AJAAncillaryFrameData::AJAAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 365 · prototype

```
AJA::AJAAncillaryFrameData::AJAAncillaryFrameData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423816)

<a id="sym-424467"></a>

## AJA::AJAAudioFrameData::AJAAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 375 · prototype

```
AJA::AJAAudioFrameData::AJAAudioFrameData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423817)

<a id="sym-424468"></a>

## AJA::AJAVideoFrameData::AJAVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 386 · prototype

```
AJA::AJAVideoFrameData::AJAVideoFrameData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423818)

<a id="sym-424469"></a>

## AJA::AJARequestInputBufferData::AJARequestInputBufferData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 400 · prototype

```
AJA::AJARequestInputBufferData::AJARequestInputBufferData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423819)

<a id="sym-424470"></a>

## AJA::AJARequestedInputBufferData::AJARequestedInputBufferData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 410 · prototype

```
AJA::AJARequestedInputBufferData::AJARequestedInputBufferData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423820)

<a id="sym-424471"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::IAJAInputOutputChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 419 · prototype

```
AJA::IAJAInputOutputChannelCallbackInterface::IAJAInputOutputChannelCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423821)

<a id="sym-424472"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnRequestInputBuffer

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 421 · prototype

```
bool AJA::IAJAInputOutputChannelCallbackInterface::OnRequestInputBuffer(const AJARequestInputBufferData & RequestBuffer,AJARequestedInputBufferData & OutRequestedBuffer)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424473"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 422 · prototype

```
bool AJA::IAJAInputOutputChannelCallbackInterface::OnInputFrameReceived(const AJAInputFrameData & InFrameData,const AJAAncillaryFrameData & InAncillaryFrame,const AJAAudioFrameData & InAudioFrame,const AJAVideoFrameData & InVideoFrame)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424474"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnOutputFrameStarted

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 423 · function

```
void AJA::IAJAInputOutputChannelCallbackInterface::OnOutputFrameStarted()
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-424475"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnOutputFrameCopied

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 424 · prototype

```
bool AJA::IAJAInputOutputChannelCallbackInterface::OnOutputFrameCopied(const AJAOutputFrameData & InFrameData)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424476"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnCompletion

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 425 · prototype

```
void AJA::IAJAInputOutputChannelCallbackInterface::OnCompletion(bool bSucceed)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424477"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::OnFormatChange

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 426 · function

```
void AJA::IAJAInputOutputChannelCallbackInterface::OnFormatChange(FAJAVideoFormat VideoFormat)
```

AST · строки 426–426

```
426 Пустое тело функции.
```

<a id="sym-424478"></a>

## AJA::AJAInputOutputChannelOptions::AJAInputOutputChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 440 · prototype

```
AJA::AJAInputOutputChannelOptions::AJAInputOutputChannelOptions(const TCHAR * DebugName,uint32_t InChannelIndex)
```

[Разбор связанной реализации](symbols-0424.md#sym-423822)

<a id="sym-424479"></a>

## AJA::AJAInputChannel::AJAInputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 488 · prototype

```
AJA::AJAInputChannel::AJAInputChannel(AJAInputChannel &)
```

Явное объявление · строки 488–488

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424480"></a>

## AJA::AJAInputChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 489 · prototype

```
AJAInputChannel & AJA::AJAInputChannel::operator =(AJAInputChannel &)
```

Явное объявление · строки 489–489

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424481"></a>

## AJA::AJAInputChannel::AJAInputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 491 · prototype

```
AJA::AJAInputChannel::AJAInputChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423823)

<a id="sym-424482"></a>

## AJA::AJAInputChannel::~AJAInputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 492 · prototype

```
AJA::AJAInputChannel::~AJAInputChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423826)

<a id="sym-424483"></a>

## AJA::AJAInputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 495 · prototype

```
bool AJA::AJAInputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

[Разбор связанной реализации](symbols-0424.md#sym-423824)

<a id="sym-424484"></a>

## AJA::AJAInputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 496 · prototype

```
void AJA::AJAInputChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423825)

<a id="sym-424485"></a>

## AJA::AJAInputChannel::GetFrameDropCount

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 499 · prototype

```
uint32_t AJA::AJAInputChannel::GetFrameDropCount() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423827)

Комментарий исходника

```
Only available if the initialization succeeded
```

<a id="sym-424486"></a>

## AJA::AJAInputChannel::GetOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 500 · prototype

```
const AJAInputOutputChannelOptions & AJA::AJAInputChannel::GetOptions() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423828)

<a id="sym-424487"></a>

## AJA::AJAInputChannel::GetDeviceOptions

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 501 · prototype

```
const AJADeviceOptions & AJA::AJAInputChannel::GetDeviceOptions() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423829)

<a id="sym-424488"></a>

## AJA::AJAOutputFrameBufferData::AJAOutputFrameBufferData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 511 · prototype

```
AJA::AJAOutputFrameBufferData::AJAOutputFrameBufferData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423830)

<a id="sym-424489"></a>

## AJA::AJAOutputChannel::AJAOutputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 525 · prototype

```
AJA::AJAOutputChannel::AJAOutputChannel(AJAOutputChannel &)
```

Явное объявление · строки 525–525

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424490"></a>

## AJA::AJAOutputChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 526 · prototype

```
AJAOutputChannel & AJA::AJAOutputChannel::operator =(AJAOutputChannel &)
```

Явное объявление · строки 526–526

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424491"></a>

## AJA::AJAOutputChannel::AJAOutputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 528 · prototype

```
AJA::AJAOutputChannel::AJAOutputChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423831)

<a id="sym-424492"></a>

## AJA::AJAOutputChannel::~AJAOutputChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 529 · prototype

```
AJA::AJAOutputChannel::~AJAOutputChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423834)

<a id="sym-424493"></a>

## AJA::AJAOutputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 532 · prototype

```
bool AJA::AJAOutputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

[Разбор связанной реализации](symbols-0424.md#sym-423832)

<a id="sym-424494"></a>

## AJA::AJAOutputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 538 · prototype

```
void AJA::AJAOutputChannel::Uninitialize(TPromise<void> Promise={})
```

[Разбор связанной реализации](symbols-0424.md#sym-423833)

Комментарий исходника

```
Clean up card connections for this channel. (Asynchronous)
@param Promise Used to inform when the uninitialization is complete.
```

<a id="sym-424495"></a>

## AJA::AJAOutputChannel::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 541 · prototype

```
bool AJA::AJAOutputChannel::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AncillaryBuffer,uint32_t AncillaryBufferSize)
```

[Разбор связанной реализации](symbols-0424.md#sym-423835)

Комментарий исходника

```
Set a new buffer that will be copied to the AJA.
```

<a id="sym-424496"></a>

## AJA::AJAOutputChannel::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 542 · prototype

```
bool AJA::AJAOutputChannel::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AudioBuffer,uint32_t AudioBufferSize)
```

[Разбор связанной реализации](symbols-0424.md#sym-423836)

<a id="sym-424497"></a>

## AJA::AJAOutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 543 · prototype

```
bool AJA::AJAOutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * VideoBuffer,uint32_t VideoBufferSize)
```

[Разбор связанной реализации](symbols-0424.md#sym-423837)

<a id="sym-424498"></a>

## AJA::AJAOutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 544 · prototype

```
bool AJA::AJAOutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

[Разбор связанной реализации](symbols-0424.md#sym-423838)

<a id="sym-424499"></a>

## AJA::AJAOutputChannel::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 545 · prototype

```
bool AJA::AJAOutputChannel::DMAWriteAudio(const uint8 * Buffer,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0424.md#sym-423839)

<a id="sym-424500"></a>

## AJA::AJAOutputChannel::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 548 · prototype

```
bool AJA::AJAOutputChannel::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 SourceFrameNumber)
```

[Разбор связанной реализации](symbols-0424.md#sym-423840)

Комментарий исходника

```
Return whether to capture or discard a frame based on its timecode and frame number.
```

<a id="sym-424501"></a>

## AJA::AJAOutputChannel::GetOutputDimension

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 550 · prototype

```
bool AJA::AJAOutputChannel::GetOutputDimension(uint32_t & OutWidth,uint32_t & OutHeight) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423841)

<a id="sym-424502"></a>

## AJA::AJAOutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 551 · prototype

```
int32_t AJA::AJAOutputChannel::GetNumAudioSamplesPerFrame(const AJAOutputFrameBufferData & InFrameData) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423842)

<a id="sym-424503"></a>

## AJA::IAJAAutoDetectCallbackInterface::IAJAAutoDetectCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 562 · prototype

```
AJA::IAJAAutoDetectCallbackInterface::IAJAAutoDetectCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423843)

<a id="sym-424504"></a>

## AJA::IAJAAutoDetectCallbackInterface::~IAJAAutoDetectCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 563 · prototype

```
AJA::IAJAAutoDetectCallbackInterface::~IAJAAutoDetectCallbackInterface()
```

[Разбор связанной реализации](symbols-0424.md#sym-423844)

<a id="sym-424505"></a>

## AJA::IAJAAutoDetectCallbackInterface::OnCompletion

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 565 · prototype

```
void AJA::IAJAAutoDetectCallbackInterface::OnCompletion(bool bSucceed)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424506"></a>

## AJA::AJAAutoDetectChannel::AutoDetectChannelData::AutoDetectChannelData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 575 · prototype

```
AJA::AJAAutoDetectChannel::AutoDetectChannelData::AutoDetectChannelData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423845)

<a id="sym-424507"></a>

## AJA::AJAAutoDetectChannel::AJAAutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 584 · prototype

```
AJA::AJAAutoDetectChannel::AJAAutoDetectChannel(AJAAutoDetectChannel &)
```

Явное объявление · строки 584–584

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424508"></a>

## AJA::AJAAutoDetectChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 585 · prototype

```
AJAAutoDetectChannel & AJA::AJAAutoDetectChannel::operator =(AJAAutoDetectChannel &)
```

Явное объявление · строки 585–585

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424509"></a>

## AJA::AJAAutoDetectChannel::AJAAutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 587 · prototype

```
AJA::AJAAutoDetectChannel::AJAAutoDetectChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423846)

<a id="sym-424510"></a>

## AJA::AJAAutoDetectChannel::~AJAAutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 588 · prototype

```
AJA::AJAAutoDetectChannel::~AJAAutoDetectChannel()
```

[Разбор связанной реализации](symbols-0424.md#sym-423847)

<a id="sym-424511"></a>

## AJA::AJAAutoDetectChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 591 · prototype

```
bool AJA::AJAAutoDetectChannel::Initialize(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

[Разбор связанной реализации](symbols-0424.md#sym-423848)

<a id="sym-424512"></a>

## AJA::AJAAutoDetectChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 592 · prototype

```
void AJA::AJAAutoDetectChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423849)

<a id="sym-424513"></a>

## AJA::AJAAutoDetectChannel::GetNumOfChannelData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 594 · prototype

```
int32_t AJA::AJAAutoDetectChannel::GetNumOfChannelData() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423850)

<a id="sym-424514"></a>

## AJA::AJAAutoDetectChannel::GetChannelData

Plugins/Media/AjaMedia/Source/Aja/Public/AJALib.h, строка 595 · prototype

```
AutoDetectChannelData AJA::AJAAutoDetectChannel::GetChannelData(int32_t Index) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423851)

<a id="sym-424515"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AjaMedia/Source/Aja/Public/AjaCoreModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAjaCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-424516"></a>

## FAja::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.cpp, строка 17 · function

```
bool FAja::Initialize()
```

AST · строки 17–26

```
20 Ветка препроцессора — #if AJAMEDIA_DLL_PLATFORM
21   Записывает в bCanForceAJAUsage значение FParse::Param(FCommandLine::Get(), TEXT("forceajausage"))
22   Возвращает true
23   Ветка препроцессора — #else
24     Возвращает false
```

<a id="sym-424517"></a>

## FAja::IsInitialized

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.cpp, строка 28 · function

```
bool FAja::IsInitialized()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-424518"></a>

## FAja::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.cpp, строка 33 · function

```
void FAja::Shutdown()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-424519"></a>

## FAja::ConvertAJATimecode2Timecode

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.cpp, строка 40 · function

```
FTimecode FAja::ConvertAJATimecode2Timecode(const AJA::FTimecode & InTimecode,const FFrameRate & InFPS)
```

Возвращает результат FTimecode с аргументами InTimecode.Hours, InTimecode.Minutes, InTimecode.Seconds, InTimecode.Frames, InTimecode.bDropFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
42 Возвращает FTimecode(InTimecode.Hours, InTimecode.Minutes, InTimecode.Seconds, InTimecode.Frames, InTimecode.bDropFrame)
```

<a id="sym-424520"></a>

## FAja::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.h, строка 19 · prototype

```
bool FAja::Initialize()
```

[Разбор связанной реализации](symbols-0425.md#sym-424516)

<a id="sym-424521"></a>

## FAja::IsInitialized

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.h, строка 20 · prototype

```
bool FAja::IsInitialized()
```

[Разбор связанной реализации](symbols-0425.md#sym-424517)

<a id="sym-424522"></a>

## FAja::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.h, строка 21 · prototype

```
void FAja::Shutdown()
```

[Разбор связанной реализации](symbols-0425.md#sym-424518)

<a id="sym-424523"></a>

## FAja::ConvertAJATimecode2Timecode

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.h, строка 24 · prototype

```
FTimecode FAja::ConvertAJATimecode2Timecode(const AJA::FTimecode & InTimecode,const FFrameRate & InFPS)
```

[Разбор связанной реализации](symbols-0425.md#sym-424519)

Комментарий исходника

```
Helpers
```

<a id="sym-424524"></a>

## FAja::CanUseAJACard

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/Aja.h, строка 26 · function

```
bool FAja::CanUseAJACard()
```

AST · строки 26–26

```
26 Возвращает (FApp::CanEverRender() || bCanForceAJAUsage)
```

<a id="sym-424525"></a>

## FAjaMediaTimecodeConfiguration::FAjaMediaTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 17 · function

```
FAjaMediaTimecodeConfiguration::FAjaMediaTimecodeConfiguration()
```

AST · строки 17–20

```
18 Инициализирует — : TimecodeFormat(EMediaIOTimecodeFormat::LTC)
19 Пустое тело функции.
```

<a id="sym-424526"></a>

## FAjaMediaTimecodeConfiguration::GetDefault

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 22 · function

```
FAjaMediaTimecodeConfiguration FAjaMediaTimecodeConfiguration::GetDefault()
```

AST · строки 22–27

```
24 Объявляет — FAjaMediaTimecodeConfiguration Result;
25 Записывает в Result.MediaConfiguration значение FAjaDeviceProvider().GetDefaultConfiguration()
26 Возвращает Result
```

<a id="sym-424527"></a>

## FAjaMediaTimecodeConfiguration::IsValid

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 29 · function

```
bool FAjaMediaTimecodeConfiguration::IsValid() const
```

AST · строки 29–32

```
31 Возвращает TimecodeFormat != EMediaIOTimecodeFormat::None && MediaConfiguration.IsValid()
```

<a id="sym-424528"></a>

## FAjaMediaTimecodeConfiguration::operator ==

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 34 · function

```
bool FAjaMediaTimecodeConfiguration::operator ==(const FAjaMediaTimecodeConfiguration & Other) const
```

AST · строки 34–38

```
36 Возвращает MediaConfiguration == Other.MediaConfiguration && TimecodeFormat == Other.TimecodeFormat
```

<a id="sym-424529"></a>

## FAjaMediaTimecodeConfiguration::ToText

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 40 · function

```
FText FAjaMediaTimecodeConfiguration::ToText() const
```

AST · строки 40–61

```
42 Если (IsValid())
44   Объявляет — FText Timecode = LOCTEXT("Invalid", "<Invalid>");
45   Выбор ветви — switch(TimecodeFormat)
47     Ветка EMediaIOTimecodeFormat::LTC
48       Записывает в Timecode значение LOCTEXT("LTCLabel", "LTC")
49       Выходит из ближайшего цикла или switch — break;
50     Ветка EMediaIOTimecodeFormat::VITC
51       Записывает в Timecode значение LOCTEXT("VITCLabel", "VITC")
52       Выходит из ближайшего цикла или switch — break;
55   Возвращает FText::Format(LOCTEXT("MediaTimecodeConfigurationRefText", "{0}/{1}") , FAjaDeviceProvider().ToText(MediaConfiguration) , Timecode )
60 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-424530"></a>

## FAjaMediaTimecodeReference::FAjaMediaTimecodeReference

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 65 · function

```
FAjaMediaTimecodeReference::FAjaMediaTimecodeReference()
```

AST · строки 65–69

```
66 Инициализирует — : LtcIndex(-1) , LtcFrameRate(30, 1)
68 Пустое тело функции.
```

<a id="sym-424531"></a>

## FAjaMediaTimecodeReference::GetDefault

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 71 · function

```
FAjaMediaTimecodeReference FAjaMediaTimecodeReference::GetDefault()
```

AST · строки 71–78

```
73 Объявляет — FAjaMediaTimecodeReference Reference;
74 Записывает в Reference.Device.DeviceIdentifier значение 1
75 Записывает в Reference.LtcIndex значение 1
76 Записывает в Reference.LtcFrameRate значение FFrameRate(30, 1)
77 Возвращает Reference
```

<a id="sym-424532"></a>

## FAjaMediaTimecodeReference::IsValid

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 80 · function

```
bool FAjaMediaTimecodeReference::IsValid() const
```

AST · строки 80–83

```
82 Возвращает LtcIndex > 0 && Device.IsValid()
```

<a id="sym-424533"></a>

## FAjaMediaTimecodeReference::operator ==

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 85 · function

```
bool FAjaMediaTimecodeReference::operator ==(const FAjaMediaTimecodeReference & Other) const
```

AST · строки 85–90

```
87 Возвращает LtcIndex == Other.LtcIndex && Device == Other.Device && LtcFrameRate == Other.LtcFrameRate
```

<a id="sym-424534"></a>

## FAjaMediaTimecodeReference::ToText

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 92 · function

```
FText FAjaMediaTimecodeReference::ToText() const
```

AST · строки 92–105

```
94 Если (IsValid())
96   Возвращает FText::Format(LOCTEXT("MediaTimecodeRefText", "Ref[{0}] {1} [device{2}/{3}]") , FText::AsNumber(LtcIndex) , FText::FromName(Device.DeviceName) , FText::AsNumber(Device.DeviceIdentifier) , LtcFrameRate.ToPrettyText() )
104 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-424535"></a>

## AjaDeviceProvider::ToMediaMode

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 111 · function

```
FMediaIOMode AjaDeviceProvider::ToMediaMode(const AJA::AJAVideoFormats::VideoFormatDescriptor & InDescriptor)
```

AST · строки 111–133

```
113 Объявляет — FMediaIOMode MediaMode;
114 Записывает в MediaMode.Resolution значение FIntPoint(InDescriptor.ResolutionWidth, InDescriptor.ResolutionHeight)
115 Записывает в MediaMode.Standard значение EMediaIOStandardType::Progressive
116 Если (InDescriptor.bIsInterlacedStandard)
118   Записывает в MediaMode.Standard значение EMediaIOStandardType::Interlaced
120 Иначе
120   Если (InDescriptor.bIsPsfStandard)
122     Записывает в MediaMode.Standard значение EMediaIOStandardType::ProgressiveSegmentedFrame
124 Записывает в MediaMode.FrameRate значение FFrameRate(InDescriptor.FrameRateNumerator, InDescriptor.FrameRateDenominator)
125 Записывает в MediaMode.DeviceModeIdentifier значение InDescriptor.VideoFormatIndex
127 Если (InDescriptor.bIsInterlacedStandard)
129   Обновляет MediaMode.FrameRate.Numerator операцией *= с 2
132 Возвращает MediaMode
```

<a id="sym-424536"></a>

## AjaDeviceProvider::IsVideoFormatValid

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 135 · function

```
bool AjaDeviceProvider::IsVideoFormatValid(const AJA::AJAVideoFormats::VideoFormatDescriptor & InDescriptor)
```

AST · строки 135–150

```
137 Если (!InDescriptor.bIsValid)
139   Возвращает false
141 Если (InDescriptor.bIsSD)
143   Возвращает false
145 Если (InDescriptor.bIsVideoFormatB && !InDescriptor.bIs372DualLink)
147   Возвращает false
149 Возвращает true
```

<a id="sym-424537"></a>

## FAJAAutoDetectChannelCallback::FAJAAutoDetectChannelCallback

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 161 · function

```
FAJAAutoDetectChannelCallback::FAJAAutoDetectChannelCallback(FAjaDeviceProvider::FOnConfigurationAutoDetected InOnAutoDetected)
```

AST · строки 161–166

```
162 Инициализирует — : OnAutoDetected(InOnAutoDetected)
164 Записывает в AutoDetectChannel значение MakeShared<AJA::AJAAutoDetectChannel, ESPMode::ThreadSafe>()
165 Вызывает AutoDetectChannel->Initialize(this)
```

<a id="sym-424538"></a>

## FAJAAutoDetectChannelCallback::~FAJAAutoDetectChannelCallback

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 168 · function

```
FAJAAutoDetectChannelCallback::~FAJAAutoDetectChannelCallback()
```

Передаёт управление AutoDetectChannel->Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает AutoDetectChannel->Uninitialize()
```

<a id="sym-424539"></a>

## FAJAAutoDetectChannelCallback::OnCompletion

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 173 · function

```
void FAJAAutoDetectChannelCallback::OnCompletion(bool bSucceed)
```

AST · строки 173–242

```
175 Объявляет — TWeakPtr<AJA::AJAAutoDetectChannel, ESPMode::ThreadSafe> InWeakAutoDetectChannel = AutoDetectChannel;
176 Объявляет — FAjaDeviceProvider::FOnConfigurationAutoDetected InOnAutoDetected = OnAutoDetected;
178 Вызывает AsyncTask(ENamedThreads::GameThread, [InWeakAutoDetectChannel, InOnAutoDetected]() { if (TSharedPtr<AJA::AJAAutoDetectChannel, ESPMode::ThreadSafe> AutoDetectChannelPin = InWeakAutoDetectChannel.Pin()) { TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> Configurations; int32 NumberOfChannels = AutoDetectChannelPin->GetNumOfChannelData(); for (int32 Index = 0; Index < NumberOfChannels; ++Index) { AJA::AJAAutoDetectChannel::AutoDetectChannelData Data = AutoDetectChannelPin->GetChannelData(Index); AJA::AJADeviceScanner DeviceScanner; AJA::AJADeviceScanner::DeviceInfo DeviceInfo; if (!DeviceScanner.GetDeviceInfo(Data.DeviceIndex, DeviceInfo)) { continue; } if (!DeviceInfo.bIsSupported) { continue; } TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize]; if (!DeviceScanner.GetDeviceTextId(Data.DeviceIndex, DeviceNameBuffer)) { continue; } FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat NewResult; NewResult.Configuration.bIsInput = true; NewResult.Configuration.MediaConnection.Device.DeviceIdentifier = Data.DeviceIndex; NewResult.Configuration.MediaConnection.Device.DeviceName = DeviceNameBuffer; NewResult.Configuration.MediaConnection.Protocol = FAjaDeviceProvider::GetProtocolName(); NewResult.Configuration.MediaConnection.PortIdentifier = Data.ChannelIndex + 1; NewResult.Configuration.MediaConnection.TransportType = EMediaIOTransportType::SingleLink; const AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(Data.DetectedVideoFormat); if (!AjaDeviceProvider::IsVideoFormatValid(Descriptor)) { continue; } NewResult.Configuration.MediaMode = AjaDeviceProvider::ToMediaMode(Descriptor); switch (Data.TimecodeFormat) { case AJA::ETimecodeFormat::TCF_LTC: NewResult.TimecodeFormat = EMediaIOTimecodeFormat::LTC; break; case AJA::ETimecodeFormat::TCF_VITC1: NewResult.TimecodeFormat = EMediaIOTimecodeFormat::VITC; break; case AJA::ETimecodeFormat::TCF_None: default: NewResult.TimecodeFormat = EMediaIOTimecodeFormat::None; break; } Configurations.Add(NewResult); } InOnAutoDetected.ExecuteIfBound(Configurations); AutoDetectChannelPin->Uninitialize(); } })
```

<a id="sym-424540"></a>

## FAJAAutoDetectChannelCallback::OnCompletion::__anonbc9887780102

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 179 · function

```
FAJAAutoDetectChannelCallback::OnCompletion::__anonbc9887780102()
```

Лямбда AST · строки 179–241

```
178 Захват лямбды — [InWeakAutoDetectChannel, InOnAutoDetected]
180 Если (TSharedPtr<AJA::AJAAutoDetectChannel, ESPMode::ThreadSafe> AutoDetectChannelPin = InWeakAutoDetectChannel.Pin())
182   Объявляет — TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> Configurations;
183   Объявляет — int32 NumberOfChannels = AutoDetectChannelPin->GetNumOfChannelData();
184   Цикл — for (int32 Index = 0; Index < NumberOfChannels; ++Index)
186     Объявляет — AJA::AJAAutoDetectChannel::AutoDetectChannelData Data = AutoDetectChannelPin->GetChannelData(Index);
188     Объявляет — AJA::AJADeviceScanner DeviceScanner;
189     Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
190     Если (!DeviceScanner.GetDeviceInfo(Data.DeviceIndex, DeviceInfo))
192       Переходит к следующей итерации — continue;
195     Если (!DeviceInfo.bIsSupported)
197       Переходит к следующей итерации — continue;
200     Объявляет — TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize];
201     Если (!DeviceScanner.GetDeviceTextId(Data.DeviceIndex, DeviceNameBuffer))
203       Переходит к следующей итерации — continue;
206     Объявляет — FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat NewResult;
207     Записывает в NewResult.Configuration.bIsInput значение true
208     Записывает в NewResult.Configuration.MediaConnection.Device.DeviceIdentifier значение Data.DeviceIndex
209     Записывает в NewResult.Configuration.MediaConnection.Device.DeviceName значение DeviceNameBuffer
210     Записывает в NewResult.Configuration.MediaConnection.Protocol значение FAjaDeviceProvider::GetProtocolName()
211     Записывает в NewResult.Configuration.MediaConnection.PortIdentifier значение Data.ChannelIndex + 1
212     Записывает в NewResult.Configuration.MediaConnection.TransportType значение EMediaIOTransportType::SingleLink
214     Объявляет — const AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(Data.DetectedVideoFormat);
215     Если (!AjaDeviceProvider::IsVideoFormatValid(Descriptor))
217       Переходит к следующей итерации — continue;
220     Записывает в NewResult.Configuration.MediaMode значение AjaDeviceProvider::ToMediaMode(Descriptor)
221     Выбор ветви — switch (Data.TimecodeFormat)
223       Ветка AJA::ETimecodeFormat::TCF_LTC
224         Записывает в NewResult.TimecodeFormat значение EMediaIOTimecodeFormat::LTC
225         Выходит из ближайшего цикла или switch — break;
226       Ветка AJA::ETimecodeFormat::TCF_VITC1
227         Записывает в NewResult.TimecodeFormat значение EMediaIOTimecodeFormat::VITC
228         Выходит из ближайшего цикла или switch — break;
229       Ветка AJA::ETimecodeFormat::TCF_None
230       Ветка default
231         Записывает в NewResult.TimecodeFormat значение EMediaIOTimecodeFormat::None
232         Выходит из ближайшего цикла или switch — break;
235     Вызывает Configurations.Add(NewResult)
238   Вызывает InOnAutoDetected.ExecuteIfBound(Configurations)
239   Вызывает AutoDetectChannelPin->Uninitialize()
```

<a id="sym-424541"></a>

## FAjaDeviceProvider::FAjaDeviceProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 247 · function

```
FAjaDeviceProvider::FAjaDeviceProvider()
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-424542"></a>

## FAjaDeviceProvider::~FAjaDeviceProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 252 · function

```
FAjaDeviceProvider::~FAjaDeviceProvider()
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-424543"></a>

## FAjaDeviceProvider::GetProviderName

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 256 · function

```
FName FAjaDeviceProvider::GetProviderName()
```

AST · строки 256–260

```
258 Объявляет — static FName NAME_Provider = "aja";
259 Возвращает NAME_Provider
```

<a id="sym-424544"></a>

## FAjaDeviceProvider::GetProtocolName

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 262 · function

```
FName FAjaDeviceProvider::GetProtocolName()
```

AST · строки 262–266

```
264 Объявляет — static FName NAME_Protocol = "aja";
265 Возвращает NAME_Protocol
```

<a id="sym-424545"></a>

## FAjaDeviceProvider::GetFName

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 268 · function

```
FName FAjaDeviceProvider::GetFName()
```

Возвращает результат GetProviderName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает GetProviderName()
```

<a id="sym-424546"></a>

## FAjaDeviceProvider::CanDeviceDoAlpha

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 273 · function

```
bool FAjaDeviceProvider::CanDeviceDoAlpha(const FMediaIODevice & InDevice) const
```

AST · строки 273–293

```
275 Если (!FAja::IsInitialized() || !InDevice.IsValid() || !FAja::CanUseAJACard())
277   Возвращает false
280 Объявляет — AJA::AJADeviceScanner DeviceScanner;
281 Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
282 Если (!DeviceScanner.GetDeviceInfo(InDevice.DeviceIdentifier, DeviceInfo))
284   Возвращает false
287 Если (!DeviceInfo.bIsSupported)
289   Возвращает false
292 Возвращает DeviceInfo.bCanDoAlpha
```

<a id="sym-424547"></a>

## FAjaDeviceProvider::AutoDetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 295 · function

```
void FAjaDeviceProvider::AutoDetectConfiguration(FOnConfigurationAutoDetected OnAutoDetected)
```

AST · строки 295–308

```
297 Если (!FAja::IsInitialized() || !FAja::CanUseAJACard())
299   Объявляет — TArray<FMediaIOConfigurationWithTimecodeFormat> Results;
300   Вызывает OnAutoDetected.ExecuteIfBound(Results)
301   Завершает вызов без значения
304 Если (OnAutoDetected.IsBound())
306   Записывает в AutoDetectCallback значение MakeUnique<FAJAAutoDetectChannelCallback>(OnAutoDetected)
```

<a id="sym-424548"></a>

## FAjaDeviceProvider::EndAutoDetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 310 · function

```
void FAjaDeviceProvider::EndAutoDetectConfiguration()
```

Передаёт управление AutoDetectCallback.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает AutoDetectCallback.Reset()
```

<a id="sym-424549"></a>

## FAjaDeviceProvider::GetConnections

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 315 · function

```
TArray<FMediaIOConnection> FAjaDeviceProvider::GetConnections() const
```

AST · строки 315–363

```
317 Объявляет — TArray<FMediaIOConnection> Results;
318 Если (!FAja::IsInitialized() || !FAja::CanUseAJACard())
320   Возвращает Results
323 Объявляет — AJA::AJADeviceScanner DeviceScanner;
324 Объявляет — const int32 NumDevices = DeviceScanner.GetNumDevices();
325 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < NumDevices; ++DeviceIndex)
327   Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
328   Если (!DeviceScanner.GetDeviceInfo(DeviceIndex, DeviceInfo))
330     Переходит к следующей итерации — continue;
333   Если (!DeviceInfo.bIsSupported)
335     Переходит к следующей итерации — continue;
338   Объявляет — TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize];
339   Если (DeviceScanner.GetDeviceTextId(DeviceIndex, DeviceNameBuffer))
341     Объявляет — FMediaIOConnection Connection;
342     Записывает в Connection.Device.DeviceName значение DeviceNameBuffer
343     Записывает в Connection.Device.DeviceIdentifier значение DeviceIndex
344     Записывает в Connection.Protocol значение GetProtocolName()
346     Записывает в Connection.TransportType значение EMediaIOTransportType::SingleLink
347     Цикл — for (int32 Input = 0; Input < DeviceInfo.NumSdiInput; ++Input)
349       Записывает в Connection.PortIdentifier значение Input + 1
350       Вызывает Results.Add(Connection)
353     Записывает в Connection.TransportType значение EMediaIOTransportType::HDMI
354     Цикл — for (int32 Input = 0; Input < DeviceInfo.NumHdmiInput; ++Input)
356       Записывает в Connection.PortIdentifier значение Input + 1
357       Вызывает Results.Add(Connection)
362 Возвращает Results
```

<a id="sym-424550"></a>

## FAjaDeviceProvider::GetConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 365 · function

```
TArray<FMediaIOConfiguration> FAjaDeviceProvider::GetConfigurations() const
```

Возвращает результат GetConfigurations с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает GetConfigurations(true, true)
```

<a id="sym-424551"></a>

## FAjaDeviceProvider::GetConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 370 · function

```
TArray<FMediaIOConfiguration> FAjaDeviceProvider::GetConfigurations(bool bAllowInput,bool bAllowOutput) const
```

AST · строки 370–535

```
372 Объявляет — const int32 MaxNumberOfChannel = 8;
374 Объявляет — TArray<FMediaIOConfiguration> Results;
375 Если (!FAja::IsInitialized() || !FAja::CanUseAJACard())
377   Возвращает Results
380 Объявляет — AJA::AJADeviceScanner DeviceScanner;
381 Объявляет — int32 NumDevices = DeviceScanner.GetNumDevices();
382 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < NumDevices; ++DeviceIndex)
384   Объявляет — TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize];
385   Если (DeviceScanner.GetDeviceTextId(DeviceIndex, DeviceNameBuffer))
387     Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
388     Если (DeviceScanner.GetDeviceInfo(DeviceIndex, DeviceInfo))
390       Если (DeviceInfo.bIsSupported)
392         Объявляет — const bool bDeviceHasInput = DeviceInfo.NumSdiInput > 0 || DeviceInfo.NumHdmiInput > 0;
393         Если (bAllowInput && !bDeviceHasInput)
395           Переходит к следующей итерации — continue;
398         Объявляет — const bool bDeviceHasOutput = DeviceInfo.NumSdiOutput > 0 || DeviceInfo.NumHdmiOutput > 0;
399         Если (bAllowOutput && !bDeviceHasOutput)
401           Переходит к следующей итерации — continue;
404         Объявляет — const int32 SdiInputCount = FMath::Min(DeviceInfo.NumSdiInput, MaxNumberOfChannel);
405         Объявляет — const int32 SdiOutputCount = FMath::Min(DeviceInfo.NumSdiOutput, MaxNumberOfChannel);
406         Объявляет — const int32 HdmiInputCount = FMath::Min(DeviceInfo.NumHdmiInput, MaxNumberOfChannel);
407         Объявляет — const int32 HdmiOutputCount = FMath::Min(DeviceInfo.NumHdmiOutput, MaxNumberOfChannel);
409         Объявляет — AJA::AJAVideoFormats FrameFormats(DeviceIndex);
410         Объявляет — const int32 NumSupportedFormat = FrameFormats.GetNumSupportedFormat();
412         Объявляет — FMediaIOConfiguration MediaConfiguration;
413         Записывает в MediaConfiguration.MediaConnection.Device.DeviceIdentifier значение DeviceIndex
414         Записывает в MediaConfiguration.MediaConnection.Device.DeviceName значение FName(DeviceNameBuffer)
415         Записывает в MediaConfiguration.MediaConnection.Protocol значение FAjaDeviceProvider::GetProtocolName()
417         Цикл — for (int32 InputOutputLoop = 0; InputOutputLoop < 2; ++InputOutputLoop)
420           Записывает в MediaConfiguration.bIsInput значение (InputOutputLoop == 0)
421           Если (!bAllowInput && MediaConfiguration.bIsInput)
423             Переходит к следующей итерации — continue;
425           Если (!bAllowOutput && !MediaConfiguration.bIsInput)
427             Переходит к следующей итерации — continue;
430           Объявляет — const int32 SdiPortCount = MediaConfiguration.bIsInput ? SdiInputCount : SdiOutputCount;
431           Если (SdiPortCount > 0)
433             Цикл — for (int32 FormatIndex = 0; FormatIndex < NumSupportedFormat; ++FormatIndex)
435               Объявляет — const AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = FrameFormats.GetSupportedFormat(FormatIndex);
436               Если (!AjaDeviceProvider::IsVideoFormatValid(Descriptor))
438                 Переходит к следующей итерации — continue;
441               Записывает в MediaConfiguration.MediaMode значение AjaDeviceProvider::ToMediaMode(Descriptor)
442               Записывает в MediaConfiguration.MediaConnection.QuadTransportType значение EMediaIOQuadLinkTransportType::SquareDivision
444               Объявляет — const bool bRequiredMoreThan3G = Descriptor.bIs4K || Descriptor.bIs2K;
446               Если (Descriptor.bIs372DualLink && DeviceInfo.bCanDoDualLink)
448                 Записывает в MediaConfiguration.MediaConnection.TransportType значение EMediaIOTransportType::DualLink
449                 Цикл — for (int32 SourceIndex = 0; SourceIndex < SdiPortCount/2; ++SourceIndex)
451                   Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение (SourceIndex*2) + 1
452                   Вызывает Results.Add(MediaConfiguration)
456               Если (Descriptor.bIs4K && SdiPortCount >= 4 && DeviceInfo.bCanDo4K)
458                 Записывает в MediaConfiguration.MediaConnection.TransportType значение EMediaIOTransportType::QuadLink
459                 Цикл — for (int32 SourceIndex = 0; SourceIndex < SdiPortCount/4; ++SourceIndex)
461                   Записывает в MediaConfiguration.MediaConnection.QuadTransportType значение EMediaIOQuadLinkTransportType::SquareDivision
462                   Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение (SourceIndex*4) + 1
463                   Вызывает Results.Add(MediaConfiguration)
465                   Если (DeviceInfo.bCanDoTSI)
467                     Записывает в MediaConfiguration.MediaConnection.QuadTransportType значение EMediaIOQuadLinkTransportType::TwoSampleInterleave
468                     Вызывает Results.Add(MediaConfiguration)
473               Если (!Descriptor.bIsVideoFormatB)
475                 Если ((DeviceInfo.bCanDo12GRouting && bRequiredMoreThan3G) || !bRequiredMoreThan3G)
477                   Записывает в MediaConfiguration.MediaConnection.TransportType значение EMediaIOTransportType::SingleLink
478                   Цикл — for (int32 SourceIndex = 0; SourceIndex < SdiPortCount; ++SourceIndex)
480                     Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение SourceIndex + 1
481                     Вызывает Results.Add(MediaConfiguration)
484                 Иначе
484                   Если (DeviceInfo.bCanDo12GSdi && bRequiredMoreThan3G)
486                     Записывает в MediaConfiguration.MediaConnection.TransportType значение EMediaIOTransportType::SingleLink
489                     Объявляет — constexpr int32 Increment = 2;
490                     Объявляет — const int32 MaxSourceIndex = (MediaConfiguration.bIsInput && Descriptor.bIs4K) ? 1 : SdiPortCount / Increment;
491                     Цикл — for (int32 SourceIndex = 0; SourceIndex < MaxSourceIndex; ++SourceIndex)
493                       Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение (SourceIndex*Increment) + 1
494                       Вызывает Results.Add(MediaConfiguration)
501           Объявляет — const int32 HdmiPortCount = MediaConfiguration.bIsInput ? HdmiInputCount : HdmiOutputCount;
502           Если (HdmiPortCount > 0)
504             Цикл — for (int32 FormatIndex = 0; FormatIndex < NumSupportedFormat; ++FormatIndex)
506               Объявляет — const AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = FrameFormats.GetSupportedFormat(FormatIndex);
507               Если (!AjaDeviceProvider::IsVideoFormatValid(Descriptor))
509                 Переходит к следующей итерации — continue;
512               Если (Descriptor.bIsVideoFormatB)
514                 Переходит к следующей итерации — continue;
517               Записывает в MediaConfiguration.MediaMode значение AjaDeviceProvider::ToMediaMode(Descriptor)
518               Записывает в MediaConfiguration.MediaConnection.QuadTransportType значение EMediaIOQuadLinkTransportType::SquareDivision
520               Записывает в MediaConfiguration.MediaConnection.TransportType значение EMediaIOTransportType::HDMI
521               Цикл — for (int32 SourceIndex = 0; SourceIndex < HdmiPortCount; ++SourceIndex)
523                 Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение SourceIndex + 1
524                 Вызывает Results.Add(MediaConfiguration)
534 Возвращает Results
```

<a id="sym-424552"></a>

## FAjaDeviceProvider::GetInputConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 537 · function

```
TArray<FMediaIOInputConfiguration> FAjaDeviceProvider::GetInputConfigurations() const
```

AST · строки 537–585

```
539 Объявляет — TArray<FMediaIOInputConfiguration> Results;
540 Объявляет — TArray<FMediaIOConfiguration> InputConfigurations = GetConfigurations(true, false);
541 Объявляет — TArray<FMediaIOConnection> OtherSources = GetConnections();
543 Объявляет — FMediaIOInputConfiguration DefaultInputConfiguration = GetDefaultInputConfiguration();
544 Вызывает Results.Reset(InputConfigurations.Num() * 2)
546 Объявляет — int32 LastDeviceIndex = INDEX_NONE;
547 Объявляет — bool bCanDoKeyAndFill = false;
549 Перебор — for (const FMediaIOConfiguration& InputConfiguration : InputConfigurations)
552   Если (InputConfiguration.MediaConnection.Device.DeviceIdentifier != LastDeviceIndex)
554     Записывает в LastDeviceIndex значение InputConfiguration.MediaConnection.Device.DeviceIdentifier
555     Записывает в bCanDoKeyAndFill значение CanDeviceDoAlpha(InputConfiguration.MediaConnection.Device)
558   Записывает в DefaultInputConfiguration.MediaConfiguration значение InputConfiguration
561   Записывает в DefaultInputConfiguration.InputType значение EMediaIOInputType::Fill
562   Вызывает Results.Add(DefaultInputConfiguration)
565   Если (bCanDoKeyAndFill)
567     Записывает в DefaultInputConfiguration.InputType значение EMediaIOInputType::FillAndKey
568     Перебор — for (const FMediaIOConnection& InputPort : OtherSources)
570       Если (InputPort.Device == InputConfiguration.MediaConnection.Device && InputPort.TransportType == InputConfiguration.MediaConnection.TransportType && InputPort.PortIdentifier != InputConfiguration.MediaConnection.PortIdentifier)
572         Если (InputPort.TransportType != EMediaIOTransportType::QuadLink || InputPort.QuadTransportType == InputConfiguration.MediaConnection.QuadTransportType)
574           Записывает в DefaultInputConfiguration.KeyPortIdentifier значение InputPort.PortIdentifier
575           Вызывает Results.Add(DefaultInputConfiguration)
582 Вызывает Algo::SortBy(Results, [](const FMediaIOInputConfiguration& Config){ return Config.MediaConfiguration.MediaConnection.Device.DeviceName; }, FNameLexicalLess())
584 Возвращает Results
```

<a id="sym-424553"></a>

## FAjaDeviceProvider::GetInputConfigurations::__anonbc9887780202

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 582 · function

```
FAjaDeviceProvider::GetInputConfigurations::__anonbc9887780202(const FMediaIOInputConfiguration& Config)
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — []
582 Возвращает Config.MediaConfiguration.MediaConnection.Device.DeviceName
```

<a id="sym-424554"></a>

## FAjaDeviceProvider::GetOutputConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 587 · function

```
TArray<FMediaIOOutputConfiguration> FAjaDeviceProvider::GetOutputConfigurations() const
```

AST · строки 587–659

```
589 Объявляет — TArray<FMediaIOOutputConfiguration> Results;
590 Объявляет — TArray<FMediaIOConfiguration> OutputConfigurations = GetConfigurations(false, true);
591 Объявляет — TArray<FMediaIOConnection> OtherSources = GetConnections();
593 Объявляет — FMediaIOOutputConfiguration DefaultOutputConfiguration = GetDefaultOutputConfiguration();
594 Вызывает Results.Reset(OutputConfigurations.Num() * 4)
596 Объявляет — int32 LastDeviceIndex = INDEX_NONE;
597 Объявляет — bool bCanDoKeyAndFill = false;
599 Перебор — for (const FMediaIOConfiguration& OutputConfiguration : OutputConfigurations)
601   Объявляет — auto BuildList = [&]() { DefaultOutputConfiguration.MediaConfiguration = OutputConfiguration; DefaultOutputConfiguration.OutputReference = EMediaIOReferenceType::FreeRun; Results.Add(DefaultOutputConfiguration); DefaultOutputConfiguration.OutputReference = EMediaIOReferenceType::External; Results.Add(DefaultOutputConfiguration); // Add all inputs for reference input DefaultOutputConfiguration.OutputReference = EMediaIOReferenceType::Input; for (const FMediaIOConnection& InputPort : OtherSources) { if (InputPort.Device == OutputConfiguration.MediaConnection.Device && InputPort.TransportType == OutputConfiguration.MediaConnection.TransportType && InputPort.PortIdentifier != OutputConfiguration.MediaConnection.PortIdentifier) { if (InputPort.TransportType != EMediaIOTransportType::QuadLink || InputPort.QuadTransportType == OutputConfiguration.MediaConnection.QuadTransportType) { if (DefaultOutputConfiguration.OutputType != EMediaIOOutputType::FillAndKey || !(InputPort.PortIdentifier == DefaultOutputConfiguration.KeyPortIdentifier)) { DefaultOutputConfiguration.ReferencePortIdentifier = InputPort.PortIdentifier; Results.Add(DefaultOutputConfiguration); } } } } };
630   Если (OutputConfiguration.MediaConnection.Device.DeviceIdentifier != LastDeviceIndex)
632     Записывает в LastDeviceIndex значение OutputConfiguration.MediaConnection.Device.DeviceIdentifier
633     Записывает в bCanDoKeyAndFill значение CanDeviceDoAlpha(OutputConfiguration.MediaConnection.Device)
637   Записывает в DefaultOutputConfiguration.OutputType значение EMediaIOOutputType::Fill
638   Вызывает BuildList()
641   Если (bCanDoKeyAndFill)
643     Записывает в DefaultOutputConfiguration.OutputType значение EMediaIOOutputType::FillAndKey
644     Перебор — for (const FMediaIOConnection& OutputPort : OtherSources)
646       Если (OutputPort.Device == OutputConfiguration.MediaConnection.Device && OutputPort.TransportType == OutputConfiguration.MediaConnection.TransportType && OutputPort.PortIdentifier != OutputConfiguration.MediaConnection.PortIdentifier)
648         Если (OutputPort.TransportType != EMediaIOTransportType::QuadLink || OutputPort.QuadTransportType == OutputConfiguration.MediaConnection.QuadTransportType)
650           Записывает в DefaultOutputConfiguration.KeyPortIdentifier значение OutputPort.PortIdentifier
651           Вызывает BuildList()
658 Возвращает Results
```

<a id="sym-424555"></a>

## FAjaDeviceProvider::GetOutputConfigurations::__anonbc9887780302

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 602 · function

```
FAjaDeviceProvider::GetOutputConfigurations::__anonbc9887780302()
```

Лямбда AST · строки 602–627

```
601 Захват лямбды — [&]
603 Записывает в DefaultOutputConfiguration.MediaConfiguration значение OutputConfiguration
605 Записывает в DefaultOutputConfiguration.OutputReference значение EMediaIOReferenceType::FreeRun
606 Вызывает Results.Add(DefaultOutputConfiguration)
608 Записывает в DefaultOutputConfiguration.OutputReference значение EMediaIOReferenceType::External
609 Вызывает Results.Add(DefaultOutputConfiguration)
612 Записывает в DefaultOutputConfiguration.OutputReference значение EMediaIOReferenceType::Input
613 Перебор — for (const FMediaIOConnection& InputPort : OtherSources)
615   Если (InputPort.Device == OutputConfiguration.MediaConnection.Device && InputPort.TransportType == OutputConfiguration.MediaConnection.TransportType && InputPort.PortIdentifier != OutputConfiguration.MediaConnection.PortIdentifier)
617     Если (InputPort.TransportType != EMediaIOTransportType::QuadLink || InputPort.QuadTransportType == OutputConfiguration.MediaConnection.QuadTransportType)
619       Если (DefaultOutputConfiguration.OutputType != EMediaIOOutputType::FillAndKey || !(InputPort.PortIdentifier == DefaultOutputConfiguration.KeyPortIdentifier))
621         Записывает в DefaultOutputConfiguration.ReferencePortIdentifier значение InputPort.PortIdentifier
622         Вызывает Results.Add(DefaultOutputConfiguration)
```

<a id="sym-424556"></a>

## FAjaDeviceProvider::GetDevices

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 661 · function

```
TArray<FMediaIODevice> FAjaDeviceProvider::GetDevices() const
```

AST · строки 661–697

```
663 Объявляет — TArray<FMediaIODevice> Results;
664 Если (!FAja::IsInitialized() || !FAja::CanUseAJACard())
666   Возвращает Results
669 Объявляет — AJA::AJADeviceScanner DeviceScanner;
670 Объявляет — int32 NumDevices = DeviceScanner.GetNumDevices();
671 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < NumDevices; ++DeviceIndex)
673   Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
674   Если (!DeviceScanner.GetDeviceInfo(DeviceIndex, DeviceInfo))
676     Переходит к следующей итерации — continue;
679   Если (!DeviceInfo.bIsSupported)
681     Переходит к следующей итерации — continue;
684   Объявляет — TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize];
685   Если (!DeviceScanner.GetDeviceTextId(DeviceIndex, DeviceNameBuffer))
687     Переходит к следующей итерации — continue;
690   Объявляет — FMediaIODevice Device;
691   Записывает в Device.DeviceIdentifier значение DeviceIndex
692   Записывает в Device.DeviceName значение DeviceNameBuffer
693   Вызывает Results.Add(Device)
696 Возвращает Results
```

<a id="sym-424557"></a>

## FAjaDeviceProvider::GetModes

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 699 · function

```
TArray<FMediaIOMode> FAjaDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

AST · строки 699–745

```
701 Объявляет — TArray<FMediaIOMode> Results;
702 Если (!FAja::IsInitialized() || !InDevice.IsValid() || !FAja::CanUseAJACard())
704   Возвращает Results
707 Объявляет — AJA::AJADeviceScanner DeviceScanner;
708 Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
709 Если (!DeviceScanner.GetDeviceInfo(InDevice.DeviceIdentifier, DeviceInfo))
711   Возвращает Results
714 Если (!DeviceInfo.bIsSupported)
716   Возвращает Results
719 Объявляет — const bool bDeviceHasInput = DeviceInfo.NumSdiInput > 0 || DeviceInfo.NumHdmiInput > 0;
720 Если (!bInOutput && !bDeviceHasInput)
722   Возвращает Results
725 Объявляет — const bool bDeviceHasOutput = DeviceInfo.NumSdiOutput > 0;
726 Если (bInOutput && !bDeviceHasOutput)
728   Возвращает Results
731 Объявляет — AJA::AJAVideoFormats FrameFormats(InDevice.DeviceIdentifier);
732 Объявляет — const int32 NumSupportedFormat = FrameFormats.GetNumSupportedFormat();
733 Вызывает Results.Reserve(NumSupportedFormat)
734 Цикл — for (int32 Index = 0; Index < NumSupportedFormat; ++Index)
736   Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = FrameFormats.GetSupportedFormat(Index);
737   Если (!AjaDeviceProvider::IsVideoFormatValid(Descriptor))
739     Переходит к следующей итерации — continue;
741   Вызывает Results.Add(AjaDeviceProvider::ToMediaMode(Descriptor))
744 Возвращает Results
```

<a id="sym-424558"></a>

## FAjaDeviceProvider::GetTimecodeConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 747 · function

```
TArray<FMediaIOVideoTimecodeConfiguration> FAjaDeviceProvider::GetTimecodeConfigurations() const
```

AST · строки 747–767

```
749 Объявляет — TArray<FMediaIOVideoTimecodeConfiguration> MediaConfigurations;
750 Объявляет — bool bHasInputConfiguration = false;
752 Объявляет — TArray<FMediaIOConfiguration> InputConfigurations = GetConfigurations(true, false);
754 Объявляет — FMediaIOVideoTimecodeConfiguration DefaultTimecodeConfiguration;
755 Вызывает MediaConfigurations.Reset(InputConfigurations.Num() * 2)
756 Перебор — for (const FMediaIOConfiguration& InputConfiguration : InputConfigurations)
758   Записывает в DefaultTimecodeConfiguration.MediaConfiguration значение InputConfiguration
759   Записывает в DefaultTimecodeConfiguration.TimecodeFormat значение EMediaIOAutoDetectableTimecodeFormat::LTC
760   Вызывает MediaConfigurations.Add(DefaultTimecodeConfiguration)
762   Записывает в DefaultTimecodeConfiguration.TimecodeFormat значение EMediaIOAutoDetectableTimecodeFormat::VITC
763   Вызывает MediaConfigurations.Add(DefaultTimecodeConfiguration)
766 Возвращает MediaConfigurations
```

<a id="sym-424559"></a>

## FAjaDeviceProvider::GetTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 769 · function

```
TArray<FAjaMediaTimecodeConfiguration> FAjaDeviceProvider::GetTimecodeConfiguration() const
```

AST · строки 769–789

```
771 Объявляет — TArray<FAjaMediaTimecodeConfiguration> MediaConfigurations;
772 Объявляет — bool bHasInputConfiguration = false;
774 Объявляет — TArray<FMediaIOConfiguration> InputConfigurations = GetConfigurations(true, false);
776 Объявляет — FAjaMediaTimecodeConfiguration DefaultTimecodeConfiguration;
777 Вызывает MediaConfigurations.Reset(InputConfigurations.Num() * 2)
778 Перебор — for (const FMediaIOConfiguration& InputConfiguration : InputConfigurations)
780   Записывает в DefaultTimecodeConfiguration.MediaConfiguration значение InputConfiguration
781   Записывает в DefaultTimecodeConfiguration.TimecodeFormat значение EMediaIOTimecodeFormat::LTC
782   Вызывает MediaConfigurations.Add(DefaultTimecodeConfiguration)
784   Записывает в DefaultTimecodeConfiguration.TimecodeFormat значение EMediaIOTimecodeFormat::VITC
785   Вызывает MediaConfigurations.Add(DefaultTimecodeConfiguration)
788 Возвращает MediaConfigurations
```

<a id="sym-424560"></a>

## FAjaDeviceProvider::GetTimecodeReferences

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 791 · function

```
TArray<FAjaMediaTimecodeReference> FAjaDeviceProvider::GetTimecodeReferences() const
```

AST · строки 791–847

```
793 Объявляет — TArray<FAjaMediaTimecodeReference> Results;
794 Если (!FAja::IsInitialized() || !FAja::CanUseAJACard())
796   Возвращает Results
799 Объявляет — const TArrayView<const FCommonFrameRateInfo> AllFrameRates = FCommonFrameRates::GetAll();
801 Объявляет — FAjaMediaTimecodeReference DefaultFAjaMediaTimecodeReference = FAjaMediaTimecodeReference();
803 Объявляет — AJA::AJADeviceScanner DeviceScanner;
804 Объявляет — int32 NumDevices = DeviceScanner.GetNumDevices();
805 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < NumDevices; ++DeviceIndex)
807   Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
808   Если (!DeviceScanner.GetDeviceInfo(DeviceIndex, DeviceInfo))
810     Переходит к следующей итерации — continue;
813   Если (!DeviceInfo.bIsSupported)
815     Переходит к следующей итерации — continue;
818   Если (DeviceInfo.NumberOfLtcInput > 0)
820     Объявляет — TCHAR DeviceNameBuffer[AJA::AJADeviceScanner::FormatedTextSize];
821     Если (!DeviceScanner.GetDeviceTextId(DeviceIndex, DeviceNameBuffer))
823       Переходит к следующей итерации — continue;
826     Записывает в DefaultFAjaMediaTimecodeReference.Device.DeviceIdentifier значение DeviceIndex
827     Записывает в DefaultFAjaMediaTimecodeReference.Device.DeviceName значение DeviceNameBuffer
829     Цикл — for (uint32 LtcIndex = 0; LtcIndex < DeviceInfo.NumberOfLtcInput; ++LtcIndex)
831       Записывает в DefaultFAjaMediaTimecodeReference.LtcIndex значение LtcIndex + 1
834       Перебор — for (const FCommonFrameRateInfo& FrameRate : AllFrameRates)
836         Если (FrameRate.FrameRate.AsDecimal() <= (30.0f + SMALL_NUMBER))
838           Записывает в DefaultFAjaMediaTimecodeReference.LtcFrameRate значение FrameRate.FrameRate
839           Вызывает Results.Add(DefaultFAjaMediaTimecodeReference)
846 Возвращает Results
```

<a id="sym-424561"></a>

## FAjaDeviceProvider::GetDefaultConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 849 · function

```
FMediaIOConfiguration FAjaDeviceProvider::GetDefaultConfiguration() const
```

AST · строки 849–859

```
851 Объявляет — FMediaIOConfiguration Result;
852 Записывает в Result.bIsInput значение true
853 Записывает в Result.MediaConnection.Device.DeviceIdentifier значение 0
854 Записывает в Result.MediaConnection.Protocol значение GetProtocolName()
855 Записывает в Result.MediaConnection.PortIdentifier значение 1
856 Записывает в Result.MediaConnection.TransportType значение EMediaIOTransportType::SingleLink
857 Записывает в Result.MediaMode значение GetDefaultMode()
858 Возвращает Result
```

<a id="sym-424562"></a>

## FAjaDeviceProvider::GetDefaultMode

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 861 · function

```
FMediaIOMode FAjaDeviceProvider::GetDefaultMode() const
```

AST · строки 861–869

```
863 Объявляет — FMediaIOMode Mode;
864 Записывает в Mode.DeviceModeIdentifier значение AjaMediaOption::DefaultVideoFormat
865 Записывает в Mode.FrameRate значение FFrameRate(30, 1)
866 Записывает в Mode.Resolution значение FIntPoint(1920, 1080)
867 Записывает в Mode.Standard значение EMediaIOStandardType::Progressive
868 Возвращает Mode
```

<a id="sym-424563"></a>

## FAjaDeviceProvider::GetDefaultInputConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 871 · function

```
FMediaIOInputConfiguration FAjaDeviceProvider::GetDefaultInputConfiguration() const
```

AST · строки 871–878

```
873 Объявляет — FMediaIOInputConfiguration Configuration;
874 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
875 Записывает в Configuration.MediaConfiguration.bIsInput значение true
876 Записывает в Configuration.InputType значение EMediaIOInputType::Fill
877 Возвращает Configuration
```

<a id="sym-424564"></a>

## FAjaDeviceProvider::GetDefaultOutputConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 880 · function

```
FMediaIOOutputConfiguration FAjaDeviceProvider::GetDefaultOutputConfiguration() const
```

AST · строки 880–888

```
882 Объявляет — FMediaIOOutputConfiguration Configuration;
883 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
884 Записывает в Configuration.MediaConfiguration.bIsInput значение false
885 Записывает в Configuration.OutputReference значение EMediaIOReferenceType::FreeRun
886 Записывает в Configuration.OutputType значение EMediaIOOutputType::Fill
887 Возвращает Configuration
```

<a id="sym-424565"></a>

## FAjaDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Aja/AjaDeviceProvider.cpp, строка 890 · function

```
FMediaIOVideoTimecodeConfiguration FAjaDeviceProvider::GetDefaultTimecodeConfiguration() const
```

AST · строки 890–895

```
892 Объявляет — FMediaIOVideoTimecodeConfiguration Configuration;
893 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
894 Возвращает Configuration
```

<a id="sym-424566"></a>

## UE::AjaMedia::MakeAjaMediaHDROptions

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaDefinitions.cpp, строка 9 · function

```
FAjaMediaHDROptions UE::AjaMedia::MakeAjaMediaHDROptions(const AJA::FAjaHDROptions & HDROptions)
```

AST · строки 9–17

```
11 Объявляет — FAjaMediaHDROptions HDRMetadata;
13 Записывает в HDRMetadata.Gamut значение (EAjaHDRMetadataGamut)HDROptions.Gamut
14 Записывает в HDRMetadata.EOTF значение (EAjaHDRMetadataEOTF)HDROptions.EOTF
16 Возвращает HDRMetadata
```

<a id="sym-424567"></a>

## UE::AjaMedia::MakeAjaHDROptions

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaDefinitions.cpp, строка 19 · function

```
AJA::FAjaHDROptions UE::AjaMedia::MakeAjaHDROptions(const FAjaMediaHDROptions & HDROptions)
```

AST · строки 19–27

```
21 Объявляет — AJA::FAjaHDROptions HDRMetadata;
23 Записывает в HDRMetadata.Gamut значение (AJA::EAjaHDRMetadataGamut)HDROptions.Gamut
24 Записывает в HDRMetadata.EOTF значение (AJA::EAjaHDRMetadataEOTF)HDROptions.EOTF
26 Возвращает HDRMetadata
```

<a id="sym-424568"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogAjaMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-424569"></a>

## FAjaMediaModule::CreatePlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 29 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAjaMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 29–32

```
31 Возвращает MakeShared<FAjaMediaPlayer, ESPMode::ThreadSafe>(EventSink)
```

<a id="sym-424570"></a>

## FAjaMediaModule::GetStyle

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 34 · function

```
TSharedPtr<FSlateStyleSet> FAjaMediaModule::GetStyle()
```

AST · строки 34–37

```
36 Возвращает StyleSet
```

<a id="sym-424571"></a>

## FAjaMediaModule::IsInitialized

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 39 · function

```
bool FAjaMediaModule::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-424572"></a>

## FAjaMediaModule::CanBeUsed

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 41 · function

```
bool FAjaMediaModule::CanBeUsed() const
```

Возвращает результат FAja::CanUseAJACard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FAja::CanUseAJACard()
```

<a id="sym-424573"></a>

## FAjaMediaModule::StartupModule

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 46 · function

```
void FAjaMediaModule::StartupModule()
```

AST · строки 46–51

```
48 Вызывает CreateStyle()
50 Вызывает IMediaIOCoreModule::Get().RegisterDeviceProvider(&DeviceProvider)
```

<a id="sym-424574"></a>

## FAjaMediaModule::ShutdownModule

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 53 · function

```
void FAjaMediaModule::ShutdownModule()
```

AST · строки 53–59

```
55 Если (IMediaIOCoreModule::IsAvailable())
57   Вызывает IMediaIOCoreModule::Get().UnregisterDeviceProvider(&DeviceProvider)
```

<a id="sym-424575"></a>

## FAjaMediaModule::CreateStyle

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 62 · function

```
void FAjaMediaModule::CreateStyle()
```

AST · строки 62–70

```
64 Объявляет — static FName StyleName(TEXT("AjaMediaStyle"));
65 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(StyleName)
67 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("AjaMedia"))->GetContentDir();
68 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
69 Вызывает StyleSet->Set("AjaMediaIcon", new FSlateImageBrush((ContentDir / TEXT("Editor/Icons/AjaMediaSource_64x")) + TEXT(".png"), Icon16x16))
```

<a id="sym-424576"></a>

## IMPLEMENT_MODULE

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaModule.cpp, строка 77 · prototype

```
IMPLEMENT_MODULE(FAjaMediaModule,AjaMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-424577"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AjaMedia/Source/AjaMedia/Private/AjaMediaPrivate.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAjaMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-424578"></a>

## UAjaCustomTimeStep::FAJACallback::FAJACallback

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 16 · function

```
UAjaCustomTimeStep::FAJACallback::FAJACallback(UAjaCustomTimeStep * InOwner)
```

AST · строки 16–18

```
17 Инициализирует — : Owner(InOwner)
18 Пустое тело функции.
```

<a id="sym-424579"></a>

## UAjaCustomTimeStep::FAJACallback::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 21 · function

```
void UAjaCustomTimeStep::FAJACallback::OnInitializationCompleted(bool bSucceed)
```

AST · строки 21–28

```
23 Записывает в Owner->State значение bSucceed ? ECustomTimeStepSynchronizationState::Synchronizing : ECustomTimeStepSynchronizationState::Error
24 Если (!bSucceed)
26   Вызывает UE_LOGF(LogAjaMedia, Error, "The initialization of '%ls' failed. The CustomTimeStep won't be synchronized.", *Owner->GetName())
```

<a id="sym-424580"></a>

## UAjaCustomTimeStep::UAjaCustomTimeStep

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 34 · function

```
UAjaCustomTimeStep::UAjaCustomTimeStep(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–56

```
35 Инициализирует — : Super(ObjectInitializer) , bUseReferenceIn(false) , TimecodeFormat(EMediaIOTimecodeFormat::LTC) , bEnableOverrunDetection(true) , SyncChannel(nullptr) , SyncCallback(nullptr) #if WITH_EDITORONLY_DATA , InitializedEngine(nullptr) , LastAutoSynchronizeInEditorAppTime(0.0) , LastAutoDetectInEditorAppTime(0.0) #endif , State(ECustomTimeStepSynchronizationState::Closed) , bWarnedAboutVSync(false) , bIsPreviousSyncCountValid(false) , PreviousSyncCount(0) , SyncCountDelta(0) , LastDetectedVideoFormat(0) // 0 means UNKNOWN , bLastDetectedVideoFormatInitialized(false)
54 Записывает в MediaConfiguration.bIsInput значение !bUseReferenceIn
55 Записывает в DeviceProvider значение MakeUnique<FAjaDeviceProvider>()
```

<a id="sym-424581"></a>

## UAjaCustomTimeStep::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 58 · function

```
bool UAjaCustomTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 58–110

```
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Записывает в InitializedEngine значение nullptr
64 Записывает в State значение ECustomTimeStepSynchronizationState::Closed
66 Записывает в bLastDetectedVideoFormatInitialized значение false
68 Если (!FAja::IsInitialized())
70   Записывает в State значение ECustomTimeStepSynchronizationState::Error
71   Вызывает UE_LOGF(LogAjaMedia, Error, "The CustomTimeStep '%ls' can't be initialized. AJA is not initialized on your machine.", *GetName())
72   Возвращает false
75 Если (!FAja::CanUseAJACard())
77   Записывает в State значение ECustomTimeStepSynchronizationState::Error
78   Вызывает UE_LOGF(LogAjaMedia, Warning, "The CustomTimeStep '%ls' can't be initialized because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage", *GetName())
79   Возвращает false
82 Если (bUseReferenceIn && bWaitForFrameToBeReady)
84   Вызывает UE_LOGF(LogAjaMedia, Warning, "The CustomTimeStep '%ls' use both the reference and wait for the frame to be ready. These options are not compatible.", *GetName())
87 Если (bWaitForFrameToBeReady && MediaConfiguration.MediaMode.Standard == EMediaIOStandardType::Interlaced)
89   Вызывает UE_LOGF(LogAjaMedia, Warning, "The CustomTimeStep '%ls' is waiting for the frame to be ready and interlaced picture is not supported.", *GetName())
92 Если (bAutoDetectFormat && !bUseReferenceIn)
94   Объявляет — constexpr bool bReinitialize = true;
95   Вызывает DetectConfiguration(InEngine, bReinitialize)
96   Возвращает true
98 Иначе
100   Объявляет — FString FailureReason;
101   Если (!MediaConfiguration.IsValid())
103     Записывает в State значение ECustomTimeStepSynchronizationState::Error
104     Вызывает UE_LOGF(LogAjaMedia, Error, "The CustomTimeStep '%ls' configuration is invalid.", *GetName())
105     Возвращает false
109 Возвращает Initialize_Internal(InEngine)
```

<a id="sym-424582"></a>

## UAjaCustomTimeStep::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 112 · function

```
void UAjaCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 112–120

```
114 Ветка препроцессора — #if WITH_EDITORONLY_DATA
115   Записывает в InitializedEngine значение nullptr
118 Записывает в State значение ECustomTimeStepSynchronizationState::Closed
119 Вызывает ReleaseResources()
```

<a id="sym-424583"></a>

## UAjaCustomTimeStep::VerifyGenlockSignal

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 122 · function

```
bool UAjaCustomTimeStep::VerifyGenlockSignal()
```

AST · строки 122–181

```
124 Объявляет — bool bGenlockSignalValid = true;
126 Объявляет — AJA::FAJAVideoFormat VideoFormat;
127 Объявляет — const bool bHasGenlockSignal = SyncChannel->GetVideoFormat(VideoFormat);
130 Объявляет — const bool bShouldLogError = !bAutoDetectFormat && (!bLastDetectedVideoFormatInitialized || (LastDetectedVideoFormat != VideoFormat));
132 Если (bHasGenlockSignal)
134   Если (VideoFormat != MediaConfiguration.MediaMode.DeviceModeIdentifier)
136     Записывает в bGenlockSignalValid значение false
138     Если (bShouldLogError)
140       Объявляет — constexpr uint32 MaxStringLen = 128;
141       Объявляет — char VideoFormatStdString[MaxStringLen];
142       Объявляет — char ExpectedVideoFormatStdString[MaxStringLen];
144       Объявляет — const bool bVideoFormatStringOk = AJA::AJAVideoFormats::VideoFormatToString( VideoFormat, VideoFormatStdString, sizeof(VideoFormatStdString) );
148       Объявляет — const bool bExpectedVideoFormatStringOk = AJA::AJAVideoFormats::VideoFormatToString( MediaConfiguration.MediaMode.DeviceModeIdentifier, ExpectedVideoFormatStdString, sizeof(ExpectedVideoFormatStdString) );
152       Если (bVideoFormatStringOk && bExpectedVideoFormatStringOk)
154         Объявляет — FString VideoFormatString(UTF8_TO_TCHAR(VideoFormatStdString));
155         Объявляет — FString ExpectedVideoFormatString(UTF8_TO_TCHAR(ExpectedVideoFormatStdString));
157         Вызывает UE_LOGF(LogAjaMedia, Warning, "Detected Genlock signal '%ls' differs from expected '%ls'", *VideoFormatString, *ExpectedVideoFormatString)
159       Иначе
161         Вызывает UE_LOGF(LogAjaMedia, Warning, "Detected Genlock signal '%d' differs from expected '%d'", VideoFormat, MediaConfiguration.MediaMode.DeviceModeIdentifier )
168 Иначе
170   Записывает в bGenlockSignalValid значение false
172   Если (bShouldLogError)
174     Вызывает UE_LOGF(LogAjaMedia, Warning, "Genlock signal not detected")
178 Записывает в LastDetectedVideoFormat значение VideoFormat
179 Записывает в bLastDetectedVideoFormatInitialized значение true
180 Возвращает bGenlockSignalValid
```

<a id="sym-424584"></a>

## UAjaCustomTimeStep::Initialize_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 183 · function

```
bool UAjaCustomTimeStep::Initialize_Internal(UEngine * InEngine)
```

AST · строки 183–257

```
185 Вызывает check(SyncCallback == nullptr)
186 Записывает в SyncCallback значение new FAJACallback(this)
188 Объявляет — AJA::AJADeviceOptions DeviceOptions(MediaConfiguration.MediaConnection.Device.DeviceIdentifier);
191 Объявляет — AJA::AJASyncChannelOptions Options(*GetName());
192 Записывает в Options.CallbackInterface значение SyncCallback
193 Записывает в Options.ChannelIndex значение MediaConfiguration.MediaConnection.PortIdentifier
194 Записывает в Options.VideoFormatIndex значение MediaConfiguration.MediaMode.DeviceModeIdentifier
195 Записывает в Options.bOutput значение bUseReferenceIn
196 Записывает в Options.bWaitForFrameToBeReady значение bWaitForFrameToBeReady && !bUseReferenceIn
197 Записывает в Options.TransportType значение AJA::ETransportType::TT_SdiSingle
198 Записывает в Options.bAutoDetectFormat значение bAutoDetectFormat
199 Записывает в Options.bStopOnCardTimeout значение bStopOnCardTimeout
202 Объявляет — const EMediaIOTransportType TransportType = MediaConfiguration.MediaConnection.TransportType;
203 Объявляет — const EMediaIOQuadLinkTransportType QuadTransportType = MediaConfiguration.MediaConnection.QuadTransportType;
204 Выбор ветви — switch (TransportType)
206   Ветка EMediaIOTransportType::SingleLink
207     Записывает в Options.TransportType значение AJA::ETransportType::TT_SdiSingle
208     Выходит из ближайшего цикла или switch — break;
209   Ветка EMediaIOTransportType::DualLink
210     Записывает в Options.TransportType значение AJA::ETransportType::TT_SdiDual
211     Выходит из ближайшего цикла или switch — break;
212   Ветка EMediaIOTransportType::QuadLink
213     Записывает в Options.TransportType значение QuadTransportType == EMediaIOQuadLinkTransportType::SquareDivision ? AJA::ETransportType::TT_SdiQuadSQ : AJA::ETransportType::TT_SdiQuadTSI
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EMediaIOTransportType::HDMI
216     Записывает в Options.TransportType значение AJA::ETransportType::TT_Hdmi
217     Выходит из ближайшего цикла или switch — break;
221 Записывает в Options.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
222 Если (!Options.bOutput)
224   Выбор ветви — switch (TimecodeFormat)
226     Ветка EMediaIOTimecodeFormat::None
227       Записывает в Options.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
228       Выходит из ближайшего цикла или switch — break;
229     Ветка EMediaIOTimecodeFormat::LTC
230       Записывает в Options.TimecodeFormat значение AJA::ETimecodeFormat::TCF_LTC
231       Выходит из ближайшего цикла или switch — break;
232     Ветка EMediaIOTimecodeFormat::VITC
233       Записывает в Options.TimecodeFormat значение AJA::ETimecodeFormat::TCF_VITC1
234       Выходит из ближайшего цикла или switch — break;
235     Ветка default
236       Выходит из ближайшего цикла или switch — break;
240 Вызывает check(SyncChannel == nullptr)
241 Записывает в SyncChannel значение new AJA::AJASyncChannel()
242 Если (!SyncChannel->Initialize(DeviceOptions, Options))
244   Записывает в State значение ECustomTimeStepSynchronizationState::Error
245   Операция — delete SyncChannel
246   Записывает в SyncChannel значение nullptr
247   Операция — delete SyncCallback
248   Записывает в SyncCallback значение nullptr
249   Возвращает false
252 Ветка препроцессора — #if WITH_EDITORONLY_DATA
253   Записывает в InitializedEngine значение InEngine
256 Возвращает true
```

<a id="sym-424585"></a>

## UAjaCustomTimeStep::OnConfigurationAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 259 · function

```
void UAjaCustomTimeStep::OnConfigurationAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> InConfigurations,UEngine * InEngine,bool bReinitialize)
```

AST · строки 259–283

```
261 Объявляет — bool bConfigurationFound = false;
262 Перебор — for (const FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat& Configuration : InConfigurations)
264   Если (Configuration.Configuration.MediaConnection.Device.DeviceIdentifier == MediaConfiguration.MediaConnection.Device.DeviceIdentifier && Configuration.Configuration.MediaConnection.PortIdentifier == MediaConfiguration.MediaConnection.PortIdentifier)
267     Записывает в MediaConfiguration значение Configuration.Configuration
268     Записывает в bConfigurationFound значение true
269     Выходит из ближайшего цикла или switch — break;
272 Если (!bConfigurationFound)
274   Вызывает UE_LOGF(LogAjaMedia, Warning, "No configuration was detected for Custom Time Step '%ls'", *GetName())
275   Вызывает ReleaseResources()
276   Завершает вызов без значения
279 Если (bReinitialize)
281   Вызывает Initialize_Internal(InEngine)
```

<a id="sym-424586"></a>

## UAjaCustomTimeStep::UpdateTimeStep

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 285 · function

```
bool UAjaCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 285–381

```
287 Если (State == ECustomTimeStepSynchronizationState::Closed)
289   Возвращает true
292 Если (State == ECustomTimeStepSynchronizationState::Error)
294   Вызывает ReleaseResources()
295   Записывает в bLastDetectedVideoFormatInitialized значение false
296   Записывает в bIsPreviousSyncCountValid значение false
299   Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
300     Если (InitializedEngine && !GIsPlayInEditorWorld && GIsEditor)
302       Объявляет — constexpr double TimeBetweenAttempt = 1.0;
303       Если (FApp::GetCurrentTime() - LastAutoSynchronizeInEditorAppTime > TimeBetweenAttempt)
305         Вызывает Initialize(InitializedEngine)
306         Записывает в LastAutoSynchronizeInEditorAppTime значение FApp::GetCurrentTime()
310   Возвращает true
313 Вызывает check(State == ECustomTimeStepSynchronizationState::Synchronized || State == ECustomTimeStepSynchronizationState::Synchronizing)
317 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VSync"));
318 Если (!bWarnedAboutVSync)
320   Объявляет — bool bLockToVsync = CVar->GetValueOnGameThread() != 0;
321   Если (bLockToVsync)
323     Вызывает UE_LOGF(LogAjaMedia, Warning, "The Engine is using VSync and may break the 'genlock'")
324     Записывает в bWarnedAboutVSync значение true
330 Вызывает UpdateApplicationLastTime()
332 Объявляет — const double TimeBeforeSync = FPlatformTime::Seconds();
334 Объявляет — const bool bValidGenlockSignal = VerifyGenlockSignal();
335 Объявляет — const bool bWaitedForSync = WaitForSync();
337 Объявляет — const double TimeAfterSync = FPlatformTime::Seconds();
339 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
340   Если (!bValidGenlockSignal && bAutoDetectFormat)
342     Если (InitializedEngine && !GIsPlayInEditorWorld && GIsEditor)
344       Объявляет — constexpr double TimeBetweenAttempt = 3.0;
345       Если (FApp::GetCurrentTime() - LastAutoDetectInEditorAppTime > TimeBetweenAttempt)
347         Объявляет — constexpr bool bReinitialize = false;
348         Вызывает DetectConfiguration(InEngine, bReinitialize)
349         Записывает в LastAutoDetectInEditorAppTime значение FApp::GetCurrentTime()
355 Если (!bWaitedForSync)
357   Если (bAutoDetectFormat)
359     Записывает в State значение ECustomTimeStepSynchronizationState::Closed
360     Возвращает true
362   Иначе
364     Записывает в State значение ECustomTimeStepSynchronizationState::Error
365     Возвращает true
369 Если (bValidGenlockSignal)
371   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronized
373 Иначе
375   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
378 Вызывает UpdateAppTimes(TimeBeforeSync, TimeAfterSync)
380 Возвращает false
```

<a id="sym-424587"></a>

## UAjaCustomTimeStep::GetSynchronizationState

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 383 · function

```
ECustomTimeStepSynchronizationState UAjaCustomTimeStep::GetSynchronizationState() const
```

AST · строки 383–386

```
385 Возвращает State
```

<a id="sym-424588"></a>

## UAjaCustomTimeStep::GetFixedFrameRate

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 388 · function

```
FFrameRate UAjaCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 388–391

```
390 Возвращает MediaConfiguration.MediaMode.FrameRate
```

<a id="sym-424589"></a>

## UAjaCustomTimeStep::GetSyncRate

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 393 · function

```
FFrameRate UAjaCustomTimeStep::GetSyncRate() const
```

AST · строки 393–404

```
395 Объявляет — FFrameRate SyncRate = GetFixedFrameRate();
397 Если (MediaConfiguration.MediaMode.Standard == EMediaIOStandardType::ProgressiveSegmentedFrame || bWaitForBothFields)
400   Обновляет SyncRate.Numerator операцией *= с 2
403 Возвращает SyncRate
```

<a id="sym-424590"></a>

## UAjaCustomTimeStep::GetLastSyncCountDelta

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 406 · function

```
uint32 UAjaCustomTimeStep::GetLastSyncCountDelta() const
```

AST · строки 406–409

```
408 Возвращает SyncCountDelta
```

<a id="sym-424591"></a>

## UAjaCustomTimeStep::IsLastSyncDataValid

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 411 · function

```
bool UAjaCustomTimeStep::IsLastSyncDataValid() const
```

AST · строки 411–414

```
413 Возвращает bIsPreviousSyncCountValid
```

<a id="sym-424592"></a>

## UAjaCustomTimeStep::BeginDestroy

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 418 · function

```
void UAjaCustomTimeStep::BeginDestroy()
```

AST · строки 418–422

```
420 Вызывает ReleaseResources()
421 Вызывает Super::BeginDestroy()
```

<a id="sym-424593"></a>

## UAjaCustomTimeStep::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 425 · function

```
void UAjaCustomTimeStep::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 425–434

```
427 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaCustomTimeStep, bUseReferenceIn))
429   Записывает в MediaConfiguration значение FMediaIOConfiguration()
430   Записывает в MediaConfiguration.bIsInput значение !bUseReferenceIn
433 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-424594"></a>

## UAjaCustomTimeStep::WaitForSync

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 439 · function

```
bool UAjaCustomTimeStep::WaitForSync()
```

AST · строки 439–525

```
441 Вызывает check(SyncChannel)
443 Записывает в SyncCountDelta значение 1
445 Объявляет — const bool bWaitIsValid = SyncChannel->WaitForSync();
447 Если (!bWaitIsValid)
449   Ветка препроцессора — #if WITH_EDITORONLY_DATA
450     Если (bAutoDetectFormat && InitializedEngine)
452       Вызывает UE_LOGF(LogAjaMedia, Display, "Custom time step sync format changed, restarting time step...")
453       Записывает в bIgnoreWarningForOneFrame значение true
454       Объявляет — UEngine* Engine = InitializedEngine;
455       Вызывает Shutdown(Engine)
456       Вызывает Initialize(Engine)
457       Возвращает false
461   Записывает в State значение ECustomTimeStepSynchronizationState::Error
462   Записывает в bIsPreviousSyncCountValid значение false
463   Если (!bIgnoreWarningForOneFrame)
465     Вызывает UE_LOGF(LogAjaMedia, Error, "The Engine couldn't run fast enough to keep up with the CustomTimeStep Sync. The wait timed out.")
468   Возвращает false
471 Объявляет — uint32 NewSyncCount = 0;
472 Объявляет — const bool bIsNewSyncCountValid = SyncChannel->GetSyncCount(NewSyncCount);
474 Объявляет — const int32 ExpectedSyncCountsPerWait = GetExpectedSyncCountDelta();
476 Если (bIsNewSyncCountValid && bIsPreviousSyncCountValid && (NewSyncCount != (PreviousSyncCount + ExpectedSyncCountsPerWait)))
480   Объявляет — uint32 Difference = NewSyncCount - PreviousSyncCount - ExpectedSyncCountsPerWait;
481   Если (IsInterlaced() && UGenlockedCustomTimeStep::CVarExperimentalFieldFlipFix.GetValueOnAnyThread() && Difference % 2 != 0)
484     Объявляет — bool bSyncSuccess = true;
485     Цикл с условием — while (Difference % 2 != 0 && bSyncSuccess)
487       Записывает в bSyncSuccess значение SyncChannel->WaitForSync()
488       Если (bSyncSuccess)
490         Вызывает SyncChannel->GetSyncCount(NewSyncCount)
491         Записывает в Difference значение NewSyncCount - PreviousSyncCount - ExpectedSyncCountsPerWait
493       Иначе
495         Вызывает UE_LOGF(LogAjaMedia, Error, "The Engine couldn't run fast enough to keep up with the CustomTimeStep Sync. The wait timed out.")
500   Если (bEnableOverrunDetection)
502     Вызывает UE_LOGF(LogAjaMedia, Warning, "The Engine couldn't run fast enough to keep up with the CustomTimeStep Sync. '%d' frame(s) dropped.", NewSyncCount - PreviousSyncCount - ExpectedSyncCountsPerWait)
508 Если (bIsNewSyncCountValid)
510   Если (bIsPreviousSyncCountValid)
512     Записывает в SyncCountDelta значение NewSyncCount - PreviousSyncCount
515   Записывает в PreviousSyncCount значение NewSyncCount
518 Записывает в bIsPreviousSyncCountValid значение bIsNewSyncCountValid
519 Если (bIsPreviousSyncCountValid)
521   Записывает в bEncounteredInvalidAutoDetectFrame значение false
524 Возвращает true
```

<a id="sym-424595"></a>

## UAjaCustomTimeStep::ReleaseResources

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 527 · function

```
void UAjaCustomTimeStep::ReleaseResources()
```

AST · строки 527–545

```
529 Если (SyncChannel)
531   Вызывает SyncChannel->Uninitialize()
532   Операция — delete SyncChannel
533   Записывает в SyncChannel значение nullptr
534   Операция — delete SyncCallback
535   Записывает в SyncCallback значение nullptr
538 Записывает в bWarnedAboutVSync значение false
539 Записывает в bIsPreviousSyncCountValid значение false
541 Если (DeviceProvider)
543   Вызывает DeviceProvider->EndAutoDetectConfiguration()
```

<a id="sym-424596"></a>

## UAjaCustomTimeStep::DetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 547 · function

```
void UAjaCustomTimeStep::DetectConfiguration(class UEngine * InEngine,bool bReinitialize)
```

AST · строки 547–553

```
549 Если (DeviceProvider)
551   Вызывает DeviceProvider->AutoDetectConfiguration(FAjaDeviceProvider::FOnConfigurationAutoDetected::CreateUObject(this, &UAjaCustomTimeStep::OnConfigurationAutoDetected, InEngine, bReinitialize))
```

<a id="sym-424597"></a>

## UAjaCustomTimeStep::IsInterlaced

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaCustomTimeStep.cpp, строка 555 · function

```
bool UAjaCustomTimeStep::IsInterlaced() const
```

Результат определяет оператор == для левого операнда MediaConfiguration.MediaMode.Standard и правого операнда EMediaIOStandardType::Interlaced.

AST · строки 555–558

```
557 Возвращает MediaConfiguration.MediaMode.Standard == EMediaIOStandardType::Interlaced
```

<a id="sym-424598"></a>

## UAjaMediaSource::UAjaMediaSource

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 11 · function

```
UAjaMediaSource::UAjaMediaSource()
```

AST · строки 11–26

```
12 Инициализирует — : UCaptureCardMediaSource() , bCaptureWithAutoCirculating(true) , bCaptureAncillary(false) , MaxNumAncillaryFrameBuffer(8) , bCaptureAudio(false) , AudioChannel(EAjaMediaAudioChannel::Channel8) , MaxNumAudioFrameBuffer(8) , bCaptureVideo(true) , ColorFormat(EAjaMediaSourceColorFormat::YUV2_8bit) , MaxNumVideoFrameBuffer(8) , bLogDropFrame(true) , bEncodeTimecodeInTexel(false)
25 Вызывает AssignDefaultConfiguration()
```

<a id="sym-424599"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 32 · function

```
bool UAjaMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 32–64

```
34 Если (Key == AjaMediaOption::CaptureWithAutoCirculating)
36   Возвращает bCaptureWithAutoCirculating
38 Если (Key == AjaMediaOption::CaptureAncillary)
40   Возвращает bCaptureAncillary
42 Если (Key == AjaMediaOption::CaptureAudio)
44   Возвращает bCaptureAudio
46 Если (Key == AjaMediaOption::CaptureVideo)
48   Возвращает bCaptureVideo
50 Если (Key == AjaMediaOption::LogDropFrame)
52   Возвращает bLogDropFrame
54 Если (Key == AjaMediaOption::EncodeTimecodeInTexel)
56   Возвращает bEncodeTimecodeInTexel
58 Если (Key == AjaMediaOption::StopOnTimeout)
60   Возвращает bStopInputOnCardTimeout
63 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-424600"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 66 · function

```
int64 UAjaMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 66–130

```
68 Если (Key == AjaMediaOption::DeviceIndex)
70   Возвращает MediaConfiguration.MediaConnection.Device.DeviceIdentifier
72 Если (Key == AjaMediaOption::PortIndex)
74   Возвращает MediaConfiguration.MediaConnection.PortIdentifier
76 Если (Key == AjaMediaOption::TransportType)
78   Возвращает (int64)MediaConfiguration.MediaConnection.TransportType
80 Если (Key == AjaMediaOption::QuadTransportType)
82   Возвращает (int64)MediaConfiguration.MediaConnection.QuadTransportType
84 Если (Key == FMediaIOCoreMediaOption::FrameRateNumerator)
86   Возвращает MediaConfiguration.MediaMode.FrameRate.Numerator
88 Если (Key == FMediaIOCoreMediaOption::FrameRateDenominator)
90   Возвращает MediaConfiguration.MediaMode.FrameRate.Denominator
92 Если (Key == FMediaIOCoreMediaOption::ResolutionWidth)
94   Возвращает MediaConfiguration.MediaMode.Resolution.X
96 Если (Key == FMediaIOCoreMediaOption::ResolutionHeight)
98   Возвращает MediaConfiguration.MediaMode.Resolution.Y
100 Если (Key == AjaMediaOption::TimecodeFormat)
102   Возвращает (int64)AutoDetectableTimecodeFormat
104 Если (Key == AjaMediaOption::MaxAncillaryFrameBuffer)
106   Возвращает MaxNumAncillaryFrameBuffer
108 Если (Key == AjaMediaOption::AudioChannel)
110   Возвращает (int64)AudioChannel
112 Если (Key == AjaMediaOption::MaxAudioFrameBuffer)
114   Возвращает MaxNumAudioFrameBuffer
116 Если (Key == AjaMediaOption::AjaVideoFormat)
118   Возвращает MediaConfiguration.MediaMode.DeviceModeIdentifier
120 Если (Key == AjaMediaOption::ColorFormat)
122   Возвращает (int64)ColorFormat
124 Если (Key == AjaMediaOption::MaxVideoFrameBuffer)
126   Возвращает MaxNumVideoFrameBuffer
129 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-424601"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 132 · function

```
FString UAjaMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 132–139

```
134 Если (Key == FMediaIOCoreMediaOption::VideoModeName)
136   Возвращает MediaConfiguration.MediaMode.GetModeName().ToString()
138 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-424602"></a>

## UAjaMediaSource::HasMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 141 · function

```
bool UAjaMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 141–171

```
143 Если ((Key == AjaMediaOption::DeviceIndex) || (Key == AjaMediaOption::PortIndex) || (Key == AjaMediaOption::TransportType) || (Key == AjaMediaOption::QuadTransportType) || (Key == FMediaIOCoreMediaOption::FrameRateNumerator) || (Key == FMediaIOCoreMediaOption::FrameRateDenominator) || (Key == FMediaIOCoreMediaOption::ResolutionWidth) || (Key == FMediaIOCoreMediaOption::ResolutionHeight) || (Key == FMediaIOCoreMediaOption::VideoModeName) || (Key == AjaMediaOption::TimecodeFormat) || (Key == AjaMediaOption::CaptureWithAutoCirculating) || (Key == AjaMediaOption::CaptureAncillary) || (Key == AjaMediaOption::CaptureAudio) || (Key == AjaMediaOption::CaptureVideo) || (Key == AjaMediaOption::MaxAncillaryFrameBuffer) || (Key == AjaMediaOption::AudioChannel) || (Key == AjaMediaOption::MaxAudioFrameBuffer) || (Key == AjaMediaOption::AjaVideoFormat) || (Key == AjaMediaOption::ColorFormat) || (Key == AjaMediaOption::MaxVideoFrameBuffer) || (Key == AjaMediaOption::LogDropFrame) || (Key == AjaMediaOption::EncodeTimecodeInTexel) )
167   Возвращает true
170 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-424603"></a>

## UAjaMediaSource::GetUrl

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 177 · function

```
FString UAjaMediaSource::GetUrl() const
```

Возвращает результат MediaConfiguration.MediaConnection.ToUrl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает MediaConfiguration.MediaConnection.ToUrl()
```

<a id="sym-424604"></a>

## UAjaMediaSource::Validate

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 182 · function

```
bool UAjaMediaSource::Validate() const
```

AST · строки 182–287

```
184 Объявляет — FString FailureReason;
185 Если (bAutoDetectInput)
187   Если (!MediaConfiguration.MediaConnection.IsValid())
189     Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaConfiguration '%ls' is invalid.", *GetName())
190     Возвращает false
193 Иначе
195   Если (!MediaConfiguration.IsValid())
197     Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaConfiguration '%ls' is invalid.", *GetName())
198     Возвращает false
203 Если (!FAja::IsInitialized())
205   Вызывает UE_LOGF(LogAjaMedia, Warning, "Can't validate MediaSource '%ls'. the Aja library was not initialized.", *GetName())
206   Возвращает false
209 Если (!FAja::CanUseAJACard())
211   Вызывает UE_LOGF(LogAjaMedia, Warning, "Can't validate MediaSource '%ls' because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage", *GetName())
212   Возвращает false
215 Объявляет — TUniquePtr<AJA::AJADeviceScanner> Scanner = MakeUnique<AJA::AJADeviceScanner>();
216 Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
217 Объявляет — FMediaIODevice Device = MediaConfiguration.MediaConnection.Device;
219 Если (!Scanner->GetDeviceInfo(Device.DeviceIdentifier, DeviceInfo))
221   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that doesn't exist on this machine.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
222   Возвращает false
225 Если (!DeviceInfo.bIsSupported)
227   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that is not supported by the AJA SDK.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
228   Возвращает false
231 Если (DeviceInfo.NumSdiInput == 0 && DeviceInfo.NumHdmiInput == 0)
233   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that can't capture.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
234   Возвращает false
237 Если (bCaptureAncillary && !DeviceInfo.bCanDoCustomAnc)
239   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that can't capture Ancillary data.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
240   Возвращает false
243 Если (bUseTimeSynchronization && AutoDetectableTimecodeFormat == EMediaIOAutoDetectableTimecodeFormat::None)
245   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' uses time synchronization but hasn't enabled the timecode.", *GetName())
246   Возвращает false
249 Если (bCaptureVideo)
251   Если (ColorFormat == EAjaMediaSourceColorFormat::YUV2_8bit && !DeviceInfo.bSupportPixelFormat8bitYCBCR)
253     Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that doesn't support the 8bit YUV pixel format.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
254     Возвращает false
256   Если (ColorFormat == EAjaMediaSourceColorFormat::YUV_10bit && !DeviceInfo.bSupportPixelFormat10bitYCBCR)
258     Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' use the device '%ls' that doesn't support the 10bit YUV pixel format.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
259     Возвращает false
263 Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode && (!bUseTimeSynchronization || AutoDetectableTimecodeFormat == EMediaIOAutoDetectableTimecodeFormat::None))
265   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' uses 'Timecode' evaluation type which requires time synchronization and timecode enabled.", *GetName())
266   Возвращает false
269 Если (bFramelock && (!bRenderJIT || !bUseTimeSynchronization || AutoDetectableTimecodeFormat == EMediaIOAutoDetectableTimecodeFormat::None))
271   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' uses 'Framelock' which requires JIT rendering, time synchronization and timecode enabled.", *GetName())
272   Возвращает false
275 Если (!bRenderJIT && EvaluationType == EMediaIOSampleEvaluationType::Latest)
277   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' uses 'Latest' evaluation type which requires JIT rendering.", *GetName())
278   Возвращает false
281 Если (bFramelock)
283   Вызывает UE_LOGF(LogAjaMedia, Warning, "The MediaSource '%ls' uses 'Framelock' which has not been implemented yet. This option will be ignored.", *GetName())
286 Возвращает true
```

<a id="sym-424605"></a>

## UAjaMediaSource::GetDescriptionString

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 290 · function

```
FString UAjaMediaSource::GetDescriptionString() const
```

AST · строки 290–299

```
292 Объявляет — IMediaIOCoreDeviceProvider* DeviceProviderPtr = IMediaIOCoreModule::Get().GetDeviceProvider(FAjaDeviceProvider::GetProviderName());
293 Если (DeviceProviderPtr)
295   Возвращает DeviceProviderPtr->ToText(MediaConfiguration, bAutoDetectInput).ToString()
298 Возвращает Super::GetDescriptionString()
```

<a id="sym-424606"></a>

## UAjaMediaSource::GetDetailsPanelInfoElements

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 301 · function

```
void UAjaMediaSource::GetDetailsPanelInfoElements(TArray<TTuple<FText,FText,FText>> & OutInfoElements) const
```

AST · строки 301–345

```
303 Операция — #define LOCTEXT_NAMESPACE "AjaMediaSource"
304 Объявляет — IMediaIOCoreDeviceProvider* DeviceProviderPtr = IMediaIOCoreModule::Get().GetDeviceProvider(FAjaDeviceProvider::GetProviderName());
305 Если (!DeviceProviderPtr)
307   Завершает вызов без значения
310 Объявляет — const FText ConfigHeader = LOCTEXT("MediaConfigurationHeader", "Media Configuration");
312 Объявляет — const FText SourceText = FText::Format(LOCTEXT("TransportFormat", "{0} {1}"), DeviceProviderPtr->GetTransportName(MediaConfiguration.MediaConnection.TransportType, MediaConfiguration.MediaConnection.QuadTransportType), FText::AsNumber(MediaConfiguration.MediaConnection.PortIdentifier));
316 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("DeviceLabel", "Device"), FText::FromName(MediaConfiguration.MediaConnection.Device.DeviceName)))
317 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("SourceLabel", "Source"), SourceText))
320 Объявляет — const bool bShowAuto = bAutoDetectInput;
321 Объявляет — const bool bDetectedConfigurationAvailable = bShowAuto && HasLastDetectedConfiguration();
322 Объявляет — const FMediaIOConfiguration& EffectiveConfig = bDetectedConfigurationAvailable ? GetLastDetectedConfiguration() : MediaConfiguration;
323 Объявляет — const FText AutoNoSignal = LOCTEXT("AutoNoSignal", "Auto (no signal)");
325 Объявляет — const FText ResolutionText = (bShowAuto && !bDetectedConfigurationAvailable) ? AutoNoSignal : EffectiveConfig.MediaMode.GetModeName();
326 Объявляет — const FText StandardText = (bShowAuto && !bDetectedConfigurationAvailable) ? AutoNoSignal : UEnum::GetDisplayValueAsText(EffectiveConfig.MediaMode.Standard);
327 Объявляет — const FText FramerateText = (bShowAuto && !bDetectedConfigurationAvailable) ? AutoNoSignal : EffectiveConfig.MediaMode.FrameRate.ToPrettyText();
329 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("ResolutionLabel", "Resolution"), ResolutionText))
330 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("StandardLabel", "Standard"), StandardText))
331 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("FramerateLabel", "Framerate"), FramerateText))
333 Объявляет — const FText AdditionalHeader = LOCTEXT("AdditionalSettingsHeader", "Additional Settings");
334 Объявляет — const FText DisabledText = LOCTEXT("Disabled", "Disabled");
335 Объявляет — const FText AncillaryBufferText = FText::Format(LOCTEXT("AncillaryBufferFormat", "{0} buffered frames"), FText::AsNumber(MaxNumAncillaryFrameBuffer));
336 Объявляет — const FText AudioText = FText::Format(LOCTEXT("AudioFormat", "{0}, {1} buffered frames"), UEnum::GetDisplayValueAsText(AudioChannel), FText::AsNumber(MaxNumAudioFrameBuffer));
339 Вызывает OutInfoElements.Add(FInfoElement(AdditionalHeader, LOCTEXT("TimecodeFormatLabel", "Timecode Format"), UEnum::GetDisplayValueAsText(AutoDetectableTimecodeFormat)))
340 Вызывает OutInfoElements.Add(FInfoElement(AdditionalHeader, LOCTEXT("AncillaryLabel", "Ancillary"), bCaptureAncillary ? AncillaryBufferText : DisabledText))
341 Вызывает OutInfoElements.Add(FInfoElement(AdditionalHeader, LOCTEXT("AudioLabel", "Audio"), bCaptureAudio ? AudioText : DisabledText))
342 Вызывает OutInfoElements.Add(FInfoElement(AdditionalHeader, LOCTEXT("ColorConversionLabel", "Color Conversion"), FText::FromString(ColorConversionSettings.ToString())))
344 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-424607"></a>

## UAjaMediaSource::CanEditChange

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 349 · function

```
bool UAjaMediaSource::CanEditChange(const FProperty * InProperty) const
```

AST · строки 349–367

```
351 Если (!Super::CanEditChange(InProperty))
353   Возвращает false
356 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaSource, bEncodeTimecodeInTexel))
358   Возвращает AutoDetectableTimecodeFormat != EMediaIOAutoDetectableTimecodeFormat::None && bCaptureVideo
361 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTimeSynchronizableMediaSource, bUseTimeSynchronization))
363   Возвращает AutoDetectableTimecodeFormat != EMediaIOAutoDetectableTimecodeFormat::None
366 Возвращает true
```

<a id="sym-424608"></a>

## UAjaMediaSource::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 369 · function

```
void UAjaMediaSource::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 369–398

```
371 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaSource, AutoDetectableTimecodeFormat))
373   Если (AutoDetectableTimecodeFormat == EMediaIOAutoDetectableTimecodeFormat::None)
375     Записывает в bUseTimeSynchronization значение false
376     Записывает в bEncodeTimecodeInTexel значение false
377     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::PlatformTime
378     Записывает в bFramelock значение false
382 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, EvaluationType))
385   Если (AutoDetectableTimecodeFormat == EMediaIOAutoDetectableTimecodeFormat::None || !bUseTimeSynchronization)
387     Записывает в EvaluationType значение (EvaluationType == EMediaIOSampleEvaluationType::Timecode ? EMediaIOSampleEvaluationType::PlatformTime : EvaluationType)
391   Если (!bRenderJIT)
393     Записывает в EvaluationType значение (EvaluationType == EMediaIOSampleEvaluationType::Latest ? EMediaIOSampleEvaluationType::PlatformTime : EvaluationType)
397 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-424609"></a>

## UAjaMediaSource::PostLoad

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 401 · function

```
void UAjaMediaSource::PostLoad()
```

AST с фрагментами · строки 401–426

```
403 Вызывает Super::PostLoad()
405 Вызывает AssignDefaultConfiguration()
407 Ветка препроцессора — #if WITH_EDITORONLY_DATA
408   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (TimecodeFormat_DEPRECATED != EMediaIOTimecodeFormat::None)
411   Выбор ветви — switch (TimecodeFormat_DEPRECATED)
413     Ветка EMediaIOTimecodeFormat::LTC
414       Записывает в AutoDetectableTimecodeFormat значение EMediaIOAutoDetectableTimecodeFormat::LTC
415       Выходит из ближайшего цикла или switch — break;
416     Ветка EMediaIOTimecodeFormat::VITC
417       Записывает в AutoDetectableTimecodeFormat значение EMediaIOAutoDetectableTimecodeFormat::VITC
418       Выходит из ближайшего цикла или switch — break;
419     Ветка default
420       Выходит из ближайшего цикла или switch — break;
422   Записывает в TimecodeFormat_DEPRECATED значение EMediaIOTimecodeFormat::None
424   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-424610"></a>

## UAjaMediaSource::AssignDefaultConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaMediaSource.cpp, строка 429 · function

```
void UAjaMediaSource::AssignDefaultConfiguration()
```

AST · строки 429–445

```
431 Если (!MediaConfiguration.IsValid())
433   Объявляет — const FAjaDeviceProvider DeviceProvider;
434   Объявляет — const TArray<FMediaIOConfiguration> Configurations = DeviceProvider.GetConfigurations();
435   Перебор — for (const FMediaIOConfiguration& Configuration : Configurations)
437     Если (Configuration.bIsInput)
439       Записывает в MediaConfiguration значение Configuration
440       Записывает в bRenderJIT значение false
441       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-424611"></a>

## UAjaTimecodeProvider::FAJACallback::FAJACallback

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 19 · function

```
UAjaTimecodeProvider::FAJACallback::FAJACallback(UAjaTimecodeProvider * InOwner)
```

AST · строки 19–21

```
20 Инициализирует — : Owner(InOwner)
21 Пустое тело функции.
```

<a id="sym-424612"></a>

## UAjaTimecodeProvider::FAJACallback::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 24 · function

```
void UAjaTimecodeProvider::FAJACallback::OnInitializationCompleted(bool bSucceed)
```

AST · строки 24–31

```
26 Записывает в Owner->State значение bSucceed ? ETimecodeProviderSynchronizationState::Synchronized : ETimecodeProviderSynchronizationState::Error
27 Если (!bSucceed)
29   Вызывает UE_LOGF(LogAjaMedia, Error, "The initialization of '%ls' failed. The TimecodeProvider won't be synchronized.", *Owner->GetName())
```

<a id="sym-424613"></a>

## UAjaTimecodeProvider::UAjaTimecodeProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 36 · function

```
UAjaTimecodeProvider::UAjaTimecodeProvider()
```

AST · строки 36–46

```
37 Инициализирует — : TimecodeChannel(nullptr) , SyncCallback(nullptr) #if WITH_EDITORONLY_DATA , InitializedEngine(nullptr) , LastAutoSynchronizeInEditorAppTime(0.0) #endif , State(ETimecodeProviderSynchronizationState::Closed)
45 Записывает в DeviceProvider значение MakeUnique<FAjaDeviceProvider>()
```

<a id="sym-424614"></a>

## UAjaTimecodeProvider::FetchTimecode

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 48 · function

```
bool UAjaTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

AST · строки 48–72

```
50 Если (!TimecodeChannel || (State != ETimecodeProviderSynchronizationState::Synchronized))
52   Возвращает false
55 Объявляет — AJA::FTimecode NewTimecode;
57 Если (!TimecodeChannel->GetTimecode(NewTimecode))
59   Записывает в State значение ETimecodeProviderSynchronizationState::Error
60   Возвращает false
66 Объявляет — FFrameRate FrameRate = bUseDedicatedPin ? LTCConfiguration.LtcFrameRate : TimecodeConfiguration.MediaConfiguration.MediaMode.FrameRate;
67 Объявляет — FTimecode Timecode = FAja::ConvertAJATimecode2Timecode(NewTimecode, FrameRate);
69 Записывает в OutFrameTime значение FQualifiedFrameTime(Timecode, FrameRate)
71 Возвращает true
```

<a id="sym-424615"></a>

## UAjaTimecodeProvider::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 74 · function

```
bool UAjaTimecodeProvider::Initialize(class UEngine * InEngine)
```

AST · строки 74–113

```
76 Ветка препроцессора — #if WITH_EDITORONLY_DATA
77   Записывает в InitializedEngine значение nullptr
80 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
82 Если (!FAja::IsInitialized())
84   Записывает в State значение ETimecodeProviderSynchronizationState::Error
85   Вызывает UE_LOGF(LogAjaMedia, Warning, "The TimecodeProvider '%ls' can't be initialized. AJA is not initialized on your machine.", *GetName())
86   Возвращает false
89 Если (!FAja::CanUseAJACard())
91   Записывает в State значение ETimecodeProviderSynchronizationState::Error
92   Вызывает UE_LOGF(LogAjaMedia, Warning, "The TimecodeProvider '%ls' can't be initialized because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage", *GetName())
93   Возвращает false
96 Если (bAutoDetectTimecode && !bUseDedicatedPin && !bUseReferenceIn)
98   Вызывает DeviceProvider->AutoDetectConfiguration(FAjaDeviceProvider::FOnConfigurationAutoDetected::CreateUObject(this, &UAjaTimecodeProvider::OnConfigurationAutoDetected, InEngine))
99   Возвращает true
101 Иначе
103   Объявляет — FString FailureReason;
104   Если ((bUseDedicatedPin && !LTCConfiguration.IsValid()) || (!bUseDedicatedPin && !TimecodeConfiguration.IsValid()))
106     Записывает в State значение ETimecodeProviderSynchronizationState::Error
107     Вызывает UE_LOGF(LogAjaMedia, Warning, "The TimecodeProvider '%ls' configuration is invalid.", *GetName())
108     Возвращает false
112 Возвращает Initialize_Internal(InEngine, AJA::AJATimecodeChannelOptions(*GetName()))
```

<a id="sym-424616"></a>

## UAjaTimecodeProvider::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 115 · function

```
void UAjaTimecodeProvider::Shutdown(class UEngine * InEngine)
```

AST · строки 115–123

```
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA
118   Записывает в InitializedEngine значение nullptr
121 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
122 Вызывает ReleaseResources()
```

<a id="sym-424617"></a>

## UAjaTimecodeProvider::BeginDestroy

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 125 · function

```
void UAjaTimecodeProvider::BeginDestroy()
```

AST · строки 125–129

```
127 Вызывает ReleaseResources()
128 Вызывает Super::BeginDestroy()
```

<a id="sym-424618"></a>

## UAjaTimecodeProvider::Serialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 131 · function

```
void UAjaTimecodeProvider::Serialize(FArchive & Ar)
```

AST · строки 131–142

```
133 Вызывает Super::Serialize(Ar)
135 Вызывает Ar.UsingCustomVersion(FVirtualProductionObjectVersion::GUID)
137 Если (Ar.IsLoading() && Ar.CustomVer(FVirtualProductionObjectVersion::GUID) < FVirtualProductionObjectVersion::SupportAjaLTCPin)
140   Записывает в bUseDedicatedPin значение bUseReferenceIn
```

<a id="sym-424619"></a>

## UAjaTimecodeProvider::PostLoad

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 144 · function

```
void UAjaTimecodeProvider::PostLoad()
```

AST с фрагментами · строки 144–163

```
146 Вызывает Super::PostLoad()
148 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (VideoConfiguration_DEPRECATED.TimecodeFormat != EMediaIOTimecodeFormat::None)
152   Записывает в TimecodeConfiguration.TimecodeFormat значение UE::MediaIO::ToAutoDetectableTimecodeFormat(VideoConfiguration_DEPRECATED.TimecodeFormat)
153   Записывает в VideoConfiguration_DEPRECATED.TimecodeFormat значение EMediaIOTimecodeFormat::None
156   Если (VideoConfiguration_DEPRECATED.IsValid())
158     Записывает в TimecodeConfiguration.MediaConfiguration значение VideoConfiguration_DEPRECATED.MediaConfiguration
159     Записывает в VideoConfiguration_DEPRECATED.MediaConfiguration значение FMediaIOConfiguration()
161   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-424620"></a>

## UAjaTimecodeProvider::ReleaseResources

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 166 · function

```
void UAjaTimecodeProvider::ReleaseResources()
```

AST · строки 166–183

```
168 Если (TimecodeChannel)
170   Вызывает TimecodeChannel->Uninitialize()
171   Операция — delete TimecodeChannel
172   Записывает в TimecodeChannel значение nullptr
174   Вызывает check(SyncCallback)
175   Операция — delete SyncCallback
176   Записывает в SyncCallback значение nullptr
179 Если (DeviceProvider)
181   Вызывает DeviceProvider->EndAutoDetectConfiguration()
```

<a id="sym-424621"></a>

## UAjaTimecodeProvider::GetTickableTickType

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 185 · function

```
ETickableTickType UAjaTimecodeProvider::GetTickableTickType() const
```

AST · строки 185–192

```
187 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
188   Возвращает ETickableTickType::Conditional
189   Ветка препроцессора — #else
190     Возвращает ETickableTickType::Never
```

<a id="sym-424622"></a>

## UAjaTimecodeProvider::IsTickable

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 194 · function

```
bool UAjaTimecodeProvider::IsTickable() const
```

Результат определяет оператор == для левого операнда State и правого операнда ETimecodeProviderSynchronizationState::Error.

AST · строки 194–197

```
196 Возвращает State == ETimecodeProviderSynchronizationState::Error
```

<a id="sym-424623"></a>

## UAjaTimecodeProvider::Tick

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 199 · function

```
void UAjaTimecodeProvider::Tick(float DeltaTime)
```

AST · строки 199–218

```
201 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
202   Если (State == ETimecodeProviderSynchronizationState::Error)
204     Вызывает ReleaseResources()
207     Если (InitializedEngine && !GIsPlayInEditorWorld && GIsEditor)
209       Объявляет — const double TimeBetweenAttempt = 1.0;
210       Если (FApp::GetCurrentTime() - LastAutoSynchronizeInEditorAppTime > TimeBetweenAttempt)
212         Вызывает Initialize(InitializedEngine)
213         Записывает в LastAutoSynchronizeInEditorAppTime значение FApp::GetCurrentTime()
```

<a id="sym-424624"></a>

## UAjaTimecodeProvider::OnConfigurationAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 220 · function

```
void UAjaTimecodeProvider::OnConfigurationAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> InConfigurations,class UEngine * InEngine)
```

AST · строки 220–245

```
222 Объявляет — AJA::AJATimecodeChannelOptions Options(*GetName());
224 Объявляет — bool bConfigurationFound = false;
225 Перебор — for (const FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat& Configuration : InConfigurations)
227   Если (Configuration.Configuration.MediaConnection.Device.DeviceIdentifier == TimecodeConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier && Configuration.Configuration.MediaConnection.PortIdentifier == TimecodeConfiguration.MediaConfiguration.MediaConnection.PortIdentifier)
230     Записывает в TimecodeConfiguration.MediaConfiguration значение Configuration.Configuration
231     Записывает в TimecodeConfiguration.TimecodeFormat значение UE::MediaIO::ToAutoDetectableTimecodeFormat(Configuration.TimecodeFormat)
232     Записывает в bConfigurationFound значение true
233     Выходит из ближайшего цикла или switch — break;
237 Если (!bConfigurationFound)
239   Вызывает UE_LOGF(LogAjaMedia, Warning, "No configuration was detected for TimecodeProvider '%ls'", *GetName())
240   Вызывает ReleaseResources()
241   Завершает вызов без значения
244 Вызывает Initialize_Internal(InEngine, Options)
```

<a id="sym-424625"></a>

## UAjaTimecodeProvider::Initialize_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Assets/AjaTimecodeProvider.cpp, строка 247 · function

```
bool UAjaTimecodeProvider::Initialize_Internal(class UEngine * InEngine,AJA::AJATimecodeChannelOptions InOptions)
```

AST · строки 247–335

```
249 Вызывает check(SyncCallback == nullptr)
250 Записывает в SyncCallback значение new FAJACallback(this)
252 Объявляет — const int32 DeviceIndex = bUseDedicatedPin ? LTCConfiguration.Device.DeviceIdentifier : TimecodeConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier;
253 Если (DeviceIndex == -1)
255   Записывает в State значение ETimecodeProviderSynchronizationState::Error
256   Вызывает ReleaseResources()
257   Возвращает false
260 Объявляет — AJA::AJADeviceOptions DeviceOptions(DeviceIndex);
262 Записывает в InOptions.CallbackInterface значение SyncCallback
263 Записывает в InOptions.bUseDedicatedPin значение bUseDedicatedPin
264 Записывает в InOptions.bAutoDetectFormat значение bAutoDetectTimecode
266 Если (bUseDedicatedPin)
268   Записывает в InOptions.bReadTimecodeFromReferenceIn значение bUseReferenceIn
269   Записывает в InOptions.LTCSourceIndex значение LTCConfiguration.LtcIndex
270   Записывает в InOptions.LTCFrameRateNumerator значение LTCConfiguration.LtcFrameRate.Numerator
271   Записывает в InOptions.LTCFrameRateDenominator значение LTCConfiguration.LtcFrameRate.Denominator
273 Иначе
275   Записывает в InOptions.bReadTimecodeFromReferenceIn значение false
276   Записывает в InOptions.LTCSourceIndex значение 0
278   Записывает в InOptions.ChannelIndex значение TimecodeConfiguration.MediaConfiguration.MediaConnection.PortIdentifier
279   Записывает в InOptions.VideoFormatIndex значение TimecodeConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier
281   Записывает в InOptions.TransportType значение AJA::ETransportType::TT_SdiSingle
283   Объявляет — const EMediaIOTransportType TransportType = TimecodeConfiguration.MediaConfiguration.MediaConnection.TransportType;
284   Объявляет — const EMediaIOQuadLinkTransportType QuadTransportType = TimecodeConfiguration.MediaConfiguration.MediaConnection.QuadTransportType;
285   Выбор ветви — switch (TransportType)
287     Ветка EMediaIOTransportType::SingleLink
288       Записывает в InOptions.TransportType значение AJA::ETransportType::TT_SdiSingle
289       Выходит из ближайшего цикла или switch — break;
290     Ветка EMediaIOTransportType::DualLink
291       Записывает в InOptions.TransportType значение AJA::ETransportType::TT_SdiDual
292       Выходит из ближайшего цикла или switch — break;
293     Ветка EMediaIOTransportType::QuadLink
294       Записывает в InOptions.TransportType значение QuadTransportType == EMediaIOQuadLinkTransportType::SquareDivision ? AJA::ETransportType::TT_SdiQuadSQ : AJA::ETransportType::TT_SdiQuadTSI
295       Выходит из ближайшего цикла или switch — break;
296     Ветка EMediaIOTransportType::HDMI
297       Записывает в InOptions.TransportType значение AJA::ETransportType::TT_Hdmi
298       Выходит из ближайшего цикла или switch — break;
302   Записывает в InOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
303   Выбор ветви — switch (TimecodeConfiguration.TimecodeFormat)
305     Ветка EMediaIOAutoDetectableTimecodeFormat::None
306       Записывает в InOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
307       Выходит из ближайшего цикла или switch — break;
308     Ветка EMediaIOAutoDetectableTimecodeFormat::LTC
309       Записывает в InOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_LTC
310       Выходит из ближайшего цикла или switch — break;
311     Ветка EMediaIOAutoDetectableTimecodeFormat::VITC
312       Записывает в InOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_VITC1
313       Выходит из ближайшего цикла или switch — break;
314     Ветка default
315       Выходит из ближайшего цикла или switch — break;
319 Вызывает check(TimecodeChannel == nullptr)
320 Записывает в TimecodeChannel значение new AJA::AJATimecodeChannel()
322 Если (!TimecodeChannel->Initialize(DeviceOptions, InOptions))
324   Записывает в State значение ETimecodeProviderSynchronizationState::Error
325   Вызывает ReleaseResources()
326   Возвращает false
329 Ветка препроцессора — #if WITH_EDITORONLY_DATA
330   Записывает в InitializedEngine значение InEngine
333 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronizing
334 Возвращает true
```

<a id="sym-424626"></a>

## FAjaMediaAudioSample::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaAudioSample.h, строка 18 · function

```
bool FAjaMediaAudioSample::Initialize(const AJA::AJAAudioFrameData & InAudioData,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

AST · строки 18–27

```
20 Возвращает Super::Initialize( reinterpret_cast<int32*>(InAudioData.AudioBuffer) , InAudioData.AudioBufferSize / sizeof(int32) , InAudioData.NumChannels , InAudioData.AudioRate , InTime , InTimecode)
```

<a id="sym-424627"></a>

## FAjaMediaAudioSample::RequestBuffer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaAudioSample.h, строка 29 · function

```
void * FAjaMediaAudioSample::RequestBuffer(uint32 InBufferSize)
```

AST · строки 29–32

```
31 Возвращает Super::RequestBuffer(InBufferSize / sizeof(int32))
```

<a id="sym-424628"></a>

## __anon01ef570b0102

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 55 · function

```
__anon01ef570b0102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Записывает в bAjaWriteOutputRawDataCmdEnable значение true
```

<a id="sym-424629"></a>

## FAjaMediaPlayer::FAjaMediaPlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 61 · function

```
FAjaMediaPlayer::FAjaMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 61–70

```
62 Инициализирует — : Super(InEventSink) , AudioSamplePool(MakeUnique<FAjaMediaAudioSamplePool>()) , MetadataSamplePool(MakeUnique<FAjaMediaBinarySamplePool>()) , TextureSamplePool(MakeUnique<FAjaMediaTextureSamplePool>()) , EventSink(InEventSink) , AjaColorSettings(MakeShared<FNativeMediaSourceColorSettings>()) , DeviceProvider(MakePimpl<FAjaDeviceProvider>())
69 Пустое тело функции.
```

<a id="sym-424630"></a>

## FAjaMediaPlayer::~FAjaMediaPlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 73 · function

```
FAjaMediaPlayer::~FAjaMediaPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Close()
```

<a id="sym-424631"></a>

## FAjaMediaPlayer::Open

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 88 · function

```
bool FAjaMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

AST · строки 88–121

```
90 Записывает в bAddedSynchronizedSamples значение false
92 Если (!FAja::CanUseAJACard())
94   Вызывает UE_LOGF(LogAjaMedia, Warning, "The AjaMediaPlayer can't open URL '%ls' because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage", *Url)
95   Возвращает false
98 Если (!Super::Open(Url, Options))
100   Возвращает false
103 Объявляет — const EMediaIOAutoDetectableTimecodeFormat Timecode = (EMediaIOAutoDetectableTimecodeFormat)(Options->GetMediaOption(AjaMediaOption::TimecodeFormat, (int64)EMediaIOAutoDetectableTimecodeFormat::None));
104 Объявляет — const bool bAutoDetectTimecode = Timecode == EMediaIOAutoDetectableTimecodeFormat::Auto;
105 Объявляет — const bool bAutoDetectVideoFormat = bAutoDetect;
107 Если (!bAutoDetectTimecode)
109   Записывает в TimecodeFormat значение UE::MediaIO::FromAutoDetectableTimecodeFormat(Timecode)
111 Если (bAutoDetectTimecode || bAutoDetectVideoFormat)
113   Вызывает DeviceProvider->AutoDetectConfiguration(FAjaDeviceProvider::FOnConfigurationAutoDetected::CreateRaw(this, &FAjaMediaPlayer::OnAutoDetected, Url, Options, bAutoDetectVideoFormat, bAutoDetectTimecode))
114   Возвращает true
116 Иначе
118   Объявляет — AJA::AJAInputOutputChannelOptions AjaOptions(TEXT("MediaPlayer"), Options->GetMediaOption(AjaMediaOption::PortIndex, (int64)0));
119   Возвращает Open_Internal(Url, Options, AjaOptions)
```

<a id="sym-424632"></a>

## FAjaMediaPlayer::Close

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 123 · function

```
void FAjaMediaPlayer::Close()
```

AST · строки 123–160

```
125 Записывает в AjaThreadNewState значение EMediaState::Closed
127 Вызывает DeviceProvider->EndAutoDetectConfiguration()
129 Если (InputChannel)
131   Вызывает InputChannel->Uninitialize()
132   Операция — delete InputChannel
133   Записывает в InputChannel значение nullptr
136 Вызывает AudioSamplePool->Reset()
137 Вызывает MetadataSamplePool->Reset()
138 Вызывает TextureSamplePool->Reset()
141 Вызывает Samples->EnableTimedDataChannels(this, EMediaIOSampleType::None)
143 Вызывает AjaThreadCurrentAncSample.Reset()
144 Вызывает AjaThreadCurrentAncF2Sample.Reset()
145 Вызывает AjaThreadCurrentAudioSample.Reset()
146 Вызывает AjaThreadCurrentTextureSample.Reset()
148 Ветка препроцессора — #if WITH_EDITOR
149   Объявляет — TWeakObjectPtr<UObject> WeakSourceObj = MediaSourceObject;
150   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSourceObj]() { if (UCaptureCardMediaSource* Source = Cast<UCaptureCardMediaSource>(WeakSourceObj.Get())) { Source->ClearLastDetectedConfiguration(); } })
159 Вызывает Super::Close()
```

<a id="sym-424633"></a>

## FAjaMediaPlayer::Close::__anon01ef570b0202

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 151 · function

```
FAjaMediaPlayer::Close::__anon01ef570b0202()
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [WeakSourceObj]
152 Если (UCaptureCardMediaSource* Source = Cast<UCaptureCardMediaSource>(WeakSourceObj.Get()))
154   Вызывает Source->ClearLastDetectedConfiguration()
```

<a id="sym-424634"></a>

## FAjaMediaPlayer::GetPlayerPluginGUID

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 162 · function

```
FGuid FAjaMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 162–166

```
164 Объявляет — static FGuid PlayerPluginGUID(0xfde28f0a, 0xf72c4cb9, 0x9c1358fb, 0x1ae552d9);
165 Возвращает PlayerPluginGUID
```

<a id="sym-424635"></a>

## FAjaMediaPlayer::GetStats

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 169 · function

```
FString FAjaMediaPlayer::GetStats() const
```

AST · строки 169–211

```
171 Объявляет — FString Stats;
173 Обновляет Stats операцией += с FString::Printf(TEXT("		Input port: %s\n"), *GetUrl())
174 Обновляет Stats операцией += с FString::Printf(TEXT("		Frame rate: %s\n"), *VideoFrameRate.ToPrettyText().ToString())
175 Обновляет Stats операцией += с FString::Printf(TEXT("		  AJA Mode: %s\n"), *VideoTrackFormat.TypeName)
177 Обновляет Stats операцией += с TEXT("\n\n")
178 Обновляет Stats операцией += с TEXT("Status\n")
180 Если (bUseFrameTimecode)
183   Обновляет Stats операцией += с FString::Printf(TEXT("		Newest Timecode: %02d:%02d:%02d:%02d\n"), AjaThreadPreviousFrameTimecode.Hours, AjaThreadPreviousFrameTimecode.Minutes, AjaThreadPreviousFrameTimecode.Seconds, AjaThreadPreviousFrameTimecode.Frames)
185 Иначе
187   Обновляет Stats операцией += с FString::Printf(TEXT("		Timecode: Not Enabled\n"))
190 Если (bUseVideo)
192   Обновляет Stats операцией += с FString::Printf(TEXT("		Buffered video frames: %d\n"), GetSamples().NumVideoSamples())
194 Иначе
196   Обновляет Stats операцией += с FString::Printf(TEXT("		Buffered video frames: Not enabled\n"))
199 Если (bUseAudio)
201   Обновляет Stats операцией += с FString::Printf(TEXT("		Buffered audio frames: %d\n"), GetSamples().NumAudioSamples())
203 Иначе
205   Обновляет Stats операцией += с FString::Printf(TEXT("		Buffered audio frames: Not enabled\n"))
208 Обновляет Stats операцией += с FString::Printf(TEXT("		Frames dropped: %d"), LastFrameDropCount)
210 Возвращает Stats
```

<a id="sym-424636"></a>

## FAjaMediaPlayer::GetDisplayIcon

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 214 · function

```
const FSlateBrush * FAjaMediaPlayer::GetDisplayIcon() const
```

AST · строки 214–217

```
216 Возвращает IAjaMediaModule::Get().GetStyle()->GetBrush("AjaMediaIcon")
```

<a id="sym-424637"></a>

## FAjaMediaPlayer::TickFetch

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 220 · function

```
void FAjaMediaPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 220–228

```
222 Вызывает Super::TickFetch(DeltaTime, Timecode)
223 Если (InputChannel && CurrentState == EMediaState::Playing)
225   Вызывает ProcessFrame()
226   Вызывает VerifyFrameDropCount()
```

<a id="sym-424638"></a>

## FAjaMediaPlayer::TickInput

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 230 · function

```
void FAjaMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 230–257

```
233 Объявляет — EMediaState NewState = AjaThreadNewState;
235 Если (NewState != CurrentState)
237   Записывает в CurrentState значение NewState
238   Если (CurrentState == EMediaState::Playing)
240     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
241     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
242     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
244   Иначе
244     Если (NewState == EMediaState::Error)
246       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
247       Вызывает Close()
251 Если (CurrentState != EMediaState::Playing)
253   Завершает вызов без значения
256 Вызывает TickTimeManagement()
```

<a id="sym-424639"></a>

## FAjaMediaPlayer::ProcessFrame

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 262 · function

```
void FAjaMediaPlayer::ProcessFrame()
```

AST · строки 262–270

```
264 Если (CurrentState == EMediaState::Playing)
267   Записывает в AudioTrackFormat.NumChannels значение AjaThreadAudioChannels
268   Записывает в AudioTrackFormat.SampleRate значение AjaThreadAudioSampleRate
```

<a id="sym-424640"></a>

## FAjaMediaPlayer::VerifyFrameDropCount

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 272 · function

```
void FAjaMediaPlayer::VerifyFrameDropCount()
```

AST · строки 272–336

```
275 Если (bVerifyFrameDropCount)
277   Объявляет — uint32 FrameDropCount = AjaThreadFrameDropCount;
278   Если (FrameDropCount > LastFrameDropCount)
280     Обновляет PreviousFrameDropCount операцией += с FrameDropCount - LastFrameDropCount
282     Объявляет — static const int32 NumMaxFrameBeforeWarning = 50;
283     Если (PreviousFrameDropCount % NumMaxFrameBeforeWarning == 0)
285       Вызывает UE_LOGF(LogAjaMedia, Warning, "Loosing frames on AJA input %ls. The current count is %d.", *GetUrl(), PreviousFrameDropCount)
288   Иначе
288     Если (PreviousFrameDropCount > 0)
290       Вызывает UE_LOGF(LogAjaMedia, Warning, "Lost %d frames on input %ls. Unreal Engine's frame rate is too slow and the capture card was not able to send the frame(s) to Unreal.", PreviousFrameDropCount, *GetUrl())
291       Записывает в PreviousFrameDropCount значение 0
293   Записывает в LastFrameDropCount значение FrameDropCount
297   Если (!IsJustInTimeRenderingEnabled())
299     Объявляет — const int32 CurrentMetadataDropCount = Samples->GetMetadataFrameDropCount();
300     Объявляет — int32 DeltaMetadataDropCount = CurrentMetadataDropCount;
301     Если (CurrentMetadataDropCount >= PreviousMetadataFrameDropCount)
303       Записывает в DeltaMetadataDropCount значение CurrentMetadataDropCount - PreviousMetadataFrameDropCount
305     Записывает в PreviousMetadataFrameDropCount значение CurrentMetadataDropCount
306     Если (DeltaMetadataDropCount > 0)
308       Вызывает UE_LOGF(LogAjaMedia, Warning, "Lost %d metadata frames on input %ls. Frame rate is either too slow or buffering capacity is too small.", DeltaMetadataDropCount, *GetUrl())
311     Объявляет — const int32 CurrentAudioDropCount = Samples->GetAudioFrameDropCount();
312     Объявляет — int32 DeltaAudioDropCount = CurrentAudioDropCount;
313     Если (CurrentAudioDropCount >= PreviousAudioFrameDropCount)
315       Записывает в DeltaAudioDropCount значение CurrentAudioDropCount - PreviousAudioFrameDropCount
317     Записывает в PreviousAudioFrameDropCount значение CurrentAudioDropCount
318     Если (DeltaAudioDropCount > 0)
320       Вызывает UE_LOGF(LogAjaMedia, Warning, "Lost %d audio frames on input %ls. Frame rate is either too slow or buffering capacity is too small.", DeltaAudioDropCount, *GetUrl())
323     Объявляет — const int32 CurrentVideoDropCount = Samples->GetVideoFrameDropCount();
324     Объявляет — int32 DeltaVideoDropCount = CurrentVideoDropCount;
325     Если (CurrentVideoDropCount >= PreviousVideoFrameDropCount)
327       Записывает в DeltaVideoDropCount значение CurrentVideoDropCount - PreviousVideoFrameDropCount
329     Записывает в PreviousVideoFrameDropCount значение CurrentVideoDropCount
330     Если (DeltaVideoDropCount > 0)
332       Вызывает UE_LOGF(LogAjaMedia, Warning, "Lost %d video frames on input %ls. Frame rate is either too slow or buffering capacity is too small.", DeltaVideoDropCount, *GetUrl())
```

<a id="sym-424641"></a>

## FAjaMediaPlayer::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 342 · function

```
void FAjaMediaPlayer::OnInitializationCompleted(bool bSucceed)
```

AST · строки 342–349

```
344 Если (bSucceed)
346   Записывает в LastFrameDropCount значение InputChannel->GetFrameDropCount()
348 Записывает в AjaThreadNewState значение bSucceed ? EMediaState::Playing : EMediaState::Error
```

<a id="sym-424642"></a>

## FAjaMediaPlayer::OnCompletion

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 352 · function

```
void FAjaMediaPlayer::OnCompletion(bool bSucceed)
```

AST · строки 352–362

```
354 Если (bAutoDetect)
356   Записывает в AjaThreadNewState значение EMediaState::Paused
358 Иначе
360   Записывает в AjaThreadNewState значение bSucceed ? EMediaState::Closed : EMediaState::Error
```

<a id="sym-424643"></a>

## FAjaMediaPlayer::OnFormatChange

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 364 · function

```
void FAjaMediaPlayer::OnFormatChange(AJA::FAJAVideoFormat Format)
```

AST · строки 364–396

```
366 Объявляет — const AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(Format);
368 Объявляет — FMediaIOMode MediaIOMode;
369 Записывает в MediaIOMode.DeviceModeIdentifier значение Format
370 Записывает в MediaIOMode.FrameRate значение VideoFrameRate
371 Записывает в MediaIOMode.Resolution значение VideoTrackFormat.Dim
373 Объявляет — EMediaIOStandardType Standard = EMediaIOStandardType::Progressive;
374 Если (Descriptor.bIsInterlacedStandard)
376   Записывает в Standard значение EMediaIOStandardType::Interlaced
378 Иначе
378   Если (Descriptor.bIsPsfStandard)
380     Записывает в Standard значение EMediaIOStandardType::ProgressiveSegmentedFrame
383 Записывает в MediaIOMode.Standard значение Standard
384 Записывает в VideoTrackFormat.TypeName значение MediaIOMode.GetModeName().ToString()
386 Объявляет — AJA::AJAInputOutputChannelOptions Options = InputChannel->GetOptions();
387 Объявляет — AJA::AJADeviceOptions DeviceOptions = InputChannel->GetDeviceOptions();
389 Вызывает UE_LOGF(LogAjaMedia, Display, "New configuration was detected for AjaMediaPlayer: %ls", *VideoTrackFormat.TypeName)
391 Вызывает Close()
392 Вызывает AsyncTask(ENamedThreads::GameThread, [this, DeviceOptions, Options]() { OpenFromFormatChange(DeviceOptions, Options); })
```

<a id="sym-424644"></a>

## FAjaMediaPlayer::OnFormatChange::__anon01ef570b0302

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 393 · function

```
FAjaMediaPlayer::OnFormatChange::__anon01ef570b0302()
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — [this, DeviceOptions, Options]
394 Вызывает OpenFromFormatChange(DeviceOptions, Options)
```

<a id="sym-424645"></a>

## FAjaMediaPlayer::OnRequestInputBuffer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 398 · function

```
bool FAjaMediaPlayer::OnRequestInputBuffer(const AJA::AJARequestInputBufferData & InRequestBuffer,AJA::AJARequestedInputBufferData & OutRequestedBuffer)
```

AST · строки 398–461

```
401 Вызывает SCOPE_CYCLE_COUNTER(STAT_AJA_MediaPlayer_RequestFrame)
406 Если (AjaThreadNewState != EMediaState::Playing)
408   Возвращает false
412 Если (bUseAncillary && InRequestBuffer.AncBufferSize > 0)
414   Записывает в AjaThreadCurrentAncSample значение MetadataSamplePool->AcquireShared()
415   Записывает в OutRequestedBuffer.AncBuffer значение reinterpret_cast<uint8_t*>(AjaThreadCurrentAncSample->RequestBuffer(InRequestBuffer.AncBufferSize))
419 Если (bUseAncillary && InRequestBuffer.AncF2BufferSize > 0)
421   Записывает в AjaThreadCurrentAncF2Sample значение MetadataSamplePool->AcquireShared()
422   Записывает в OutRequestedBuffer.AncF2Buffer значение reinterpret_cast<uint8_t*>(AjaThreadCurrentAncF2Sample->RequestBuffer(InRequestBuffer.AncF2BufferSize))
426 Если (bUseAudio && InRequestBuffer.AudioBufferSize > 0)
428   Записывает в AjaThreadCurrentAudioSample значение AudioSamplePool->AcquireShared()
429   Записывает в OutRequestedBuffer.AudioBuffer значение reinterpret_cast<uint8_t*>(AjaThreadCurrentAudioSample->RequestBuffer(InRequestBuffer.AudioBufferSize))
433 Если (bUseVideo && InRequestBuffer.VideoBufferSize > 0 && InRequestBuffer.bIsProgressivePicture)
436   Объявляет — const bool bIsJustInTimeRenderingEnabled = IsJustInTimeRenderingEnabled();
437   Объявляет — const bool bCanUseGPUTextureTransfer = CanUseGPUTextureTransfer();
438   Если (!bIsJustInTimeRenderingEnabled && bCanUseGPUTextureTransfer)
440     Объявляет — const bool bHasTextureAvailableForGPUTransfer = HasTextureAvailableForGPUTransfer();
441     Если (!bHasTextureAvailableForGPUTransfer)
443       Вызывает UE_LOGF(LogAjaMedia, Error, "No texture available while doing a gpu texture transfer.")
444       Возвращает false
448   Записывает в AjaThreadCurrentTextureSample значение TextureSamplePool->AcquireShared()
449   Вызывает AjaThreadCurrentTextureSample->RequestBuffer(InRequestBuffer.VideoBufferSize)
450   Вызывает AjaThreadCurrentTextureSample->SetColorConversionSettings(OCIOSettings)
452   Если (bIsJustInTimeRenderingEnabled && bCanUseGPUTextureTransfer)
454     Вызывает AjaThreadCurrentTextureSample->SetAwaitingForGPUTransfer()
457   Записывает в OutRequestedBuffer.VideoBuffer значение reinterpret_cast<uint8_t*>(AjaThreadCurrentTextureSample->GetMutableBuffer())
460 Возвращает true
```

<a id="sym-424646"></a>

## FAjaMediaPlayer::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 463 · function

```
bool FAjaMediaPlayer::OnInputFrameReceived(const AJA::AJAInputFrameData & InInputFrame,const AJA::AJAAncillaryFrameData & InAncillaryFrame,const AJA::AJAAudioFrameData & InAudioFrame,const AJA::AJAVideoFrameData & InVideoFrame)
```

AST · строки 463–756

```
465 Вызывает SCOPE_CYCLE_COUNTER(STAT_AJA_MediaPlayer_ProcessFrame)
467 Если ((AjaThreadNewState != EMediaState::Playing) && (AjaThreadNewState != EMediaState::Paused))
469   Возвращает false
472 Записывает в AjaThreadNewState значение bPauseRequested ? EMediaState::Paused : EMediaState::Playing
474 Записывает в AjaThreadFrameDropCount значение InInputFrame.FramesDropped
476 Объявляет — FTimespan DecodedTime = FTimespan::FromSeconds(GetPlatformSeconds());
477 Объявляет — FTimespan DecodedTimeF2 = DecodedTime + FTimespan::FromSeconds(VideoFrameRate.AsInterval());
479 Объявляет — TOptional<FTimecode> DecodedTimecode;
480 Объявляет — TOptional<FTimecode> DecodedTimecodeF2;
481 Если (bUseFrameTimecode)
484   Объявляет — const int32 FrameLimit = InVideoFrame.bIsProgressivePicture ? FMath::RoundToInt(VideoFrameRate.AsDecimal()) : FMath::RoundToInt(VideoFrameRate.AsDecimal()) - 1;
485   Если ((int32)InInputFrame.Timecode.Frames >= FrameLimit)
487     Вызывает UE_LOGF(LogAjaMedia, Warning, "Input %ls received an invalid Timecode frame number (%d) for the current frame rate (%ls).", *GetUrl(), InInputFrame.Timecode.Frames, *VideoFrameRate.ToPrettyText().ToString())
490   Записывает в DecodedTimecode значение FAja::ConvertAJATimecode2Timecode(InInputFrame.Timecode, VideoFrameRate)
491   Записывает в DecodedTimecodeF2 значение DecodedTimecode
492   Операция — ++DecodedTimecodeF2->Frames
494   Объявляет — const FFrameNumber ConvertedFrameNumber = DecodedTimecode.GetValue().ToFrameNumber(VideoFrameRate);
495   Объявляет — const double NumberOfSeconds = ConvertedFrameNumber.Value * VideoFrameRate.AsInterval();
496   Объявляет — const FTimespan TimecodeDecodedTime = FTimespan::FromSeconds(NumberOfSeconds);
497   Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode)
499     Записывает в DecodedTime значение TimecodeDecodedTime
500     Записывает в DecodedTimeF2 значение TimecodeDecodedTime + FTimespan::FromSeconds(VideoFrameRate.AsInterval())
504   Записывает в AjaThreadPreviousFrameTimecode значение InInputFrame.Timecode
506   Если (IsTimecodeLogEnabled())
508     Вызывает UE_LOGF(LogAjaMedia, Log, "Input %ls has timecode : %02d:%02d:%02d:%02d", *GetUrl(), InInputFrame.Timecode.Hours, InInputFrame.Timecode.Minutes, InInputFrame.Timecode.Seconds, InInputFrame.Timecode.Frames)
513 Если (bUseAncillary && InAncillaryFrame.AncBuffer)
515   Если (AjaThreadCurrentAncSample.IsValid())
517     Если (AjaThreadCurrentAncSample->SetProperties(DecodedTime, VideoFrameRate, DecodedTimecode))
519       Вызывает AddMetadataSample(AjaThreadCurrentAncSample.ToSharedRef())
522   Иначе
524     Объявляет — auto MetaDataSample = MetadataSamplePool->AcquireShared();
525     Если (MetaDataSample->Initialize(InAncillaryFrame.AncBuffer, InAncillaryFrame.AncBufferSize, DecodedTime, VideoFrameRate, DecodedTimecode))
527       Вызывает AddMetadataSample(MetaDataSample)
533 Если (bUseAncillary && InAncillaryFrame.AncF2Buffer && !InVideoFrame.bIsProgressivePicture)
535   Если (AjaThreadCurrentAncF2Sample.IsValid())
537     Если (AjaThreadCurrentAncF2Sample->SetProperties(DecodedTimeF2, VideoFrameRate, DecodedTimecodeF2))
539       Вызывает AddMetadataSample(AjaThreadCurrentAncF2Sample.ToSharedRef())
542   Иначе
544     Объявляет — auto MetaDataSample = MetadataSamplePool->AcquireShared();
545     Если (MetaDataSample->Initialize(InAncillaryFrame.AncF2Buffer, InAncillaryFrame.AncF2BufferSize, DecodedTimeF2, VideoFrameRate, DecodedTimecodeF2))
547       Вызывает AddMetadataSample(MetaDataSample)
553 Если (bUseAudio && InAudioFrame.AudioBuffer)
555   Если (AjaThreadCurrentAudioSample.IsValid())
557     Если (AjaThreadCurrentAudioSample->SetProperties(InAudioFrame.AudioBufferSize / sizeof(int32), InAudioFrame.NumChannels, InAudioFrame.AudioRate, DecodedTime, DecodedTimecode))
559       Вызывает AddAudioSample(AjaThreadCurrentAudioSample.ToSharedRef())
562     Записывает в AjaThreadAudioChannels значение AjaThreadCurrentAudioSample->GetChannels()
563     Записывает в AjaThreadAudioSampleRate значение AjaThreadCurrentAudioSample->GetSampleRate()
565   Иначе
567     Объявляет — auto AudioSample = AudioSamplePool->AcquireShared();
568     Если (AudioSample->Initialize(InAudioFrame, DecodedTime, DecodedTimecode))
570       Вызывает AddAudioSample(AudioSample)
573     Записывает в AjaThreadAudioChannels значение AudioSample->GetChannels()
574     Записывает в AjaThreadAudioSampleRate значение AudioSample->GetSampleRate()
579 Если (bUseVideo && InVideoFrame.VideoBuffer)
581   Объявляет — EMediaTextureSampleFormat VideoSampleFormat = EMediaTextureSampleFormat::CharBGRA;
582   Объявляет — EMediaIOCoreEncodePixelFormat EncodePixelFormat = EMediaIOCoreEncodePixelFormat::CharBGRA;
583   Объявляет — FString OutputFilename;
585   Выбор ветви — switch (InVideoFrame.PixelFormat)
587     Ветка AJA::EPixelFormat::PF_8BIT_ARGB
588       Записывает в VideoSampleFormat значение EMediaTextureSampleFormat::CharBGRA
589       Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::CharBGRA
590       Записывает в OutputFilename значение TEXT("Aja_Output_8_RGBA")
591       Выходит из ближайшего цикла или switch — break;
592     Ветка AJA::EPixelFormat::PF_8BIT_YCBCR
593       Записывает в VideoSampleFormat значение EMediaTextureSampleFormat::CharUYVY
594       Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::CharUYVY
595       Записывает в OutputFilename значение TEXT("Aja_Output_8_YUV")
596       Выходит из ближайшего цикла или switch — break;
597     Ветка AJA::EPixelFormat::PF_10BIT_RGB
598       Записывает в VideoSampleFormat значение EMediaTextureSampleFormat::CharBGR10A2
599       Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::A2B10G10R10
600       Записывает в OutputFilename значение TEXT("Aja_Output_10_RGBA")
601       Выходит из ближайшего цикла или switch — break;
602     Ветка AJA::EPixelFormat::PF_10BIT_YCBCR
603       Записывает в VideoSampleFormat значение EMediaTextureSampleFormat::YUVv210
604       Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::YUVv210
605       Записывает в OutputFilename значение TEXT("Aja_Output_10_YUV")
606       Выходит из ближайшего цикла или switch — break;
609   Если (bEncodeTimecodeInTexel && DecodedTimecode.IsSet() && InVideoFrame.bIsProgressivePicture)
611     Объявляет — FTimecode SetTimecode = DecodedTimecode.GetValue();
612     Объявляет — FMediaIOCoreEncodeTime EncodeTime(EncodePixelFormat, InVideoFrame.VideoBuffer, InVideoFrame.Stride, InVideoFrame.Width, InVideoFrame.Height);
613     Вызывает EncodeTime.Render(SetTimecode.Hours, SetTimecode.Minutes, SetTimecode.Seconds, SetTimecode.Frames)
616   Если (bAjaWriteOutputRawDataCmdEnable)
618     Вызывает MediaIOCoreFileWriter::WriteRawFile( OutputFilename, reinterpret_cast<uint8*>(InVideoFrame.VideoBuffer), InVideoFrame.Stride * InVideoFrame.Height, false // bAppend )
625     Записывает в bAjaWriteOutputRawDataCmdEnable значение false
628   Объявляет — FAjaMediaHDROptions HDROptions = UE::AjaMedia::MakeAjaMediaHDROptions(InVideoFrame.HDROptions);
629   Вызывает ensure(AjaColorSettings.IsValid())
631   Объявляет — const UE::Color::EEncoding SourceEncoding = SourceColorSettings.IsValid() ? SourceColorSettings->GetEncodingOverride() : UE::Color::EEncoding::None;
632   Если (SourceEncoding != UE::Color::EEncoding::None)
636     Вызывает AjaColorSettings->SetEncodingOverride(SourceEncoding)
637     Вызывает AjaColorSettings->SetReferenceWhiteOverride(SourceColorSettings->GetReferenceWhiteOverride())
639   Иначе
641     Объявляет — const FTimespan TimeBetweenLogs = FTimespan::FromSeconds(5);
643     Выбор ветви — switch (HDROptions.EOTF)
645       Ветка EAjaHDRMetadataEOTF::SDR
646         Вызывает AjaColorSettings->SetEncodingOverride(UE::Color::EEncoding::sRGB)
647         Выходит из ближайшего цикла или switch — break;
648       Ветка EAjaHDRMetadataEOTF::PQ
649         Вызывает AjaColorSettings->SetEncodingOverride(UE::Color::EEncoding::ST2084)
650         Выходит из ближайшего цикла или switch — break;
651       Ветка EAjaHDRMetadataEOTF::HLG
652         Вызывает AjaColorSettings->SetEncodingOverride(UE::Color::EEncoding::HLG)
653         Выходит из ближайшего цикла или switch — break;
654       Ветка default
655         Вызывает checkNoEntry()
659     Вызывает AjaColorSettings->SetReferenceWhiteOverride(UE::Color::EReferenceWhite::None)
662   Если (SourceColorSettings.IsValid() && SourceColorSettings->HasColorSpaceOverride())
664     Вызывает AjaColorSettings->SetColorSpaceOverride(SourceColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB()))
666   Иначе
668     Выбор ветви — switch (HDROptions.Gamut)
670       Ветка EAjaHDRMetadataGamut::Rec709
671         Вызывает AjaColorSettings->SetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB())
672         Выходит из ближайшего цикла или switch — break;
673       Ветка EAjaHDRMetadataGamut::Rec2020
674         Вызывает AjaColorSettings->SetColorSpaceOverride(UE::Color::FColorSpace::GetRec2020())
675         Выходит из ближайшего цикла или switch — break;
676       Ветка default
677         Вызывает checkNoEntry()
681   Если (AjaThreadCurrentTextureSample.IsValid())
683     Если (AjaThreadCurrentTextureSample->SetProperties(InVideoFrame.Stride, InVideoFrame.Width, InVideoFrame.Height, VideoSampleFormat, DecodedTime, VideoFrameRate, DecodedTimecode, AjaColorSettings))
685       Вызывает AddVideoSample(AjaThreadCurrentTextureSample.ToSharedRef())
688   Иначе
690     Объявляет — bool bEvenField = GFrameCounter % 2 == 0;
691     Если (bEvenField && !InVideoFrame.bIsProgressivePicture && !bAddedSynchronizedSamples && UGenlockedCustomTimeStep::CVarExperimentalFieldFlipFix.GetValueOnAnyThread())
694       Если (UGenlockedCustomTimeStep* TimeStep = Cast<UGenlockedCustomTimeStep>(GEngine->GetCustomTimeStep()))
696         Если (TimeStep->GetSynchronizationState() == ECustomTimeStepSynchronizationState::Synchronized)
699           Вызывает AsyncTask(ENamedThreads::GameThread, [TimeStep]() { TimeStep->Shutdown(GEngine); TimeStep->Initialize(GEngine); })
706     Иначе
708       Если (InVideoFrame.bIsProgressivePicture)
710         Объявляет — auto TextureSample = TextureSamplePool->AcquireShared();
711         Если (TextureSample->InitializeProgressive(InVideoFrame, VideoSampleFormat, DecodedTime, VideoFrameRate, DecodedTimecode, AjaColorSettings))
713           Вызывает TextureSample->SetColorConversionSettings(OCIOSettings)
714           Вызывает AddVideoSample(TextureSample)
717       Иначе
719         Если (UGenlockedCustomTimeStep* TimeStep = Cast<UGenlockedCustomTimeStep>(GEngine->GetCustomTimeStep()))
721           Записывает в bAddedSynchronizedSamples значение TimeStep->GetSynchronizationState() == ECustomTimeStepSynchronizationState::Synchronized
724         Объявляет — UE::MediaIOCore::FVideoFrame FrameInfo { InVideoFrame.VideoBuffer, InVideoFrame.VideoBufferSize, InVideoFrame.Stride, InVideoFrame.Width, InVideoFrame.Height, VideoSampleFormat, DecodedTime, VideoFrameRate, DecodedTimecode, AjaColorSettings };
738         Объявляет — const TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlace(FrameInfo);
740         Перебор — for (const TSharedRef<FMediaIOCoreTextureSampleBase>& TextureSample : DeinterlacedSamples)
742           Вызывает TextureSample->SetColorConversionSettings(OCIOSettings)
743           Вызывает AddVideoSample(TextureSample)
749   Вызывает AjaThreadCurrentAncSample.Reset()
750   Вызывает AjaThreadCurrentAncF2Sample.Reset()
751   Вызывает AjaThreadCurrentAudioSample.Reset()
752   Вызывает AjaThreadCurrentTextureSample.Reset()
755 Возвращает true
```

<a id="sym-424647"></a>

## FAjaMediaPlayer::OnInputFrameReceived::__anon01ef570b0402

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 699 · function

```
FAjaMediaPlayer::OnInputFrameReceived::__anon01ef570b0402()
```

Лямбда AST · строки 699–702

```
699 Захват лямбды — [TimeStep]
700 Вызывает TimeStep->Shutdown(GEngine)
701 Вызывает TimeStep->Initialize(GEngine)
```

<a id="sym-424648"></a>

## FAjaMediaPlayer::OnOutputFrameCopied

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 758 · function

```
bool FAjaMediaPlayer::OnOutputFrameCopied(const AJA::AJAOutputFrameData & InFrameData)
```

AST · строки 758–763

```
761 Вызывает check(false)
762 Возвращает false
```

<a id="sym-424649"></a>

## FAjaMediaPlayer::IsHardwareReady

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 765 · function

```
bool FAjaMediaPlayer::IsHardwareReady() const
```

AST · строки 765–768

```
767 Возвращает (AjaThreadNewState == EMediaState::Playing) || (AjaThreadNewState == EMediaState::Paused)
```

<a id="sym-424650"></a>

## FAjaMediaPlayer::SetupSampleChannels

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 770 · function

```
void FAjaMediaPlayer::SetupSampleChannels()
```

AST · строки 770–783

```
772 Объявляет — FMediaIOSamplingSettings VideoSettings = BaseSettings;
773 Записывает в VideoSettings.BufferSize значение MaxNumVideoFrameBuffer
774 Вызывает Samples->InitializeVideoBuffer(VideoSettings)
776 Объявляет — FMediaIOSamplingSettings AudioSettings = BaseSettings;
777 Записывает в AudioSettings.BufferSize значение MaxNumAudioFrameBuffer
778 Вызывает Samples->InitializeAudioBuffer(AudioSettings)
780 Объявляет — FMediaIOSamplingSettings MetadataSettings = BaseSettings;
781 Записывает в MetadataSettings.BufferSize значение MaxNumMetadataFrameBuffer
782 Вызывает Samples->InitializeMetadataBuffer(MetadataSettings)
```

<a id="sym-424651"></a>

## FAjaMediaPlayer::Open_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 785 · function

```
bool FAjaMediaPlayer::Open_Internal(const FString & Url,const IMediaOptions * Options,AJA::AJAInputOutputChannelOptions AjaOptions)
```

AST · строки 785–923

```
787 Объявляет — AJA::AJADeviceOptions DeviceOptions(Options->GetMediaOption(AjaMediaOption::DeviceIndex, (int64)0));
789 Записывает в AjaOptions.CallbackInterface значение this
790 Записывает в AjaOptions.bOutput значение false
792 Объявляет — const EMediaIOTransportType TransportType = (EMediaIOTransportType)(Options->GetMediaOption(AjaMediaOption::TransportType, (int64)EMediaIOTransportType::SingleLink));
793 Объявляет — const EMediaIOQuadLinkTransportType QuadTransportType = (EMediaIOQuadLinkTransportType)(Options->GetMediaOption(AjaMediaOption::QuadTransportType, (int64)EMediaIOQuadLinkTransportType::SquareDivision));
794 Выбор ветви — switch (TransportType)
796   Ветка EMediaIOTransportType::SingleLink
797     Записывает в AjaOptions.TransportType значение AJA::ETransportType::TT_SdiSingle
798     Выходит из ближайшего цикла или switch — break;
799   Ветка EMediaIOTransportType::DualLink
800     Записывает в AjaOptions.TransportType значение AJA::ETransportType::TT_SdiDual
801     Выходит из ближайшего цикла или switch — break;
802   Ветка EMediaIOTransportType::QuadLink
803     Записывает в AjaOptions.TransportType значение QuadTransportType == EMediaIOQuadLinkTransportType::SquareDivision ? AJA::ETransportType::TT_SdiQuadSQ : AJA::ETransportType::TT_SdiQuadTSI
804     Выходит из ближайшего цикла или switch — break;
805   Ветка EMediaIOTransportType::HDMI
806     Записывает в AjaOptions.TransportType значение AJA::ETransportType::TT_Hdmi
807     Выходит из ближайшего цикла или switch — break;
811 Записывает в bUseFrameTimecode значение TimecodeFormat != EMediaIOTimecodeFormat::None
812 Записывает в AjaOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
813 Выбор ветви — switch (TimecodeFormat)
815   Ветка EMediaIOTimecodeFormat::None
816     Записывает в AjaOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_None
817     Выходит из ближайшего цикла или switch — break;
818   Ветка EMediaIOTimecodeFormat::LTC
819     Записывает в AjaOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_LTC
820     Выходит из ближайшего цикла или switch — break;
821   Ветка EMediaIOTimecodeFormat::VITC
822     Записывает в AjaOptions.TimecodeFormat значение AJA::ETimecodeFormat::TCF_VITC1
823     Выходит из ближайшего цикла или switch — break;
824   Ветка default
825     Выходит из ближайшего цикла или switch — break;
827 Записывает в bEncodeTimecodeInTexel значение Options->GetMediaOption(AjaMediaOption::EncodeTimecodeInTexel, false)
830 Объявляет — const EAjaMediaAudioChannel AudioChannelOption = (EAjaMediaAudioChannel)(Options->GetMediaOption(AjaMediaOption::AudioChannel, (int64)EAjaMediaAudioChannel::Channel8));
831 Записывает в AjaOptions.NumberOfAudioChannel значение (AudioChannelOption == EAjaMediaAudioChannel::Channel8) ? 8 : 6
834 Если (!bAutoDetect)
836   Записывает в AjaOptions.VideoFormatIndex значение Options->GetMediaOption(AjaMediaOption::AjaVideoFormat, (int64)0)
840 Записывает в AjaColorFormat значение (EAjaMediaSourceColorFormat)(Options->GetMediaOption(AjaMediaOption::ColorFormat, (int64)EAjaMediaSourceColorFormat::YUV2_8bit))
841 Выбор ветви — switch (AjaColorFormat)
843   Ветка EAjaMediaSourceColorFormat::YUV2_8bit
844     Если (AjaOptions.bUseKey)
846       Записывает в AjaOptions.PixelFormat значение AJA::EPixelFormat::PF_8BIT_ARGB
848     Иначе
850       Записывает в AjaOptions.PixelFormat значение AJA::EPixelFormat::PF_8BIT_YCBCR
852     Выходит из ближайшего цикла или switch — break;
853   Ветка EAjaMediaSourceColorFormat::YUV_10bit
854     Если (AjaOptions.bUseKey)
856       Записывает в AjaOptions.PixelFormat значение AJA::EPixelFormat::PF_10BIT_RGB
858     Иначе
860       Записывает в AjaOptions.PixelFormat значение AJA::EPixelFormat::PF_10BIT_YCBCR
862     Выходит из ближайшего цикла или switch — break;
863   Ветка default
864     Записывает в AjaOptions.PixelFormat значение AJA::EPixelFormat::PF_8BIT_ARGB
865     Выходит из ближайшего цикла или switch — break;
868 Записывает в bIsSRGBInput значение Options->GetMediaOption(AjaMediaOption::SRGBInput, false)
871 Записывает в AjaOptions.bUseAncillary значение bUseAncillary = Options->GetMediaOption(AjaMediaOption::CaptureAncillary, false)
872 Записывает в AjaOptions.bUseAudio значение bUseAudio = Options->GetMediaOption(AjaMediaOption::CaptureAudio, false)
873 Записывает в AjaOptions.bUseVideo значение bUseVideo = Options->GetMediaOption(AjaMediaOption::CaptureVideo, true)
874 Записывает в AjaOptions.bUseAutoCirculating значение Options->GetMediaOption(AjaMediaOption::CaptureWithAutoCirculating, true)
875 Записывает в AjaOptions.bUseKey значение false
876 Записывает в AjaOptions.bBurnTimecode значение false
877 Записывает в AjaOptions.BurnTimecodePercentY значение 80
878 Записывает в AjaOptions.bAutoDetectFormat значение bAutoDetect
879 Записывает в AjaOptions.bStopOnTimeout значение Options->GetMediaOption(AjaMediaOption::StopOnTimeout, true)
882 Записывает в SupportedSampleTypes значение AjaOptions.bUseVideo ? EMediaIOSampleType::Video : EMediaIOSampleType::None
883 Обновляет SupportedSampleTypes операцией |= с AjaOptions.bUseAudio ? EMediaIOSampleType::Audio : EMediaIOSampleType::None
884 Обновляет SupportedSampleTypes операцией |= с AjaOptions.bUseAncillary ? EMediaIOSampleType::Metadata : EMediaIOSampleType::None
885 Вызывает Samples->EnableTimedDataChannels(this, SupportedSampleTypes)
888 Записывает в bVerifyFrameDropCount значение Options->GetMediaOption(AjaMediaOption::LogDropFrame, true)
889 Записывает в MaxNumAudioFrameBuffer значение Options->GetMediaOption(AjaMediaOption::MaxAudioFrameBuffer, (int64)8)
890 Записывает в MaxNumMetadataFrameBuffer значение Options->GetMediaOption(AjaMediaOption::MaxAncillaryFrameBuffer, (int64)8)
891 Записывает в MaxNumVideoFrameBuffer значение Options->GetMediaOption(AjaMediaOption::MaxVideoFrameBuffer, (int64)8)
893 Вызывает check(InputChannel == nullptr)
894 Записывает в InputChannel значение new AJA::AJAInputChannel()
895 Если (!InputChannel->Initialize(DeviceOptions, AjaOptions))
897   Вызывает UE_LOGF(LogAjaMedia, Warning, "The AJA port couldn't be opened.")
898   Записывает в CurrentState значение EMediaState::Error
899   Записывает в AjaThreadNewState значение EMediaState::Error
900   Операция — delete InputChannel
901   Записывает в InputChannel значение nullptr
905 Вызывает SetupSampleChannels()
908 Записывает в AudioTrackFormat.BitsPerSample значение 32
909 Записывает в AudioTrackFormat.NumChannels значение 0
910 Записывает в AudioTrackFormat.SampleRate значение 48000
911 Записывает в AudioTrackFormat.TypeName значение FString(TEXT("PCM"))
914 Записывает в CurrentState значение EMediaState::Preparing
915 Записывает в AjaThreadNewState значение EMediaState::Preparing
916 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
918 Ветка препроцессора — #if WITH_EDITOR
919   Вызывает RecordSourceOpenedEvent()
922 Возвращает true
```

<a id="sym-424652"></a>

## FAjaMediaPlayer::OpenFromFormatChange

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 925 · function

```
void FAjaMediaPlayer::OpenFromFormatChange(AJA::AJADeviceOptions DeviceOptions,AJA::AJAInputOutputChannelOptions AjaOptions)
```

AST · строки 925–955

```
929 Записывает в SupportedSampleTypes значение AjaOptions.bUseVideo ? EMediaIOSampleType::Video : EMediaIOSampleType::None
930 Обновляет SupportedSampleTypes операцией |= с AjaOptions.bUseAudio ? EMediaIOSampleType::Audio : EMediaIOSampleType::None
931 Обновляет SupportedSampleTypes операцией |= с AjaOptions.bUseAncillary ? EMediaIOSampleType::Metadata : EMediaIOSampleType::None
932 Вызывает Samples->EnableTimedDataChannels(this, SupportedSampleTypes)
935 Вызывает check(InputChannel == nullptr)
936 Записывает в InputChannel значение new AJA::AJAInputChannel()
937 Если (!InputChannel->Initialize(DeviceOptions, AjaOptions))
939   Вызывает UE_LOGF(LogAjaMedia, Warning, "The AJA port couldn't be opened.")
940   Записывает в CurrentState значение EMediaState::Error
941   Записывает в AjaThreadNewState значение EMediaState::Error
942   Операция — delete InputChannel
943   Записывает в InputChannel значение nullptr
947 Вызывает SetupSampleChannels()
952 Записывает в CurrentState значение EMediaState::Preparing
953 Записывает в AjaThreadNewState значение EMediaState::Preparing
954 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
```

<a id="sym-424653"></a>

## FAjaMediaPlayer::OnAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 957 · function

```
void FAjaMediaPlayer::OnAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> Configurations,FString Url,const IMediaOptions * Options,bool bAutoDetectVideoFormat,bool bAutoDetectTimecodeFormat)
```

AST · строки 957–1009

```
959 Объявляет — bool bConfigurationFound = false;
960 Объявляет — const int64 PortIndex = Options->GetMediaOption(AjaMediaOption::PortIndex, (int64)0);
961 Объявляет — const int64 DeviceIndex = Options->GetMediaOption(AjaMediaOption::DeviceIndex, (int64)0);
962 Объявляет — AJA::AJAInputOutputChannelOptions AjaOptions(TEXT("MediaPlayer"), PortIndex);
964 Перебор — for (const FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat& Configuration : Configurations)
966   Если (Configuration.Configuration.MediaConnection.Device.DeviceIdentifier == DeviceIndex && Configuration.Configuration.MediaConnection.PortIdentifier == PortIndex)
969     Записывает в bConfigurationFound значение true
970     Если (bAutoDetectVideoFormat)
972       Записывает в VideoFrameRate значение Configuration.Configuration.MediaMode.FrameRate
973       Объявляет — FIntPoint Resolution = Configuration.Configuration.MediaMode.Resolution;
975       Записывает в VideoTrackFormat.Dim значение Resolution
976       Записывает в VideoTrackFormat.FrameRates значение TRange<float>(VideoFrameRate.AsDecimal())
977       Записывает в VideoTrackFormat.FrameRate значение VideoFrameRate.AsDecimal()
978       Записывает в VideoTrackFormat.TypeName значение Configuration.Configuration.MediaMode.GetModeName().ToString()
980       Записывает в AjaOptions.VideoFormatIndex значение Configuration.Configuration.MediaMode.DeviceModeIdentifier
981       Вызывает UE_LOGF(LogAjaMedia, Display, "New configuration was detected for AjaMediaPlayer: %ls", *VideoTrackFormat.TypeName)
983       Ветка препроцессора — #if WITH_EDITOR
984         Вызывает PublishAutoDetectedFormatToSource(Configuration.Configuration)
988     Если (bAutoDetectTimecodeFormat)
990       Записывает в TimecodeFormat значение Configuration.TimecodeFormat
994     Записывает в BaseSettings.FrameRate значение VideoFrameRate
995     Выходит из ближайшего цикла или switch — break;
999 Если (!bConfigurationFound)
1001   Вызывает UE_LOGF(LogAjaMedia, Warning, "No configuration was detected for MediaPlayer.")
1002   Вызывает Close()
1003   Завершает вызов без значения
1006 Вызывает Open_Internal(Url, Options, AjaOptions)
1008 Вызывает NotifyVideoFormatDetected()
```

<a id="sym-424654"></a>

## FAjaMediaPlayer::PublishAutoDetectedFormatToSource

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1012 · function

```
void FAjaMediaPlayer::PublishAutoDetectedFormatToSource(const FMediaIOConfiguration & InDetectedConfiguration)
```

AST · строки 1012–1023

```
1014 Объявляет — TWeakObjectPtr<UObject> WeakSourceObj = MediaSourceObject;
1015 Объявляет — FMediaIOConfiguration Detected = InDetectedConfiguration;
1016 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSourceObj, Detected]() { if (UCaptureCardMediaSource* Source = Cast<UCaptureCardMediaSource>(WeakSourceObj.Get())) { Source->SetLastDetectedConfiguration(Detected); } })
```

<a id="sym-424655"></a>

## FAjaMediaPlayer::PublishAutoDetectedFormatToSource::__anon01ef570b0502

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1017 · function

```
FAjaMediaPlayer::PublishAutoDetectedFormatToSource::__anon01ef570b0502()
```

Лямбда AST · строки 1017–1022

```
1016 Захват лямбды — [WeakSourceObj, Detected]
1018 Если (UCaptureCardMediaSource* Source = Cast<UCaptureCardMediaSource>(WeakSourceObj.Get()))
1020   Вызывает Source->SetLastDetectedConfiguration(Detected)
```

<a id="sym-424656"></a>

## FAjaMediaPlayer::SetRate

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1026 · function

```
bool FAjaMediaPlayer::SetRate(float Rate)
```

AST · строки 1026–1041

```
1028 Если (FMath::IsNearlyEqual(Rate, 1.0f))
1030   Записывает в bPauseRequested значение false
1031   Возвращает true
1034 Если (FMath::IsNearlyEqual(Rate, 0.0f))
1036   Записывает в bPauseRequested значение true
1037   Возвращает true
1040 Возвращает false
```

<a id="sym-424657"></a>

## FAjaMediaPlayer::ShouldAutoRecordSourceOpenedEvent

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1044 · function

```
bool FAjaMediaPlayer::ShouldAutoRecordSourceOpenedEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1044–1048

```
1047 Возвращает false
```

<a id="sym-424658"></a>

## FAjaMediaPlayer::AcquireTextureSample_AnyThread

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1051 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FAjaMediaPlayer::AcquireTextureSample_AnyThread() const
```

Возвращает результат TextureSamplePool->AcquireShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1054

```
1053 Возвращает TextureSamplePool->AcquireShared()
```

<a id="sym-424659"></a>

## FAjaMediaPlayer::GetAnalyticsEventPrefix

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1057 · function

```
FString FAjaMediaPlayer::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.Aja". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает TEXT("MediaFramework.Aja")
```

<a id="sym-424660"></a>

## FAjaMediaPlayer::GetAnalyticsEventAttributes

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1062 · function

```
void FAjaMediaPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 1062–1098

```
1064 Вызывает FMediaIOCorePlayerBase::GetAnalyticsEventAttributes(EventName, InOutAttributes)
1066 Если (InputChannel)
1068   Объявляет — const int64 DeviceIndex = InputChannel->GetDeviceOptions().DeviceIndex;
1069   Если (FMediaIOConfiguration* Configuration = DeviceProvider->GetConfigurations().FindByPredicate([DeviceIndex](const FMediaIOConfiguration& InConfiguration) { return InConfiguration.MediaConnection.Device.DeviceIdentifier == DeviceIndex; }))
1074     Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Device"), Configuration->MediaConnection.Device.DeviceName))
1076     Объявляет — const FString SourceStr = FString::Format(TEXT("{0} {1}"), { DeviceProvider->GetTransportName(Configuration->MediaConnection.TransportType, Configuration->MediaConnection.QuadTransportType).ToString(), Configuration->MediaConnection.PortIdentifier });
1079     Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Source"), SourceStr))
1080     Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Standard"), UEnum::GetValueAsString(Configuration->MediaMode.Standard)))
1084 Если (AjaColorSettings->HasColorSpaceOverride())
1086   Объявляет — const UE::Color::FColorSpace& ColorSpace = AjaColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB());
1087   Объявляет — FVector2d Red, Green, Blue, White;
1088   Вызывает ColorSpace.GetChromaticities(Red, Green, Blue, White)
1089   Объявляет — const FString ColorSpaceStr = FString::Format(TEXT("R:{0} G:{1} B:{2} W:{3}"), { Red.ToString(), Green.ToString(), Blue.ToString(), White.ToString() });
1090   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ColorSpaceOverride"), ColorSpaceStr))
1093 Если (AjaColorSettings->HasEncodingOverride())
1095   Объявляет — UE::Color::EEncoding Encoding = AjaColorSettings->GetEncodingOverride();
1096   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Encoding"), UEnum::GetValueAsString((ETextureSourceEncoding)Encoding)))
```

<a id="sym-424661"></a>

## FAjaMediaPlayer::GetAnalyticsEventAttributes::__anon01ef570b0602

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.cpp, строка 1070 · function

```
FAjaMediaPlayer::GetAnalyticsEventAttributes::__anon01ef570b0602(const FMediaIOConfiguration& InConfiguration)
```

Лямбда AST · строки 1070–1072

```
1069 Захват лямбды — [DeviceIndex]
1071 Возвращает InConfiguration.MediaConnection.Device.DeviceIdentifier == DeviceIndex
```

<a id="sym-424662"></a>

## FAjaMediaPlayer::FAjaMediaPlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 56 · prototype

```
FAjaMediaPlayer::FAjaMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0425.md#sym-424629)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-424663"></a>

## FAjaMediaPlayer::~FAjaMediaPlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 59 · prototype

```
FAjaMediaPlayer::~FAjaMediaPlayer()
```

[Разбор связанной реализации](symbols-0425.md#sym-424630)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-424664"></a>

## FAjaMediaPlayer::Close

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 65 · prototype

```
void FAjaMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0425.md#sym-424632)

<a id="sym-424665"></a>

## FAjaMediaPlayer::GetPlayerPluginGUID

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 66 · prototype

```
FGuid FAjaMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424634)

<a id="sym-424666"></a>

## FAjaMediaPlayer::Open

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 68 · prototype

```
bool FAjaMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0425.md#sym-424631)

<a id="sym-424667"></a>

## FAjaMediaPlayer::TickFetch

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 70 · prototype

```
void FAjaMediaPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424637)

<a id="sym-424668"></a>

## FAjaMediaPlayer::TickInput

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 71 · prototype

```
void FAjaMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0425.md#sym-424638)

<a id="sym-424669"></a>

## FAjaMediaPlayer::GetStats

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 73 · prototype

```
FString FAjaMediaPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424635)

<a id="sym-424670"></a>

## FAjaMediaPlayer::SetRate

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 75 · prototype

```
bool FAjaMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0425.md#sym-424656)

<a id="sym-424671"></a>

## FAjaMediaPlayer::ShouldAutoRecordSourceOpenedEvent

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 78 · prototype

```
bool FAjaMediaPlayer::ShouldAutoRecordSourceOpenedEvent() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424657)

<a id="sym-424672"></a>

## FAjaMediaPlayer::GetDisplayIcon

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 83 · prototype

```
const FSlateBrush * FAjaMediaPlayer::GetDisplayIcon() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424636)

<a id="sym-424673"></a>

## FAjaMediaPlayer::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 90 · prototype

```
void FAjaMediaPlayer::OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424641)

<a id="sym-424674"></a>

## FAjaMediaPlayer::OnRequestInputBuffer

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 91 · prototype

```
bool FAjaMediaPlayer::OnRequestInputBuffer(const AJA::AJARequestInputBufferData & InRequestBuffer,AJA::AJARequestedInputBufferData & OutRequestedBuffer)
```

[Разбор связанной реализации](symbols-0425.md#sym-424645)

<a id="sym-424675"></a>

## FAjaMediaPlayer::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 92 · prototype

```
bool FAjaMediaPlayer::OnInputFrameReceived(const AJA::AJAInputFrameData & InInputFrame,const AJA::AJAAncillaryFrameData & InAncillaryFrame,const AJA::AJAAudioFrameData & AudioFrame,const AJA::AJAVideoFrameData & VideoFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424646)

<a id="sym-424676"></a>

## FAjaMediaPlayer::OnOutputFrameCopied

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 93 · prototype

```
bool FAjaMediaPlayer::OnOutputFrameCopied(const AJA::AJAOutputFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-0425.md#sym-424648)

<a id="sym-424677"></a>

## FAjaMediaPlayer::OnCompletion

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 94 · prototype

```
void FAjaMediaPlayer::OnCompletion(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424642)

<a id="sym-424678"></a>

## FAjaMediaPlayer::OnFormatChange

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 95 · prototype

```
void FAjaMediaPlayer::OnFormatChange(AJA::FAJAVideoFormat Format)
```

[Разбор связанной реализации](symbols-0425.md#sym-424643)

<a id="sym-424679"></a>

## FAjaMediaPlayer::ProcessFrame

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 103 · prototype

```
void FAjaMediaPlayer::ProcessFrame()
```

[Разбор связанной реализации](symbols-0425.md#sym-424639)

Комментарий исходника

```
Process pending audio and video frames, and forward them to the sinks.
```

<a id="sym-424680"></a>

## FAjaMediaPlayer::VerifyFrameDropCount

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 108 · prototype

```
void FAjaMediaPlayer::VerifyFrameDropCount()
```

[Разбор связанной реализации](symbols-0425.md#sym-424640)

Комментарий исходника

```
Verify if we lost some frames since last Tick
```

<a id="sym-424681"></a>

## FAjaMediaPlayer::IsHardwareReady

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 110 · prototype

```
bool FAjaMediaPlayer::IsHardwareReady() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424649)

<a id="sym-424682"></a>

## FAjaMediaPlayer::SetupSampleChannels

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 113 · prototype

```
void FAjaMediaPlayer::SetupSampleChannels()
```

[Разбор связанной реализации](symbols-0425.md#sym-424650)

Комментарий исходника

```
~ Begin FMediaIOCorePlayerBase interface
```

<a id="sym-424683"></a>

## FAjaMediaPlayer::GetNumVideoFrameBuffers

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 114 · function

```
uint32 FAjaMediaPlayer::GetNumVideoFrameBuffers() const
```

AST · строки 114–117

```
116 Возвращает MaxNumVideoFrameBuffer
```

<a id="sym-424684"></a>

## FAjaMediaPlayer::GetColorFormat

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 118 · function

```
EMediaIOCoreColorFormat FAjaMediaPlayer::GetColorFormat() const
```

AST · строки 118–121

```
120 Возвращает AjaColorFormat == EAjaMediaSourceColorFormat::YUV2_8bit ? EMediaIOCoreColorFormat::YUV8 : EMediaIOCoreColorFormat::YUV10
```

<a id="sym-424685"></a>

## FAjaMediaPlayer::AcquireTextureSample_AnyThread

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 123 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FAjaMediaPlayer::AcquireTextureSample_AnyThread() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424658)

<a id="sym-424686"></a>

## FAjaMediaPlayer::GetAnalyticsEventPrefix

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 126 · prototype

```
FString FAjaMediaPlayer::GetAnalyticsEventPrefix() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424659)

<a id="sym-424687"></a>

## FAjaMediaPlayer::GetAnalyticsEventAttributes

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 127 · prototype

```
void FAjaMediaPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424660)

<a id="sym-424688"></a>

## FAjaMediaPlayer::Open_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 132 · prototype

```
bool FAjaMediaPlayer::Open_Internal(const FString & Url,const IMediaOptions * Options,AJA::AJAInputOutputChannelOptions AjaOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424651)

<a id="sym-424689"></a>

## FAjaMediaPlayer::OpenFromFormatChange

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 133 · prototype

```
void FAjaMediaPlayer::OpenFromFormatChange(AJA::AJADeviceOptions DeviceOptions,AJA::AJAInputOutputChannelOptions AjaOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424652)

<a id="sym-424690"></a>

## FAjaMediaPlayer::OnAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 134 · prototype

```
void FAjaMediaPlayer::OnAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> Configurations,FString Url,const IMediaOptions * Options,bool bAutoDetectVideoFormat,bool bAutoDetectTimecodeFormat)
```

[Разбор связанной реализации](symbols-0425.md#sym-424653)

<a id="sym-424691"></a>

## FAjaMediaPlayer::PublishAutoDetectedFormatToSource

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaPlayer.h, строка 142 · prototype

```
void FAjaMediaPlayer::PublishAutoDetectedFormatToSource(const FMediaIOConfiguration & InDetectedConfiguration)
```

[Разбор связанной реализации](symbols-0425.md#sym-424654)

Комментарий исходника

```
Surface the auto-detected configuration on the source asset so the Media Profile editor can
display the actual signal format instead of the stored default. Safe to call from any thread;
the UObject mutation is dispatched onto the game thread.
```

<a id="sym-424692"></a>

## FAjaMediaTextureSample::InitializeProgressive

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaTextureSample.h, строка 28 · function

```
bool FAjaMediaTextureSample::InitializeProgressive(const AJA::AJAVideoFrameData & InVideoData,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

Возвращает результат Super::Initialize с аргументами InVideoData.VideoBuffer , InVideoData.VideoBufferSize , InVideoData.Stride , InVideoData.Width , InVideoData.Height , InSampleFormat , InTime , InFrameRate , InTimecode , InSourceColorSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–40

```
30 Возвращает Super::Initialize(InVideoData.VideoBuffer , InVideoData.VideoBufferSize , InVideoData.Stride , InVideoData.Width , InVideoData.Height , InSampleFormat , InTime , InFrameRate , InTimecode , InSourceColorSettings)
```

<a id="sym-424693"></a>

## FAjaMediaTextureSample::InitializeInterlaced_Halfed

Plugins/Media/AjaMedia/Source/AjaMedia/Private/Player/AjaMediaTextureSample.h, строка 53 · function

```
bool FAjaMediaTextureSample::InitializeInterlaced_Halfed(const AJA::AJAVideoFrameData & InVideoData,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,bool bInEven,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

Возвращает результат Super::InitializeWithEvenOddLine с аргументами bInEven , InVideoData.VideoBuffer , InVideoData.VideoBufferSize , InVideoData.Stride , InVideoData.Width , InVideoData.Height , InSampleFormat , InTime , InFrameRate , InTimecode , InSourceColorSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–66

```
55 Возвращает Super::InitializeWithEvenOddLine(bInEven , InVideoData.VideoBuffer , InVideoData.VideoBufferSize , InVideoData.Stride , InVideoData.Width , InVideoData.Height , InSampleFormat , InTime , InFrameRate , InTimecode , InSourceColorSettings)
```

<a id="sym-424694"></a>

## UAjaCustomTimeStep::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 29 · prototype

```
bool UAjaCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424581)

Комментарий исходника

```
~ UFixedFrameRateCustomTimeStep interface
```

<a id="sym-424695"></a>

## UAjaCustomTimeStep::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 30 · prototype

```
void UAjaCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424582)

<a id="sym-424696"></a>

## UAjaCustomTimeStep::UpdateTimeStep

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 31 · prototype

```
bool UAjaCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424586)

<a id="sym-424697"></a>

## UAjaCustomTimeStep::GetSynchronizationState

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 32 · prototype

```
ECustomTimeStepSynchronizationState UAjaCustomTimeStep::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424587)

<a id="sym-424698"></a>

## UAjaCustomTimeStep::GetFixedFrameRate

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 33 · prototype

```
FFrameRate UAjaCustomTimeStep::GetFixedFrameRate() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424588)

<a id="sym-424699"></a>

## UAjaCustomTimeStep::GetLastSyncCountDelta

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 36 · prototype

```
uint32 UAjaCustomTimeStep::GetLastSyncCountDelta() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424590)

Комментарий исходника

```
~ UGenlockedCustomTimeStep interface
```

<a id="sym-424700"></a>

## UAjaCustomTimeStep::IsLastSyncDataValid

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 37 · prototype

```
bool UAjaCustomTimeStep::IsLastSyncDataValid() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424591)

<a id="sym-424701"></a>

## UAjaCustomTimeStep::GetSyncRate

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 38 · prototype

```
FFrameRate UAjaCustomTimeStep::GetSyncRate() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424589)

<a id="sym-424702"></a>

## UAjaCustomTimeStep::WaitForSync

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 39 · prototype

```
bool UAjaCustomTimeStep::WaitForSync()
```

[Разбор связанной реализации](symbols-0425.md#sym-424594)

<a id="sym-424703"></a>

## UAjaCustomTimeStep::SupportsFormatAutoDetection

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 40 · function

```
bool UAjaCustomTimeStep::SupportsFormatAutoDetection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-424704"></a>

## UAjaCustomTimeStep::BeginDestroy

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 43 · prototype

```
void UAjaCustomTimeStep::BeginDestroy()
```

[Разбор связанной реализации](symbols-0425.md#sym-424592)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-424705"></a>

## UAjaCustomTimeStep::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 45 · prototype

```
void UAjaCustomTimeStep::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0425.md#sym-424593)

<a id="sym-424706"></a>

## UAjaCustomTimeStep::ReleaseResources

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 52 · prototype

```
void UAjaCustomTimeStep::ReleaseResources()
```

[Разбор связанной реализации](symbols-0425.md#sym-424595)

<a id="sym-424707"></a>

## UAjaCustomTimeStep::VerifyGenlockSignal

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 53 · prototype

```
bool UAjaCustomTimeStep::VerifyGenlockSignal()
```

[Разбор связанной реализации](symbols-0425.md#sym-424583)

<a id="sym-424708"></a>

## UAjaCustomTimeStep::Initialize_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 54 · prototype

```
bool UAjaCustomTimeStep::Initialize_Internal(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424584)

<a id="sym-424709"></a>

## UAjaCustomTimeStep::OnConfigurationAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 55 · prototype

```
void UAjaCustomTimeStep::OnConfigurationAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> InConfigurations,class UEngine * InEngine,bool bReinitialize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424585)

<a id="sym-424710"></a>

## UAjaCustomTimeStep::DetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 56 · prototype

```
void UAjaCustomTimeStep::DetectConfiguration(class UEngine * InEngine,bool bReinitialize)
```

[Разбор связанной реализации](symbols-0425.md#sym-424596)

<a id="sym-424711"></a>

## UAjaCustomTimeStep::IsInterlaced

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaCustomTimeStep.h, строка 57 · prototype

```
bool UAjaCustomTimeStep::IsInterlaced() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424597)

<a id="sym-424712"></a>

## FAjaMediaTimecodeConfiguration::FAjaMediaTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 19 · prototype

```
FAjaMediaTimecodeConfiguration::FAjaMediaTimecodeConfiguration()
```

[Разбор связанной реализации](symbols-0425.md#sym-424525)

<a id="sym-424713"></a>

## FAjaMediaTimecodeConfiguration::GetDefault

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 22 · prototype

```
FAjaMediaTimecodeConfiguration FAjaMediaTimecodeConfiguration::GetDefault()
```

[Разбор связанной реализации](symbols-0425.md#sym-424526)

Комментарий исходника

```
Used by the UX to have a default selected value. May not be valid with every device.
```

<a id="sym-424714"></a>

## FAjaMediaTimecodeConfiguration::IsValid

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 36 · prototype

```
bool FAjaMediaTimecodeConfiguration::IsValid() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424527)

Комментарий исходника

```
Return true if the configuration has been set properly
```

<a id="sym-424715"></a>

## FAjaMediaTimecodeConfiguration::operator ==

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 38 · prototype

```
bool FAjaMediaTimecodeConfiguration::operator ==(const FAjaMediaTimecodeConfiguration & Other) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424528)

<a id="sym-424716"></a>

## FAjaMediaTimecodeConfiguration::ToText

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 44 · prototype

```
FText FAjaMediaTimecodeConfiguration::ToText() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424529)

Комментарий исходника

```
Get the configuration text representation.
@return String representation, i.e. "Video/Single1/1080p30fps/LTC".
```

<a id="sym-424717"></a>

## FAjaMediaTimecodeReference::FAjaMediaTimecodeReference

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 55 · prototype

```
FAjaMediaTimecodeReference::FAjaMediaTimecodeReference()
```

[Разбор связанной реализации](symbols-0425.md#sym-424530)

<a id="sym-424718"></a>

## FAjaMediaTimecodeReference::GetDefault

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 58 · prototype

```
FAjaMediaTimecodeReference FAjaMediaTimecodeReference::GetDefault()
```

[Разбор связанной реализации](symbols-0425.md#sym-424531)

Комментарий исходника

```
Used by the UX to have a default selected value. May not be valid with every device.
```

<a id="sym-424719"></a>

## FAjaMediaTimecodeReference::IsValid

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 75 · prototype

```
bool FAjaMediaTimecodeReference::IsValid() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424532)

Комментарий исходника

```
Return true if the configuration has been set properly
```

<a id="sym-424720"></a>

## FAjaMediaTimecodeReference::operator ==

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 77 · prototype

```
bool FAjaMediaTimecodeReference::operator ==(const FAjaMediaTimecodeReference & Other) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424533)

<a id="sym-424721"></a>

## FAjaMediaTimecodeReference::ToText

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 80 · prototype

```
FText FAjaMediaTimecodeReference::ToText() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424534)

Комментарий исходника

```
Get the configuration text representation.
```

<a id="sym-424722"></a>

## FAjaDeviceProvider::GetProviderName

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 91 · prototype

```
FName FAjaDeviceProvider::GetProviderName()
```

[Разбор связанной реализации](symbols-0425.md#sym-424543)

<a id="sym-424723"></a>

## FAjaDeviceProvider::GetProtocolName

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 92 · prototype

```
FName FAjaDeviceProvider::GetProtocolName()
```

[Разбор связанной реализации](symbols-0425.md#sym-424544)

<a id="sym-424724"></a>

## FAjaDeviceProvider::FAjaDeviceProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 94 · prototype

```
FAjaDeviceProvider::FAjaDeviceProvider()
```

[Разбор связанной реализации](symbols-0425.md#sym-424541)

<a id="sym-424725"></a>

## FAjaDeviceProvider::~FAjaDeviceProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 95 · prototype

```
FAjaDeviceProvider::~FAjaDeviceProvider()
```

[Разбор связанной реализации](symbols-0425.md#sym-424542)

<a id="sym-424726"></a>

## FAjaDeviceProvider::FAjaDeviceProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 96 · prototype

```
FAjaDeviceProvider::FAjaDeviceProvider(const FAjaDeviceProvider &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-424727"></a>

## FAjaDeviceProvider::operator =

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 97 · prototype

```
FAjaDeviceProvider & FAjaDeviceProvider::operator =(const FAjaDeviceProvider &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-424728"></a>

## FAjaDeviceProvider::CanDeviceDoAlpha

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 100 · prototype

```
bool FAjaDeviceProvider::CanDeviceDoAlpha(const FMediaIODevice & InDevice) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424546)

Комментарий исходника

```
Can device do fill and key
```

<a id="sym-424729"></a>

## FAjaDeviceProvider::DECLARE_DELEGATE_OneParam

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 108 · prototype

```
FAjaDeviceProvider::DECLARE_DELEGATE_OneParam(FOnConfigurationAutoDetected,TArray<FMediaIOConfigurationWithTimecodeFormat>)
```

Явное объявление · строки 108–108

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConfigurationAutoDetected,TArray<FMediaIOConfigurationWithTimecodeFormat>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-424730"></a>

## FAjaDeviceProvider::AutoDetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 111 · prototype

```
void FAjaDeviceProvider::AutoDetectConfiguration(FOnConfigurationAutoDetected OnAutoDetected)
```

[Разбор связанной реализации](symbols-0425.md#sym-424547)

Комментарий исходника

```
Auto detect sources that are currently streaming to the device
```

<a id="sym-424731"></a>

## FAjaDeviceProvider::EndAutoDetectConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 112 · prototype

```
void FAjaDeviceProvider::EndAutoDetectConfiguration()
```

[Разбор связанной реализации](symbols-0425.md#sym-424548)

<a id="sym-424732"></a>

## FAjaDeviceProvider::GetFName

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 116 · prototype

```
FName FAjaDeviceProvider::GetFName()
```

[Разбор связанной реализации](symbols-0425.md#sym-424545)

<a id="sym-424733"></a>

## FAjaDeviceProvider::GetConnections

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 118 · prototype

```
TArray<FMediaIOConnection> FAjaDeviceProvider::GetConnections() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424549)

<a id="sym-424734"></a>

## FAjaDeviceProvider::GetConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 119 · prototype

```
TArray<FMediaIOConfiguration> FAjaDeviceProvider::GetConfigurations() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424550)

<a id="sym-424735"></a>

## FAjaDeviceProvider::GetConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 120 · prototype

```
TArray<FMediaIOConfiguration> FAjaDeviceProvider::GetConfigurations(bool bAllowInput,bool bAllowOutput) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424551)

<a id="sym-424736"></a>

## FAjaDeviceProvider::GetInputConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 121 · prototype

```
TArray<FMediaIOInputConfiguration> FAjaDeviceProvider::GetInputConfigurations() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424552)

<a id="sym-424737"></a>

## FAjaDeviceProvider::GetOutputConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 122 · prototype

```
TArray<FMediaIOOutputConfiguration> FAjaDeviceProvider::GetOutputConfigurations() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424554)

<a id="sym-424738"></a>

## FAjaDeviceProvider::GetDevices

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 123 · prototype

```
TArray<FMediaIODevice> FAjaDeviceProvider::GetDevices() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424556)

<a id="sym-424739"></a>

## FAjaDeviceProvider::GetModes

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 124 · prototype

```
TArray<FMediaIOMode> FAjaDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424557)

<a id="sym-424740"></a>

## FAjaDeviceProvider::GetTimecodeConfigurations

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 125 · prototype

```
TArray<FMediaIOVideoTimecodeConfiguration> FAjaDeviceProvider::GetTimecodeConfigurations() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424558)

<a id="sym-424741"></a>

## FAjaDeviceProvider::GetTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 126 · prototype

```
TArray<FAjaMediaTimecodeConfiguration> FAjaDeviceProvider::GetTimecodeConfiguration() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424559)

<a id="sym-424742"></a>

## FAjaDeviceProvider::GetTimecodeReferences

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 127 · prototype

```
TArray<FAjaMediaTimecodeReference> FAjaDeviceProvider::GetTimecodeReferences() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424560)

<a id="sym-424743"></a>

## FAjaDeviceProvider::GetDefaultConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 129 · prototype

```
FMediaIOConfiguration FAjaDeviceProvider::GetDefaultConfiguration() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424561)

<a id="sym-424744"></a>

## FAjaDeviceProvider::GetDefaultMode

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 130 · prototype

```
FMediaIOMode FAjaDeviceProvider::GetDefaultMode() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424562)

<a id="sym-424745"></a>

## FAjaDeviceProvider::GetDefaultInputConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 131 · prototype

```
FMediaIOInputConfiguration FAjaDeviceProvider::GetDefaultInputConfiguration() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424563)

<a id="sym-424746"></a>

## FAjaDeviceProvider::GetDefaultOutputConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 132 · prototype

```
FMediaIOOutputConfiguration FAjaDeviceProvider::GetDefaultOutputConfiguration() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424564)

<a id="sym-424747"></a>

## FAjaDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaDeviceProvider.h, строка 133 · prototype

```
FMediaIOVideoTimecodeConfiguration FAjaDeviceProvider::GetDefaultTimecodeConfiguration() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424565)

<a id="sym-424748"></a>

## UE::AjaMedia::MakeAjaMediaHDROptions

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaDefinitions.h, строка 56 · prototype

```
FAjaMediaHDROptions UE::AjaMedia::MakeAjaMediaHDROptions(const AJA::FAjaHDROptions & HDROptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424566)

Комментарий исходника

```
Create Aja HDR UStruct from the AJALib's hdr struct.
```

<a id="sym-424749"></a>

## UE::AjaMedia::MakeAjaHDROptions

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaDefinitions.h, строка 58 · prototype

```
AJA::FAjaHDROptions UE::AjaMedia::MakeAjaHDROptions(const FAjaMediaHDROptions & HDROptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424567)

Комментарий исходника

```
Create AJALib's hdr struct from the Aja HDR UStruct.
```

<a id="sym-424750"></a>

## UAjaMediaSource::UAjaMediaSource

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 41 · prototype

```
UAjaMediaSource::UAjaMediaSource()
```

[Разбор связанной реализации](symbols-0425.md#sym-424598)

Комментарий исходника

```
Default constructor.
```

<a id="sym-424751"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 136 · prototype

```
bool UAjaMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424599)

<a id="sym-424752"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 137 · prototype

```
int64 UAjaMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424600)

<a id="sym-424753"></a>

## UAjaMediaSource::GetMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 138 · prototype

```
FString UAjaMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424601)

<a id="sym-424754"></a>

## UAjaMediaSource::HasMediaOption

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 139 · prototype

```
bool UAjaMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424602)

<a id="sym-424755"></a>

## UAjaMediaSource::GetUrl

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 144 · prototype

```
FString UAjaMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424603)

<a id="sym-424756"></a>

## UAjaMediaSource::Validate

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 145 · prototype

```
bool UAjaMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424604)

<a id="sym-424757"></a>

## UAjaMediaSource::GetDescriptionString

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 148 · prototype

```
FString UAjaMediaSource::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424605)

<a id="sym-424758"></a>

## UAjaMediaSource::GetDetailsPanelInfoElements

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 149 · prototype

```
void UAjaMediaSource::GetDetailsPanelInfoElements(TArray<TTuple<FText,FText,FText>> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424606)

<a id="sym-424759"></a>

## UAjaMediaSource::CanEditChange

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 156 · prototype

```
bool UAjaMediaSource::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424607)

<a id="sym-424760"></a>

## UAjaMediaSource::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 157 · prototype

```
void UAjaMediaSource::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0425.md#sym-424608)

<a id="sym-424761"></a>

## UAjaMediaSource::PostLoad

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 160 · prototype

```
void UAjaMediaSource::PostLoad()
```

[Разбор связанной реализации](symbols-0425.md#sym-424609)

<a id="sym-424762"></a>

## UAjaMediaSource::SupportsFormatAutoDetection

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 161 · function

```
bool UAjaMediaSource::SupportsFormatAutoDetection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-424763"></a>

## UAjaMediaSource::AssignDefaultConfiguration

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaMediaSource.h, строка 166 · prototype

```
void UAjaMediaSource::AssignDefaultConfiguration()
```

[Разбор связанной реализации](symbols-0425.md#sym-424610)

Комментарий исходника

```
Assigns a default configuration if the current configuration is invalid.
```

<a id="sym-424764"></a>

## UAjaTimecodeProvider::UAjaTimecodeProvider

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 31 · prototype

```
UAjaTimecodeProvider::UAjaTimecodeProvider()
```

[Разбор связанной реализации](symbols-0425.md#sym-424613)

<a id="sym-424765"></a>

## UAjaTimecodeProvider::FetchTimecode

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 34 · prototype

```
bool UAjaTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

[Разбор связанной реализации](symbols-0425.md#sym-424614)

Комментарий исходника

```
~ UTimecodeProvider interface
```

<a id="sym-424766"></a>

## UAjaTimecodeProvider::GetSynchronizationState

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 35 · function

```
ETimecodeProviderSynchronizationState UAjaTimecodeProvider::GetSynchronizationState() const
```

AST · строки 35–35

```
35 Возвращает State
```

<a id="sym-424767"></a>

## UAjaTimecodeProvider::Initialize

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 36 · prototype

```
bool UAjaTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424615)

<a id="sym-424768"></a>

## UAjaTimecodeProvider::Shutdown

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 37 · prototype

```
void UAjaTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424616)

<a id="sym-424769"></a>

## UAjaTimecodeProvider::SupportsAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 38 · function

```
bool UAjaTimecodeProvider::SupportsAutoDetected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-424770"></a>

## UAjaTimecodeProvider::SetIsAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 43 · function

```
void UAjaTimecodeProvider::SetIsAutoDetected(bool bInIsAutoDetected)
```

Выполняет присваивание bAutoDetectTimecode из bInIsAutoDetected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bAutoDetectTimecode значение bInIsAutoDetected
```

<a id="sym-424771"></a>

## UAjaTimecodeProvider::IsAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 48 · function

```
bool UAjaTimecodeProvider::IsAutoDetected() const
```

AST · строки 48–51

```
50 Возвращает bAutoDetectTimecode
```

<a id="sym-424772"></a>

## UAjaTimecodeProvider::GetTickableTickType

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 54 · prototype

```
ETickableTickType UAjaTimecodeProvider::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424621)

Комментарий исходника

```
~ FTickableGameObject interface
```

<a id="sym-424773"></a>

## UAjaTimecodeProvider::IsTickable

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 55 · prototype

```
bool UAjaTimecodeProvider::IsTickable() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424622)

<a id="sym-424774"></a>

## UAjaTimecodeProvider::IsTickableWhenPaused

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 56 · function

```
bool UAjaTimecodeProvider::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-424775"></a>

## UAjaTimecodeProvider::IsTickableInEditor

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 57 · function

```
bool UAjaTimecodeProvider::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-424776"></a>

## UAjaTimecodeProvider::Tick

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 58 · prototype

```
void UAjaTimecodeProvider::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0425.md#sym-424623)

<a id="sym-424777"></a>

## UAjaTimecodeProvider::GetStatId

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 59 · function

```
TStatId UAjaTimecodeProvider::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAjaTimecodeProvider, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAjaTimecodeProvider, STATGROUP_Tickables)
```

<a id="sym-424778"></a>

## UAjaTimecodeProvider::BeginDestroy

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 62 · prototype

```
void UAjaTimecodeProvider::BeginDestroy()
```

[Разбор связанной реализации](symbols-0425.md#sym-424617)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-424779"></a>

## UAjaTimecodeProvider::Serialize

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 63 · prototype

```
void UAjaTimecodeProvider::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0425.md#sym-424618)

<a id="sym-424780"></a>

## UAjaTimecodeProvider::PostLoad

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 64 · prototype

```
void UAjaTimecodeProvider::PostLoad()
```

[Разбор связанной реализации](symbols-0425.md#sym-424619)

<a id="sym-424781"></a>

## UAjaTimecodeProvider::ReleaseResources

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 70 · prototype

```
void UAjaTimecodeProvider::ReleaseResources()
```

[Разбор связанной реализации](symbols-0425.md#sym-424620)

<a id="sym-424782"></a>

## UAjaTimecodeProvider::Initialize_Internal

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 71 · prototype

```
bool UAjaTimecodeProvider::Initialize_Internal(class UEngine * InEngine,AJA::AJATimecodeChannelOptions InOptions)
```

[Разбор связанной реализации](symbols-0425.md#sym-424625)

<a id="sym-424783"></a>

## UAjaTimecodeProvider::OnConfigurationAutoDetected

Plugins/Media/AjaMedia/Source/AjaMedia/Public/AjaTimecodeProvider.h, строка 72 · prototype

```
void UAjaTimecodeProvider::OnConfigurationAutoDetected(TArray<FAjaDeviceProvider::FMediaIOConfigurationWithTimecodeFormat> InConfigurations,class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0425.md#sym-424624)

<a id="sym-424784"></a>

## IAjaMediaModule::Get

Plugins/Media/AjaMedia/Source/AjaMedia/Public/IAjaMediaModule.h, строка 20 · function

```
IAjaMediaModule & IAjaMediaModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FName ModuleName = "AjaMedia";
23 Возвращает FModuleManager::LoadModuleChecked<IAjaMediaModule>(ModuleName)
```

<a id="sym-424785"></a>

## IAjaMediaModule::CreatePlayer

Plugins/Media/AjaMedia/Source/AjaMedia/Public/IAjaMediaModule.h, строка 31 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IAjaMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424786"></a>

## IAjaMediaModule::GetStyle

Plugins/Media/AjaMedia/Source/AjaMedia/Public/IAjaMediaModule.h, строка 34 · prototype

```
TSharedPtr<FSlateStyleSet> IAjaMediaModule::GetStyle()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424787"></a>

## IAjaMediaModule::IsInitialized

Plugins/Media/AjaMedia/Source/AjaMedia/Public/IAjaMediaModule.h, строка 37 · prototype

```
bool IAjaMediaModule::IsInitialized() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424788"></a>

## IAjaMediaModule::CanBeUsed

Plugins/Media/AjaMedia/Source/AjaMedia/Public/IAjaMediaModule.h, строка 40 · prototype

```
bool IAjaMediaModule::CanBeUsed() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-424789"></a>

## FAjaMediaEditorModule::StartupModule

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 33 · function

```
void FAjaMediaEditorModule::StartupModule()
```

AST · строки 33–37

```
35 Вызывает RegisterCustomizations()
36 Вызывает RegisterStyle()
```

<a id="sym-424790"></a>

## FAjaMediaEditorModule::ShutdownModule

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 39 · function

```
void FAjaMediaEditorModule::ShutdownModule()
```

AST · строки 39–46

```
41 Если (UObjectInitialized() && !IsEngineExitRequested())
43   Вызывает UnregisterStyle()
44   Вызывает UnregisterCustomizations()
```

<a id="sym-424791"></a>

## FAjaMediaEditorModule::RegisterCustomizations

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 54 · function

```
void FAjaMediaEditorModule::RegisterCustomizations()
```

AST · строки 54–59

```
56 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAjaMediaTimecodeReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAjaMediaTimecodeReferenceCustomization::MakeInstance))
```

<a id="sym-424792"></a>

## FAjaMediaEditorModule::UnregisterCustomizations

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 62 · function

```
void FAjaMediaEditorModule::UnregisterCustomizations()
```

AST · строки 62–67

```
64 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Вызывает PropertyModule.UnregisterCustomClassLayout(UAjaMediaSource::StaticClass()->GetFName())
66 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAjaMediaTimecodeReference::StaticStruct()->GetFName())
```

<a id="sym-424793"></a>

## FAjaMediaEditorModule::RegisterStyle

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 69 · function

```
void FAjaMediaEditorModule::RegisterStyle()
```

AST · строки 69–92

```
71 Операция — #define IMAGE_BRUSH(RelativePath, ...) FSlateImageBrush(StyleInstance->RootToContentDir(RelativePath, TEXT(".png")), __VA_ARGS__)
73 Записывает в StyleInstance значение MakeUnique<FSlateStyleSet>("AjaMediaStyle")
75 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("AjaMedia"));
76 Если (Plugin.IsValid())
78   Вызывает StyleInstance->SetContentRoot(FPaths::Combine(Plugin->GetContentDir(), TEXT("Editor/Icons")))
81 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
82 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
84 Вызывает StyleInstance->Set("ClassThumbnail.AjaMediaSource", new IMAGE_BRUSH("AjaMediaSource_64x", Icon64x64))
85 Вызывает StyleInstance->Set("ClassIcon.AjaMediaSource", new IMAGE_BRUSH("AjaMediaSource_20x", Icon20x20))
86 Вызывает StyleInstance->Set("ClassThumbnail.AjaMediaOutput", new IMAGE_BRUSH("AjaMediaOutput_64x", Icon64x64))
87 Вызывает StyleInstance->Set("ClassIcon.AjaMediaOutput", new IMAGE_BRUSH("AjaMediaOutput_20x", Icon20x20))
89 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance.Get())
91 Операция — #undef IMAGE_BRUSH
```

<a id="sym-424794"></a>

## FAjaMediaEditorModule::UnregisterStyle

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 94 · function

```
void FAjaMediaEditorModule::UnregisterStyle()
```

AST · строки 94–98

```
96 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance.Get())
97 Вызывает StyleInstance.Reset()
```

<a id="sym-424795"></a>

## IMPLEMENT_MODULE

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AjaMediaEditorModule.cpp, строка 102 · prototype

```
IMPLEMENT_MODULE(FAjaMediaEditorModule,AjaMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-424796"></a>

## UAssetDefinition_AjaMediaOutput::GetAssetDisplayName

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaOutput.h, строка 14 · function

```
FText UAssetDefinition_AjaMediaOutput::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AjaMediaOutput", "AJA Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AjaMediaOutput", "AJA Media Output")
```

<a id="sym-424797"></a>

## UAssetDefinition_AjaMediaOutput::GetAssetClass

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaOutput.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AjaMediaOutput::GetAssetClass() const
```

Возвращает результат UAjaMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UAjaMediaOutput::StaticClass()
```

<a id="sym-424798"></a>

## UAssetDefinition_AjaMediaOutput::GetAssetCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaOutput.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AjaMediaOutput::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_AjaMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-424799"></a>

## UAssetDefinition_AjaMediaSource::GetAssetDisplayName

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaSource.h, строка 14 · function

```
FText UAssetDefinition_AjaMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AjaMediaSource", "AJA Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AjaMediaSource", "AJA Media Source")
```

<a id="sym-424800"></a>

## UAssetDefinition_AjaMediaSource::GetAssetClass

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AjaMediaSource::GetAssetClass() const
```

Возвращает результат UAjaMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UAjaMediaSource::StaticClass()
```

<a id="sym-424801"></a>

## UAssetDefinition_AjaMediaSource::GetAssetCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/AssetDefinition/AssetDefinition_AjaMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AjaMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_AjaMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-424802"></a>

## AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::IdenticalProperty

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 31 · function

```
bool AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::IdenticalProperty(FName ColumnName,const FAjaMediaTimecodeReference & Left,const FAjaMediaTimecodeReference & Right)
```

AST · строки 31–38

```
33 Если (ColumnName == NAME_DeviceIndex)
33   Возвращает Left.Device.DeviceIdentifier == Right.Device.DeviceIdentifier
34 Если (ColumnName == NAME_LtcIndex)
34   Возвращает Left.LtcIndex == Right.LtcIndex
35 Если (ColumnName == NAME_FrameRate)
35   Возвращает Left.LtcFrameRate == Right.LtcFrameRate
36 Вызывает check(false)
37 Возвращает false
```

<a id="sym-424803"></a>

## AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::Less

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 40 · function

```
bool AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::Less(FName ColumnName,const FAjaMediaTimecodeReference & Left,const FAjaMediaTimecodeReference & Right)
```

AST · строки 40–47

```
42 Если (ColumnName == NAME_DeviceIndex)
42   Возвращает Left.Device.DeviceIdentifier < Right.Device.DeviceIdentifier
43 Если (ColumnName == NAME_LtcIndex)
43   Возвращает Left.LtcIndex < Right.LtcIndex
44 Если (ColumnName == NAME_FrameRate)
44   Возвращает Left.LtcFrameRate.AsDecimal() < Right.LtcFrameRate.AsDecimal()
45 Вызывает check(false)
46 Возвращает false
```

<a id="sym-424804"></a>

## AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::GetLabel

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 49 · function

```
FText AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::GetLabel(FName ColumnName,const FAjaMediaTimecodeReference & Item)
```

AST · строки 49–56

```
51 Если (ColumnName == NAME_DeviceIndex)
51   Возвращает FText::FromName(Item.Device.DeviceName)
52 Если (ColumnName == NAME_LtcIndex)
52   Возвращает FText::AsNumber(Item.LtcIndex)
53 Если (ColumnName == NAME_FrameRate)
53   Возвращает Item.LtcFrameRate.ToPrettyText()
54 Вызывает check(false)
55 Возвращает FText::GetEmpty()
```

<a id="sym-424805"></a>

## AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::GetTooltip

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 58 · function

```
FText AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder::GetTooltip(FName ColumnName,const FAjaMediaTimecodeReference & Item)
```

AST · строки 58–72

```
60 Если (ColumnName == NAME_DeviceIndex)
60   Возвращает FText::FromString(FString::Printf(TEXT("%s as index: %d"), *Item.Device.DeviceName.ToString(), Item.Device.DeviceIdentifier))
61 Если (ColumnName == NAME_LtcIndex)
61   Возвращает LOCTEXT("ReferenceLtcIndexTooltip", "The LTC index to read from the reference pin.")
62 Если (ColumnName == NAME_FrameRate)
64   Если (const FCommonFrameRateInfo* Found = FCommonFrameRates::Find(Item.LtcFrameRate))
66     Возвращает Found->Description
68   Возвращает Item.LtcFrameRate.ToPrettyText()
70 Вызывает check(false)
71 Возвращает FText::GetEmpty()
```

<a id="sym-424806"></a>

## FAjaMediaTimecodeReferenceCustomization::GetContentText

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 76 · function

```
TAttribute<FText> FAjaMediaTimecodeReferenceCustomization::GetContentText()
```

AST · строки 76–80

```
78 Объявляет — FAjaMediaTimecodeReference* Value = GetPropertyValueFromPropertyHandle<FAjaMediaTimecodeReference>();
79 Возвращает MakeAttributeLambda([=] { return Value->ToText(); })
```

<a id="sym-424807"></a>

## FAjaMediaTimecodeReferenceCustomization::GetContentText::__anonde8e15b60102

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 79 · function

```
FAjaMediaTimecodeReferenceCustomization::GetContentText::__anonde8e15b60102
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [=]
79 Возвращает Value->ToText()
```

<a id="sym-424808"></a>

## FAjaMediaTimecodeReferenceCustomization::HandleSourceComboButtonMenuContent

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 82 · function

```
TSharedRef<SWidget> FAjaMediaTimecodeReferenceCustomization::HandleSourceComboButtonMenuContent()
```

AST · строки 82–110

```
84 Вызывает PermutationSelector.Reset()
86 Записывает в SelectedConfiguration значение *GetPropertyValueFromPropertyHandle<FAjaMediaTimecodeReference>()
88 Объявляет — TArray<FAjaMediaTimecodeReference> MediaConfigurations = FAjaDeviceProvider().GetTimecodeReferences();
89 Если (MediaConfigurations.Num() == 0)
91   Возвращает SNew(STextBlock) .Text(LOCTEXT("NoConfigurationFound", "No configuration found"))
95 Операция — using TSelection = SMediaPermutationsSelector<FAjaMediaTimecodeReference, AjaMediaTimecodeReferenceCustomization::FMediaTimecodePermutationsSelectorBuilder>;
96 Объявляет — TSharedRef<TSelection> Selector = SNew(TSelection) .PermutationsSource(MoveTemp(MediaConfigurations)) .SelectedPermutation(SelectedConfiguration) .OnSelectionChanged(this, &FAjaMediaTimecodeReferenceCustomization::OnSelectionChanged) .OnButtonClicked(this, &FAjaMediaTimecodeReferenceCustomization::OnButtonClicked) + TSelection::Column(AjaMediaTimecodeReferenceCustomization::NAME_DeviceIndex) .Label(LOCTEXT("DeviceLabel", "Device")) + TSelection::Column(AjaMediaTimecodeReferenceCustomization::NAME_LtcIndex) .Label(LOCTEXT("LtcIndexLabel", "LTC Index")) + TSelection::Column(AjaMediaTimecodeReferenceCustomization::NAME_FrameRate) .Label(LOCTEXT("FrameRateLabel", "Frame Rate"));
107 Записывает в PermutationSelector значение Selector
109 Возвращает Selector
```

<a id="sym-424809"></a>

## FAjaMediaTimecodeReferenceCustomization::OnSelectionChanged

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 112 · function

```
void FAjaMediaTimecodeReferenceCustomization::OnSelectionChanged(FAjaMediaTimecodeReference SelectedItem)
```

Выполняет присваивание SelectedConfiguration из SelectedItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в SelectedConfiguration значение SelectedItem
```

<a id="sym-424810"></a>

## FAjaMediaTimecodeReferenceCustomization::OnButtonClicked

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.cpp, строка 117 · function

```
FReply FAjaMediaTimecodeReferenceCustomization::OnButtonClicked() const
```

AST · строки 117–129

```
119 Вызывает AssignValue(SelectedConfiguration)
121 Объявляет — TSharedPtr<SWidget> SharedPermutationSelector = PermutationSelector.Pin();
122 Если (SharedPermutationSelector.IsValid())
124   Объявляет — TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow(SharedPermutationSelector.ToSharedRef()).ToSharedRef();
125   Вызывает FSlateApplication::Get().RequestDestroyWindow(ParentContextMenuWindow)
128 Возвращает FReply::Handled()
```

<a id="sym-424811"></a>

## FAjaMediaTimecodeReferenceCustomization::MakeInstance

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FAjaMediaTimecodeReferenceCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAjaMediaTimecodeReferenceCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает MakeShareable(new FAjaMediaTimecodeReferenceCustomization)
```

<a id="sym-424812"></a>

## FAjaMediaTimecodeReferenceCustomization::GetContentText

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.h, строка 19 · prototype

```
TAttribute<FText> FAjaMediaTimecodeReferenceCustomization::GetContentText()
```

[Разбор связанной реализации](symbols-0425.md#sym-424806)

<a id="sym-424813"></a>

## FAjaMediaTimecodeReferenceCustomization::HandleSourceComboButtonMenuContent

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.h, строка 20 · prototype

```
TSharedRef<SWidget> FAjaMediaTimecodeReferenceCustomization::HandleSourceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0425.md#sym-424808)

<a id="sym-424814"></a>

## FAjaMediaTimecodeReferenceCustomization::OnSelectionChanged

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.h, строка 22 · prototype

```
void FAjaMediaTimecodeReferenceCustomization::OnSelectionChanged(FAjaMediaTimecodeReference SelectedItem)
```

[Разбор связанной реализации](symbols-0425.md#sym-424809)

<a id="sym-424815"></a>

## FAjaMediaTimecodeReferenceCustomization::OnButtonClicked

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Customizations/AjaMediaTimecodeReferenceCustomization.h, строка 23 · prototype

```
FReply FAjaMediaTimecodeReferenceCustomization::OnButtonClicked() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424810)

<a id="sym-424816"></a>

## UAjaMediaOutputFactoryNew::UAjaMediaOutputFactoryNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.cpp, строка 13 · function

```
UAjaMediaOutputFactoryNew::UAjaMediaOutputFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UAjaMediaOutput::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-424817"></a>

## UAjaMediaOutputFactoryNew::FactoryCreateNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.cpp, строка 31 · function

```
UObject * UAjaMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 31–39

```
33 Если (FEngineAnalytics::IsAvailable())
35   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.AjaMediaOutputCreated"))
38 Возвращает NewObject<UAjaMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-424818"></a>

## UAjaMediaOutputFactoryNew::GetMenuCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.cpp, строка 42 · function

```
uint32 UAjaMediaOutputFactoryNew::GetMenuCategories() const
```

AST · строки 42–45

```
44 Возвращает EAssetTypeCategories::Media
```

<a id="sym-424819"></a>

## UAjaMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.cpp, строка 48 · function

```
bool UAjaMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-424820"></a>

## UAjaMediaOutputFactoryNew::FactoryCreateNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.h, строка 19 · prototype

```
UObject * UAjaMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0425.md#sym-424817)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-424821"></a>

## UAjaMediaOutputFactoryNew::GetMenuCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.h, строка 20 · prototype

```
uint32 UAjaMediaOutputFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424818)

<a id="sym-424822"></a>

## UAjaMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaOutputFactoryNew.h, строка 21 · prototype

```
bool UAjaMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424819)

<a id="sym-424823"></a>

## UAjaMediaSourceFactoryNew::UAjaMediaSourceFactoryNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.cpp, строка 12 · function

```
UAjaMediaSourceFactoryNew::UAjaMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UAjaMediaSource::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-424824"></a>

## UAjaMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.cpp, строка 24 · function

```
UObject * UAjaMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–27

```
26 Возвращает NewObject<UAjaMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-424825"></a>

## UAjaMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.cpp, строка 30 · function

```
uint32 UAjaMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 30–33

```
32 Возвращает EAssetTypeCategories::Media
```

<a id="sym-424826"></a>

## UAjaMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.cpp, строка 36 · function

```
bool UAjaMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-424827"></a>

## UAjaMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.h, строка 22 · prototype

```
UObject * UAjaMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0425.md#sym-424824)

<a id="sym-424828"></a>

## UAjaMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.h, строка 23 · prototype

```
uint32 UAjaMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424825)

<a id="sym-424829"></a>

## UAjaMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/AjaMedia/Source/AjaMediaEditor/Private/Factories/AjaMediaSourceFactoryNew.h, строка 24 · prototype

```
bool UAjaMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424826)

<a id="sym-424830"></a>

## FAjaMediaFactoryModule::CanPlayUrl

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 32 · function

```
bool FAjaMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 32–35

```
34 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-424831"></a>

## FAjaMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 37 · function

```
int32 FAjaMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 37–64

```
39 Объявляет — FString Scheme;
40 Объявляет — FString Location;
43 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
45   Если (OutErrors != nullptr)
47     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
50   Возвращает 0
53 Если (!SupportedUriSchemes.Contains(Scheme))
55   Если (OutErrors != nullptr)
57     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
60   Возвращает 0
63 Возвращает 100
```

<a id="sym-424832"></a>

## FAjaMediaFactoryModule::CreatePlayer

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 66 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAjaMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 66–70

```
68 Объявляет — auto AjaMediaModule = FModuleManager::LoadModulePtr<IAjaMediaModule>("AjaMedia");
69 Возвращает (AjaMediaModule != nullptr) ? AjaMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-424833"></a>

## FAjaMediaFactoryModule::GetDisplayName

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 72 · function

```
FText FAjaMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "AJA Device Interface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("MediaPlayerDisplayName", "AJA Device Interface")
```

<a id="sym-424834"></a>

## FAjaMediaFactoryModule::GetPlayerName

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 77 · function

```
FName FAjaMediaFactoryModule::GetPlayerName() const
```

AST · строки 77–81

```
79 Объявляет — static FName PlayerName(TEXT("AJAMedia"));
80 Возвращает PlayerName
```

<a id="sym-424835"></a>

## FAjaMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 83 · function

```
FGuid FAjaMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 83–87

```
85 Объявляет — static FGuid PlayerPluginGUID(0xfde28f0a, 0xf72c4cb9, 0x9c1358fb, 0x1ae552d9);
86 Возвращает PlayerPluginGUID
```

<a id="sym-424836"></a>

## FAjaMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 89 · function

```
const TArray<FString> & FAjaMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 89–92

```
91 Возвращает SupportedPlatforms
```

<a id="sym-424837"></a>

## FAjaMediaFactoryModule::SupportsFeature

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 94 · function

```
bool FAjaMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 94–100

```
96 Возвращает Feature == EMediaFeature::AudioSamples || Feature == EMediaFeature::MetadataTracks || Feature == EMediaFeature::VideoSamples
```

<a id="sym-424838"></a>

## FAjaMediaFactoryModule::StartupModule

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 106 · function

```
void FAjaMediaFactoryModule::StartupModule()
```

AST · строки 106–121

```
109 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
112 Вызывает SupportedUriSchemes.Add(TEXT("aja"))
115 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
117 Если (MediaModule != nullptr)
119   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-424839"></a>

## FAjaMediaFactoryModule::ShutdownModule

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 123 · function

```
void FAjaMediaFactoryModule::ShutdownModule()
```

AST · строки 123–132

```
126 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
128 Если (MediaModule != nullptr)
130   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-424840"></a>

## IMPLEMENT_MODULE

Plugins/Media/AjaMedia/Source/AjaMediaFactory/Private/AjaMediaFactoryModule.cpp, строка 145 · prototype

```
IMPLEMENT_MODULE(FAjaMediaFactoryModule,AjaMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-424841"></a>

## AjaMediaCaptureDevice::FAjaMediaEncodeOptions::FAjaMediaEncodeOptions

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 39 · function

```
AjaMediaCaptureDevice::FAjaMediaEncodeOptions::FAjaMediaEncodeOptions(const int32 InWidth,const int32 InHeight,const EAjaMediaOutputPixelFormat InEncodePixelFormat,bool bInUseKey)
```

AST · строки 39–68

```
41 Выбор ветви — switch (InEncodePixelFormat)
43   Ветка EAjaMediaOutputPixelFormat::PF_8BIT_YUV
44     Если (bInUseKey)
46       Вызывает Initialize(InWidth * 4, InWidth, EMediaIOCoreEncodePixelFormat::CharBGRA, TEXT("Aja_Input_8_RGBA"))
47       Выходит из ближайшего цикла или switch — break;
49     Иначе
51       Вызывает Initialize(InWidth * 4, InWidth * 2, EMediaIOCoreEncodePixelFormat::CharUYVY, TEXT("Aja_Input_8_YUV"))
52       Выходит из ближайшего цикла или switch — break;
54   Ветка EAjaMediaOutputPixelFormat::PF_10BIT_YUV
55     Если (bInUseKey)
57       Вызывает Initialize(InWidth * 4, InWidth, EMediaIOCoreEncodePixelFormat::A2B10G10R10, TEXT("Aja_Input_10_RGBA"))
58       Выходит из ближайшего цикла или switch — break;
60     Иначе
62       Вызывает Initialize(InWidth * 16, InWidth * 6, EMediaIOCoreEncodePixelFormat::YUVv210, TEXT("Aja_Input_10_YUV"))
63       Выходит из ближайшего цикла или switch — break;
65   Ветка default
66     Вызывает checkNoEntry()
```

<a id="sym-424842"></a>

## AjaMediaCaptureDevice::FAjaMediaEncodeOptions::Initialize

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 70 · function

```
void AjaMediaCaptureDevice::FAjaMediaEncodeOptions::Initialize(const uint32 InStride,const uint32 InTimeEncodeWidth,const EMediaIOCoreEncodePixelFormat InEncodePixelFormat,const FString InOutputFilename)
```

AST · строки 70–76

```
72 Записывает в Stride значение InStride
73 Записывает в TimeEncodeWidth значение InTimeEncodeWidth
74 Записывает в EncodePixelFormat значение InEncodePixelFormat
75 Записывает в OutputFilename значение InOutputFilename
```

<a id="sym-424843"></a>

## AjaMediaCaptureDevice::ConvertToAJATimecode

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 84 · function

```
AJA::FTimecode AjaMediaCaptureDevice::ConvertToAJATimecode(const FTimecode & InTimecode,float InEngineFPS,float InAjaFPS)
```

AST · строки 84–94

```
86 Объявляет — const float Divider = InEngineFPS / InAjaFPS;
88 Объявляет — AJA::FTimecode Timecode;
89 Записывает в Timecode.Hours значение InTimecode.Hours
90 Записывает в Timecode.Minutes значение InTimecode.Minutes
91 Записывает в Timecode.Seconds значение InTimecode.Seconds
92 Записывает в Timecode.Frames значение int32(float(InTimecode.Frames) / Divider)
93 Возвращает Timecode
```

<a id="sym-424844"></a>

## AjaMediaCaptureUtils::MakeAjaHDRMetadata

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 99 · function

```
AJA::FAjaHDROptions AjaMediaCaptureUtils::MakeAjaHDRMetadata(const FAjaMediaHDROptions & HDROptions)
```

AST · строки 99–107

```
101 Объявляет — AJA::FAjaHDROptions HDRMetadata;
103 Записывает в HDRMetadata.Gamut значение (AJA::EAjaHDRMetadataGamut) HDROptions.Gamut
104 Записывает в HDRMetadata.EOTF значение (AJA::EAjaHDRMetadataEOTF) HDROptions.EOTF
106 Возвращает HDRMetadata
```

<a id="sym-424845"></a>

## AjaMediaCaptureUtils::ConvertTransportType

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 109 · function

```
AJA::ETransportType AjaMediaCaptureUtils::ConvertTransportType(const EMediaIOTransportType TransportType,const EMediaIOQuadLinkTransportType QuadTransportType)
```

AST · строки 109–125

```
111 Выбор ветви — switch (TransportType)
113   Ветка EMediaIOTransportType::SingleLink
114     Возвращает AJA::ETransportType::TT_SdiSingle
115   Ветка EMediaIOTransportType::DualLink
116     Возвращает AJA::ETransportType::TT_SdiDual
117   Ветка EMediaIOTransportType::QuadLink
118     Возвращает QuadTransportType == EMediaIOQuadLinkTransportType::SquareDivision ? AJA::ETransportType::TT_SdiQuadSQ : AJA::ETransportType::TT_SdiQuadTSI
119   Ветка EMediaIOTransportType::HDMI
120     Возвращает AJA::ETransportType::TT_Hdmi
121   Ветка default
122     Вызывает checkNoEntry()
123     Возвращает AJA::ETransportType::TT_SdiSingle
```

<a id="sym-424846"></a>

## AjaMediaCaptureUtils::ConvertPixelFormat

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 127 · function

```
AJA::EPixelFormat AjaMediaCaptureUtils::ConvertPixelFormat(EAjaMediaOutputPixelFormat PixelFormat,bool bUseKey)
```

AST · строки 127–138

```
129 Выбор ветви — switch (PixelFormat)
131   Ветка EAjaMediaOutputPixelFormat::PF_8BIT_YUV
132     Возвращает bUseKey ? AJA::EPixelFormat::PF_8BIT_ARGB : AJA::EPixelFormat::PF_8BIT_YCBCR
133   Ветка EAjaMediaOutputPixelFormat::PF_10BIT_YUV
134     Возвращает bUseKey ? AJA::EPixelFormat::PF_10BIT_RGB : AJA::EPixelFormat::PF_10BIT_YCBCR
135   Ветка default
136     Возвращает AJA::EPixelFormat::PF_8BIT_YCBCR
```

<a id="sym-424847"></a>

## AjaMediaCaptureUtils::ConvertTimecode

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 140 · function

```
AJA::ETimecodeFormat AjaMediaCaptureUtils::ConvertTimecode(EMediaIOTimecodeFormat TimecodeFormat)
```

AST · строки 140–153

```
142 Выбор ветви — switch (TimecodeFormat)
144   Ветка EMediaIOTimecodeFormat::None
145     Возвращает AJA::ETimecodeFormat::TCF_None
146   Ветка EMediaIOTimecodeFormat::LTC
147     Возвращает AJA::ETimecodeFormat::TCF_LTC
148   Ветка EMediaIOTimecodeFormat::VITC
149     Возвращает AJA::ETimecodeFormat::TCF_VITC1
150   Ветка default
151     Возвращает AJA::ETimecodeFormat::TCF_None
```

<a id="sym-424848"></a>

## AjaMediaCaptureUtils::Convert

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 155 · function

```
AJA::EAJAReferenceType AjaMediaCaptureUtils::Convert(EMediaIOReferenceType OutputReference)
```

AST · строки 155–166

```
157 Выбор ветви — switch(OutputReference)
159   Ветка EMediaIOReferenceType::External
160     Возвращает AJA::EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL
161   Ветка EMediaIOReferenceType::Input
162     Возвращает AJA::EAJAReferenceType::EAJA_REFERENCETYPE_INPUT
163   Ветка default
164     Возвращает AJA::EAJAReferenceType::EAJA_REFERENCETYPE_FREERUN
```

<a id="sym-424849"></a>

## __anon688cc1e70102

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 173 · function

```
__anon688cc1e70102()
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — []
173 Записывает в bAjaWriteInputRawDataCmdEnable значение true
```

<a id="sym-424850"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 180 · prototype

```
void UAjaMediaCapture::FAjaOutputCallback::OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424890)

<a id="sym-424851"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnRequestInputBuffer

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 181 · prototype

```
bool UAjaMediaCapture::FAjaOutputCallback::OnRequestInputBuffer(const AJA::AJARequestInputBufferData & RequestBuffer,AJA::AJARequestedInputBufferData & OutRequestedBuffer)
```

[Разбор связанной реализации](symbols-0425.md#sym-424894)

<a id="sym-424852"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 182 · prototype

```
bool UAjaMediaCapture::FAjaOutputCallback::OnInputFrameReceived(const AJA::AJAInputFrameData & InInputFrame,const AJA::AJAAncillaryFrameData & InAncillaryFrame,const AJA::AJAAudioFrameData & AudioFrame,const AJA::AJAVideoFrameData & VideoFrame)
```

[Разбор связанной реализации](symbols-0425.md#sym-424895)

<a id="sym-424853"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameCopied

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 183 · prototype

```
bool UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameCopied(const AJA::AJAOutputFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-0425.md#sym-424891)

<a id="sym-424854"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameStarted

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 184 · prototype

```
void UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameStarted()
```

[Разбор связанной реализации](symbols-0425.md#sym-424892)

<a id="sym-424855"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnCompletion

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 185 · prototype

```
void UAjaMediaCapture::FAjaOutputCallback::OnCompletion(bool bSucceed)
```

[Разбор связанной реализации](symbols-0425.md#sym-424893)

<a id="sym-424856"></a>

## UAjaMediaCapture::FAJAOutputChannel::FAJAOutputChannel

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 197 · prototype

```
UAjaMediaCapture::FAJAOutputChannel::FAJAOutputChannel()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-424857"></a>

## UAjaMediaCapture::UAjaMediaCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 202 · function

```
UAjaMediaCapture::UAjaMediaCapture()
```

AST · строки 202–232

```
203 Инициализирует — : bWaitForSyncEvent(false) , bLogDropFrame(false) , bEncodeTimecodeInTexel(false) , PixelFormat(EAjaMediaOutputPixelFormat::PF_8BIT_YUV) , UseKey(false) , bSavedIgnoreTextureAlpha(false) , bIgnoreTextureAlphaChanged(false) , FrameRate(30, 1) , WakeUpEvent(nullptr)
213 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
215   Если (FGPUTextureTransferModule::Get().IsInitialized())
217     Записывает в TextureTransfer значение FGPUTextureTransferModule::Get().GetTextureTransfer()
220   Ветка препроцессора — #if WITH_EDITOR
221     Если (GEditor)
225       Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
226       Записывает в CanCloseEditorDelegateHandle значение MainFrame.RegisterCanCloseEditor(IMainFrameModule::FMainFrameCanCloseEditor::CreateUObject(this, &UAjaMediaCapture::CleanupPreEditorExit))
228     Ветка препроцессора — #else
229       Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UAjaMediaCapture::OnEnginePreExit)
```

<a id="sym-424858"></a>

## UAjaMediaCapture::~UAjaMediaCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 234 · function

```
UAjaMediaCapture::~UAjaMediaCapture()
```

AST · строки 234–244

```
236 Ветка препроцессора — #if WITH_EDITOR
237   Если (IMainFrameModule* MainFrame = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
239     Вызывает MainFrame->UnregisterCanCloseEditor(CanCloseEditorDelegateHandle)
241   Ветка препроцессора — #else
242     Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-424859"></a>

## UAjaMediaCapture::ValidateMediaOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 246 · function

```
bool UAjaMediaCapture::ValidateMediaOutput() const
```

AST · строки 246–256

```
248 Объявляет — UAjaMediaOutput* AjaMediaOutput = Cast<UAjaMediaOutput>(MediaOutput);
249 Если (!AjaMediaOutput)
251   Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Can not start the capture. MediaSource's class is not supported.")
252   Возвращает false
255 Возвращает true
```

<a id="sym-424860"></a>

## UAjaMediaCapture::InitializeCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 258 · function

```
bool UAjaMediaCapture::InitializeCapture()
```

AST · строки 258–276

```
260 Объявляет — UAjaMediaOutput* AjaMediaSource = CastChecked<UAjaMediaOutput>(MediaOutput);
262 Если (FGPUTextureTransferModule::Get().IsEnabled() && !FGPUTextureTransferModule::Get().IsInitialized())
265   Записывает в TextureTransfer значение FGPUTextureTransferModule::Get().GetTextureTransfer()
268 Объявляет — const bool bResult = InitAJA(AjaMediaSource);
270 Если (GEngine)
272   Вызывает GEngine->GetEngineSubsystem<UMediaIOCoreSubsystem>()->OnBufferReceived_AudioThread().AddUObject(this, &UAjaMediaCapture::OnAudioBufferReceived_AudioThread)
275 Возвращает bResult
```

<a id="sym-424861"></a>

## UAjaMediaCapture::PostInitializeCaptureViewport

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 278 · function

```
bool UAjaMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 278–282

```
280 Вызывает ApplyViewportTextureAlpha(InSceneViewport)
281 Возвращает true
```

<a id="sym-424862"></a>

## UAjaMediaCapture::UpdateSceneViewportImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 284 · function

```
bool UAjaMediaCapture::UpdateSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 284–289

```
286 Вызывает RestoreViewportTextureAlpha(GetCapturingSceneViewport())
287 Вызывает ApplyViewportTextureAlpha(InSceneViewport)
288 Возвращает true
```

<a id="sym-424863"></a>

## UAjaMediaCapture::UpdateRenderTargetImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 291 · function

```
bool UAjaMediaCapture::UpdateRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 291–295

```
293 Вызывает RestoreViewportTextureAlpha(GetCapturingSceneViewport())
294 Возвращает true
```

<a id="sym-424864"></a>

## UAjaMediaCapture::UpdateMediaTextureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 297 · function

```
bool UAjaMediaCapture::UpdateMediaTextureImpl(UMediaTexture * InMediaTexture)
```

AST · строки 297–301

```
299 Вызывает RestoreViewportTextureAlpha(GetCapturingSceneViewport())
300 Возвращает true
```

<a id="sym-424865"></a>

## UAjaMediaCapture::UpdateAudioDeviceImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 303 · function

```
bool UAjaMediaCapture::UpdateAudioDeviceImpl(const FAudioDeviceHandle & InAudioDeviceHandle)
```

AST · строки 303–306

```
305 Возвращает CreateAudioOutput(InAudioDeviceHandle, Cast<UAjaMediaOutput>(MediaOutput))
```

<a id="sym-424866"></a>

## UAjaMediaCapture::StopCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 308 · function

```
void UAjaMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

AST · строки 308–314

```
310 Если (!bAllowPendingFrameToBeProcess)
312   Вызывает StopCapture_Future()
```

<a id="sym-424867"></a>

## UAjaMediaCapture::StopCapture_Future

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 316 · function

```
TFuture<void> UAjaMediaCapture::StopCapture_Future()
```

AST · строки 316–353

```
318 Объявляет — FScopeLock ScopeLock(&CopyingCriticalSection);
320 Объявляет — TFuture<void> Future;
322 Если (OutputChannel)
324   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::StopCapture_Future)
326   Объявляет — TPromise<void> CompletionPromise;
327   Записывает в Future значение CompletionPromise.GetFuture()
329   Если (TexturesToRelease.Num())
331     Вызывает ENQUEUE_RENDER_COMMAND(AjaMediaCaptureInitialize)( [this, TexturesToUnregister = TexturesToRelease](FRHICommandListImmediate& RHICmdList) mutable { // Unregistering them from the game thread would cause a crash in the GPUDirect SDK. for (FTextureRHIRef& Texture : TexturesToUnregister) { TextureTransfer->UnregisterTexture(Texture->GetTexture2D()); } })
341     Вызывает TexturesToRelease.Reset()
344   Вызывает OutputChannel->Uninitialize(MoveTemp(CompletionPromise))
347 Если (!Future.IsValid())
349   Записывает в Future значение MakeFulfilledPromise<void>().GetFuture()
352 Возвращает Future
```

<a id="sym-424868"></a>

## UAjaMediaCapture::StopCapture_Future::__anon688cc1e70202

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 333 · function

```
UAjaMediaCapture::StopCapture_Future::__anon688cc1e70202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 333–339

```
332 Захват лямбды — [this, TexturesToUnregister = TexturesToRelease]
335 Перебор — for (FTextureRHIRef& Texture : TexturesToUnregister)
337   Вызывает TextureTransfer->UnregisterTexture(Texture->GetTexture2D())
```

<a id="sym-424869"></a>

## UAjaMediaCapture::ShouldCaptureRHIResource

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 355 · function

```
bool UAjaMediaCapture::ShouldCaptureRHIResource() const
```

AST · строки 355–358

```
357 Возвращает TextureTransfer && FGPUTextureTransferModule::Get().IsEnabled()
```

<a id="sym-424870"></a>

## UAjaMediaCapture::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 360 · function

```
bool UAjaMediaCapture::ShouldCaptureThisFrame(const FCaptureBaseData & InBaseData) const
```

AST · строки 360–367

```
362 Если (OutputChannel)
364   Возвращает OutputChannel->ShouldCaptureThisFrame(InBaseData.SourceFrameTimecode, InBaseData.SourceFrameNumber)
366 Возвращает false
```

<a id="sym-424871"></a>

## UAjaMediaCapture::ApplyViewportTextureAlpha

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 369 · function

```
void UAjaMediaCapture::ApplyViewportTextureAlpha(TSharedPtr<FSceneViewport> InSceneViewport)
```

AST · строки 369–389

```
371 Если (InSceneViewport.IsValid())
373   Объявляет — TSharedPtr<SViewport> Widget(InSceneViewport->GetViewportWidget().Pin());
374   Если (Widget.IsValid())
376     Записывает в bSavedIgnoreTextureAlpha значение Widget->GetIgnoreTextureAlpha()
378     Объявляет — UAjaMediaOutput* AjaMediaSource = CastChecked<UAjaMediaOutput>(MediaOutput);
379     Если (AjaMediaSource->OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey)
381       Если (bSavedIgnoreTextureAlpha)
383         Записывает в bIgnoreTextureAlphaChanged значение true
384         Вызывает Widget->SetIgnoreTextureAlpha(false)
```

<a id="sym-424872"></a>

## UAjaMediaCapture::RestoreViewportTextureAlpha

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 391 · function

```
void UAjaMediaCapture::RestoreViewportTextureAlpha(TSharedPtr<FSceneViewport> InSceneViewport)
```

AST · строки 391–406

```
394 Если (bIgnoreTextureAlphaChanged)
396   Если (InSceneViewport.IsValid())
398     Объявляет — TSharedPtr<SViewport> Widget(InSceneViewport->GetViewportWidget().Pin());
399     Если (Widget.IsValid())
401       Вызывает Widget->SetIgnoreTextureAlpha(bSavedIgnoreTextureAlpha)
404   Записывает в bIgnoreTextureAlphaChanged значение false
```

<a id="sym-424873"></a>

## UAjaMediaCapture::CleanupPreEditorExit

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 408 · function

```
bool UAjaMediaCapture::CleanupPreEditorExit()
```

AST · строки 408–412

```
410 Вызывает OnEnginePreExit()
411 Возвращает true
```

<a id="sym-424874"></a>

## UAjaMediaCapture::OnEnginePreExit

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 414 · function

```
void UAjaMediaCapture::OnEnginePreExit()
```

AST · строки 414–422

```
416 Если (OutputChannel)
418   Вызывает OutputChannel->Uninitialize()
419   Вызывает OutputChannel.Reset()
420   Вызывает OutputCallback.Reset()
```

<a id="sym-424875"></a>

## UAjaMediaCapture::HasFinishedProcessing

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 424 · function

```
bool UAjaMediaCapture::HasFinishedProcessing() const
```

AST · строки 424–427

```
426 Возвращает Super::HasFinishedProcessing() || !OutputChannel
```

<a id="sym-424876"></a>

## UAjaMediaCapture::GetRGBToYUVConversionMatrix

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 429 · function

```
const FMatrix & UAjaMediaCapture::GetRGBToYUVConversionMatrix() const
```

Границы Ctags · строки 429–446

```
431 Если (const UAjaMediaOutput* AjaOutput = Cast<UAjaMediaOutput>(MediaOutput))
433   Выбор ветви — switch(AjaOutput->HDROptions.Gamut)
435     Ветка EAjaHDRMetadataGamut::Rec709
436       Возвращает MediaShaders::RgbToYuvRec709Scaled
437     Ветка EAjaHDRMetadataGamut::Rec2020
438       Возвращает MediaShaders::RgbToYuvRec2020Scaled
439     Ветка default
440       Вызывает checkNoEntry()
441       Возвращает MediaShaders::RgbToYuvRec709Scaled
445 Возвращает Super::GetRGBToYUVConversionMatrix()
```

<a id="sym-424877"></a>

## UAjaMediaCapture::WaitForGPU

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 448 · function

```
void UAjaMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

AST · строки 448–454

```
450 Если (TextureTransfer)
452   Вызывает TextureTransfer->WaitForGPU(InRHITexture)
```

<a id="sym-424878"></a>

## UAjaMediaCapture::GetAnalyticsEventPrefix

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 458 · function

```
FString UAjaMediaCapture::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.Aja". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает TEXT("MediaFramework.Aja")
```

<a id="sym-424879"></a>

## UAjaMediaCapture::GetAnalyticsEventAttributes

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 463 · function

```
void UAjaMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 463–484

```
465 Вызывает Super::GetAnalyticsEventAttributes(EventName, InOutAttributes)
467 Объявляет — UAjaMediaOutput* AjaMediaOutput = CastChecked<UAjaMediaOutput>(MediaOutput);
469 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Framerate"), AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaMode.FrameRate.ToPrettyText().ToString()))
470 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Device"), AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName))
472 Если (IMediaIOCoreDeviceProvider* DeviceProvider = IMediaIOCoreModule::Get().GetDeviceProvider(FAjaDeviceProvider::GetProviderName()))
474   Объявляет — const FString DestStr = FString::Format(TEXT("{0} {1}"), { DeviceProvider->GetTransportName( AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.TransportType, AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.QuadTransportType).ToString(), AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.PortIdentifier });
479   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Destination"), DestStr))
482 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Standard"), UEnum::GetValueAsString(AjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaMode.Standard)))
483 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Reference"), UEnum::GetValueAsString(AjaMediaOutput->OutputConfiguration.OutputReference)))
```

<a id="sym-424880"></a>

## UAjaMediaCapture::InitAJA

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 487 · function

```
bool UAjaMediaCapture::InitAJA(UAjaMediaOutput * InAjaMediaOutput)
```

AST · строки 487–599

```
489 Вызывает check(InAjaMediaOutput)
491 Объявляет — IAjaMediaModule& MediaModule = FModuleManager::LoadModuleChecked<IAjaMediaModule>(TEXT("AjaMedia"));
492 Если (!MediaModule.CanBeUsed())
494   Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "The AjaMediaCapture can't open MediaOutput '%ls' because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage", *InAjaMediaOutput->GetName())
495   Возвращает false
499 Записывает в bWaitForSyncEvent значение InAjaMediaOutput->bWaitForSyncEvent
500 Записывает в bLogDropFrame значение InAjaMediaOutput->bLogDropFrame
501 Записывает в bEncodeTimecodeInTexel значение InAjaMediaOutput->bEncodeTimecodeInTexel
502 Записывает в FrameRate значение InAjaMediaOutput->GetRequestedFrameRate()
503 Записывает в PortName значение FAjaDeviceProvider().ToText(InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection).ToString()
505 Если (ShouldCaptureRHIResource())
507   Если (InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaMode.Standard != EMediaIOStandardType::Progressive)
509     Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "GPU DMA is not supported with interlaced, defaulting to regular path.")
510     Вызывает TextureTransfer.Reset()
515 Объявляет — AJA::AJADeviceOptions DeviceOptions(InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier);
517 Записывает в OutputCallback значение MakePimpl<UAjaMediaCapture::FAjaOutputCallback>()
518 Записывает в OutputCallback->Owner значение this
520 Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
523 Объявляет — AJA::AJAInputOutputChannelOptions ChannelOptions(TEXT("ViewportOutput"), InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.PortIdentifier);
524 Записывает в ChannelOptions.CallbackInterface значение OutputCallback.Get()
525 Записывает в ChannelOptions.bOutput значение true
526 Записывает в ChannelOptions.NumberOfAudioChannel значение static_cast<int32>(InAjaMediaOutput->NumOutputAudioChannels)
527 Записывает в ChannelOptions.SynchronizeChannelIndex значение InAjaMediaOutput->OutputConfiguration.ReferencePortIdentifier
528 Записывает в ChannelOptions.KeyChannelIndex значение InAjaMediaOutput->OutputConfiguration.KeyPortIdentifier
529 Записывает в ChannelOptions.OutputNumberOfBuffers значение InAjaMediaOutput->NumberOfAJABuffers
530 Записывает в ChannelOptions.VideoFormatIndex значение InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier
531 Записывает в ChannelOptions.bUseAutoCirculating значение InAjaMediaOutput->bOutputWithAutoCirculating
532 Записывает в ChannelOptions.bUseKey значение InAjaMediaOutput->OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey
533 Записывает в ChannelOptions.bUseAncillary значение false
534 Записывает в ChannelOptions.bUseAudio значение InAjaMediaOutput->bOutputAudio
535 Записывает в ChannelOptions.bUseVideo значение true
536 Записывает в ChannelOptions.bOutputInterlacedFieldsTimecodeNeedToMatch значение InAjaMediaOutput->bInterlacedFieldsTimecodeNeedToMatch && Descriptor.bIsInterlacedStandard && InAjaMediaOutput->TimecodeFormat != EMediaIOTimecodeFormat::None
537 Записывает в ChannelOptions.bOutputInterlaceAsProgressive значение InAjaMediaOutput->bOutputInterlaceAsProgressive
538 Записывает в ChannelOptions.bOutputInterlaceOnEvenFrames значение InAjaMediaOutput->bOutputInterlaceOnEvenFrames
539 Записывает в ChannelOptions.bDisplayWarningIfDropFrames значение bLogDropFrame
540 Записывает в ChannelOptions.bConvertOutputLevelAToB значение InAjaMediaOutput->bOutputIn3GLevelB && Descriptor.bIsVideoFormatA
541 Записывает в ChannelOptions.TransportType значение AjaMediaCaptureUtils::ConvertTransportType(InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.TransportType, InAjaMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.QuadTransportType)
542 Записывает в ChannelOptions.PixelFormat значение AjaMediaCaptureUtils::ConvertPixelFormat(InAjaMediaOutput->PixelFormat, ChannelOptions.bUseKey)
543 Записывает в ChannelOptions.TimecodeFormat значение AjaMediaCaptureUtils::ConvertTimecode(InAjaMediaOutput->TimecodeFormat)
544 Записывает в ChannelOptions.OutputReferenceType значение AjaMediaCaptureUtils::Convert(InAjaMediaOutput->OutputConfiguration.OutputReference)
545 Записывает в ChannelOptions.bUseGPUDMA значение ShouldCaptureRHIResource()
546 Записывает в ChannelOptions.bDirectlyWriteAudio значение InAjaMediaOutput->bOutputAudioOnAudioThread
547 Записывает в ChannelOptions.bStopOnTimeout значение InAjaMediaOutput->bStopOutputOnCardTimeout
549 Записывает в ChannelOptions.HDROptions значение AjaMediaCaptureUtils::MakeAjaHDRMetadata(InAjaMediaOutput->HDROptions)
551 Записывает в bOutputAudio значение InAjaMediaOutput->bOutputAudio
552 Записывает в bDirectlyWriteAudio значение InAjaMediaOutput->bOutputAudioOnAudioThread
554 Если (bOutputAudio)
556   Если (!CreateAudioOutput(AudioDeviceHandle, InAjaMediaOutput))
558     Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Failed to initialize audio output.")
562 Если (GEngine)
564   Записывает в NumInputChannels значение GEngine->GetEngineSubsystem<UMediaIOCoreSubsystem>()->GetNumAudioInputChannels()
565   Записывает в NumOutputChannels значение static_cast<int32>(InAjaMediaOutput->NumOutputAudioChannels)
568 Записывает в PixelFormat значение InAjaMediaOutput->PixelFormat
569 Записывает в UseKey значение ChannelOptions.bUseKey
571 Записывает в OutputChannel значение MakePimpl<FAJAOutputChannel>()
572 Если (!OutputChannel->Initialize(DeviceOptions, ChannelOptions))
574   Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "The AJA output port for '%ls' could not be opened.", *InAjaMediaOutput->GetName())
575   Вызывает OutputChannel.Reset()
576   Вызывает OutputCallback.Reset()
577   Возвращает false
580 Если (bWaitForSyncEvent)
582   Объявляет — const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VSync"));
583   Объявляет — bool bLockToVsync = CVar->GetValueOnGameThread() != 0;
584   Если (bLockToVsync)
586     Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "The Engine use VSync and something wants to wait for the sync event. This may break the \"gen-lock\".")
589   Объявляет — const bool bIsManualReset = false;
590   Записывает в WakeUpEvent значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
593 Если (ShouldCaptureRHIResource())
595   Вызывает UE_LOGF(LogAjaMediaOutput, Display, "Aja capture started using GPU Direct")
598 Возвращает true
```

<a id="sym-424881"></a>

## UAjaMediaCapture::CreateAudioOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 601 · function

```
bool UAjaMediaCapture::CreateAudioOutput(const FAudioDeviceHandle & InAudioDeviceHandle,const UAjaMediaOutput * InAjaMediaOutput)
```

AST · строки 601–615

```
603 Если (GEngine && bOutputAudio && InAjaMediaOutput)
605   Объявляет — UMediaIOCoreSubsystem::FCreateAudioOutputArgs Args;
606   Записывает в Args.NumOutputChannels значение static_cast<int32>(InAjaMediaOutput->NumOutputAudioChannels)
607   Записывает в Args.TargetFrameRate значение FrameRate
608   Записывает в Args.MaxSampleLatency значение Align(InAjaMediaOutput->AudioBufferSize, 4)
609   Записывает в Args.OutputSampleRate значение static_cast<uint32>(InAjaMediaOutput->AudioSampleRate)
610   Записывает в Args.AudioDeviceHandle значение InAudioDeviceHandle
611   Записывает в AudioOutput значение GEngine->GetEngineSubsystem<UMediaIOCoreSubsystem>()->CreateAudioOutput(Args)
612   Возвращает AudioOutput.IsValid()
614 Возвращает false
```

<a id="sym-424882"></a>

## UAjaMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 617 · function

```
void UAjaMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 617–628

```
619 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_RenderingThread)
621 Объявляет — FMediaCaptureResourceData InResourceData;
622 Записывает в InResourceData.Buffer значение InBuffer
623 Записывает в InResourceData.Width значение Width
624 Записывает в InResourceData.Height значение Height
625 Записывает в InResourceData.BytesPerRow значение BytesPerRow
627 Вызывает OnFrameCapturedInternal_AnyThread(InBaseData, InUserData, MoveTemp(InResourceData))
```

<a id="sym-424883"></a>

## UAjaMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 630 · function

```
void UAjaMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate &,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

Передаёт управление OnRHIResourceCaptured_AnyThread с аргументами InBaseData, InUserData, InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 630–633

```
632 Вызывает OnRHIResourceCaptured_AnyThread(InBaseData, InUserData, InTexture)
```

<a id="sym-424884"></a>

## UAjaMediaCapture::LockDMATexture_RenderThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 635 · function

```
void UAjaMediaCapture::LockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

AST · строки 635–678

```
637 Если (ShouldCaptureRHIResource())
639   Если (!TexturesToRelease.Contains(InTexture))
641     Вызывает TexturesToRelease.Add(InTexture)
643     Объявляет — FRHITexture* Texture = InTexture->GetTexture2D();
644     Объявляет — UE::GPUTextureTransfer::FRegisterDMATextureArgs Args;
645     Записывает в Args.RHITexture значение Texture
647     Записывает в Args.RHIResourceMemory значение nullptr
648     Записывает в Args.Width значение Texture->GetDesc().GetSize().X
649     Записывает в Args.Height значение Texture->GetDesc().GetSize().Y
651     Если (Args.RHITexture->GetFormat() == EPixelFormat::PF_B8G8R8A8)
653       Записывает в Args.PixelFormat значение UE::GPUTextureTransfer::EPixelFormat::PF_8Bit
654       Записывает в Args.Stride значение Args.Width * 4
656     Иначе
656       Если (Args.RHITexture->GetFormat() == EPixelFormat::PF_R32G32B32A32_UINT)
658         Записывает в Args.PixelFormat значение UE::GPUTextureTransfer::EPixelFormat::PF_10Bit
659         Записывает в Args.Stride значение Args.Width * 16
661       Иначе
661         Если (Args.RHITexture->GetFormat() == EPixelFormat::PF_A2B10G10R10)
664           Записывает в Args.PixelFormat значение UE::GPUTextureTransfer::EPixelFormat::PF_8Bit
665           Записывает в Args.Stride значение Args.Width * 4
667         Иначе
669           Вызывает checkf(false, TEXT("Format not supported"))
672     Вызывает TextureTransfer->RegisterTexture(Args)
675   Вызывает TextureTransfer->LockTexture(InTexture->GetTexture2D())
```

<a id="sym-424885"></a>

## UAjaMediaCapture::UnlockDMATexture_RenderThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 680 · function

```
void UAjaMediaCapture::UnlockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

AST · строки 680–687

```
682 Если (ShouldCaptureRHIResource())
684   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_RenderingThread::UnlockDMATexture)
685   Вызывает TextureTransfer->UnlockTexture(InTexture->GetTexture2D())
```

<a id="sym-424886"></a>

## UAjaMediaCapture::SupportsAnyThreadCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 689 · function

```
bool UAjaMediaCapture::SupportsAnyThreadCapture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 689–692

```
691 Возвращает true
```

<a id="sym-424887"></a>

## UAjaMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 694 · function

```
void UAjaMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

AST · строки 694–698

```
696 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_AnyThread)
697 Вызывает OnFrameCapturedInternal_AnyThread(InBaseData, InUserData, InResourceData)
```

<a id="sym-424888"></a>

## UAjaMediaCapture::WaitForSync_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 700 · function

```
void UAjaMediaCapture::WaitForSync_AnyThread() const
```

AST · строки 700–709

```
702 Если (bWaitForSyncEvent)
704   Если (WakeUpEvent && GetState() != EMediaCaptureState::Error)
706     Вызывает WakeUpEvent->Wait()
```

<a id="sym-424889"></a>

## UAjaMediaCapture::OutputAudio_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 711 · function

```
void UAjaMediaCapture::OutputAudio_AnyThread(const AJA::AJAOutputFrameBufferData & FrameBuffer) const
```

AST · строки 711–728

```
713 Если (bOutputAudio && !bDirectlyWriteAudio)
715   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_RenderingThread::SetAudio)
718   Объявляет — const TSharedPtr<FMediaIOAudioOutput> LocalAudioOutput = AudioOutput;
719   Если (!LocalAudioOutput)
721     Завершает вызов без значения
724   Объявляет — const int32 NumSamplesToPull = FMath::RoundToInt32(48000.f * LocalAudioOutput->NumInputChannels / FrameRate.AsDecimal());
725   Объявляет — TArray<int32> AudioSamples = LocalAudioOutput->GetAudioSamples<int32>(NumSamplesToPull);
726   Вызывает OutputChannel->SetAudioFrameData(FrameBuffer, reinterpret_cast<uint8*>(AudioSamples.GetData()), AudioSamples.Num() * sizeof(int32))
```

<a id="sym-424890"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnInitializationCompleted

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 733 · function

```
void UAjaMediaCapture::FAjaOutputCallback::OnInitializationCompleted(bool bSucceed)
```

Границы Ctags · строки 733–745

```
735 Вызывает check(Owner)
736 Если (Owner->GetState() != EMediaCaptureState::Stopped)
738   Вызывает Owner->SetState(bSucceed ? EMediaCaptureState::Capturing : EMediaCaptureState::Error)
741 Если (Owner->WakeUpEvent)
743   Вызывает Owner->WakeUpEvent->Trigger()
```

<a id="sym-424891"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameCopied

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 747 · function

```
bool UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameCopied(const AJA::AJAOutputFrameData & InFrameData)
```

Границы Ctags · строки 747–771

```
749 Объявляет — const uint32 FrameDropCount = InFrameData.FramesDropped;
750 Если (Owner->bLogDropFrame)
752   Если (FrameDropCount > LastFrameDropCount)
754     Обновляет PreviousDroppedCount операцией += с FrameDropCount - LastFrameDropCount
756     Объявляет — static const int32 NumMaxFrameBeforeWarning = 50;
757     Если (PreviousDroppedCount % NumMaxFrameBeforeWarning == 0)
759       Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "Loosing frames on AJA output %ls. The current count is %lld.", *Owner->PortName, PreviousDroppedCount)
762   Иначе
762     Если (PreviousDroppedCount > 0)
764       Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "Lost %lld frames on AJA output %ls. Frame rate may be too slow.", PreviousDroppedCount, *Owner->PortName)
765       Записывает в PreviousDroppedCount значение 0
768 Записывает в LastFrameDropCount значение FrameDropCount
770 Возвращает true
```

<a id="sym-424892"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameStarted

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 773 · function

```
void UAjaMediaCapture::FAjaOutputCallback::OnOutputFrameStarted()
```

Границы Ctags · строки 773–779

```
775 Если (Owner->WakeUpEvent)
777   Вызывает Owner->WakeUpEvent->Trigger()
```

<a id="sym-424893"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnCompletion

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 781 · function

```
void UAjaMediaCapture::FAjaOutputCallback::OnCompletion(bool bSucceed)
```

Границы Ctags · строки 781–792

```
783 Если (!bSucceed)
785   Вызывает Owner->SetState(EMediaCaptureState::Error)
788 Если (Owner->WakeUpEvent)
790   Вызывает Owner->WakeUpEvent->Trigger()
```

<a id="sym-424894"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnRequestInputBuffer

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 794 · function

```
bool UAjaMediaCapture::FAjaOutputCallback::OnRequestInputBuffer(const AJA::AJARequestInputBufferData & RequestBuffer,AJA::AJARequestedInputBufferData & OutRequestedBuffer)
```

Границы Ctags · строки 794–798

```
796 Вызывает check(false)
797 Возвращает false
```

<a id="sym-424895"></a>

## UAjaMediaCapture::FAjaOutputCallback::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 800 · function

```
bool UAjaMediaCapture::FAjaOutputCallback::OnInputFrameReceived(const AJA::AJAInputFrameData & InInputFrame,const AJA::AJAAncillaryFrameData & InAncillaryFrame,const AJA::AJAAudioFrameData & AudioFrame,const AJA::AJAVideoFrameData & VideoFrame)
```

Границы Ctags · строки 800–804

```
802 Вызывает check(false)
803 Возвращает false
```

<a id="sym-424896"></a>

## UAjaMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 806 · function

```
void UAjaMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 806–840

```
808 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_AnyThread)
811 Объявляет — FScopeLock ScopeLock(&CopyingCriticalSection);
812 Если (OutputChannel)
814   Объявляет — const AJA::FTimecode Timecode = AjaMediaCaptureDevice::ConvertToAJATimecode(InBaseData.SourceFrameTimecode, InBaseData.SourceFrameTimecodeFramerate.AsDecimal(), FrameRate.AsDecimal());
816   Объявляет — AJA::AJAOutputFrameBufferData FrameBuffer;
817   Записывает в FrameBuffer.Timecode значение Timecode
818   Записывает в FrameBuffer.FrameIdentifier значение InBaseData.SourceFrameNumberRenderThread
820   Объявляет — bool bSetVideoResult = false;
822   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured_RenderingThread::SetVideo_GPUDirect)
823   Записывает в bSetVideoResult значение OutputChannel->SetVideoFrameData(FrameBuffer, InTexture->GetTexture2D())
828   Если (bSetVideoResult)
830     Вызывает OutputAudio_AnyThread(FrameBuffer)
833   Вызывает WaitForSync_AnyThread()
836 Иначе
836   Если (GetState() != EMediaCaptureState::Stopped)
838     Вызывает SetState(EMediaCaptureState::Error)
```

<a id="sym-424897"></a>

## UAjaMediaCapture::OnFrameCapturedInternal_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 842 · function

```
void UAjaMediaCapture::OnFrameCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

AST · строки 842–905

```
845 Объявляет — FScopeLock ScopeLock(&CopyingCriticalSection);
846 Если (OutputChannel)
848   Объявляет — const AJA::FTimecode Timecode = AjaMediaCaptureDevice::ConvertToAJATimecode(InBaseData.SourceFrameTimecode, InBaseData.SourceFrameTimecodeFramerate.AsDecimal(), FrameRate.AsDecimal());
849   Объявляет — const AjaMediaCaptureDevice::FAjaMediaEncodeOptions EncodeOptions(InResourceData.Width, InResourceData.Height, PixelFormat, UseKey);
851   Если (bEncodeTimecodeInTexel)
853     Объявляет — const FMediaIOCoreEncodeTime EncodeTime(EncodeOptions.EncodePixelFormat, InResourceData.Buffer, EncodeOptions.Stride, EncodeOptions.TimeEncodeWidth, InResourceData.Height);
854     Вызывает EncodeTime.Render(Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames)
857   Объявляет — AJA::AJAOutputFrameBufferData FrameBuffer;
858   Записывает в FrameBuffer.Timecode значение Timecode
859   Записывает в FrameBuffer.FrameIdentifier значение InBaseData.SourceFrameNumber
862   Записывает в FrameBuffer.bEvenFrame значение GFrameCounterRenderThread % 2 == 0
867   Объявляет — using namespace UE::MediaIOCore;
868   Объявляет — const FName SyncName = InterlaceFieldSync::GetSyncName();
869   Объявляет — EDisplayedFieldIdentity DisplayedField = EDisplayedFieldIdentity::Unknown;
872   Если (!SyncName.IsNone() && FDisplayedFieldRegistry::Get().Lookup(SyncName, InBaseData.SourceFrameNumberRenderThread, DisplayedField) && DisplayedField != EDisplayedFieldIdentity::Unknown)
876     Записывает в FrameBuffer.bEvenFrame значение DisplayedField == EDisplayedFieldIdentity::FirstField
880   Объявляет — bool bSetVideoResult = false;
882   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::OnFrameCaptured::SetVideo)
883   Записывает в bSetVideoResult значение OutputChannel->SetVideoFrameData(FrameBuffer, reinterpret_cast<uint8_t*>(InResourceData.Buffer), EncodeOptions.Stride * InResourceData.Height)
888   Если (bSetVideoResult)
890     Вызывает OutputAudio_AnyThread(FrameBuffer)
893   Если (bAjaWriteInputRawDataCmdEnable)
895     Вызывает MediaIOCoreFileWriter::WriteRawFile(EncodeOptions.OutputFilename, reinterpret_cast<uint8*>(InResourceData.Buffer), EncodeOptions.Stride * InResourceData.Height)
896     Записывает в bAjaWriteInputRawDataCmdEnable значение false
899   Вызывает WaitForSync_AnyThread()
901 Иначе
901   Если (GetState() != EMediaCaptureState::Stopped)
903     Вызывает SetState(EMediaCaptureState::Error)
```

<a id="sym-424898"></a>

## UAjaMediaCapture::OnAudioBufferReceived_AudioThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 907 · function

```
void UAjaMediaCapture::OnAudioBufferReceived_AudioThread(Audio::FDeviceId DeviceId,float * Data,int32 NumSamples) const
```

AST · строки 907–919

```
909 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAjaMediaCapture::AudioBufferReceived)
911 Если (bOutputAudio && OutputChannel)
913   Если (ensure(NumInputChannels != 0))
915     Объявляет — const TArray<int32> ConvertedSamples = FMediaIOAudioOutput::ConvertAndUpmixBuffer<int32>(MakeArrayView<float>(Data, NumSamples), NumInputChannels, NumOutputChannels);
916     Вызывает OutputChannel->DMAWriteAudio(reinterpret_cast<const uint8*>(ConvertedSamples.GetData()), ConvertedSamples.Num() * sizeof(int32))
```

<a id="sym-424899"></a>

## UAjaMediaCapture::PostCaptureCleanupImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaCapture.cpp, строка 921 · function

```
void UAjaMediaCapture::PostCaptureCleanupImpl()
```

AST · строки 921–944

```
923 Вызывает OutputChannel.Reset()
924 Вызывает OutputCallback.Reset()
926 Если (WakeUpEvent)
928   Вызывает FPlatformProcess::ReturnSynchEventToPool(WakeUpEvent)
929   Записывает в WakeUpEvent значение nullptr
932 Если (GEngine)
934   Объявляет — UMediaIOCoreSubsystem* SubSystem = GEngine->GetEngineSubsystem<UMediaIOCoreSubsystem>();
935   Если (SubSystem)
937     Вызывает SubSystem->OnBufferReceived_AudioThread().RemoveAll(this)
941 Вызывает AudioOutput.Reset()
943 Вызывает RestoreViewportTextureAlpha(GetCapturingSceneViewport())
```

<a id="sym-424900"></a>

## UAjaFrameGrabberProtocol::UAjaFrameGrabberProtocol

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaFrameGrabberProtocol.cpp, строка 17 · function

```
UAjaFrameGrabberProtocol::UAjaFrameGrabberProtocol(const FObjectInitializer & ObjInit)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjInit) , Information("FrameRate, Resolution, Output Directory and Filename Format options won't be used with AJA output") , TransientMediaOutputPtr(nullptr) , TransientMediaCapturePtr(nullptr)
22 Пустое тело функции.
```

<a id="sym-424901"></a>

## UAjaFrameGrabberProtocol::StartCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaFrameGrabberProtocol.cpp, строка 25 · function

```
bool UAjaFrameGrabberProtocol::StartCaptureImpl()
```

AST · строки 25–63

```
27 Если (MediaOutput == nullptr)
29   Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Couldn't start the capture. No Media Output was provided.")
30   Возвращает false
33 Записывает в TransientMediaOutputPtr значение Cast<UAjaMediaOutput>(MediaOutput.TryLoad())
34 Если (TransientMediaOutputPtr == nullptr)
36   Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Couldn't start the capture. No Media Output was provided.")
37   Возвращает false
40 Если (TransientMediaOutputPtr->GetRequestedFrameRate() != CaptureHost->GetCaptureFrameRate())
42   Вызывает UE_LOGF(LogAjaMediaOutput, Warning, "AjaMediaOutput %ls FrameRate doesn't match sequence FrameRate.", *TransientMediaOutputPtr->GetName())
43   Возвращает false
46 Записывает в TransientMediaCapturePtr значение CastChecked<UAjaMediaCapture>(TransientMediaOutputPtr->CreateMediaCapture(), ECastCheckedType::NullAllowed)
47 Если (TransientMediaCapturePtr)
49   Объявляет — bool bResult = TransientMediaCapturePtr->CaptureSceneViewport(InitSettings->SceneViewport, FMediaCaptureOptions());
50   Если (!bResult)
52     Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Could not initialize the Media Capture.")
53     Возвращает false
56 Иначе
58   Вызывает UE_LOGF(LogAjaMediaOutput, Error, "Could not create the Media Capture.")
59   Возвращает false
62 Возвращает true
```

<a id="sym-424902"></a>

## UAjaFrameGrabberProtocol::HasFinishedProcessingImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaFrameGrabberProtocol.cpp, строка 65 · function

```
bool UAjaFrameGrabberProtocol::HasFinishedProcessingImpl() const
```

AST · строки 65–68

```
67 Возвращает TransientMediaCapturePtr == nullptr || TransientMediaCapturePtr->HasFinishedProcessing()
```

<a id="sym-424903"></a>

## UAjaFrameGrabberProtocol::FinalizeImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaFrameGrabberProtocol.cpp, строка 70 · function

```
void UAjaFrameGrabberProtocol::FinalizeImpl()
```

AST · строки 70–77

```
72 Если (TransientMediaCapturePtr)
74   Вызывает TransientMediaCapturePtr->StopCapture(true)
75   Записывает в TransientMediaCapturePtr значение nullptr
```

<a id="sym-424904"></a>

## UAjaMediaOutput::UAjaMediaOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 21 · function

```
UAjaMediaOutput::UAjaMediaOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–35

```
22 Инициализирует — : Super(ObjectInitializer) , bOutputWithAutoCirculating(false) , TimecodeFormat(EMediaIOTimecodeFormat::LTC) , PixelFormat(EAjaMediaOutputPixelFormat::PF_8BIT_YUV) , bOutputIn3GLevelB(false) , bInvertKeyOutput(false) , bOutputAudio(false) , NumberOfAJABuffers(2) , bInterlacedFieldsTimecodeNeedToMatch(false) , bWaitForSyncEvent(false) , bLogDropFrame(true) , bEncodeTimecodeInTexel(false)
34 Пустое тело функции.
```

<a id="sym-424905"></a>

## UAjaMediaOutput::Validate

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 37 · function

```
bool UAjaMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 37–143

```
39 Если (!Super::Validate(OutFailureReason))
41   Возвращает false
44 Если (!OutputConfiguration.IsValid())
46   Записывает в OutFailureReason значение FString::Printf(TEXT("The Configuration of '%s' is invalid ."), *GetName())
47   Возвращает false
50 Объявляет — IAjaMediaModule& MediaModule = FModuleManager::LoadModuleChecked<IAjaMediaModule>(TEXT("AjaMedia"));
51 Если (!MediaModule.IsInitialized())
53   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s'. The Aja library was not initialized."), *GetName())
54   Возвращает false
57 Если (!MediaModule.CanBeUsed())
59   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s' because Aja card cannot be used. Are you in a Commandlet? You may override this behavior by launching with -ForceAjaUsage"), *GetName())
60   Возвращает false
63 Объявляет — AJA::AJADeviceScanner Scanner;
64 Объявляет — AJA::AJADeviceScanner::DeviceInfo DeviceInfo;
65 Если (!Scanner.GetDeviceInfo(OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier, DeviceInfo))
67   Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't exist on this machine."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
68   Возвращает false
71 Если (!DeviceInfo.bIsSupported)
73   Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that is not supported by the AJA SDK."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
74   Возвращает false
77 Объявляет — const bool bDeviceHasOutput = DeviceInfo.NumSdiOutput > 0;
78 Если (!bDeviceHasOutput)
80   Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that can't do playback."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
81   Возвращает false
84 Если (!DeviceInfo.bCanFrameStore1DoPlayback)
86   Если (OutputConfiguration.MediaConfiguration.MediaConnection.PortIdentifier == 1)
88     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that can't do playback on port 1."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
89     Возвращает false
92   Если (OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey && OutputConfiguration.MediaConfiguration.MediaConnection.PortIdentifier == 1)
94     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that can't do playback on port 1."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
95     Возвращает false
99 Если (OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey)
102   Если (PixelFormat == EAjaMediaOutputPixelFormat::PF_8BIT_YUV && !DeviceInfo.bSupportPixelFormat8bitARGB)
104     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't support the 8bit ARGB pixel format."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
105     Возвращает false
107   Если (PixelFormat == EAjaMediaOutputPixelFormat::PF_10BIT_YUV && !DeviceInfo.bSupportPixelFormat10bitRGB)
109     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't support the 10bit RGB pixel format."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
110     Возвращает false
113 Иначе
115   Если (PixelFormat == EAjaMediaOutputPixelFormat::PF_8BIT_YUV && !DeviceInfo.bSupportPixelFormat8bitYCBCR)
117     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't support the 8bit YUV pixel format."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
118     Возвращает false
120   Если (PixelFormat == EAjaMediaOutputPixelFormat::PF_10BIT_YUV && !DeviceInfo.bSupportPixelFormat10bitYCBCR)
122     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't support the 10bit YUV pixel format."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
123     Возвращает false
127 Если (bOutputIn3GLevelB)
129   Если (!DeviceInfo.bCanDo3GLevelConversion)
131     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' use the device '%s' that doesn't support the 3G level conversion."), *GetName(), *OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
132     Возвращает false
134   Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
135   Если (!Descriptor.bIsVideoFormatA)
137     Записывает в OutFailureReason значение FString::Printf(TEXT("The MediaOutput '%s' wants level A to level B conversion but it's not supported by the format."), *GetName())
138     Возвращает false
142 Возвращает true
```

<a id="sym-424906"></a>

## UAjaMediaOutput::GetRequestedFrameRate

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 145 · function

```
FFrameRate UAjaMediaOutput::GetRequestedFrameRate() const
```

AST · строки 145–148

```
147 Возвращает OutputConfiguration.MediaConfiguration.MediaMode.FrameRate
```

<a id="sym-424907"></a>

## UAjaMediaOutput::GetRequestedSize

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 150 · function

```
FIntPoint UAjaMediaOutput::GetRequestedSize() const
```

AST · строки 150–153

```
152 Возвращает OutputConfiguration.MediaConfiguration.MediaMode.Resolution
```

<a id="sym-424908"></a>

## UAjaMediaOutput::GetRequestedPixelFormat

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 155 · function

```
EPixelFormat UAjaMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 155–168

```
157 Объявляет — EPixelFormat Result = EPixelFormat::PF_A2B10G10R10;
158 Выбор ветви — switch (PixelFormat)
160   Ветка EAjaMediaOutputPixelFormat::PF_8BIT_YUV
161     Записывает в Result значение EPixelFormat::PF_B8G8R8A8
162     Выходит из ближайшего цикла или switch — break;
163   Ветка EAjaMediaOutputPixelFormat::PF_10BIT_YUV
164     Записывает в Result значение EPixelFormat::PF_A2B10G10R10
165     Выходит из ближайшего цикла или switch — break;
167 Возвращает Result
```

<a id="sym-424909"></a>

## UAjaMediaOutput::GetConversionOperation

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 170 · function

```
EMediaCaptureConversionOperation UAjaMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 170–206

```
172 Объявляет — EMediaCaptureConversionOperation Result = EMediaCaptureConversionOperation::NONE;
174 Выбор ветви — switch (PixelFormat)
176   Ветка EAjaMediaOutputPixelFormat::PF_8BIT_YUV
177     Если (OutputConfiguration.OutputType == EMediaIOOutputType::Fill)
179       Записывает в Result значение EMediaCaptureConversionOperation::RGBA8_TO_YUV_8BIT
181     Иначе
181       Если (OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey && bInvertKeyOutput)
183         Записывает в Result значение EMediaCaptureConversionOperation::INVERT_ALPHA
185       Иначе
187         Записывает в Result значение EMediaCaptureConversionOperation::NONE
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EAjaMediaOutputPixelFormat::PF_10BIT_YUV
191     Если (OutputConfiguration.OutputType == EMediaIOOutputType::Fill)
193       Записывает в Result значение EMediaCaptureConversionOperation::RGB10_TO_YUVv210_10BIT
195     Иначе
195       Если (OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey && bInvertKeyOutput)
197         Записывает в Result значение EMediaCaptureConversionOperation::INVERT_ALPHA
199       Иначе
201         Записывает в Result значение EMediaCaptureConversionOperation::NONE
203     Выходит из ближайшего цикла или switch — break;
205 Возвращает Result
```

<a id="sym-424910"></a>

## UAjaMediaOutput::GetDescriptionString

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 209 · function

```
FString UAjaMediaOutput::GetDescriptionString() const
```

AST · строки 209–218

```
211 Объявляет — IMediaIOCoreDeviceProvider* DeviceProviderPtr = IMediaIOCoreModule::Get().GetDeviceProvider(FAjaDeviceProvider::GetProviderName());
212 Если (DeviceProviderPtr)
214   Возвращает DeviceProviderPtr->ToText(OutputConfiguration).ToString()
217 Возвращает Super::GetDescriptionString()
```

<a id="sym-424911"></a>

## UAjaMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 220 · function

```
void UAjaMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 220–239

```
222 Объявляет — IMediaIOCoreDeviceProvider* DeviceProviderPtr = IMediaIOCoreModule::Get().GetDeviceProvider(FAjaDeviceProvider::GetProviderName());
223 Если (!DeviceProviderPtr)
225   Завершает вызов без значения
228 Объявляет — const FText ConfigHeader = LOCTEXT("MediaConfigurationHeader", "Media Configuration");
230 Объявляет — const FText SourceText = FText::Format(LOCTEXT("TransportFormat", "{0} {1}"), DeviceProviderPtr->GetTransportName(OutputConfiguration.MediaConfiguration.MediaConnection.TransportType, OutputConfiguration.MediaConfiguration.MediaConnection.QuadTransportType), FText::AsNumber(OutputConfiguration.MediaConfiguration.MediaConnection.PortIdentifier));
234 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("DeviceLabel", "Device"), FText::FromName(OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName)))
235 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("SourceLabel", "Source"), SourceText))
236 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("ResolutionLabel", "Resolution"), OutputConfiguration.MediaConfiguration.MediaMode.GetModeName()))
237 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("StandardLabel", "Standard"), UEnum::GetDisplayValueAsText(OutputConfiguration.MediaConfiguration.MediaMode.Standard)))
238 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("FramerateLabel", "Framerate"), OutputConfiguration.MediaConfiguration.MediaMode.FrameRate.ToPrettyText()))
```

<a id="sym-424912"></a>

## UAjaMediaOutput::CreateMediaCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 242 · function

```
UMediaCapture * UAjaMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 242–250

```
244 Объявляет — UMediaCapture* Result = NewObject<UAjaMediaCapture>();
245 Если (Result)
247   Вызывает Result->SetMediaOutput(this)
249 Возвращает Result
```

<a id="sym-424913"></a>

## UAjaMediaOutput::CanEditChange

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 253 · function

```
bool UAjaMediaOutput::CanEditChange(const FProperty * InProperty) const
```

AST · строки 253–293

```
255 Если (!Super::CanEditChange(InProperty))
257   Возвращает false
260 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, bEncodeTimecodeInTexel))
262   Возвращает TimecodeFormat != EMediaIOTimecodeFormat::None
265 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, bOutputIn3GLevelB))
267   Объявляет — bool bValid = false;
268   Если (OutputConfiguration.IsValid())
270     Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
271     Записывает в bValid значение Descriptor.bIsVideoFormatA
273   Возвращает bValid
276 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, bInvertKeyOutput))
278   Возвращает (OutputConfiguration.OutputType == EMediaIOOutputType::FillAndKey)
281 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, bInterlacedFieldsTimecodeNeedToMatch))
283   Объявляет — bool bValid = false;
284   Если (OutputConfiguration.IsValid() && TimecodeFormat != EMediaIOTimecodeFormat::None)
286     Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
287     Записывает в bValid значение Descriptor.bIsInterlacedStandard
289   Возвращает bValid
292 Возвращает true
```

<a id="sym-424914"></a>

## UAjaMediaOutput::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutput.cpp, строка 295 · function

```
void UAjaMediaOutput::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 295–335

```
297 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, TimecodeFormat))
299   Если (TimecodeFormat == EMediaIOTimecodeFormat::None)
301     Записывает в bEncodeTimecodeInTexel значение false
302     Записывает в bInterlacedFieldsTimecodeNeedToMatch значение false
306 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAjaMediaOutput, OutputConfiguration))
308   Если (bOutputIn3GLevelB)
310     Записывает в bOutputIn3GLevelB значение false
311     Если (OutputConfiguration.IsValid())
313       Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
314       Записывает в bOutputIn3GLevelB значение Descriptor.bIsVideoFormatA
318   Если (OutputConfiguration.OutputType == EMediaIOOutputType::Fill)
320     Записывает в bInvertKeyOutput значение false
323   Если (bInterlacedFieldsTimecodeNeedToMatch)
325     Записывает в bInterlacedFieldsTimecodeNeedToMatch значение false
326     Если (OutputConfiguration.IsValid() && TimecodeFormat != EMediaIOTimecodeFormat::None)
328       Объявляет — AJA::AJAVideoFormats::VideoFormatDescriptor Descriptor = AJA::AJAVideoFormats::GetVideoFormat(OutputConfiguration.MediaConfiguration.MediaMode.DeviceModeIdentifier);
329       Записывает в bInterlacedFieldsTimecodeNeedToMatch значение Descriptor.bIsInterlacedStandard
334 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-424915"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutputModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAjaMediaOutput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-424916"></a>

## FAjaMediaOutputModule::StartupModule

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutputModule.cpp, строка 9 · function

```
void FAjaMediaOutputModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-424917"></a>

## FAjaMediaOutputModule::ShutdownModule

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutputModule.cpp, строка 13 · function

```
void FAjaMediaOutputModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-424918"></a>

## FAjaMediaOutputModule::StartupModule

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutputModule.h, строка 11 · prototype

```
void FAjaMediaOutputModule::StartupModule()
```

[Разбор связанной реализации](symbols-0425.md#sym-424916)

<a id="sym-424919"></a>

## FAjaMediaOutputModule::ShutdownModule

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Private/AjaMediaOutputModule.h, строка 12 · prototype

```
void FAjaMediaOutputModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0425.md#sym-424917)

<a id="sym-424920"></a>

## UAjaMediaCapture::UAjaMediaCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 38 · prototype

```
UAjaMediaCapture::UAjaMediaCapture()
```

[Разбор связанной реализации](symbols-0425.md#sym-424857)

<a id="sym-424921"></a>

## UAjaMediaCapture::~UAjaMediaCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 39 · prototype

```
UAjaMediaCapture::~UAjaMediaCapture()
```

[Разбор связанной реализации](symbols-0425.md#sym-424858)

<a id="sym-424922"></a>

## UAjaMediaCapture::HasFinishedProcessing

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 42 · prototype

```
bool UAjaMediaCapture::HasFinishedProcessing() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424875)

Комментарий исходника

```
~ UMediaCapture interface
```

<a id="sym-424923"></a>

## UAjaMediaCapture::ValidateMediaOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 44 · prototype

```
bool UAjaMediaCapture::ValidateMediaOutput() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424859)

<a id="sym-424924"></a>

## UAjaMediaCapture::InitializeCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 45 · prototype

```
bool UAjaMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0425.md#sym-424860)

<a id="sym-424925"></a>

## UAjaMediaCapture::PostInitializeCaptureViewport

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 46 · prototype

```
bool UAjaMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0425.md#sym-424861)

<a id="sym-424926"></a>

## UAjaMediaCapture::UpdateSceneViewportImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 47 · prototype

```
bool UAjaMediaCapture::UpdateSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0425.md#sym-424862)

<a id="sym-424927"></a>

## UAjaMediaCapture::UpdateRenderTargetImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 48 · prototype

```
bool UAjaMediaCapture::UpdateRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0425.md#sym-424863)

<a id="sym-424928"></a>

## UAjaMediaCapture::UpdateMediaTextureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 49 · prototype

```
bool UAjaMediaCapture::UpdateMediaTextureImpl(UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424864)

<a id="sym-424929"></a>

## UAjaMediaCapture::UpdateAudioDeviceImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 50 · prototype

```
bool UAjaMediaCapture::UpdateAudioDeviceImpl(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0425.md#sym-424865)

<a id="sym-424930"></a>

## UAjaMediaCapture::StopCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 51 · prototype

```
void UAjaMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0425.md#sym-424866)

<a id="sym-424931"></a>

## UAjaMediaCapture::PostCaptureCleanupImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 52 · prototype

```
void UAjaMediaCapture::PostCaptureCleanupImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424899)

<a id="sym-424932"></a>

## UAjaMediaCapture::SupportsStopCapture_Future

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 53 · function

```
bool UAjaMediaCapture::SupportsStopCapture_Future() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-424933"></a>

## UAjaMediaCapture::StopCapture_Future

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 54 · prototype

```
TFuture<void> UAjaMediaCapture::StopCapture_Future()
```

[Разбор связанной реализации](symbols-0425.md#sym-424867)

<a id="sym-424934"></a>

## UAjaMediaCapture::ShouldCaptureRHIResource

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 55 · prototype

```
bool UAjaMediaCapture::ShouldCaptureRHIResource() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424869)

<a id="sym-424935"></a>

## UAjaMediaCapture::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 56 · prototype

```
bool UAjaMediaCapture::ShouldCaptureThisFrame(const FCaptureBaseData & InBaseData) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424870)

<a id="sym-424936"></a>

## UAjaMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 58 · prototype

```
void UAjaMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0425.md#sym-424882)

<a id="sym-424937"></a>

## UAjaMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 59 · prototype

```
void UAjaMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424883)

<a id="sym-424938"></a>

## UAjaMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 60 · prototype

```
void UAjaMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424896)

<a id="sym-424939"></a>

## UAjaMediaCapture::LockDMATexture_RenderThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 61 · prototype

```
void UAjaMediaCapture::LockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424884)

<a id="sym-424940"></a>

## UAjaMediaCapture::UnlockDMATexture_RenderThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 62 · prototype

```
void UAjaMediaCapture::UnlockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424885)

<a id="sym-424941"></a>

## UAjaMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 63 · prototype

```
void UAjaMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

[Разбор связанной реализации](symbols-0425.md#sym-424887)

<a id="sym-424942"></a>

## UAjaMediaCapture::SupportsAnyThreadCapture

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 64 · prototype

```
bool UAjaMediaCapture::SupportsAnyThreadCapture() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424886)

<a id="sym-424943"></a>

## UAjaMediaCapture::GetRGBToYUVConversionMatrix

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 65 · prototype

```
const FMatrix & UAjaMediaCapture::GetRGBToYUVConversionMatrix() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424876)

<a id="sym-424944"></a>

## UAjaMediaCapture::WaitForGPU

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 66 · prototype

```
void UAjaMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0425.md#sym-424877)

<a id="sym-424945"></a>

## UAjaMediaCapture::GetAnalyticsEventPrefix

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 69 · prototype

```
FString UAjaMediaCapture::GetAnalyticsEventPrefix() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424878)

<a id="sym-424946"></a>

## UAjaMediaCapture::GetAnalyticsEventAttributes

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 70 · prototype

```
void UAjaMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424879)

<a id="sym-424947"></a>

## UAjaMediaCapture::InitAJA

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 79 · prototype

```
bool UAjaMediaCapture::InitAJA(UAjaMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0425.md#sym-424880)

<a id="sym-424948"></a>

## UAjaMediaCapture::CreateAudioOutput

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 80 · prototype

```
bool UAjaMediaCapture::CreateAudioOutput(const FAudioDeviceHandle & InAudioDeviceHandle,const UAjaMediaOutput * InAjaMediaOutput)
```

[Разбор связанной реализации](symbols-0425.md#sym-424881)

<a id="sym-424949"></a>

## UAjaMediaCapture::WaitForSync_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 81 · prototype

```
void UAjaMediaCapture::WaitForSync_AnyThread() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424888)

<a id="sym-424950"></a>

## UAjaMediaCapture::OutputAudio_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 82 · prototype

```
void UAjaMediaCapture::OutputAudio_AnyThread(const AJA::AJAOutputFrameBufferData & FrameBuffer) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424889)

<a id="sym-424951"></a>

## UAjaMediaCapture::ApplyViewportTextureAlpha

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 83 · prototype

```
void UAjaMediaCapture::ApplyViewportTextureAlpha(TSharedPtr<FSceneViewport> InSceneViewport)
```

[Разбор связанной реализации](symbols-0425.md#sym-424871)

<a id="sym-424952"></a>

## UAjaMediaCapture::RestoreViewportTextureAlpha

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 84 · prototype

```
void UAjaMediaCapture::RestoreViewportTextureAlpha(TSharedPtr<FSceneViewport> InSceneViewport)
```

[Разбор связанной реализации](symbols-0425.md#sym-424872)

<a id="sym-424953"></a>

## UAjaMediaCapture::CleanupPreEditorExit

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 85 · prototype

```
bool UAjaMediaCapture::CleanupPreEditorExit()
```

[Разбор связанной реализации](symbols-0425.md#sym-424873)

<a id="sym-424954"></a>

## UAjaMediaCapture::OnEnginePreExit

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 86 · prototype

```
void UAjaMediaCapture::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0425.md#sym-424874)

<a id="sym-424955"></a>

## UAjaMediaCapture::OnFrameCapturedInternal_AnyThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 87 · prototype

```
void UAjaMediaCapture::OnFrameCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

[Разбор связанной реализации](symbols-0425.md#sym-424897)

<a id="sym-424956"></a>

## UAjaMediaCapture::OnAudioBufferReceived_AudioThread

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaCapture.h, строка 88 · prototype

```
void UAjaMediaCapture::OnAudioBufferReceived_AudioThread(Audio::FDeviceId DeviceId,float * Data,int32 NumSamples) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424898)

<a id="sym-424957"></a>

## UAjaFrameGrabberProtocol::UAjaFrameGrabberProtocol

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaFrameGrabberProtocol.h, строка 20 · prototype

```
UAjaFrameGrabberProtocol::UAjaFrameGrabberProtocol(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0425.md#sym-424900)

<a id="sym-424958"></a>

## UAjaFrameGrabberProtocol::StartCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaFrameGrabberProtocol.h, строка 23 · prototype

```
bool UAjaFrameGrabberProtocol::StartCaptureImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424901)

Комментарий исходника

```
~UMovieSceneCaptureProtocolBase implementation
```

<a id="sym-424959"></a>

## UAjaFrameGrabberProtocol::HasFinishedProcessingImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaFrameGrabberProtocol.h, строка 24 · prototype

```
bool UAjaFrameGrabberProtocol::HasFinishedProcessingImpl() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424902)

<a id="sym-424960"></a>

## UAjaFrameGrabberProtocol::FinalizeImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaFrameGrabberProtocol.h, строка 25 · prototype

```
void UAjaFrameGrabberProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424903)

<a id="sym-424961"></a>

## UAjaFrameGrabberProtocol::CanWriteToFileImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaFrameGrabberProtocol.h, строка 26 · function

```
bool UAjaFrameGrabberProtocol::CanWriteToFileImpl(const TCHAR * InFilename,bool bOverwriteExisting) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-424962"></a>

## UAjaMediaOutput::Validate

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 154 · prototype

```
bool UAjaMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424905)

<a id="sym-424963"></a>

## UAjaMediaOutput::GetRequestedFrameRate

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 156 · prototype

```
FFrameRate UAjaMediaOutput::GetRequestedFrameRate() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424906)

<a id="sym-424964"></a>

## UAjaMediaOutput::GetRequestedSize

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 157 · prototype

```
FIntPoint UAjaMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424907)

<a id="sym-424965"></a>

## UAjaMediaOutput::GetRequestedPixelFormat

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 158 · prototype

```
EPixelFormat UAjaMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424908)

<a id="sym-424966"></a>

## UAjaMediaOutput::GetConversionOperation

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 159 · prototype

```
EMediaCaptureConversionOperation UAjaMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424909)

<a id="sym-424967"></a>

## UAjaMediaOutput::GetDescriptionString

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 162 · prototype

```
FString UAjaMediaOutput::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0425.md#sym-424910)

<a id="sym-424968"></a>

## UAjaMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 163 · prototype

```
void UAjaMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424911)

<a id="sym-424969"></a>

## UAjaMediaOutput::CreateMediaCaptureImpl

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 167 · prototype

```
UMediaCapture * UAjaMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0425.md#sym-424912)

<a id="sym-424970"></a>

## UAjaMediaOutput::CanEditChange

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 172 · prototype

```
bool UAjaMediaOutput::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0425.md#sym-424913)

<a id="sym-424971"></a>

## UAjaMediaOutput::PostEditChangeChainProperty

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/AjaMediaOutput.h, строка 173 · prototype

```
void UAjaMediaOutput::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0425.md#sym-424914)

<a id="sym-424972"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/IAjaMediaOutputModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAjaMediaOutput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-424973"></a>

## IAjaMediaOutputModule::Get

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/IAjaMediaOutputModule.h, строка 26 · function

```
IAjaMediaOutputModule & IAjaMediaOutputModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IAjaMediaOutputModule >( "AjaMediaOutput" )
```

<a id="sym-424974"></a>

## IAjaMediaOutputModule::IsAvailable

Plugins/Media/AjaMedia/Source/AjaMediaOutput/Public/IAjaMediaOutputModule.h, строка 36 · function

```
bool IAjaMediaOutputModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "AjaMediaOutput" )
```

<a id="sym-424975"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 38 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AJAAncDIDSIDPair & inData)
```

Комментарий исходника

```
@brief	Writes a human-readable rendition of the given AJAAncDIDSIDPair into the given output stream.
@param		inOutStream		Specifies the output stream to be written.
@param[in]	inData			Specifies the AJAAncDIDSIDPair to be rendered into the output stream.
@return		A non-constant reference to the specified output stream.
```

<a id="sym-424976"></a>

## AJAAncDataTypeToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 72 · prototype

```
AJAExport const std::string & AJAAncDataTypeToString(const AJAAncDataType inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataType value (or empty if not possible).
@param[in]	inValue		Specifies the AJAAncDataType value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-424977"></a>

## AJAAncDataLinkToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 96 · prototype

```
AJAExport const std::string & AJAAncDataLinkToString(const AJAAncDataLink inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataLink value (or empty if not possible).
@param[in]	inValue		Specifies the AJAAncDataLink value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-424978"></a>

## AJAAncDataStreamToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 122 · prototype

```
AJAExport const std::string & AJAAncDataStreamToString(const AJAAncDataStream inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataStream value (or empty if not possible).
@param[in]	inValue		Specifies the AJAAncDataStream value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-424979"></a>

## AJAAncDataChannelToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 145 · prototype

```
AJAExport const std::string & AJAAncDataChannelToString(const AJAAncDataChannel inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataChannel value (or empty if not possible).
@param[in]	inValue		Specifies the AJAAncDataChannel value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-424980"></a>

## AncChannelSearchSelectToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 167 · prototype

```
AJAExport std::string AncChannelSearchSelectToString(const AncChannelSearchSelect inSelect,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AncChannelSearchSelect value (or empty if not possible).
@param[in]	inSelect	Specifies the AncChannelSearchSelect value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise returns the longer symbolic format.
```

<a id="sym-424981"></a>

## AJAAncDataSpaceToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 192 · prototype

```
AJAExport const std::string & AJAAncDataSpaceToString(const AJAAncDataSpace inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataSpace value (or empty if not possible).
@param[in]	inValue		Specifies the AJAAncDataSpace value to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-424982"></a>

## AJAAncLineNumberToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 206 · prototype

```
AJAExport std::string AJAAncLineNumberToString(const uint16_t inValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-424983"></a>

## AJAAncHorizOffsetToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 219 · prototype

```
AJAExport std::string AJAAncHorizOffsetToString(const uint16_t inValue)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given horizontal offset location value.
@param[in]	inValue		Specifies the horizontal offset location value to be converted.
```

<a id="sym-424984"></a>

## AJAAncDataLoc::AJAAncDataLoc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 229 · function

```
AJAAncDataLoc::AJAAncDataLoc(const AJAAncDataLink inLink=AJAAncDataLink_Unknown,const AJAAncDataChannel inChannel=AJAAncDataChannel_Unknown,const AJAAncDataSpace inIgnored=AJAAncDataSpace_Unknown,const uint16_t inLineNum=AJAAncDataLineNumber_Unknown,const uint16_t inHorizOffset=AJAAncDataHorizOffset_Unknown,const AJAAncDataStream inStream=AJAAncDataStream_1)
```

AST · строки 229–237

```
235 Вызывает AJA_UNUSED(inIgnored)
236 Вызывает SetDataLink(inLink).SetDataChannel(inChannel).SetLineNumber(inLineNum).SetHorizontalOffset(inHorizOffset).SetDataStream(inStream)
```

<a id="sym-424985"></a>

## AJAAncDataLoc::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 239 · function

```
bool AJAAncDataLoc::operator ==(const AJAAncDataLoc & inRHS) const
```

AST · строки 239–251

```
242 Объявляет — bool equal = (GetDataLink() == inRHS.GetDataLink() && GetDataStream() == inRHS.GetDataStream() && GetDataChannel() == inRHS.GetDataChannel() // No longer necessary && GetDataSpace() == inRHS.GetDataSpace() && GetLineNumber() == inRHS.GetLineNumber());
247 Если (equal && GetHorizontalOffset() && inRHS.GetHorizontalOffset())
248   Записывает в equal значение (GetHorizontalOffset() == inRHS.GetHorizontalOffset())
250 Возвращает equal
```

<a id="sym-424986"></a>

## AJAAncDataLoc::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 253 · function

```
bool AJAAncDataLoc::operator !=(const AJAAncDataLoc & inRHS) const
```

AST · строки 253–253

```
253 Возвращает !(*this == inRHS)
```

<a id="sym-424987"></a>

## AJAAncDataLoc::operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 255 · function

```
bool AJAAncDataLoc::operator <(const AJAAncDataLoc & inRHS) const
```

AST · строки 255–260

```
257 Объявляет — const uint64_t lhs (OrdinalValue());
258 Объявляет — const uint64_t rhs (inRHS.OrdinalValue());
259 Возвращает lhs < rhs
```

<a id="sym-424988"></a>

## AJAAncDataLoc::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 262 · function

```
bool AJAAncDataLoc::IsValid(void) const
```

AST · строки 262–269

```
264 Возвращает IS_VALID_AJAAncDataLink(mLink) && IS_VALID_AJAAncDataStream(mStream) && IS_VALID_AJAAncDataChannel(mChannel) && (IS_VALID_AJAAncDataSpace(GetDataSpace()) || (GetDataSpace() == AJAAncDataSpace_Unknown))
```

<a id="sym-424989"></a>

## AJAAncDataLoc::Compare

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 276 · prototype

```
AJAStatus AJAAncDataLoc::Compare(const AJAAncDataLoc & inRHS) const
```

Комментарий исходника

```
@brief		Compares me with another location.
@param[in]	inRHS	The location I'm to be compared with.
@return		AJA_STATUS_SUCCESS if equal;  otherwise AJA_STATUS_FAIL.
```

<a id="sym-424990"></a>

## AJAAncDataLoc::CompareWithInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 284 · prototype

```
std::string AJAAncDataLoc::CompareWithInfo(const AJAAncDataLoc & inRHS) const
```

Комментарий исходника

```
@brief		Compares me with another location and returns a string that describes what's different.
@param[in]	inRHS	The location I'm to be compared with.
@return		Empty string if equal;  otherwise a string that contains one or more differences found,
delimited by newline characters.
```

<a id="sym-424991"></a>

## AJAAncDataLoc::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 290 · function

```
AJAAncDataLoc & AJAAncDataLoc::Reset(void)
```

Границы Ctags · строки 290–298

```
292 Записывает в mLink значение AJAAncDataLink_Unknown
293 Записывает в mStream значение AJAAncDataStream_Unknown
294 Записывает в mChannel значение AJAAncDataChannel_Unknown
295 Записывает в mLineNum значение AJAAncDataLineNumber_Unknown
296 Записывает в mHorizOffset значение AJAAncDataHorizOffset_Unknown
297 Возвращает *this
```

<a id="sym-424992"></a>

## AJAAncDataLoc::GetDataLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 300 · function

```
AJAAncDataLink AJAAncDataLoc::GetDataLink(void) const
```

AST · строки 300–300

```
300 Возвращает mLink
```

<a id="sym-424993"></a>

## AJAAncDataLoc::IsDataLinkA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 301 · function

```
bool AJAAncDataLoc::IsDataLinkA(void) const
```

Результат определяет оператор == для левого операнда mLink и правого операнда AJAAncDataLink_A.

AST · строки 301–301

```
301 Возвращает mLink == AJAAncDataLink_A
```

<a id="sym-424994"></a>

## AJAAncDataLoc::IsDataLinkB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 302 · function

```
bool AJAAncDataLoc::IsDataLinkB(void) const
```

Результат определяет оператор == для левого операнда mLink и правого операнда AJAAncDataLink_B.

AST · строки 302–302

```
302 Возвращает mLink == AJAAncDataLink_B
```

<a id="sym-424995"></a>

## AJAAncDataLoc::GetDataStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 304 · function

```
AJAAncDataStream AJAAncDataLoc::GetDataStream(void) const
```

AST · строки 304–304

```
304 Возвращает mStream
```

<a id="sym-424996"></a>

## AJAAncDataLoc::GetDataChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 306 · function

```
AJAAncDataChannel AJAAncDataLoc::GetDataChannel(void) const
```

AST · строки 306–306

```
306 Возвращает mChannel
```

<a id="sym-424997"></a>

## AJAAncDataLoc::IsLumaChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 307 · function

```
bool AJAAncDataLoc::IsLumaChannel(void) const
```

Результат определяет оператор == для левого операнда mChannel и правого операнда AJAAncDataChannel_Y.

AST · строки 307–307

```
307 Возвращает mChannel == AJAAncDataChannel_Y
```

<a id="sym-424998"></a>

## AJAAncDataLoc::IsChromaChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 308 · function

```
bool AJAAncDataLoc::IsChromaChannel(void) const
```

Результат определяет оператор == для левого операнда mChannel и правого операнда AJAAncDataChannel_C.

AST · строки 308–308

```
308 Возвращает mChannel == AJAAncDataChannel_C
```

<a id="sym-424999"></a>

## AJAAncDataLoc::GetDataSpace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 316 · function

```
AJAAncDataSpace AJAAncDataLoc::GetDataSpace(void) const
```

AST · строки 316–323

```
318 Если (mHorizOffset == AJAAncDataHorizOffset_AnyVanc)
319   Возвращает AJAAncDataSpace_VANC
320 Если (mHorizOffset == AJAAncDataHorizOffset_AnyHanc)
321   Возвращает AJAAncDataSpace_HANC
322 Возвращает AJAAncDataSpace_Unknown
```

<a id="sym-425000"></a>

## AJAAncDataLoc::IsVanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 324 · function

```
bool AJAAncDataLoc::IsVanc(void) const
```

AST · строки 324–324

```
324 Возвращает GetDataSpace() == AJAAncDataSpace_VANC
```

